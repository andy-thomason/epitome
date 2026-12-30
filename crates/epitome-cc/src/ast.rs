//! The syntax tree.
//!
//! As in `epitome-rustc`, a node is a kind, the range of tokens it covers,
//! and a range of the child list. Nothing is copied out of the token list,
//! and all nodes live in one arena, `Ast::nodes`, referring to each other by
//! `NodeId`. Later stages record what they learn (types, what a name refers
//! to) in side tables indexed by `NodeId`; the tree itself is not changed
//! after parsing.
//!
//! Children are the parts that carry meaning: names, literals, operators,
//! the keywords that choose a form, and sub-constructs. Punctuation and the
//! keywords that only introduce a construct (`if`, `while`) are not
//! children; they are in the node's token range.
//!
//! A declarator is a chain: each of `Pointer`, `ArrayDecl`, `FuncDecl` and
//! `ParenDecl` has the declarator it wraps as its *last* child, except that
//! `ArrayDecl` and `FuncDecl` have it as their *first*, since `*` comes
//! before what it points to and `[]` and `()` come after. An abstract
//! declarator is the same without a `NameDecl` at the bottom.

use crate::pp::PpToken;
use crate::source::Loc;
use std::fmt::Write;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct NodeId(pub u32);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    // ---- leaves ----
    /// An identifier.
    Name,
    /// A number, or `true`, `false`, `nullptr` in C23.
    Number,
    CharLit,
    /// One string literal or several adjacent ones.
    StringLit,
    /// A keyword that chooses a form: `static`, `const`, `int`, `__extension__`.
    Keyword,
    /// An operator: `+`, `<<=`, `->`.
    Op,

    // ---- expressions ----
    /// `( Expr )`.
    Paren,
    /// A prefix operator: `Op Expr`.
    Unary,
    /// `Expr Op(++|--)`.
    Postfix,
    /// `Expr Op Expr`.
    Binary,
    /// `Expr Op Expr`, with an assignment operator.
    Assign,
    /// `Expr Expr? Expr`: the condition, the middle (absent in GNU `a ?: b`), the last.
    Cond,
    /// `Expr Expr+`: the comma operator.
    Comma,
    /// `( TypeName ) Expr`: `TypeName Expr`.
    Cast,
    /// `sizeof Expr`, `_Alignof Expr` (GNU): `Expr`.
    SizeofExpr,
    /// `sizeof ( TypeName )`: `TypeName`.
    SizeofType,
    /// `_Alignof ( TypeName )`: `TypeName`.
    AlignofType,
    /// `Expr Expr*`: the function and the arguments.
    Call,
    /// `Expr Expr`.
    Index,
    /// `Expr . Name`: `Expr Name`.
    Member,
    /// `Expr -> Name`: `Expr Name`.
    Arrow,
    /// `( TypeName ) { ... }`: `TypeName InitList`.
    CompoundLit,
    /// `_Generic ( Expr , GenericAssoc+ )`: `Expr GenericAssoc+`.
    Generic,
    /// `TypeName : Expr` or `default : Expr`: `TypeName? Expr`.
    GenericAssoc,
    /// `( Compound )`, a GNU statement expression: `Compound`.
    StmtExpr,
    /// `__builtin_va_arg ( Expr , TypeName )`: `Expr TypeName`.
    VaArg,
    /// `__builtin_offsetof ( TypeName , Name (. Name | [ Expr ])* )`: `TypeName Name (Name | Expr)*`.
    Offsetof,
    /// `__builtin_types_compatible_p ( TypeName , TypeName )`: `TypeName TypeName`.
    TypesCompatible,
    /// `&& Name`, the address of a label: `Name`.
    LabelAddr,

    // ---- declarations ----
    /// The specifiers of a declaration: `Keyword`, `Name` (a typedef name),
    /// `StructSpec`, `EnumSpec`, `TypeofSpec`, `AtomicSpec`, `AlignSpec`, `Attribute`.
    DeclSpecs,
    /// `struct` or `union`: `Keyword Attribute* Name? Attribute* MemberDecl*`; the
    /// members are absent if it has no `{ }`.
    StructSpec,
    /// `enum Name? ( : DeclSpecs )? { Enumerator* }`: `Name? DeclSpecs? Enumerator*`.
    EnumSpec,
    /// `Name Attribute* ( = Expr )?`: `Name Attribute* Expr?`.
    Enumerator,
    /// `typeof ( Expr | TypeName )`: `Keyword (Expr | TypeName)`.
    TypeofSpec,
    /// `_Atomic ( TypeName )`: `TypeName`.
    AtomicSpec,
    /// `alignas ( TypeName | Expr )`: `TypeName | Expr`.
    AlignSpec,
    /// `__attribute__ (( ... ))` or `[[ ... ]]`, not looked into.
    Attribute,
    /// `asm ( ... )` after a declarator, not looked into.
    AsmLabel,
    /// `DeclSpecs Declarator?`: a type, as in a cast.
    TypeName,
    /// `* Keyword* Attribute* Declarator?`.
    Pointer,
    /// `Declarator? Keyword* Expr?`: `[ ... ]`, with `static` and qualifiers as keywords, and `*` as an Op.
    ArrayDecl,
    /// `Declarator? ParamList`.
    FuncDecl,
    /// `( Declarator )`.
    ParenDecl,
    /// `Name`: the name a declarator declares.
    NameDecl,
    /// `Param* Op(...)?`, or `IdentList`.
    ParamList,
    /// `DeclSpecs Declarator?`.
    Param,
    /// `Name*`: a K&R parameter list.
    IdentList,
    /// `DeclSpecs InitDeclarator*`.
    Declaration,
    /// `Declarator ( AsmLabel | Attribute )* Init?`, where `Init` is an expression or `InitList`.
    InitDeclarator,
    /// `DeclSpecs MemberDeclarator*`, a struct member.
    MemberDecl,
    /// `Declarator? Expr?`: the declarator, and the bit width.
    MemberDeclarator,
    /// `_Static_assert ( Expr , StringLit? ) ;`: `Expr StringLit?`.
    StaticAssert,
    /// `{ InitItem* }`.
    InitList,
    /// `Designation? ( Expr | InitList )`.
    InitItem,
    /// `( DesigIndex | DesigRange | DesigField )+`.
    Designation,
    /// `[ Expr ]`: `Expr`.
    DesigIndex,
    /// `[ Expr ... Expr ]`: `Expr Expr`.
    DesigRange,
    /// `. Name` or GNU `Name :`: `Name`.
    DesigField,

    // ---- statements ----
    /// `{ ... }`: statements and declarations.
    Compound,
    /// `Expr ;`.
    ExprStmt,
    /// `if ( Expr ) Stmt ( else Stmt )?`: `Expr Stmt Stmt?`.
    If,
    /// `switch ( Expr ) Stmt`: `Expr Stmt`.
    Switch,
    /// `while ( Expr ) Stmt`: `Expr Stmt`.
    While,
    /// `do Stmt while ( Expr ) ;`: `Stmt Expr`.
    DoWhile,
    /// `for ( Init? ; Expr? ; Expr? ) Stmt`: `Declaration | ExprStmt | Null`, then
    /// the condition and step as `Expr` or `Null`, then the body.
    For,
    /// `goto Name ;`: `Name`.
    Goto,
    /// `goto * Expr ;`: `Expr`.
    GotoIndirect,
    Continue,
    Break,
    /// `return Expr? ;`.
    Return,
    /// `Name : Stmt`.
    Labeled,
    /// `case Expr : Stmt`.
    Case,
    /// `case Expr ... Expr : Stmt` (GNU).
    CaseRange,
    /// `default : Stmt`.
    Default,
    /// `;`, or an absent part of a `for`.
    Null,
    /// `asm ... ;`, not looked into.
    AsmStmt,
    /// `__label__ Name, ... ;`: `Name+`.
    LocalLabels,

    // ---- the file ----
    /// `DeclSpecs Declarator Declaration* Compound`: the declarations are K&R parameter types.
    FunctionDef,
    TranslationUnit,
}

#[derive(Clone, Copy, Debug)]
pub struct Node {
    pub kind: Kind,
    /// The tokens covered, a half-open range of indices into `Ast::tokens`.
    pub first: u32,
    pub end: u32,
    child_start: u32,
    child_len: u32,
}

pub struct Ast {
    pub tokens: Vec<PpToken>,
    pub nodes: Vec<Node>,
    children: Vec<NodeId>,
    pub root: NodeId,
}

impl Ast {
    pub(crate) fn new(tokens: Vec<PpToken>) -> Ast {
        Ast { tokens, nodes: Vec::new(), children: Vec::new(), root: NodeId(0) }
    }

    pub(crate) fn push(&mut self, kind: Kind, first: usize, end: usize, children: &[NodeId]) -> NodeId {
        let id = NodeId(self.nodes.len() as u32);
        let child_start = self.children.len() as u32;
        self.children.extend_from_slice(children);
        self.nodes.push(Node { kind, first: first as u32, end: end as u32, child_start, child_len: children.len() as u32 });
        id
    }

    pub fn node(&self, id: NodeId) -> &Node {
        &self.nodes[id.0 as usize]
    }

    pub fn kind(&self, id: NodeId) -> Kind {
        self.nodes[id.0 as usize].kind
    }

    pub fn children(&self, id: NodeId) -> &[NodeId] {
        let n = &self.nodes[id.0 as usize];
        &self.children[n.child_start as usize..(n.child_start + n.child_len) as usize]
    }

    /// The tokens a node covers.
    pub fn tokens_of(&self, id: NodeId) -> &[PpToken] {
        let n = &self.nodes[id.0 as usize];
        &self.tokens[n.first as usize..n.end as usize]
    }

    /// Where a node starts.
    pub fn loc(&self, id: NodeId) -> Loc {
        self.tokens.get(self.nodes[id.0 as usize].first as usize).map(|t| t.loc()).unwrap_or_default()
    }

    /// The source text of a node, its tokens joined by single spaces where
    /// the source had space.
    pub fn text(&self, id: NodeId) -> String {
        let mut s = String::new();
        for (i, t) in self.tokens_of(id).iter().enumerate() {
            if i > 0 && t.space() {
                s.push(' ');
            }
            s.push_str(t.text());
        }
        s
    }

    /// The tree as an S-expression, leaves as their text: `(Binary a + b)`.
    pub fn dump(&self, id: NodeId) -> String {
        let mut s = String::new();
        self.dump_into(id, &mut s);
        s
    }

    fn dump_into(&self, id: NodeId, s: &mut String) {
        let n = self.node(id);
        let kids = self.children(id);
        let leaf = matches!(n.kind, Kind::Name | Kind::Number | Kind::CharLit | Kind::StringLit | Kind::Keyword | Kind::Op);
        if leaf {
            s.push_str(&self.text(id));
            return;
        }
        let _ = write!(s, "({:?}", n.kind);
        if kids.is_empty() && matches!(n.kind, Kind::Attribute | Kind::AsmLabel | Kind::AsmStmt) {
            let _ = write!(s, " {}", self.text(id));
        }
        for k in kids {
            s.push(' ');
            self.dump_into(*k, s);
        }
        s.push(')');
    }
}
