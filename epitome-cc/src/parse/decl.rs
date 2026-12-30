//! Declarations: specifiers, declarators, initializers, and the top level.

use super::{PResult, Parser, Tk};
use crate::ast::Kind;
use crate::pp::Sym;

/// What a declarator declares.
#[derive(Default)]
pub(super) struct DeclInfo {
    pub name: Option<Sym>,
    /// The parameter names of the function the declarator declares, if it is
    /// one (found by the declarator that the name is directly in).
    pub params: Option<Vec<Sym>>,
}

/// Which declarators a position takes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// A name is required.
    Named,
    /// No name: a type name, as in a cast.
    Abstract,
    /// A name or none: a parameter.
    Either,
}

impl Parser {
    // ---- attributes and asm ----

    /// `__attribute__ (( ... ))` or `[[ ... ]]` here, if there is one.
    pub(super) fn attribute(&mut self) -> PResult<bool> {
        let start = self.pos;
        if self.at(Tk::Attribute) {
            self.bump();
            self.skip_parens()?;
            self.push_empty(Kind::Attribute, start);
            return Ok(true);
        }
        if self.at(Tk::LBracket) && self.t_at(1) == Tk::LBracket {
            self.bump();
            self.bump();
            let mut depth = 2;
            while depth > 0 {
                match self.t() {
                    Tk::LBracket => depth += 1,
                    Tk::RBracket => depth -= 1,
                    Tk::Eof => return self.err("unterminated attribute"),
                    _ => {}
                }
                self.bump();
            }
            self.push_empty(Kind::Attribute, start);
            return Ok(true);
        }
        Ok(false)
    }

    pub(super) fn attributes(&mut self) -> PResult {
        while self.attribute()? {}
        Ok(())
    }

    /// A `( ... )` group that is not looked into, here.
    pub(super) fn skip_parens(&mut self) -> PResult {
        if !self.at(Tk::LParen) {
            return self.err("expected '('");
        }
        let mut depth = 0;
        loop {
            match self.t() {
                Tk::LParen => depth += 1,
                Tk::RParen => {
                    depth -= 1;
                    if depth == 0 {
                        self.bump();
                        return Ok(());
                    }
                }
                Tk::Eof => return self.err("unbalanced parentheses"),
                _ => {}
            }
            self.bump();
        }
    }

    /// `asm ( ... )` after a declarator.
    fn asm_label(&mut self) -> PResult {
        let start = self.pos;
        self.bump();
        while self.at(Tk::Qual) || self.at(Tk::FuncSpec) {
            self.bump();
        }
        self.skip_parens()?;
        self.push_empty(Kind::AsmLabel, start);
        Ok(())
    }

    // ---- specifiers ----

    /// Does a declaration (its specifiers) start here?
    pub(super) fn starts_declaration(&self) -> bool {
        match self.t() {
            Tk::Typedef | Tk::Storage | Tk::TypeSpec | Tk::BitInt | Tk::Qual | Tk::FuncSpec | Tk::Struct | Tk::Union | Tk::Enum | Tk::Typeof | Tk::Atomic | Tk::Alignas | Tk::Attribute
            | Tk::StaticAssert => true,
            Tk::Ident => self.t_at(1) != Tk::Colon && self.is_typedef_name(self.sym()),
            _ => false,
        }
    }

    /// Declaration specifiers: pushes a `DeclSpecs`. Returns whether `typedef` was among them.
    pub(super) fn decl_specs(&mut self) -> PResult<bool> {
        let (m, start) = (self.mark(), self.pos);
        let mut saw_type = false;
        let mut is_typedef = false;
        loop {
            match self.t() {
                Tk::Typedef => {
                    is_typedef = true;
                    self.leaf(Kind::Keyword);
                }
                Tk::Storage | Tk::Qual | Tk::FuncSpec => self.leaf(Kind::Keyword),
                Tk::TypeSpec => {
                    saw_type = true;
                    self.leaf(Kind::Keyword);
                }
                Tk::BitInt => {
                    saw_type = true;
                    let (m2, s2) = (self.mark(), self.pos);
                    self.bump();
                    self.expect(Tk::LParen, "'('")?;
                    self.assign_expr()?;
                    self.expect(Tk::RParen, "')'")?;
                    self.finish(m2, Kind::TypeofSpec, s2);
                }
                Tk::Atomic => {
                    if self.t_at(1) == Tk::LParen {
                        saw_type = true;
                        let (m2, s2) = (self.mark(), self.pos);
                        self.bump();
                        self.bump();
                        self.type_name()?;
                        self.expect(Tk::RParen, "')'")?;
                        self.finish(m2, Kind::AtomicSpec, s2);
                    } else {
                        self.leaf(Kind::Keyword);
                    }
                }
                Tk::Struct | Tk::Union => {
                    saw_type = true;
                    self.struct_spec()?;
                }
                Tk::Enum => {
                    saw_type = true;
                    self.enum_spec()?;
                }
                Tk::Typeof => {
                    saw_type = true;
                    let (m2, s2) = (self.mark(), self.pos);
                    self.leaf(Kind::Keyword);
                    self.expect(Tk::LParen, "'('")?;
                    if self.starts_type_name(0) {
                        self.type_name()?;
                    } else {
                        self.expr()?;
                    }
                    self.expect(Tk::RParen, "')'")?;
                    self.finish(m2, Kind::TypeofSpec, s2);
                }
                Tk::Alignas => {
                    let (m2, s2) = (self.mark(), self.pos);
                    self.bump();
                    self.expect(Tk::LParen, "'('")?;
                    if self.starts_type_name(0) {
                        self.type_name()?;
                    } else {
                        self.assign_expr()?;
                    }
                    self.expect(Tk::RParen, "')'")?;
                    self.finish(m2, Kind::AlignSpec, s2);
                }
                Tk::Attribute => {
                    self.attribute()?;
                }
                Tk::LBracket if self.t_at(1) == Tk::LBracket => {
                    self.attribute()?;
                }
                Tk::Extension => self.bump(),
                Tk::Ident if !saw_type && self.is_typedef_name(self.sym()) => {
                    saw_type = true;
                    self.leaf(Kind::Name);
                }
                _ => break,
            }
        }
        if self.pos == start {
            return self.err("expected a declaration");
        }
        self.finish(m, Kind::DeclSpecs, start);
        Ok(is_typedef)
    }

    pub(super) fn type_name(&mut self) -> PResult {
        let (m, start) = (self.mark(), self.pos);
        self.decl_specs()?;
        self.declarator(Mode::Abstract)?;
        self.finish(m, Kind::TypeName, start);
        Ok(())
    }

    fn struct_spec(&mut self) -> PResult {
        let (m, start) = (self.mark(), self.pos);
        self.leaf(Kind::Keyword);
        self.attributes()?;
        if self.at(Tk::Ident) {
            self.leaf(Kind::Name);
        }
        self.attributes()?;
        if self.eat(Tk::LBrace) {
            while !self.at(Tk::RBrace) {
                self.member_decl()?;
            }
            self.bump();
            self.attributes()?;
        }
        self.finish(m, Kind::StructSpec, start);
        Ok(())
    }

    fn member_decl(&mut self) -> PResult {
        let (m, start) = (self.mark(), self.pos);
        if self.at(Tk::Semi) {
            // A stray `;`, which GNU C allows in a struct.
            self.bump();
            return Ok(());
        }
        if self.at(Tk::StaticAssert) {
            return self.static_assert();
        }
        self.decl_specs()?;
        if !self.at(Tk::Semi) {
            loop {
                let (m2, s2) = (self.mark(), self.pos);
                if !self.at(Tk::Colon) {
                    self.declarator(Mode::Either)?;
                }
                if self.eat(Tk::Colon) {
                    self.cond_expr()?;
                }
                self.attributes()?;
                self.finish(m2, Kind::MemberDeclarator, s2);
                if !self.eat(Tk::Comma) {
                    break;
                }
                self.attributes()?;
            }
        }
        self.expect(Tk::Semi, "';' after a member")?;
        self.finish(m, Kind::MemberDecl, start);
        Ok(())
    }

    fn enum_spec(&mut self) -> PResult {
        let (m, start) = (self.mark(), self.pos);
        self.bump();
        self.attributes()?;
        if self.at(Tk::Ident) {
            self.leaf(Kind::Name);
        }
        if self.eat(Tk::Colon) {
            self.decl_specs()?;
        }
        if self.eat(Tk::LBrace) {
            while !self.at(Tk::RBrace) {
                let (m2, s2) = (self.mark(), self.pos);
                if !self.at(Tk::Ident) {
                    return self.err("expected an enumerator name");
                }
                let name = self.sym();
                self.leaf(Kind::Name);
                self.attributes()?;
                if self.eat(Tk::Assign) {
                    self.cond_expr()?;
                }
                self.declare(name, false);
                self.finish(m2, Kind::Enumerator, s2);
                if !self.eat(Tk::Comma) {
                    break;
                }
            }
            self.expect(Tk::RBrace, "'}'")?;
            self.attributes()?;
        }
        self.finish(m, Kind::EnumSpec, start);
        Ok(())
    }

    pub(super) fn static_assert(&mut self) -> PResult {
        let (m, start) = (self.mark(), self.pos);
        self.bump();
        self.expect(Tk::LParen, "'('")?;
        self.cond_expr()?;
        if self.eat(Tk::Comma) {
            let s2 = self.pos;
            while self.at(Tk::Str) {
                self.bump();
            }
            self.push_empty(Kind::StringLit, s2);
        }
        self.expect(Tk::RParen, "')'")?;
        self.expect(Tk::Semi, "';'")?;
        self.finish(m, Kind::StaticAssert, start);
        Ok(())
    }

    // ---- declarators ----

    fn declarator(&mut self, mode: Mode) -> PResult<DeclInfo> {
        if self.at(Tk::Star) {
            let (m, start) = (self.mark(), self.pos);
            self.bump();
            loop {
                match self.t() {
                    Tk::Qual => self.leaf(Kind::Keyword),
                    Tk::Atomic => self.leaf(Kind::Keyword),
                    Tk::Attribute => {
                        self.attribute()?;
                    }
                    Tk::LBracket if self.t_at(1) == Tk::LBracket => {
                        self.attribute()?;
                    }
                    _ => break,
                }
            }
            let info = self.declarator(mode)?;
            self.finish(m, Kind::Pointer, start);
            return Ok(info);
        }
        self.direct_declarator(mode)
    }

    fn direct_declarator(&mut self, mode: Mode) -> PResult<DeclInfo> {
        let (m, start) = (self.mark(), self.pos);
        let mut info = DeclInfo::default();
        // GNU allows attributes before the declarator proper.
        while self.at(Tk::Attribute) {
            self.attribute()?;
        }
        match self.t() {
            Tk::Ident if mode != Mode::Abstract => {
                info.name = Some(self.sym());
                let (m2, s2) = (self.mark(), self.pos);
                self.leaf(Kind::Name);
                self.finish(m2, Kind::NameDecl, s2);
            }
            Tk::LParen => {
                // `(` starts a parenthesised declarator unless parameters follow: `int (int)`.
                let params_follow = matches!(self.t_at(1), Tk::RParen | Tk::Ellipsis) || self.starts_declaration_at(1);
                if !(mode != Mode::Named && params_follow) {
                    let (m2, s2) = (self.mark(), self.pos);
                    self.bump();
                    info = self.declarator(mode)?;
                    self.expect(Tk::RParen, "')'")?;
                    self.finish(m2, Kind::ParenDecl, s2);
                }
            }
            _ => {
                if mode == Mode::Named {
                    return self.err("expected a declarator name");
                }
            }
        }
        loop {
            match self.t() {
                Tk::LBracket if self.t_at(1) == Tk::LBracket => {
                    self.attribute()?;
                }
                Tk::LBracket => {
                    self.bump();
                    loop {
                        match self.t() {
                            Tk::Qual | Tk::Storage => self.leaf(Kind::Keyword),
                            Tk::Star if self.t_at(1) == Tk::RBracket => self.leaf(Kind::Op),
                            Tk::RBracket => break,
                            Tk::Eof => return self.err("expected ']'"),
                            _ => self.assign_expr()?,
                        }
                    }
                    self.bump();
                    self.finish(m, Kind::ArrayDecl, start);
                }
                Tk::LParen => {
                    self.bump();
                    let names = self.param_list()?;
                    self.expect(Tk::RParen, "')'")?;
                    if info.name.is_some() && info.params.is_none() {
                        info.params = Some(names);
                    }
                    self.finish(m, Kind::FuncDecl, start);
                }
                _ => break,
            }
        }
        Ok(info)
    }

    fn starts_declaration_at(&self, n: usize) -> bool {
        match self.t_at(n) {
            Tk::Typedef | Tk::Storage | Tk::TypeSpec | Tk::BitInt | Tk::Qual | Tk::FuncSpec | Tk::Struct | Tk::Union | Tk::Enum | Tk::Typeof | Tk::Atomic | Tk::Alignas | Tk::Attribute => true,
            Tk::Ident => self.toks.get(self.pos + n).map_or(false, |t| self.is_typedef_name(t.sym())),
            _ => false,
        }
    }

    /// The parameters after `(`; pushes a `ParamList` and returns the names declared.
    fn param_list(&mut self) -> PResult<Vec<Sym>> {
        let (m, start) = (self.mark(), self.pos);
        let mut names = Vec::new();
        self.push_scope();
        if self.at(Tk::Ident) && !self.is_typedef_name(self.sym()) && matches!(self.t_at(1), Tk::Comma | Tk::RParen) {
            // A K&R identifier list.
            let (m2, s2) = (self.mark(), self.pos);
            loop {
                if !self.at(Tk::Ident) {
                    return self.err("expected a parameter name");
                }
                names.push(self.sym());
                self.leaf(Kind::Name);
                if !self.eat(Tk::Comma) {
                    break;
                }
            }
            self.finish(m2, Kind::IdentList, s2);
        } else if !self.at(Tk::RParen) {
            loop {
                if self.at(Tk::Ellipsis) {
                    self.leaf(Kind::Op);
                    break;
                }
                let (m2, s2) = (self.mark(), self.pos);
                self.decl_specs()?;
                let info = self.declarator(Mode::Either)?;
                self.attributes()?;
                if let Some(n) = info.name {
                    names.push(n);
                    self.declare(n, false);
                }
                self.finish(m2, Kind::Param, s2);
                if !self.eat(Tk::Comma) {
                    break;
                }
            }
        }
        self.pop_scope();
        self.finish(m, Kind::ParamList, start);
        Ok(names)
    }

    // ---- initializers ----

    pub(super) fn initializer(&mut self) -> PResult {
        if self.at(Tk::LBrace) { self.init_list() } else { self.assign_expr() }
    }

    pub(super) fn init_list(&mut self) -> PResult {
        let (m, start) = (self.mark(), self.pos);
        self.expect(Tk::LBrace, "'{'")?;
        while !self.at(Tk::RBrace) {
            let (m2, s2) = (self.mark(), self.pos);
            // A designation: `.a`, `[i]`, `[i ... j]`, GNU `a:`, followed by `=`.
            if matches!(self.t(), Tk::Dot | Tk::LBracket) || (self.at(Tk::Ident) && self.t_at(1) == Tk::Colon) {
                let (m3, s3) = (self.mark(), self.pos);
                loop {
                    let (m4, s4) = (self.mark(), self.pos);
                    match self.t() {
                        Tk::Dot => {
                            self.bump();
                            if !self.at(Tk::Ident) {
                                return self.err("expected a member name");
                            }
                            self.leaf(Kind::Name);
                            self.finish(m4, Kind::DesigField, s4);
                        }
                        Tk::Ident if self.t_at(1) == Tk::Colon => {
                            self.leaf(Kind::Name);
                            self.bump();
                            self.finish(m4, Kind::DesigField, s4);
                        }
                        Tk::LBracket => {
                            self.bump();
                            self.cond_expr()?;
                            if self.eat(Tk::Ellipsis) {
                                self.cond_expr()?;
                                self.expect(Tk::RBracket, "']'")?;
                                self.finish(m4, Kind::DesigRange, s4);
                            } else {
                                self.expect(Tk::RBracket, "']'")?;
                                self.finish(m4, Kind::DesigIndex, s4);
                            }
                        }
                        _ => break,
                    }
                }
                self.finish(m3, Kind::Designation, s3);
                // GNU also allows the `=` to be left out after an array designator.
                self.eat(Tk::Assign);
            }
            self.initializer()?;
            self.finish(m2, Kind::InitItem, s2);
            if !self.eat(Tk::Comma) {
                break;
            }
        }
        self.expect(Tk::RBrace, "'}'")?;
        self.finish(m, Kind::InitList, start);
        Ok(())
    }

    // ---- declarations ----

    fn init_declarator_rest(&mut self, m: usize, start: usize, info: &DeclInfo, is_typedef: bool) -> PResult {
        loop {
            match self.t() {
                Tk::Asm => self.asm_label()?,
                Tk::Attribute => {
                    self.attribute()?;
                }
                _ => break,
            }
        }
        if let Some(n) = info.name {
            self.declare(n, is_typedef);
        }
        if self.eat(Tk::Assign) {
            self.initializer()?;
        }
        self.finish(m, Kind::InitDeclarator, start);
        Ok(())
    }

    /// A declaration, after its specifiers have been pushed and the first
    /// declarator parsed (`first`), up to and including the `;`.
    fn declaration_rest(&mut self, m: usize, start: usize, is_typedef: bool, first: Option<(usize, usize, DeclInfo)>) -> PResult {
        let mut first = first;
        if !self.at(Tk::Semi) || first.is_some() {
            loop {
                match first.take() {
                    Some((m2, s2, info)) => self.init_declarator_rest(m2, s2, &info, is_typedef)?,
                    None => {
                        let (m2, s2) = (self.mark(), self.pos);
                        let info = self.declarator(Mode::Named)?;
                        self.init_declarator_rest(m2, s2, &info, is_typedef)?;
                    }
                }
                if !self.eat(Tk::Comma) {
                    break;
                }
                self.attributes()?;
            }
        }
        self.expect(Tk::Semi, "';' after a declaration")?;
        self.finish(m, Kind::Declaration, start);
        Ok(())
    }

    /// A declaration inside a function, or the init of a `for`.
    pub(super) fn declaration(&mut self) -> PResult {
        if self.at(Tk::StaticAssert) {
            return self.static_assert();
        }
        let (m, start) = (self.mark(), self.pos);
        let is_typedef = self.decl_specs()?;
        self.declaration_rest(m, start, is_typedef, None)
    }

    pub(super) fn external_declaration(&mut self) -> PResult {
        match self.t() {
            Tk::Semi => {
                self.bump();
                return Ok(());
            }
            Tk::StaticAssert => return self.static_assert(),
            Tk::Asm => {
                let start = self.pos;
                self.bump();
                while self.at(Tk::Qual) {
                    self.bump();
                }
                self.skip_parens()?;
                self.expect(Tk::Semi, "';'")?;
                self.push_empty(Kind::AsmStmt, start);
                return Ok(());
            }
            _ => {}
        }
        let (m, start) = (self.mark(), self.pos);
        let is_typedef = self.decl_specs()?;
        if self.at(Tk::Semi) {
            return self.declaration_rest(m, start, is_typedef, None);
        }
        let (m2, s2) = (self.mark(), self.pos);
        let info = self.declarator(Mode::Named)?;
        // A function definition: a function declarator, then `{` (or K&R parameter declarations).
        let kr = info.params.is_some() && !matches!(self.t(), Tk::LBrace | Tk::Assign | Tk::Comma | Tk::Semi | Tk::Asm | Tk::Attribute) && self.starts_declaration();
        if info.params.is_some() && (self.at(Tk::LBrace) || kr) {
            self.finish_function(m, start, m2, info, kr)?;
            return Ok(());
        }
        self.declaration_rest(m, start, is_typedef, Some((m2, s2, info)))
    }

    fn finish_function(&mut self, m: usize, start: usize, _m2: usize, info: DeclInfo, kr: bool) -> PResult {
        if kr {
            while !self.at(Tk::LBrace) {
                self.declaration()?;
            }
        }
        if let Some(n) = info.name {
            self.declare(n, false);
        }
        self.push_scope();
        for n in info.params.iter().flatten() {
            self.declare(*n, false);
        }
        let r = self.compound();
        self.pop_scope();
        r?;
        self.finish(m, Kind::FunctionDef, start);
        Ok(())
    }
}
