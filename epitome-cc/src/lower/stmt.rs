//! Functions, statements and local declarations.

use super::ctype::CFunc;
use super::expr::Val;
use super::{CTy, Ent, Lowerer, Res, Storage};
use crate::ast::{Kind, NodeId};
use crate::pp::{FxMap, Sym};
use crate::source::Loc;
use epitome_ir::build::FunctionBuilder;
use epitome_ir::module::{BlockId, Function, Linkage, Module, Op, Value};

struct SwitchCx {
    cases: Vec<(i64, BlockId)>,
    default: Option<BlockId>,
    ty: CTy,
}

/// One function being lowered.
pub(crate) struct Fx<'l, 'a, 'm> {
    pub b: FunctionBuilder<'m>,
    pub l: &'l mut Lowerer<'a>,
    pub ret: CTy,
    entry: BlockId,
    terminated: bool,
    labels: FxMap<Sym, BlockId>,
    breaks: Vec<BlockId>,
    continues: Vec<BlockId>,
    switches: Vec<SwitchCx>,
    /// The place of the construct being lowered, for errors.
    pub here: Loc,
    pub fname: String,
}

impl<'a> Lowerer<'a> {
    pub(crate) fn lower_function(&mut self, m: &mut Module, name: Sym, ft: &CFunc, linkage: Linkage, params: &[(Option<Sym>, CTy)], body: NodeId) -> Res {
        let ret_ir = self.ir_ty(&mut m.types, ft.ret);
        let mut spec = Function::builder(name.as_str()).returns(ret_ir).linkage(linkage);
        for (i, (n, t)) in params.iter().enumerate() {
            let it = self.ir_ty(&mut m.types, *t);
            spec = spec.param(&n.map(|s| s.as_str().to_string()).unwrap_or_else(|| format!("p{}", i)), it);
        }
        if ft.variadic {
            spec = spec.varargs();
        }
        let b = spec.begin(m);
        let mut fx = Fx { b, l: self, ret: ft.ret, entry: BlockId(0), terminated: false, labels: FxMap::default(), breaks: vec![], continues: vec![], switches: vec![], here: Loc::default(), fname: name.as_str().to_string() };
        fx.run(params, body, name.as_str() == "main")?;
        let loc = fx.l.ast.loc(body);
        fx.b.finish().map_err(|msg| super::LowerError { loc, msg })?;
        Ok(())
    }
}

impl<'l, 'a, 'm> Fx<'l, 'a, 'm> {
    fn run(&mut self, params: &[(Option<Sym>, CTy)], body: NodeId, is_main: bool) -> Res {
        self.entry = self.b.block("entry");
        let body_bb = self.b.new_block("body");
        self.b.at(body_bb);
        self.l.push_scope();
        for (i, (n, t)) in params.iter().enumerate() {
            let slot = self.alloca(*t);
            let v = self.b.param(i);
            self.b.store(v, slot);
            if let Some(n) = n {
                self.l.declare(*n, Ent::Var { ptr: slot, ty: *t });
            }
        }
        self.stmt(body)?;
        if !self.terminated {
            if self.l.types.is_void(self.ret) {
                self.b.ret_void();
            } else if is_main {
                let z = self.iconst(self.ret, 0);
                self.b.ret(z.v);
            } else {
                // Falling off the end of a non-void function: the value is never used.
                let it = self.irt(self.ret);
                let u = self.b.module().undef(it);
                self.b.ret(u);
            }
        }
        self.l.pop_scope();
        self.b.at(self.entry);
        self.b.br(body_bb);
        Ok(())
    }

    /// Stack space for a variable, in the entry block.
    pub(crate) fn alloca(&mut self, ty: CTy) -> Value {
        let cur = self.b.current_block();
        self.b.at(self.entry);
        let it = self.irt(ty);
        let ptr = self.b.module().types.ptr(0);
        let align = self.l.types.size_align(ty).map(|x| x.1).unwrap_or(1);
        let a = self.b.push(Op::Alloca { inalloca: false, ty: it, count: None, align: epitome_ir::module::Align::new(align), addrspace: None }, Some(ptr)).unwrap();
        if let Some(c) = cur {
            self.b.at(c);
        }
        a
    }

    // ---- control flow helpers ----

    /// Make sure there is a block to put code in (after a `return`, say).
    fn live(&mut self) {
        if self.terminated {
            self.b.block("dead");
            self.terminated = false;
        }
    }

    fn br(&mut self, dest: BlockId) {
        self.b.br(dest);
        self.terminated = true;
    }

    fn cond_br(&mut self, c: Value, t: BlockId, e: BlockId) {
        self.b.cond_br(c, t, e);
        self.terminated = true;
    }

    /// Continue in `b`, falling into it from the current block if that is open.
    fn enter(&mut self, b: BlockId) {
        if !self.terminated {
            self.b.br(b);
        }
        self.b.at(b);
        self.terminated = false;
    }

    fn cond(&mut self, e: NodeId) -> Res<Value> {
        let v = self.rvalue(e)?;
        self.to_i1(v)
    }

    fn label_block(&mut self, name: Sym) -> BlockId {
        if let Some(&b) = self.labels.get(&name) {
            return b;
        }
        let here = self.b.current_block();
        let b = self.b.new_block(name.as_str());
        if let Some(h) = here {
            self.b.at(h);
        }
        self.labels.insert(name, b);
        b
    }

    // ---- statements ----

    pub(crate) fn stmt(&mut self, s: NodeId) -> Res {
        let ast = self.l.ast;
        let kids = ast.children(s);
        self.here = ast.loc(s);
        match ast.kind(s) {
            Kind::Compound => {
                self.l.push_scope();
                for &k in kids {
                    self.stmt(k)?;
                }
                self.l.pop_scope();
            }
            Kind::Declaration => {
                self.live();
                self.local_declaration(s)?;
            }
            Kind::StaticAssert => {
                if self.l.const_eval(kids[0])? == 0 {
                    return self.fail("static assertion failed");
                }
            }
            Kind::ExprStmt => {
                self.live();
                self.rvalue(kids[0])?;
            }
            Kind::Null => {}
            Kind::If => {
                self.live();
                let c = self.cond(kids[0])?;
                let then_bb = self.b.new_block("if.then");
                let end = self.b.new_block("if.end");
                let else_bb = if kids.len() == 3 { self.b.new_block("if.else") } else { end };
                self.cond_br(c, then_bb, else_bb);
                self.enter(then_bb);
                self.stmt(kids[1])?;
                self.enter(end);
                if kids.len() == 3 {
                    // The else arm goes between: it was created first, so lay it out by branching.
                    self.b.at(else_bb);
                    self.terminated = false;
                    self.stmt(kids[2])?;
                    self.enter(end);
                }
            }
            Kind::While => {
                self.live();
                let (cond_bb, body_bb, end) = (self.b.new_block("while.cond"), self.b.new_block("while.body"), self.b.new_block("while.end"));
                self.enter(cond_bb);
                let c = self.cond(kids[0])?;
                self.cond_br(c, body_bb, end);
                self.b.at(body_bb);
                self.terminated = false;
                self.breaks.push(end);
                self.continues.push(cond_bb);
                self.stmt(kids[1])?;
                self.breaks.pop();
                self.continues.pop();
                if !self.terminated {
                    self.br(cond_bb);
                }
                self.b.at(end);
                self.terminated = false;
            }
            Kind::DoWhile => {
                self.live();
                let (body_bb, cond_bb, end) = (self.b.new_block("do.body"), self.b.new_block("do.cond"), self.b.new_block("do.end"));
                self.enter(body_bb);
                self.breaks.push(end);
                self.continues.push(cond_bb);
                self.stmt(kids[0])?;
                self.breaks.pop();
                self.continues.pop();
                self.enter(cond_bb);
                let c = self.cond(kids[1])?;
                self.cond_br(c, body_bb, end);
                self.b.at(end);
                self.terminated = false;
            }
            Kind::For => {
                self.live();
                self.l.push_scope();
                // `for (init; cond; step) body`: the children are init, cond, step, body.
                self.stmt(kids[0])?;
                let (cond_bb, body_bb, step_bb, end) = (self.b.new_block("for.cond"), self.b.new_block("for.body"), self.b.new_block("for.step"), self.b.new_block("for.end"));
                self.enter(cond_bb);
                if ast.kind(kids[1]) == Kind::Null {
                    self.br(body_bb);
                } else {
                    let c = self.cond(kids[1])?;
                    self.cond_br(c, body_bb, end);
                }
                self.b.at(body_bb);
                self.terminated = false;
                self.breaks.push(end);
                self.continues.push(step_bb);
                self.stmt(kids[3])?;
                self.breaks.pop();
                self.continues.pop();
                self.enter(step_bb);
                if ast.kind(kids[2]) != Kind::Null {
                    self.rvalue(kids[2])?;
                }
                self.br(cond_bb);
                self.b.at(end);
                self.terminated = false;
                self.l.pop_scope();
            }
            Kind::Switch => {
                self.live();
                let v = self.rvalue(kids[0])?;
                let t = self.promote(v.ty);
                let v = self.convert(v, t)?;
                let dispatch = self.b.current_block().unwrap();
                let end = self.b.new_block("sw.end");
                let body_bb = self.b.new_block("sw.body");
                self.b.at(body_bb);
                self.terminated = false;
                self.switches.push(SwitchCx { cases: vec![], default: None, ty: t });
                self.breaks.push(end);
                self.stmt(kids[1])?;
                self.breaks.pop();
                if !self.terminated {
                    self.br(end);
                }
                let cx = self.switches.pop().unwrap();
                self.b.at(dispatch);
                self.b.switch(v.v, cx.default.unwrap_or(end), &cx.cases);
                self.b.at(end);
                self.terminated = false;
            }
            Kind::Case | Kind::CaseRange | Kind::Default => {
                self.live();
                let blk = self.b.new_block("case");
                if ast.kind(s) == Kind::Default {
                    match self.switches.last_mut() {
                        Some(cx) => cx.default = Some(blk),
                        None => return self.fail("`default` outside a switch"),
                    }
                } else {
                    let lo = self.l.const_eval(kids[0])?;
                    let hi = if ast.kind(s) == Kind::CaseRange { self.l.const_eval(kids[1])? } else { lo };
                    if hi - lo > 4096 {
                        return self.fail("case range is too large");
                    }
                    let Some(ty) = self.switches.last().map(|c| c.ty) else { return self.fail("`case` outside a switch") };
                    for v in lo..=hi {
                        let w = self.l.wrap_to(v, ty);
                        self.switches.last_mut().unwrap().cases.push((w, blk));
                    }
                }
                self.enter(blk);
                self.stmt(*kids.last().unwrap())?;
            }
            Kind::Break => {
                self.live();
                let Some(&d) = self.breaks.last() else { return self.fail("`break` outside a loop or switch") };
                self.br(d);
            }
            Kind::Continue => {
                self.live();
                let Some(&d) = self.continues.last() else { return self.fail("`continue` outside a loop") };
                self.br(d);
            }
            Kind::Return => {
                self.live();
                if let Some(&e) = kids.first() {
                    let v = self.rvalue(e)?;
                    if self.l.types.is_void(self.ret) {
                        self.b.ret_void();
                    } else {
                        let c = self.convert(v, self.ret)?;
                        self.ret_value(c)?;
                    }
                } else {
                    self.b.ret_void();
                }
                self.terminated = true;
            }
            Kind::Goto => {
                self.live();
                let name = ast.tokens_of(kids[0])[0].sym();
                let b = self.label_block(name);
                self.br(b);
            }
            Kind::Labeled => {
                let name = ast.tokens_of(kids[0])[0].sym();
                let b = self.label_block(name);
                self.enter(b);
                self.stmt(kids[1])?;
            }
            Kind::LocalLabels => {}
            Kind::AsmStmt => return self.fail("inline assembly is not supported yet"),
            Kind::GotoIndirect => return self.fail("computed goto is not supported yet"),
            k => return self.fail(format!("statement {:?} is not supported yet", k)),
        }
        Ok(())
    }

    fn ret_value(&mut self, v: Val) -> Res {
        if self.l.types.is_record(v.ty) {
            return self.fail("returning a struct by value is not supported yet");
        }
        self.b.ret(v.v);
        Ok(())
    }

    /// The value of the last expression statement of a GNU `({ ... })`.
    pub(crate) fn stmt_expr(&mut self, e: NodeId) -> Res<Val> {
        let ast = self.l.ast;
        let block = ast.children(e)[0];
        let kids = ast.children(block);
        self.l.push_scope();
        let mut last: Option<Val> = None;
        for (i, &k) in kids.iter().enumerate() {
            if i + 1 == kids.len() && ast.kind(k) == Kind::ExprStmt {
                self.live();
                last = Some(self.rvalue(ast.children(k)[0])?);
            } else {
                self.stmt(k)?;
            }
        }
        self.l.pop_scope();
        match last {
            Some(v) => Ok(v),
            None => {
                let v = self.l.types.void();
                let it = self.irt(v);
                Ok(Val { v: self.b.module().const_zero(it), ty: v })
            }
        }
    }

    // ---- local declarations ----

    fn local_declaration(&mut self, d: NodeId) -> Res {
        let ast = self.l.ast;
        let kids = ast.children(d);
        let (base, st) = self.l.specs(kids[0])?;
        for &id in &kids[1..] {
            if ast.kind(id) != Kind::InitDeclarator {
                continue;
            }
            self.here = ast.loc(id);
            let ik = ast.children(id);
            let (mut ty, name) = self.l.derive(base, Some(ik[0]))?;
            let Some(name) = name else { continue };
            let init = ik.iter().skip(1).copied().find(|k| !matches!(ast.kind(*k), Kind::AsmLabel | Kind::Attribute));
            if st.typedef {
                self.l.declare(name, Ent::Typedef(ty));
                continue;
            }
            if self.l.types.is_func(ty) {
                self.l.declare(name, Ent::Func { ty, gid: None, linkage: Linkage::External });
                continue;
            }
            if st.extern_ {
                self.l.declare(name, Ent::ExternVar { ty });
                continue;
            }
            if let Some(i) = init {
                ty = self.complete_array(ty, i)?;
            }
            if st.static_ {
                self.static_local(name, ty, init, st)?;
                continue;
            }
            let slot = self.alloca(ty);
            self.l.declare(name, Ent::Var { ptr: slot, ty });
            if let Some(i) = init {
                self.init_local(slot, ty, i)?;
            }
        }
        Ok(())
    }

    fn static_local(&mut self, name: Sym, ty: CTy, init: Option<NodeId>, st: Storage) -> Res {
        self.l.nstatic += 1;
        let gname = format!("{}.{}.{}", self.fname, name.as_str(), self.l.nstatic);
        let g = self.l.emit_global(self.b.module(), &gname, ty, init, Linkage::Internal, st)?;
        let ptr = self.b.module().global_value(g);
        self.l.declare(name, Ent::Var { ptr, ty });
        Ok(())
    }
}
