//! The parser: preprocessed tokens to an `Ast`.
//!
//! A hand-written recursive-descent parser, with precedence climbing for
//! binary operators. Every parse function pushes the node it built onto
//! `stack`; `finish(mark, kind, first)` gathers what was pushed since `mark`
//! as the children of a new node. Wrapping a node that is already built (the
//! left side of a binary operator) is another `finish` with the earlier mark.
//!
//! C cannot be parsed without knowing which identifiers are types:
//! `a * b;` is a declaration if `a` is a typedef name. So the parser keeps
//! scopes of declared names and whether each is a typedef (`scopes`), and an
//! identifier is a type specifier only if it names a typedef and no type has
//! been seen yet in the specifiers.
//!
//! Each token is classified once up front (`Tk`): punctuators, and keywords
//! according to the language mode, so the rest of the parser matches on a
//! small enum, not on strings.
//!
//! The first error stops the parse.

mod decl;
mod expr;
mod stmt;

use crate::ast::{Ast, Kind, NodeId};
use crate::lexer::Kind as TokKind;
use crate::pp::{PpToken, Std, Sym};
use crate::source::Loc;

/// A parse error: where, and what was expected.
#[derive(Clone, Debug)]
pub struct ParseError {
    pub loc: Loc,
    pub msg: String,
}

pub(crate) type PResult<T = ()> = Result<T, ParseError>;

/// What a token is, for the parser.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[rustfmt::skip]
pub(crate) enum Tk {
    Eof, Ident, Number, Char, Str, Other,
    // punctuators
    LParen, RParen, LBracket, RBracket, LBrace, RBrace, Dot, Arrow, Inc, Dec, Amp, Star, Plus, Minus, Tilde, Bang,
    Slash, Percent, Shl, Shr, Lt, Gt, Le, Ge, EqEq, Ne, Caret, Pipe, AmpAmp, PipePipe, Question, Colon, ColonColon,
    Semi, Ellipsis, Assign, AssignOp, Comma, Hash, HashHash,
    // keywords
    Typedef, Storage, TypeSpec, BitInt, Qual, FuncSpec, Struct, Union, Enum, Typeof, Atomic, Alignas, Attribute, Asm,
    Extension, Label, Generic, Sizeof, Alignof, StaticAssert, If, Else, Switch, While, Do, For, Goto, Continue, Break,
    Return, Case, Default, Real, Imag, LitKw,
}

/// What the language mode changes about keywords.
#[derive(Clone, Copy)]
struct Lang {
    c23: bool,
    gnu: bool,
}

fn keyword(s: &str, lang: Lang) -> Option<Tk> {
    use Tk::*;
    Some(match s {
        "typedef" => Typedef,
        "auto" | "register" | "static" | "extern" | "_Thread_local" | "__thread" => Storage,
        "thread_local" | "constexpr" if lang.c23 => Storage,
        "void" | "char" | "short" | "int" | "long" | "float" | "double" | "signed" | "unsigned" | "_Bool" | "_Complex" | "_Imaginary" | "__signed__" | "__signed" | "__complex__"
        | "__complex" | "__int128" | "__int128_t" | "__uint128_t" | "__float128" | "__ibm128" | "__bf16" | "__fp16" | "_Float16" | "_Float32" | "_Float64" | "_Float128" | "_Float32x"
        | "_Float64x" | "_Float128x" | "_Decimal32" | "_Decimal64" | "_Decimal128" | "__builtin_va_list" | "__auto_type" => TypeSpec,
        "bool" if lang.c23 => TypeSpec,
        "_BitInt" => BitInt,
        "const" | "volatile" | "restrict" | "__const" | "__const__" | "__volatile" | "__volatile__" | "__restrict" | "__restrict__" => Qual,
        "inline" | "__inline" | "__inline__" | "_Noreturn" => FuncSpec,
        "struct" => Struct,
        "union" => Union,
        "enum" => Enum,
        "typeof" | "typeof_unqual" if lang.c23 => Typeof,
        "typeof" if lang.gnu => Typeof,
        "__typeof__" | "__typeof" | "__typeof_unqual__" => Typeof,
        "_Atomic" => Atomic,
        "_Alignas" => Alignas,
        "alignas" if lang.c23 => Alignas,
        "__attribute__" | "__attribute" => Attribute,
        "__asm__" | "__asm" => Asm,
        "asm" if lang.gnu => Asm,
        "__extension__" => Extension,
        "__label__" => Label,
        "_Generic" => Generic,
        "sizeof" => Sizeof,
        "_Alignof" | "__alignof__" | "__alignof" => Alignof,
        "alignof" if lang.c23 => Alignof,
        "_Static_assert" => StaticAssert,
        "static_assert" if lang.c23 => StaticAssert,
        "if" => If,
        "else" => Else,
        "switch" => Switch,
        "while" => While,
        "do" => Do,
        "for" => For,
        "goto" => Goto,
        "continue" => Continue,
        "break" => Break,
        "return" => Return,
        "case" => Case,
        "default" => Default,
        "__real__" | "__real" => Real,
        "__imag__" | "__imag" => Imag,
        "true" | "false" | "nullptr" if lang.c23 => LitKw,
        _ => return None,
    })
}

const KEYWORDS: &[&str] = &[
    "typedef", "auto", "register", "static", "extern", "_Thread_local", "__thread", "thread_local", "constexpr", "void", "char", "short", "int", "long", "float", "double", "signed", "unsigned", "_Bool",
    "_Complex", "_Imaginary", "__signed__", "__signed", "__complex__", "__complex", "__int128", "__int128_t", "__uint128_t", "__float128", "__ibm128", "__bf16", "__fp16", "_Float16", "_Float32",
    "_Float64", "_Float128", "_Float32x", "_Float64x", "_Float128x", "_Decimal32", "_Decimal64", "_Decimal128", "__builtin_va_list", "__auto_type", "bool", "_BitInt", "const", "volatile",
    "restrict", "__const", "__const__", "__volatile", "__volatile__", "__restrict", "__restrict__", "inline", "__inline", "__inline__", "_Noreturn", "struct", "union", "enum", "typeof",
    "typeof_unqual", "__typeof__", "__typeof", "__typeof_unqual__", "_Atomic", "_Alignas", "alignas", "__attribute__", "__attribute", "__asm__", "__asm", "asm", "__extension__", "__label__",
    "_Generic", "sizeof", "_Alignof", "__alignof__", "__alignof", "alignof", "_Static_assert", "static_assert", "if", "else", "switch", "while", "do", "for", "goto", "continue", "break", "return",
    "case", "default", "__real__", "__real", "__imag__", "__imag", "true", "false", "nullptr",
];

fn punct(s: &str) -> Tk {
    use Tk::*;
    match s {
        "(" => LParen,
        ")" => RParen,
        "[" | "<:" => LBracket,
        "]" | ":>" => RBracket,
        "{" | "<%" => LBrace,
        "}" | "%>" => RBrace,
        "." => Dot,
        "->" => Arrow,
        "++" => Inc,
        "--" => Dec,
        "&" => Amp,
        "*" => Star,
        "+" => Plus,
        "-" => Minus,
        "~" => Tilde,
        "!" => Bang,
        "/" => Slash,
        "%" => Percent,
        "<<" => Shl,
        ">>" => Shr,
        "<" => Lt,
        ">" => Gt,
        "<=" => Le,
        ">=" => Ge,
        "==" => EqEq,
        "!=" => Ne,
        "^" => Caret,
        "|" => Pipe,
        "&&" => AmpAmp,
        "||" => PipePipe,
        "?" => Question,
        ":" => Colon,
        "::" => ColonColon,
        ";" => Semi,
        "..." => Ellipsis,
        "=" => Assign,
        "*=" | "/=" | "%=" | "+=" | "-=" | "<<=" | ">>=" | "&=" | "^=" | "|=" => AssignOp,
        "," => Comma,
        "#" | "%:" => Hash,
        "##" | "%:%:" => HashHash,
        _ => Other,
    }
}

/// Spellings the parser treats specially.
struct Syms {
    va_arg: Sym,
    offsetof: Sym,
    types_compatible: Sym,
}

pub struct Parser {
    toks: Vec<PpToken>,
    tk: Vec<Tk>,
    pos: usize,
    pub(crate) ast: Ast,
    stack: Vec<NodeId>,
    /// Declared names, innermost scope last: `true` for a typedef name.
    scopes: Vec<crate::pp::FxMap<Sym, bool>>,
    syms: Syms,
}

/// Parse a translation unit from the output of the preprocessor.
pub fn parse(tokens: &[PpToken], std: Std) -> Result<Ast, ParseError> {
    let mut p = Parser::new(tokens, std);
    p.translation_unit()?;
    Ok(p.ast)
}

impl Parser {
    pub fn new(tokens: &[PpToken], std: Std) -> Parser {
        let lang = Lang { c23: std.c23(), gnu: std.gnu() };
        let mut kw: Vec<Tk> = Vec::new();
        for s in KEYWORDS {
            if let Some(t) = keyword(s, lang) {
                let i = Sym::new(s).index();
                if kw.len() <= i {
                    kw.resize(i + 1, Tk::Ident);
                }
                kw[i] = t;
            }
        }
        // `#pragma` lines and the like are not part of the grammar.
        let toks: Vec<PpToken> = tokens.iter().copied().filter(|t| !matches!(t.kind(), TokKind::Pragma | TokKind::Newline | TokKind::Placemarker | TokKind::EndMacro)).collect();
        let mut tk: Vec<Tk> = toks
            .iter()
            .map(|t| match t.kind() {
                TokKind::Ident => kw.get(t.sym().index()).copied().unwrap_or(Tk::Ident),
                TokKind::Number => Tk::Number,
                TokKind::Char => Tk::Char,
                TokKind::Str => Tk::Str,
                TokKind::Punct => punct(t.text()),
                _ => Tk::Other,
            })
            .collect();
        tk.push(Tk::Eof);
        Parser {
            ast: Ast::new(toks.clone()),
            toks,
            tk,
            pos: 0,
            stack: Vec::new(),
            scopes: vec![Default::default()],
            syms: Syms {
                va_arg: Sym::new("__builtin_va_arg"),
                offsetof: Sym::new("__builtin_offsetof"),
                types_compatible: Sym::new("__builtin_types_compatible_p"),
            },
        }
    }

    // ---- tokens ----

    fn t(&self) -> Tk {
        self.tk[self.pos]
    }

    /// The token class `n` ahead.
    fn t_at(&self, n: usize) -> Tk {
        self.tk.get(self.pos + n).copied().unwrap_or(Tk::Eof)
    }

    fn at(&self, k: Tk) -> bool {
        self.tk[self.pos] == k
    }

    fn bump(&mut self) {
        if self.pos + 1 < self.tk.len() {
            self.pos += 1;
        }
    }

    fn eat(&mut self, k: Tk) -> bool {
        if self.at(k) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn sym(&self) -> Sym {
        self.toks.get(self.pos).map(|t| t.sym()).unwrap_or(Sym::EMPTY)
    }

    fn err<T>(&self, msg: impl Into<String>) -> PResult<T> {
        let loc = self.toks.get(self.pos).or(self.toks.last()).map(|t| t.loc()).unwrap_or_default();
        let near = self.toks.get(self.pos).map(|t| t.text()).unwrap_or("end of file");
        Err(ParseError { loc, msg: format!("{} before '{}'", msg.into(), near) })
    }

    fn expect(&mut self, k: Tk, what: &str) -> PResult {
        if self.eat(k) { Ok(()) } else { self.err(format!("expected {}", what)) }
    }

    // ---- building nodes ----

    fn mark(&self) -> usize {
        self.stack.len()
    }

    /// Make a node of `kind` whose children are what was pushed since `mark`,
    /// covering the tokens from `first` to the current position, and push it.
    fn finish(&mut self, mark: usize, kind: Kind, first: usize) {
        let id = self.ast.push(kind, first, self.pos, &self.stack[mark..]);
        self.stack.truncate(mark);
        self.stack.push(id);
    }

    /// Push a leaf for the current token and move past it.
    fn leaf(&mut self, kind: Kind) {
        let id = self.ast.push(kind, self.pos, self.pos + 1, &[]);
        self.bump();
        self.stack.push(id);
    }

    /// A node with no children over the tokens `first..pos`.
    fn push_empty(&mut self, kind: Kind, first: usize) {
        let id = self.ast.push(kind, first, self.pos, &[]);
        self.stack.push(id);
    }

    // ---- scopes ----

    fn push_scope(&mut self) {
        self.scopes.push(Default::default());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    fn declare(&mut self, name: Sym, is_typedef: bool) {
        self.scopes.last_mut().unwrap().insert(name, is_typedef);
    }

    fn is_typedef_name(&self, name: Sym) -> bool {
        for s in self.scopes.iter().rev() {
            if let Some(&t) = s.get(&name) {
                return t;
            }
        }
        false
    }

    // ---- the file ----

    fn translation_unit(&mut self) -> PResult {
        let m = self.mark();
        while !self.at(Tk::Eof) {
            self.external_declaration()?;
        }
        self.finish(m, Kind::TranslationUnit, 0);
        self.ast.root = self.stack.pop().unwrap();
        Ok(())
    }
}
