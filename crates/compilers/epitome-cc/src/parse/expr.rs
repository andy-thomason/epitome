//! Expressions.

use super::{PResult, Parser, Tk};
use crate::ast::Kind;

fn binary_prec(k: Tk) -> Option<u8> {
    use Tk::*;
    Some(match k {
        PipePipe => 1,
        AmpAmp => 2,
        Pipe => 3,
        Caret => 4,
        Amp => 5,
        EqEq | Ne => 6,
        Lt | Gt | Le | Ge => 7,
        Shl | Shr => 8,
        Plus | Minus => 9,
        Star | Slash | Percent => 10,
        _ => return None,
    })
}

impl Parser {
    /// An expression, with the comma operator.
    pub(super) fn expr(&mut self) -> PResult {
        let (m, start) = (self.mark(), self.pos);
        self.assign_expr()?;
        if self.at(Tk::Comma) {
            while self.at(Tk::Comma) {
                self.bump();
                self.assign_expr()?;
            }
            self.finish(m, Kind::Comma, start);
        }
        Ok(())
    }

    pub(super) fn assign_expr(&mut self) -> PResult {
        let (m, start) = (self.mark(), self.pos);
        self.cond_expr()?;
        if self.at(Tk::Assign) || self.at(Tk::AssignOp) {
            self.leaf(Kind::Op);
            self.assign_expr()?;
            self.finish(m, Kind::Assign, start);
        }
        Ok(())
    }

    pub(super) fn cond_expr(&mut self) -> PResult {
        let (m, start) = (self.mark(), self.pos);
        self.binary(1)?;
        if self.at(Tk::Question) {
            self.bump();
            // GNU: `a ?: b` leaves the middle out.
            if !self.at(Tk::Colon) {
                self.expr()?;
            }
            self.expect(Tk::Colon, "':'")?;
            self.cond_expr()?;
            self.finish(m, Kind::Cond, start);
        }
        Ok(())
    }

    fn binary(&mut self, min: u8) -> PResult {
        let (m, start) = (self.mark(), self.pos);
        self.cast_expr()?;
        while let Some(p) = binary_prec(self.t()) {
            if p < min {
                break;
            }
            self.leaf(Kind::Op);
            self.binary(p + 1)?;
            self.finish(m, Kind::Binary, start);
        }
        Ok(())
    }

    /// Does a type name start `n` tokens ahead?
    pub(super) fn starts_type_name(&self, n: usize) -> bool {
        match self.t_at(n) {
            // (A storage class: C23's `(static int){ 0 }`, a compound literal.)
            Tk::TypeSpec | Tk::BitInt | Tk::Qual | Tk::Struct | Tk::Union | Tk::Enum | Tk::Typeof | Tk::Atomic | Tk::Alignas | Tk::Attribute | Tk::Storage => true,
            Tk::Ident => self.toks.get(self.pos + n).map_or(false, |t| self.is_typedef_name(t.sym())),
            _ => false,
        }
    }

    pub(super) fn cast_expr(&mut self) -> PResult {
        if self.at(Tk::LParen) && self.starts_type_name(1) {
            let (m, start) = (self.mark(), self.pos);
            self.bump();
            self.type_name()?;
            self.expect(Tk::RParen, "')'")?;
            if self.at(Tk::LBrace) {
                // A compound literal is a postfix expression.
                self.init_list()?;
                self.finish(m, Kind::CompoundLit, start);
                return self.postfix_suffixes(m, start);
            }
            self.cast_expr()?;
            self.finish(m, Kind::Cast, start);
            return Ok(());
        }
        self.unary_expr()
    }

    fn unary_expr(&mut self) -> PResult {
        let (m, start) = (self.mark(), self.pos);
        match self.t() {
            Tk::Inc | Tk::Dec => {
                self.leaf(Kind::Op);
                self.unary_expr()?;
                self.finish(m, Kind::Unary, start);
            }
            Tk::Amp | Tk::Star | Tk::Plus | Tk::Minus | Tk::Tilde | Tk::Bang => {
                self.leaf(Kind::Op);
                self.cast_expr()?;
                self.finish(m, Kind::Unary, start);
            }
            Tk::Real | Tk::Imag => {
                self.leaf(Kind::Keyword);
                self.cast_expr()?;
                self.finish(m, Kind::Unary, start);
            }
            Tk::AmpAmp => {
                // GNU: the address of a label.
                self.bump();
                if !self.at(Tk::Ident) {
                    return self.err("expected a label name");
                }
                self.leaf(Kind::Name);
                self.finish(m, Kind::LabelAddr, start);
            }
            Tk::Extension => {
                self.bump();
                return self.cast_expr();
            }
            Tk::Sizeof | Tk::Alignof => {
                let is_sizeof = self.at(Tk::Sizeof);
                self.bump();
                if self.at(Tk::LParen) && self.starts_type_name(1) {
                    let (m2, start2) = (self.mark(), self.pos);
                    self.bump();
                    self.type_name()?;
                    self.expect(Tk::RParen, "')'")?;
                    if self.at(Tk::LBrace) {
                        // `sizeof (T){...}`: the size of a compound literal.
                        self.init_list()?;
                        self.finish(m2, Kind::CompoundLit, start2);
                        self.postfix_suffixes(m2, start2)?;
                        self.finish(m, Kind::SizeofExpr, start);
                    } else {
                        self.finish(m, if is_sizeof { Kind::SizeofType } else { Kind::AlignofType }, start);
                    }
                } else {
                    self.unary_expr()?;
                    self.finish(m, Kind::SizeofExpr, start);
                }
            }
            _ => return self.postfix_expr(),
        }
        Ok(())
    }

    fn postfix_expr(&mut self) -> PResult {
        let (m, start) = (self.mark(), self.pos);
        self.primary()?;
        self.postfix_suffixes(m, start)
    }

    /// `[ ]`, `( )`, `.`, `->`, `++` and `--` after the expression pushed at `mark`.
    pub(super) fn postfix_suffixes(&mut self, m: usize, start: usize) -> PResult {
        loop {
            match self.t() {
                Tk::LBracket => {
                    self.bump();
                    self.expr()?;
                    self.expect(Tk::RBracket, "']'")?;
                    self.finish(m, Kind::Index, start);
                }
                Tk::LParen => {
                    self.bump();
                    if !self.at(Tk::RParen) {
                        self.assign_expr()?;
                        while self.eat(Tk::Comma) {
                            self.assign_expr()?;
                        }
                    }
                    self.expect(Tk::RParen, "')'")?;
                    self.finish(m, Kind::Call, start);
                }
                Tk::Dot | Tk::Arrow => {
                    let kind = if self.at(Tk::Dot) { Kind::Member } else { Kind::Arrow };
                    self.bump();
                    if !self.at(Tk::Ident) {
                        return self.err("expected a member name");
                    }
                    self.leaf(Kind::Name);
                    self.finish(m, kind, start);
                }
                Tk::Inc | Tk::Dec => {
                    self.leaf(Kind::Op);
                    self.finish(m, Kind::Postfix, start);
                }
                _ => return Ok(()),
            }
        }
    }

    fn primary(&mut self) -> PResult {
        let (m, start) = (self.mark(), self.pos);
        match self.t() {
            Tk::Ident => {
                let s = self.sym();
                if self.t_at(1) == Tk::LParen {
                    if s == self.syms.va_arg {
                        self.bump();
                        self.bump();
                        self.assign_expr()?;
                        self.expect(Tk::Comma, "','")?;
                        self.type_name()?;
                        self.expect(Tk::RParen, "')'")?;
                        self.finish(m, Kind::VaArg, start);
                        return Ok(());
                    }
                    if s == self.syms.offsetof {
                        self.bump();
                        self.bump();
                        self.type_name()?;
                        self.expect(Tk::Comma, "','")?;
                        if !self.at(Tk::Ident) {
                            return self.err("expected a member name");
                        }
                        self.leaf(Kind::Name);
                        loop {
                            if self.eat(Tk::Dot) {
                                if !self.at(Tk::Ident) {
                                    return self.err("expected a member name");
                                }
                                self.leaf(Kind::Name);
                            } else if self.eat(Tk::LBracket) {
                                self.expr()?;
                                self.expect(Tk::RBracket, "']'")?;
                            } else {
                                break;
                            }
                        }
                        self.expect(Tk::RParen, "')'")?;
                        self.finish(m, Kind::Offsetof, start);
                        return Ok(());
                    }
                    if s == self.syms.types_compatible {
                        self.bump();
                        self.bump();
                        self.type_name()?;
                        self.expect(Tk::Comma, "','")?;
                        self.type_name()?;
                        self.expect(Tk::RParen, "')'")?;
                        self.finish(m, Kind::TypesCompatible, start);
                        return Ok(());
                    }
                }
                self.leaf(Kind::Name);
            }
            Tk::Number | Tk::LitKw => self.leaf(Kind::Number),
            Tk::Char => self.leaf(Kind::CharLit),
            Tk::Str => {
                while self.at(Tk::Str) {
                    self.bump();
                }
                self.push_empty(Kind::StringLit, start);
            }
            Tk::LParen => {
                self.bump();
                if self.at(Tk::LBrace) {
                    // GNU: a statement expression.
                    self.compound()?;
                    self.expect(Tk::RParen, "')'")?;
                    self.finish(m, Kind::StmtExpr, start);
                } else {
                    self.expr()?;
                    self.expect(Tk::RParen, "')'")?;
                    self.finish(m, Kind::Paren, start);
                }
            }
            Tk::Generic => {
                self.bump();
                self.expect(Tk::LParen, "'('")?;
                self.assign_expr()?;
                while self.eat(Tk::Comma) {
                    let (m2, start2) = (self.mark(), self.pos);
                    if self.at(Tk::Default) {
                        self.bump();
                    } else {
                        self.type_name()?;
                    }
                    self.expect(Tk::Colon, "':'")?;
                    self.assign_expr()?;
                    self.finish(m2, Kind::GenericAssoc, start2);
                }
                self.expect(Tk::RParen, "')'")?;
                self.finish(m, Kind::Generic, start);
            }
            _ => return self.err("expected an expression"),
        }
        Ok(())
    }
}
