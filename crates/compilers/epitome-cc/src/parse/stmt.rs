//! Statements.

use super::{PResult, Parser, Tk};
use crate::ast::Kind;

impl Parser {
    /// `{ ... }`, a block with its own scope.
    pub(super) fn compound(&mut self) -> PResult {
        let (m, start) = (self.mark(), self.pos);
        self.expect(Tk::LBrace, "'{'")?;
        self.push_scope();
        let r = self.block_items();
        self.pop_scope();
        r?;
        self.expect(Tk::RBrace, "'}'")?;
        self.finish(m, Kind::Compound, start);
        Ok(())
    }

    fn block_items(&mut self) -> PResult {
        while !self.at(Tk::RBrace) {
            if self.at(Tk::Eof) {
                return self.err("expected '}'");
            }
            self.block_item()?;
        }
        Ok(())
    }

    /// The index of the token after the attributes that start here.
    fn after_attributes(&self) -> usize {
        let mut i = self.pos;
        loop {
            match self.tk.get(i).copied() {
                Some(Tk::Attribute) => {
                    i += 1;
                    let mut depth = 0;
                    while let Some(k) = self.tk.get(i).copied() {
                        match k {
                            Tk::LParen => depth += 1,
                            Tk::RParen => {
                                depth -= 1;
                                if depth == 0 {
                                    i += 1;
                                    break;
                                }
                            }
                            Tk::Eof => return i,
                            _ => {}
                        }
                        i += 1;
                    }
                }
                Some(Tk::LBracket) if self.tk.get(i + 1).copied() == Some(Tk::LBracket) => {
                    i += 2;
                    let mut depth = 2;
                    while depth > 0 {
                        match self.tk.get(i).copied() {
                            Some(Tk::LBracket) => depth += 1,
                            Some(Tk::RBracket) => depth -= 1,
                            Some(Tk::Eof) | None => return i,
                            _ => {}
                        }
                        i += 1;
                    }
                }
                _ => return i,
            }
        }
    }

    fn block_item(&mut self) -> PResult {
        if self.at(Tk::Extension) {
            self.bump();
            return self.block_item();
        }
        if self.at(Tk::Label) {
            // GNU: `__label__ a, b;`
            let (m, start) = (self.mark(), self.pos);
            self.bump();
            loop {
                if !self.at(Tk::Ident) {
                    return self.err("expected a label name");
                }
                self.leaf(Kind::Name);
                if !self.eat(Tk::Comma) {
                    break;
                }
            }
            self.expect(Tk::Semi, "';'")?;
            self.finish(m, Kind::LocalLabels, start);
            return Ok(());
        }
        // Attributes may come before a declaration or a statement.
        let after = self.after_attributes();
        if after != self.pos {
            let saved = self.pos;
            self.pos = after;
            let decl = self.starts_declaration();
            self.pos = saved;
            if decl {
                self.attributes()?;
                return self.declaration();
            }
            self.attributes()?;
            return self.statement();
        }
        if self.starts_declaration() {
            return self.declaration();
        }
        self.statement()
    }

    pub(super) fn statement(&mut self) -> PResult {
        let (m, start) = (self.mark(), self.pos);
        match self.t() {
            Tk::LBrace => self.compound()?,
            Tk::Semi => {
                self.bump();
                self.finish(m, Kind::Null, start);
            }
            Tk::If => {
                self.bump();
                self.paren_expr()?;
                self.statement()?;
                if self.eat(Tk::Else) {
                    self.statement()?;
                }
                self.finish(m, Kind::If, start);
            }
            Tk::Switch => {
                self.bump();
                self.paren_expr()?;
                self.statement()?;
                self.finish(m, Kind::Switch, start);
            }
            Tk::While => {
                self.bump();
                self.paren_expr()?;
                self.statement()?;
                self.finish(m, Kind::While, start);
            }
            Tk::Do => {
                self.bump();
                self.statement()?;
                self.expect(Tk::While, "'while'")?;
                self.paren_expr()?;
                self.expect(Tk::Semi, "';'")?;
                self.finish(m, Kind::DoWhile, start);
            }
            Tk::For => {
                self.bump();
                self.expect(Tk::LParen, "'('")?;
                self.push_scope();
                let r = self.for_head_and_body();
                self.pop_scope();
                r?;
                self.finish(m, Kind::For, start);
            }
            Tk::Goto => {
                self.bump();
                if self.eat(Tk::Star) {
                    self.expr()?;
                    self.expect(Tk::Semi, "';'")?;
                    self.finish(m, Kind::GotoIndirect, start);
                } else {
                    if !self.at(Tk::Ident) {
                        return self.err("expected a label name");
                    }
                    self.leaf(Kind::Name);
                    self.expect(Tk::Semi, "';'")?;
                    self.finish(m, Kind::Goto, start);
                }
            }
            Tk::Continue => {
                self.bump();
                self.expect(Tk::Semi, "';'")?;
                self.finish(m, Kind::Continue, start);
            }
            Tk::Break => {
                self.bump();
                self.expect(Tk::Semi, "';'")?;
                self.finish(m, Kind::Break, start);
            }
            Tk::Return => {
                self.bump();
                if !self.at(Tk::Semi) {
                    self.expr()?;
                }
                self.expect(Tk::Semi, "';'")?;
                self.finish(m, Kind::Return, start);
            }
            Tk::Case => {
                self.bump();
                self.cond_expr()?;
                let range = self.eat(Tk::Ellipsis);
                if range {
                    self.cond_expr()?;
                }
                self.expect(Tk::Colon, "':'")?;
                self.labeled_body()?;
                self.finish(m, if range { Kind::CaseRange } else { Kind::Case }, start);
            }
            Tk::Default => {
                self.bump();
                self.expect(Tk::Colon, "':'")?;
                self.labeled_body()?;
                self.finish(m, Kind::Default, start);
            }
            Tk::Asm => {
                self.bump();
                while matches!(self.t(), Tk::Qual | Tk::FuncSpec | Tk::Goto) {
                    self.bump();
                }
                self.skip_parens()?;
                self.expect(Tk::Semi, "';'")?;
                self.push_empty(Kind::AsmStmt, start);
            }
            Tk::Ident if self.t_at(1) == Tk::Colon => {
                self.leaf(Kind::Name);
                self.bump();
                self.attributes()?;
                self.labeled_body()?;
                self.finish(m, Kind::Labeled, start);
            }
            Tk::Attribute => {
                self.attributes()?;
                return self.statement();
            }
            Tk::LBracket if self.t_at(1) == Tk::LBracket => {
                self.attributes()?;
                return self.statement();
            }
            Tk::Extension => {
                self.bump();
                return self.statement();
            }
            _ => {
                self.expr()?;
                self.expect(Tk::Semi, "';'")?;
                self.finish(m, Kind::ExprStmt, start);
            }
        }
        Ok(())
    }

    /// The statement after a label. A label may end a block (C23, and GCC
    /// accepts it before): then the statement is empty.
    fn labeled_body(&mut self) -> PResult {
        if self.at(Tk::RBrace) {
            let (m, start) = (self.mark(), self.pos);
            self.finish(m, Kind::Null, start);
            Ok(())
        } else if self.starts_declaration() && !self.at(Tk::Ident) {
            // C23 allows a declaration after a label.
            self.declaration()
        } else {
            self.statement()
        }
    }

    fn paren_expr(&mut self) -> PResult {
        self.expect(Tk::LParen, "'('")?;
        self.expr()?;
        self.expect(Tk::RParen, "')'")
    }

    fn for_head_and_body(&mut self) -> PResult {
        if self.at(Tk::Semi) {
            let (m, start) = (self.mark(), self.pos);
            self.bump();
            self.finish(m, Kind::Null, start);
        } else if self.starts_declaration() || (self.at(Tk::LBracket) && self.t_at(1) == Tk::LBracket) {
            self.declaration()?;
        } else {
            let (m, start) = (self.mark(), self.pos);
            self.expr()?;
            self.expect(Tk::Semi, "';'")?;
            self.finish(m, Kind::ExprStmt, start);
        }
        for end in [Tk::Semi, Tk::RParen] {
            if self.at(end) {
                let (m, start) = (self.mark(), self.pos);
                self.finish(m, Kind::Null, start);
            } else {
                self.expr()?;
            }
            self.expect(end, if end == Tk::Semi { "';'" } else { "')'" })?;
        }
        self.statement()
    }
}
