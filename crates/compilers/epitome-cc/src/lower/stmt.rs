//! Functions, statements and local declarations.

use super::abi::{FnAbi, Pass};
use super::ctype::{CFunc, TyKind};
use super::expr::Val;
use super::{CTy, Ent, Lowerer, Res, Storage};
use crate::ast::{Kind, NodeId};
use crate::pp::{FxMap, Sym};
use crate::source::Loc;
use epitome_ir::build::FunctionBuilder;
use epitome_ir::module::{BlockId, Function, Linkage, Module, Op, Value};
use epitome_ir::types::TypeId;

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
    /// How this function's own result and parameters cross a call.
    pub abi: FnAbi,
    /// The IR result type, and for a result in memory the address it goes to.
    pub ret_ir: TypeId,
    pub sret: Option<Value>,
    entry: BlockId,
    terminated: bool,
    labels: FxMap<Sym, BlockId>,
    breaks: Vec<BlockId>,
    continues: Vec<BlockId>,
    switches: Vec<SwitchCx>,
    /// The place of the construct being lowered, for errors.
    pub here: Loc,
    /// This function's `__func__`, made on first use: one array, whatever number of uses.
    pub(crate) func_name: Option<super::expr::Lv>,
    defined_labels: Vec<Sym>,
    /// The variable length arrays in scope here (by the order of declaration), at each label and goto: a
    /// jump may leave the scope of one but not enter it.
    active_vlas: Vec<u32>,
    nvla_decls: u32,
    label_vlas: FxMap<Sym, Vec<u32>>,
    gotos: Vec<(Sym, Vec<u32>, Loc)>,
    /// The element counts of the variable length arrays declared so far, by id (an i64 each).
    pub(crate) vla_counts: FxMap<u32, Value>,
    /// The slots of the objects declared `register`: their address is not taken.
    pub(crate) registers: Vec<Value>,
    pub fname: String,
}

impl<'a> Lowerer<'a> {
    pub(crate) fn lower_function(&mut self, m: &mut Module, name: Sym, ft: &CFunc, linkage: Linkage, params: &[(Option<Sym>, CTy)], body: NodeId) -> Res {
        let abi = self.abi_of(&mut m.types, ft);
        let (ret_ir, ir_params) = self.ir_signature(&mut m.types, ft, &abi);
        let mut spec = Function::builder(name.as_str()).returns(ret_ir).linkage(linkage);
        // The IR parameters: the result's address first if it goes through memory, then each argument's pieces.
        let mut names: Vec<String> = Vec::new();
        if abi.sret() {
            names.push("sret".into());
        }
        for (i, (n, _)) in params.iter().enumerate() {
            let base = n.map(|s| s.as_str().to_string()).unwrap_or_else(|| format!("p{}", i));
            match &abi.params[i] {
                Pass::Direct(pieces) => names.extend((0..pieces.len()).map(|k| format!("{}.{}", base, k))),
                _ => names.push(base),
            }
        }
        for ((t, attr), nm) in ir_params.into_iter().zip(names) {
            spec = spec.param(&nm, t);
            if let Some(a) = attr {
                spec = spec.param_attribute(a);
            }
        }
        if ft.variadic {
            spec = spec.varargs();
        }
        let b = spec.begin(m);
        let mut fx = Fx { b, l: self, ret: ft.ret, abi, ret_ir, sret: None, entry: BlockId(0), terminated: false, labels: FxMap::default(), breaks: vec![], continues: vec![], switches: vec![], here: Loc::default(), func_name: None, defined_labels: Vec::new(), active_vlas: Vec::new(), nvla_decls: 0, label_vlas: FxMap::default(), gotos: Vec::new(), vla_counts: FxMap::default(), registers: Vec::new(), fname: name.as_str().to_string() };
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
        let mut ip = 0usize;
        if self.abi.sret() {
            self.sret = Some(self.b.param(0));
            ip = 1;
        }
        for (i, (n, t)) in params.iter().enumerate() {
            let slot = match self.abi.params[i].clone() {
                Pass::Own => {
                    let slot = self.alloca(*t);
                    let v = self.b.param(ip);
                    ip += 1;
                    self.b.store(v, slot);
                    slot
                }
                Pass::Direct(pieces) => {
                    let slot = self.pieces_slot(*t, &pieces);
                    for (off, _) in &pieces {
                        let v = self.b.param(ip);
                        ip += 1;
                        let at = self.offset(slot, *off);
                        self.b.store(v, at);
                    }
                    slot
                }
                Pass::Indirect { .. } => {
                    let p = self.b.param(ip);
                    ip += 1;
                    p
                }
            };
            if let Some(n) = n {
                self.l.declare(*n, Ent::Var { ptr: slot, ty: *t });
            }
        }
        self.stmt(body)?;
        // A goto does not enter the scope of a variable length array.
        for (name, at_goto, loc) in std::mem::take(&mut self.gotos) {
            if let Some(at_label) = self.label_vlas.get(&name) {
                if at_label.iter().any(|v| !at_goto.contains(v)) {
                    return Err(super::LowerError { loc, msg: format!("a jump to `{}` enters the scope of a variable length array", name.as_str()) });
                }
            }
        }
        if !self.terminated {
            if self.l.types.is_void(self.ret) {
                self.b.ret_void();
            } else if self.l.types.is_record(self.ret) {
                // Falling off the end of a function that returns a struct: the value is never used.
                let u = self.b.module().undef(self.ret_ir);
                self.b.ret(u);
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
        let it = self.irt(ty);
        let align = self.l.types.size_align(ty).map(|x| x.1).unwrap_or(1);
        self.alloca_raw(it, align)
    }

    /// Stack space for an object of type `ty`, at least `align`-aligned. The stack is 16-aligned, and
    /// a slot asked for with more is not honoured by the code generator, so more space is taken and
    /// the address rounded up to the alignment here.
    pub(crate) fn alloca_aligned(&mut self, ty: CTy, align: u64) -> Value {
        let (size, natural) = self.l.types.size_align(ty).unwrap_or((0, 1));
        let a = align.max(natural);
        if a <= 16 {
            return self.alloca(ty);
        }
        let (i8t, i64t, ptr) = {
            let t = &mut self.b.module().types;
            (t.int(8), t.int(64), t.ptr(0))
        };
        let arr = self.b.module().types.array(size + a, i8t);
        let raw = self.alloca_raw(arr, 16);
        let n = self.b.cast(epitome_ir::module::CastOp::PtrToInt, raw, i64t);
        let up = self.b.const_int(i64t, (a - 1) as i64);
        let n = self.b.add(n, up);
        let mask = self.b.const_int(i64t, -(a as i64));
        let n = self.b.and(n, mask);
        self.b.cast(epitome_ir::module::CastOp::IntToPtr, n, ptr)
    }

    /// Stack space of an IR type, in the entry block.
    pub(crate) fn alloca_raw(&mut self, it: TypeId, align: u64) -> Value {
        let cur = self.b.current_block();
        self.b.at(self.entry);
        let ptr = self.b.module().types.ptr(0);
        let a = self.b.push(Op::Alloca { inalloca: false, ty: it, count: None, align: epitome_ir::module::Align::new(align), addrspace: None }, Some(ptr)).unwrap();
        if let Some(c) = cur {
            self.b.at(c);
        }
        a
    }

    /// The type a `DeclSpecs` names: `typeof(expression)` is worked out here, where there is code to type it by.
    pub(crate) fn specs(&mut self, n: NodeId) -> Res<(CTy, super::Storage)> {
        let ast = self.l.ast;
        for &c in ast.children(n) {
            if ast.kind(c) == Kind::TypeofSpec && !matches!(ast.tokens_of(c)[0].text(), "_BitInt" | "__BitInt") {
                let e = *ast.children(c).last().unwrap();
                if ast.kind(e) != Kind::TypeName && !self.l.typeof_cache.contains_key(&c) {
                    let t = self.type_of_expr(e)?;
                    self.l.typeof_cache.insert(c, t);
                }
            }
        }
        self.l.specs(n)
    }

    pub(crate) fn type_name(&mut self, n: NodeId) -> Res<CTy> {
        let kids = self.l.ast.children(n);
        let (base, _) = self.specs(kids[0])?;
        let ty = self.derive_vla(base, kids.get(1).copied())?.0;
        Ok(ty)
    }

    /// `derive`, where a size that is not constant makes a variable length array, whose sizes are
    /// worked out here and now.
    pub(crate) fn derive_vla(&mut self, base: CTy, decl: Option<NodeId>) -> Res<(CTy, Option<Sym>)> {
        self.l.vla_ok = true;
        let r = self.l.derive(base, decl);
        self.l.vla_ok = false;
        let r = r?;
        for (id, e) in std::mem::take(&mut self.l.vla_pending) {
            let v = self.rvalue(e)?;
            let lt = self.l.types.long();
            let c = self.convert(v, lt)?;
            self.vla_counts.insert(id, c.v);
        }
        Ok(r)
    }

    /// The size in bytes of a type that may be a variable length array: a run-time value.
    pub(crate) fn rt_size(&mut self, ty: CTy) -> Res<Value> {
        if let TyKind::Array(e, Some(n)) = self.l.types.kind(ty).clone() {
            if n >= super::ctype::VLA_BASE {
                let Some(&count) = self.vla_counts.get(&((n - super::ctype::VLA_BASE) as u32)) else {
                    return self.fail("a variable length array whose size is not known here");
                };
                let es = self.rt_size(e)?;
                return Ok(self.b.mul(count, es));
            }
        }
        let s = self.l.types.size_of(ty).unwrap_or(0);
        let t = self.b.module().types.int(64);
        Ok(self.b.const_int(t, s as i64))
    }

    /// Stack space for `count` bytes at run time, here (not in the entry block).
    pub(crate) fn alloca_dynamic(&mut self, bytes: Value, align: u64) -> Value {
        let (i8t, ptr) = {
            let t = &mut self.b.module().types;
            (t.int(8), t.ptr(0))
        };
        self.b.push(Op::Alloca { inalloca: false, ty: i8t, count: Some(bytes), align: epitome_ir::module::Align::new(align.max(16)), addrspace: None }, Some(ptr)).unwrap()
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
                let vlas = self.active_vlas.len();
                for &k in kids {
                    self.stmt(k)?;
                }
                self.active_vlas.truncate(vlas);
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
            // An attribute statement: it says nothing the code generator needs.
            Kind::Attribute => self.l.check_attribute(s)?,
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
                // `for (init; cond; step) body`: the children are init, cond, step, body. A
                // declaration there declares auto and register objects only.
                if ast.kind(kids[0]) == Kind::Declaration {
                    let (_, st) = self.specs(ast.children(kids[0])[0])?;
                    if st.static_ || st.extern_ || st.typedef || st.thread {
                        return self.fail("the declaration in a for loop declares auto or register objects only");
                    }
                }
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
                if !self.l.types.is_integer(v.ty) {
                    return self.fail("the controlling expression of a switch has integer type");
                }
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
                        Some(cx) if cx.default.is_some() => return self.fail("two default labels in a switch"),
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
                        if self.switches.last().unwrap().cases.iter().any(|c| c.0 == w) {
                            return self.fail(format!("duplicate case value {}", v));
                        }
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
                        // (A void expression, `return f();`, is only valid in C++; GNU C allows it.)
                        if !self.l.std.gnu() && !self.l.types.is_void(v.ty) {
                            return self.fail("a return with a value in a function returning void");
                        }
                        self.b.ret_void();
                    } else {
                        let c = self.implicit(v, self.ret)?;
                        self.ret_value(c)?;
                    }
                } else {
                    if !self.l.std.gnu() && !self.l.types.is_void(self.ret) {
                        return self.fail("a return without a value in a function returning a value");
                    }
                    self.b.ret_void();
                }
                self.terminated = true;
            }
            Kind::Goto => {
                self.live();
                let name = ast.tokens_of(kids[0])[0].sym();
                self.gotos.push((name, self.active_vlas.clone(), ast.loc(s)));
                let b = self.label_block(name);
                self.br(b);
            }
            Kind::Labeled => {
                let name = ast.tokens_of(kids[0])[0].sym();
                if self.defined_labels.contains(&name) {
                    return self.fail(format!("duplicate label `{}`", name.as_str()));
                }
                self.defined_labels.push(name);
                self.label_vlas.insert(name, self.active_vlas.clone());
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
        if !self.l.types.is_record(v.ty) {
            self.b.ret(v.v);
            return Ok(());
        }
        match self.abi.ret.clone() {
            Pass::Direct(pieces) if pieces.is_empty() => self.b.ret_void(),
            Pass::Direct(pieces) => {
                // The struct's bytes, in a slot with room for whole pieces, loaded piece by piece.
                let slot = self.pieces_slot(v.ty, &pieces);
                self.copy_aggregate(slot, v.v, v.ty)?;
                let mut agg = self.b.module().undef(self.ret_ir);
                for (k, (off, t)) in pieces.iter().enumerate() {
                    let at = self.offset(slot, *off);
                    let p = self.b.load(*t, at);
                    if pieces.len() == 1 {
                        agg = p;
                    } else {
                        agg = self.b.insert_value(agg, p, &[k as u32]);
                    }
                }
                self.b.ret(agg);
            }
            Pass::Indirect { .. } => {
                let dst = self.sret.expect("the address for the result");
                self.copy_aggregate(dst, v.v, v.ty)?;
                self.b.ret(dst);
            }
            Pass::Own => return self.fail("a struct is returned as itself"),
        }
        Ok(())
    }

    /// Stack space for the struct `ty` with room for the whole pieces it is passed in.
    pub(crate) fn pieces_slot(&mut self, ty: CTy, pieces: &[(u64, TypeId)]) -> Value {
        let size = self.l.types.size_of(ty).unwrap_or(0);
        let mut end = size;
        for (off, t) in pieces {
            let psize = match self.b.module().types.get(*t) {
                epitome_ir::types::Type::Int(b) => (*b as u64) / 8,
                epitome_ir::types::Type::Float => 4,
                _ => 8,
            };
            end = end.max(off + psize);
        }
        let align = self.l.types.size_align(ty).map(|x| x.1).unwrap_or(1).max(8);
        let words = end.div_ceil(8);
        let i64t = self.b.module().types.int(64);
        let at = self.b.module().types.array(words, i64t);
        self.alloca_raw(at, align)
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
        let (base, st) = self.specs(kids[0])?;
        for &id in &kids[1..] {
            if ast.kind(id) != Kind::InitDeclarator {
                continue;
            }
            self.here = ast.loc(id);
            let ik = ast.children(id);
            let (mut ty, name) = self.derive_vla(base, Some(ik[0]))?;
            let Some(name) = name else { continue };
            let init = ik.iter().skip(1).copied().find(|k| !matches!(ast.kind(*k), Kind::AsmLabel | Kind::Attribute));
            // One declaration of a name in a block, but a typedef again as the same type, and any
            // number of function and extern declarations.
            if !st.extern_ && !self.l.types.is_func(ty) {
                if let Some(prev) = self.l.declared_here(name) {
                    let same_typedef = st.typedef && matches!(prev, Ent::Typedef(t) if *t == ty);
                    if !same_typedef {
                        return self.fail(format!("redeclaration of `{}`", name.as_str()));
                    }
                }
            }
            if st.typedef && init.is_some() {
                return self.fail("a typedef has no initializer");
            }
            if st.inline && !self.l.types.is_func(ty) {
                return self.fail("inline applies to functions only");
            }
            if st.auto_type {
                let Some(i) = init else { return self.fail("`__auto_type` needs an initializer") };
                let t = self.type_of_expr(i)?;
                // An array or function in an initializer decays, and the qualifiers of the initializer
                // go (those written with `auto`, in `base`, stay).
                let t = self.l.types.unqual(t);
                ty = match self.kind(t) {
                    TyKind::Array(e, _) => self.l.types.ptr(e),
                    TyKind::Func(_) => self.l.types.ptr(t),
                    _ => t,
                };
                let q = self.l.types.quals(base) & 7;
                ty = self.l.types.qualified(ty, q);
            }
            if st.typedef {
                self.l.declare(name, Ent::Typedef(ty));
                continue;
            }
            if self.l.types.is_func(ty) {
                self.l.declare(name, Ent::Func { ty, gid: None, linkage: Linkage::External });
                continue;
            }
            if st.extern_ {
                self.l.declare(name, Ent::ExternVar { ty, thread: st.thread });
                continue;
            }
            if let (true, Some(i)) = (st.constexpr_, init) {
                let u = self.l.types.unqual(ty);
                if self.l.types.is_integer(u) && ast.kind(i) != Kind::InitList {
                    let v = self.l.const_eval(i)?;
                    self.l.declare(name, Ent::Const(v, u));
                    continue;
                }
            }
            if let Some(i) = init {
                ty = self.complete_array(ty, i)?;
            }
            if st.static_ {
                if self.l.inline_external && self.l.types.quals(ty) & super::ctype::CONST == 0 {
                    return self.fail("an inline function with external linkage defines a modifiable static object");
                }
                self.l.check_alignas(id, ty, st)?;
                self.static_local(name, ty, init, st)?;
                continue;
            }
            self.l.check_alignas(id, ty, st)?;
            if self.l.types.has_vla(ty) {
                // A variable length array: its bytes, from the stack, at this point.
                if init.is_some() {
                    return self.fail("a variable length array has no initializer");
                }
                let bytes = self.rt_size(ty)?;
                let mut inner = ty;
                while let TyKind::Array(e, _) = self.l.types.kind(inner).clone() {
                    inner = e;
                }
                let align = self.l.types.size_align(inner).map_or(1, |x| x.1);
                let slot = self.alloca_dynamic(bytes, align);
                self.nvla_decls += 1;
                self.active_vlas.push(self.nvla_decls);
                self.l.declare(name, Ent::Var { ptr: slot, ty });
                continue;
            }
            let slot = self.alloca_aligned(ty, st.align);
            if st.register {
                self.registers.push(slot);
            }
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
