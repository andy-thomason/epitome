//! The pipeline: inlining, recursion removal and combines, run bottom-up
//! over the call graph on many threads.
//!
//! 1. Fold branches on constants (`prefold.rs`), so that calls that can
//!    never run make no cycles; then build the call graph and find its
//!    SCCs (in parallel per function).
//! 2. Declare the intrinsics the passes may call, while the module can
//!    still change.
//! 3. Split the module for parallel work (`ctx::parallel_phase`) and run
//!    each SCC as a task once the SCCs it calls are finished
//!    (`par::run_dag`). A task takes its functions' bodies and:
//!    - inlines calls to functions in other, finished SCCs;
//!    - if the SCC is a cycle, collapses it to one function and turns the
//!      remaining self-calls into loops;
//!    - runs the combiner on each function;
//!    - if the SCC was a cycle, finds the SCCs of the calls left among its
//!      functions: the passes may have deleted the ones that closed it.
//!      If it split, each piece is finished in turn, callees first, as if
//!      it were a task of its own: its calls to the pieces before it are
//!      inlined, it is simplified again, and it splits again if it can;
//!    - publishes the bodies, which unblocks the SCCs that call them.
//! 4. Put the module back together, merge identical metadata, and delete
//!    internal functions that nothing refers to any more.
//!
//! The result is the same for any number of threads: a task reads only its
//! own bodies and the published bodies of its callees, which are final.

use std::sync::atomic::{AtomicUsize, Ordering};

use epitome_ir::metadata;
use epitome_ir::module::*;
use epitome_ir::types::Type;

use crate::callgraph::CallGraph;
use crate::ctx::{Intrinsics, parallel_phase};
use crate::inline::{InlineParams, Inliner, OptLevel};
use crate::recursion::{self, RecursionMode};
use crate::{attrs, par};

#[derive(Clone, Debug)]
pub struct Options {
    /// Threads to use; 0 means one per core.
    pub threads: usize,
    pub level: OptLevel,
    pub inline: bool,
    pub combine: bool,
    pub cse: bool,
    /// The combiner's rules and steps about memory: forwarding stored
    /// values, reusing loads, deleting dead stores (memory SSA).
    pub memory: bool,
    /// Marking calls that may reuse the frame `tail` (`tailmark.rs`).
    pub tailmark: bool,
    /// `printf` calls that are `puts` or `putchar` (`libcalls.rs`).
    pub libcalls: bool,
    /// The C library's functions known: their attributes (`libfuncs.rs`).
    /// Off for `-fno-builtin` and freestanding programs, with `libcalls`.
    pub libfuncs: bool,
    /// After the bottom-up passes, the interprocedural ones (`ipo.rs`):
    /// constant returns and arguments, argument promotion, leaf inlining.
    pub ipo: bool,
    pub mem2reg: bool,
    pub sroa: bool,
    pub simplifycfg: bool,
    /// Folding what dominating branches imply (`implied.rs`).
    pub implied: bool,
    /// Loop rotation, then induction variables and trip counts.
    pub loops: bool,
    /// Last, merging identical functions and constants (`merge.rs`).
    pub merge: bool,
    pub recursion: RecursionMode,
    /// Autochop: how far elective changes may go (`epitome_ir::chop`).
    pub chop: Option<epitome_ir::chop::Limit>,
    /// Combine rules to try before the standard ones.
    pub extra_rules: Option<String>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            threads: 0,
            level: OptLevel::O2,
            inline: true,
            combine: true,
            cse: true,
            memory: true,
            tailmark: true,
            libcalls: true,
            libfuncs: true,
            ipo: true,
            mem2reg: true,
            sroa: true,
            simplifycfg: true,
            implied: true,
            loops: true,
            merge: true,
            recursion: RecursionMode::Tail,
            chop: None,
            extra_rules: None,
        }
    }
}

#[derive(Debug, Default)]
pub struct Report {
    /// Library declarations given their known attributes.
    pub libfuncs: usize,
    /// `printf` calls made `puts` or `putchar`.
    pub libcalls: usize,
    pub threads: usize,
    pub functions: usize,
    pub sccs: usize,
    /// One line per call-graph cycle, as found before the passes ran.
    pub cycles: Vec<String>,
    /// The number of functions in each of those cycles.
    pub cycle_sizes: Vec<usize>,
    /// What was folded before the call graph was built.
    pub prefold: crate::prefold::Stats,
    /// The sizes of the cycles left once the SCCs' tasks had split them
    /// where the passes deleted the calls that closed them.
    pub cycles_left: Vec<usize>,
    /// For each cycle cut so that the rest could be inlined (`cut.rs`):
    /// its size, the calls cut, and how many of those were cold.
    pub cuts: Vec<(usize, usize, usize)>,
    pub inlined: usize,
    /// How often each combine rule fired, over the whole module.
    pub combines: crate::combine::Stats,
    /// What CSE removed, over the whole module.
    pub cse: crate::cse::Stats,
    /// Runs of stores made memsets.
    pub memcpyopt: crate::memcpyopt::Stats,
    /// What moved out of loops.
    pub licm: crate::licm::Stats,
    /// What mem2reg promoted, over the whole module.
    pub mem2reg: crate::mem2reg::Stats,
    /// What SROA split, over the whole module.
    pub sroa: crate::sroa::Stats,
    /// What CFG simplification did, over the whole module.
    pub simplifycfg: crate::simplifycfg::Stats,
    /// What dominating branches implied, over the whole module.
    pub implied: crate::implied::Stats,
    pub rotated: usize,
    pub indvars: crate::indvars::Stats,
    pub tail_calls: usize,
    /// Calls marked `tail` (`tailmark.rs`).
    pub tail_marked: usize,
    pub accumulator_calls: usize,
    pub frame_calls: usize,
    /// Remarks per function, in module order.
    pub remarks: Vec<(String, Vec<String>)>,
    /// Autochop: the functions counted, in their order, each one's count,
    /// and where the limit stopped (function, steps made, the last step).
    pub chop_names: Vec<String>,
    pub chop_counts: Vec<epitome_ir::chop::Counter>,
    pub chop_stopped: Option<(usize, u64, Option<String>)>,
    /// The first step refused there.
    pub chop_next: Option<String>,
    /// What the interprocedural passes did.
    pub ipo: crate::ipo::Stats,
    /// Functions deleted because nothing used them any more.
    pub deleted: Vec<String>,
    /// What merging identical functions and constants did.
    pub merge: crate::merge::Stats,
    /// The size of all functions, and of the longest chain of SCCs that
    /// must run one after another, in instructions. Their ratio bounds the
    /// speed-up from threads.
    pub total_work: u64,
    pub critical_path: u64,
    /// The same two measures in time: the sum of every task's run time, and
    /// the longest chain of dependent tasks by run time.
    pub task_time: std::time::Duration,
    pub task_critical_path: std::time::Duration,
    /// Time spent in each step, in order.
    pub timings: Vec<(&'static str, std::time::Duration)>,
}

/// Optimises `m`. Functions marked `"epitome-opaque"` are for another tool
/// (Epitome's `docs/design/partial-machines.md`): their bodies are out of
/// the module while it is optimised, so that no pass reads, changes or
/// inlines them, and a call to one is a call to a declaration, which may
/// read and write any memory its own attributes allow.
///
/// A function with `"epitome-opt-level"="0"` (a crate built without
/// optimisation, beside others built with it) is left as it is, the same
/// way. What its body refers to is treated as visible to other modules
/// while the rest is optimised, so that nothing it calls or uses is
/// deleted, or changed on the assumption that every use is known. Other
/// levels (`1`, `2`, `3`, `s`, `z`) set the inliner's limits for that
/// function as a caller (see `InlineParams::for_caller`).
pub fn run(m: &mut Module, opts: &Options) -> Report {
    let mut fenced = take_opaque_bodies(m);
    let unoptimised = take_unoptimised_bodies(m);
    // What the unoptimised bodies refer to, made external for the while.
    let mentions = crate::callgraph::const_mentions(&m.consts);
    let mut pinned: Vec<(GlobalId, Linkage)> = Vec::new();
    for (_, body) in &unoptimised {
        for b in &body.blocks {
            for &i in &b.insts {
                body.insts[i.index()].op.for_each_value(|v| {
                    if let Value::Const(c) = v {
                        for &g in &mentions[c.index()] {
                            let l = m.globals[g.index()].props.linkage;
                            if matches!(l, Linkage::Internal | Linkage::Private) {
                                pinned.push((g, l));
                                m.globals[g.index()].props.linkage = Linkage::External;
                            }
                        }
                    }
                });
            }
        }
    }
    fenced.extend(unoptimised);
    let report = optimise(m, opts);
    for (g, l) in pinned {
        m.globals[g.index()].props.linkage = l;
    }
    for (g, body) in fenced {
        if let GlobalKind::Function(f) = &mut m.globals[g.index()].kind {
            f.locals = body.locals;
            f.blocks = body.blocks;
            f.layout = body.layout;
            f.insts = body.insts;
            f.has_body = true;
        }
    }
    report
}

/// The bodies of `m`'s `"epitome-opaque"` functions, taken out, which
/// leaves each a declaration (its parameters stay).
fn take_opaque_bodies(m: &mut Module) -> Vec<(GlobalId, Function)> {
    take_bodies(m, |m, f| epitome_ir::fits::opaque(m, &f.fn_attrs))
}

/// The bodies of `m`'s functions at `"epitome-opt-level"="0"`, taken out.
fn take_unoptimised_bodies(m: &mut Module) -> Vec<(GlobalId, Function)> {
    take_bodies(m, |m, f| attrs::string(m, &f.fn_attrs, "epitome-opt-level") == Some(b"0"))
}

/// The bodies of the functions `which` picks, taken out, which leaves each
/// a declaration (its parameters stay).
fn take_bodies(m: &mut Module, which: impl Fn(&Module, &Function) -> bool) -> Vec<(GlobalId, Function)> {
    let opaque: Vec<GlobalId> = m
        .global_order
        .iter()
        .copied()
        .filter(|&g| match &m.globals[g.index()].kind {
            GlobalKind::Function(f) => f.has_body && which(m, f),
            _ => false,
        })
        .collect();
    let mut out = Vec::new();
    for g in opaque {
        let GlobalKind::Function(f) = &mut m.globals[g.index()].kind else { continue };
        let mut body = Function { locals: f.locals[..f.params.len()].to_vec(), ..Default::default() };
        std::mem::swap(&mut body.locals, &mut f.locals);
        body.blocks = std::mem::take(&mut f.blocks);
        body.layout = std::mem::take(&mut f.layout);
        body.insts = std::mem::take(&mut f.insts);
        f.has_body = false;
        out.push((g, body));
    }
    out
}

fn optimise(m: &mut Module, opts: &Options) -> Report {
    let threads = if opts.threads == 0 { par::default_threads() } else { opts.threads };
    let mut clock = std::time::Instant::now();
    let mut timings = Vec::new();
    let mut lap = |name: &'static str| {
        let now = std::time::Instant::now();
        timings.push((name, now - clock));
        clock = now;
    };
    // Autochop: functions with bodies are numbered in module order, and
    // each one's elective changes are counted while its passes run.
    let chop_order: Vec<GlobalId> = m
        .global_order
        .iter()
        .copied()
        .filter(|&g| matches!(&m.global(g).kind, GlobalKind::Function(f) if f.has_body))
        .collect();
    let mut chop_index = vec![usize::MAX; m.globals.len()];
    for (k, g) in chop_order.iter().enumerate() {
        chop_index[g.index()] = k;
    }
    let chop = epitome_ir::chop::Session::new(chop_order.len(), opts.chop);
    let counted = |g: GlobalId| chop.enter(chop_index[g.index()]);
    // Branches on constants go first, so that the calls behind them do
    // not make cycles in the call graph.
    let (prefold, prefold_remarks) =
        if opts.simplifycfg { crate::prefold::run(m, threads, counted) } else { Default::default() };
    lap("prefold");
    let cg = CallGraph::build(m, threads);
    let mut report = Report {
        prefold,
        threads,
        functions: cg.nodes.len(),
        sccs: cg.sccs.len(),
        cycles: cg.describe_cycles(m),
        cycle_sizes: (0..cg.sccs.len()).filter(|&s| cg.is_recursive(s)).map(|s| cg.sccs[s].len()).collect(),
        ..Default::default()
    };
    if opts.libfuncs {
        crate::libfuncs::declare_calloc(m);
        report.libfuncs = crate::libfuncs::annotate(m);
        if opts.libcalls {
            report.libcalls = crate::libcalls::run(m);
        }
    }
    let mut intrinsics = declare_intrinsics(m);
    if opts.libfuncs {
        intrinsics.libs = (0..m.globals.len()).map(|g| crate::libfuncs::identify(m, GlobalId(g as u32))).collect();
        intrinsics.calloc = m.globals.iter().position(|g| g.name.as_deref() == Some("calloc")).map(|i| GlobalId(i as u32)).filter(|&g| intrinsics.libs[g.index()] == Some(crate::libfuncs::Lib::Calloc));
    }
    let deps = cg.scc_deps();
    let priority = cg.scc_priorities(&deps);
    report.total_work = cg.size.iter().map(|&s| s.max(1) as u64).sum();
    report.critical_path = priority.iter().copied().max().unwrap_or(0);
    lap("call graph");
    let inliner = Inliner::new(InlineParams::for_level(opts.level), &cg, m.globals.len());
    let inlined = AtomicUsize::new(0);
    let combines = std::sync::Mutex::new(crate::combine::Stats::default());
    let cse_stats = std::sync::Mutex::new(crate::cse::Stats::default());
    let memcpy_stats = std::sync::Mutex::new(crate::memcpyopt::Stats::default());
    let licm_stats = std::sync::Mutex::new(crate::licm::Stats::default());
    let m2r_stats = std::sync::Mutex::new(crate::mem2reg::Stats::default());
    let sroa_stats = std::sync::Mutex::new(crate::sroa::Stats::default());
    let cfg_stats = std::sync::Mutex::new(crate::simplifycfg::Stats::default());
    let implied_stats = std::sync::Mutex::new(crate::implied::Stats::default());
    let extra = opts.extra_rules.as_deref().map(|r| crate::combine::with_extra(r).unwrap_or_else(|e| panic!("{e}")));
    let matcher = extra.as_ref().unwrap_or_else(|| crate::combine::standard());
    let rotated = AtomicUsize::new(0);
    let iv_stats = std::sync::Mutex::new(crate::indvars::Stats::default());
    let tail_calls = AtomicUsize::new(0);
    let tail_marked = AtomicUsize::new(0);
    let accumulator_calls = AtomicUsize::new(0);
    let frame_calls = AtomicUsize::new(0);
    let cycles_left = std::sync::Mutex::new(Vec::new());
    let cuts = std::sync::Mutex::new(Vec::new());
    let task_nanos: Vec<std::sync::atomic::AtomicU64> = (0..cg.sccs.len()).map(|_| Default::default()).collect();

    let ((), remarks) = parallel_phase(m, intrinsics.clone(), |sh| {
        for (g, line) in prefold_remarks {
            sh.remark(g, line);
        }
        par::run_dag(&deps, &priority, threads, |s| {
            let started = std::time::Instant::now();
            let mut bodies: Vec<(GlobalId, Box<Function>)> = cg.sccs[s]
                .iter()
                .map(|&v| cg.nodes[v])
                .filter(|&g| sh.published(g).is_none())
                .map(|g| (g, sh.take(g)))
                .collect();
            // Locals in memory become SSA values first, so every later pass
            // sees them; and again after inlining, which often makes an
            // alloca promotable by bringing in the code it was passed to.
            let promote = |g: GlobalId, f: &mut Function| {
                if opts.sroa {
                    let s = crate::sroa::run(sh, f);
                    if s.split > 0 {
                        sh.remark(g, format!("sroa: {} allocas split into {} pieces", s.split, s.pieces));
                        let mut all = sroa_stats.lock().unwrap();
                        all.split += s.split;
                        all.pieces += s.pieces;
                    }
                }
                if !opts.mem2reg {
                    return;
                }
                let s = crate::mem2reg::run(sh, f);
                if s.promoted > 0 {
                    sh.remark(
                        g,
                        format!(
                            "mem2reg: {} allocas promoted ({} loads, {} stores removed)",
                            s.promoted, s.loads, s.stores
                        ),
                    );
                    let mut all = m2r_stats.lock().unwrap();
                    all.promoted += s.promoted;
                    all.loads += s.loads;
                    all.stores += s.stores;
                }
            };
            if opts.mem2reg || opts.sroa {
                for (g, f) in &mut bodies {
                    let _counted = counted(*g);
                    promote(*g, f);
                }
            }
            // `llvm.expect` becomes weights on the branches that test it.
            for (_, f) in &mut bodies {
                crate::expect::lower(sh, f);
            }
            if opts.inline {
                for (g, f) in &mut bodies {
                    let _counted = counted(*g);
                    let n = inliner.run_on(sh, *g, f);
                    inlined.fetch_add(n, Ordering::Relaxed);
                    if n > 0 && (opts.mem2reg || opts.sroa) {
                        promote(*g, f);
                    }
                }
            }
            // Recursion removal for one function: self-calls become loops.
            let remove = |g: GlobalId, f: &mut Function| {
                let m = sh.module;
                if attrs::has(m, &f.fn_attrs, "optnone") {
                    return;
                }
                let mode = if attrs::has(m, &f.fn_attrs, "minsize") { RecursionMode::Tail } else { opts.recursion };
                if !epitome_ir::chop::allow(|| format!("recursion: remove @{}'s recursion", sh.name(g))) {
                    return;
                }
                let block_addresses = cg.node(g).is_some_and(|n| cg.has_blockaddress[n]);
                match recursion::eliminate(sh, g, f, mode, block_addresses) {
                    Ok(o) => {
                        tail_calls.fetch_add(o.tail_calls, Ordering::Relaxed);
                        accumulator_calls.fetch_add(o.accumulator_calls, Ordering::Relaxed);
                        frame_calls.fetch_add(o.frame_calls.len(), Ordering::Relaxed);
                        if o.accumulator_calls > 0 {
                            let op = o.accumulator_op.map_or("", |op| op.keyword());
                            sh.remark(
                                g,
                                format!(
                                    "recursion: {} accumulator call(s) now jump back to the start, folding with {op}",
                                    o.accumulator_calls
                                ),
                            );
                        }
                        if o.tail_calls > 0 {
                            sh.remark(
                                g,
                                format!("recursion: {} tail call(s) now jump back to the start", o.tail_calls),
                            );
                        }
                        if !o.frame_calls.is_empty() {
                            let sizes: Vec<String> = o.frame_calls.iter().map(|n| n.to_string()).collect();
                            sh.remark(
                                g,
                                format!(
                                    "recursion: {} call(s) now push a frame on an explicit stack (values saved per frame: {})",
                                    o.frame_calls.len(),
                                    sizes.join(", ")
                                ),
                            );
                        }
                        if o.kept > 0 {
                            sh.remark(g, format!("recursion: {} recursive call(s) kept", o.kept));
                        }
                    }
                    Err(e) => sh.remark(g, format!("recursion: not removed: {e}")),
                }
            };
            if opts.recursion != RecursionMode::Off && cg.is_recursive(s) && !bodies.is_empty() {
                // Self-calls first, so that inlining members into each other
                // below terminates.
                for (g, f) in &mut bodies {
                    let _counted = counted(*g);
                    remove(*g, f);
                }
                // Collapsing the cycle is one step, of its first function.
                // It inlines every other member at least once, so a cycle
                // of more than `COLLAPSE_INLINES + 1` cannot collapse.
                if bodies.len() > COLLAPSE_INLINES + 1 {
                    let line = format!("recursion: cycle of {} functions not collapsed: too many", bodies.len());
                    sh.remark(bodies[0].0, line);
                }
                let collapse = bodies.len() > 1 && bodies.len() <= COLLAPSE_INLINES + 1 && {
                    let _counted = counted(bodies[0].0);
                    epitome_ir::chop::allow(|| format!("recursion: collapse the cycle of @{}", sh.name(bodies[0].0)))
                };
                if collapse {
                    for (e, result) in recursion::collapse_scc(sh, &cg, &mut bodies, COLLAPSE_INLINES) {
                        let g = bodies[e].0;
                        match result {
                            Ok(()) => {
                                let others: Vec<String> = bodies
                                    .iter()
                                    .filter(|(x, _)| *x != g)
                                    .map(|(x, _)| format!("@{}", sh.name(*x)))
                                    .collect();
                                sh.remark(g, format!("recursion: inlined {} to break the cycle", others.join(", ")));
                                let (g, f) = &mut bodies[e];
                                let _counted = counted(*g);
                                remove(*g, f);
                            }
                            Err(err) => sh.remark(g, format!("recursion: cycle not collapsed: {err}")),
                        }
                    }
                }
            }
            // Collapsing a cycle inlines its members into each other, which
            // brings in allocas as inlining does.
            if (opts.mem2reg || opts.sroa) && opts.recursion != RecursionMode::Off && cg.is_recursive(s) {
                for (g, f) in &mut bodies {
                    let _counted = counted(*g);
                    promote(*g, f);
                }
            }
            // Simplify before publishing, so callers see the simpler body:
            // combine, then CSE, then combine again if CSE found anything,
            // since merged values can make new patterns (`x - y` with
            // `y` now known to be `x`).
            let combine = |g: GlobalId, f: &mut Function, seeds: Option<&[InstId]>| {
                let stats = crate::combine::run_with(sh, f, matcher, seeds, opts.memory);
                if stats.total() > 0 {
                    let list: Vec<String> = stats.fired.iter().map(|(k, v)| format!("{k} x{v}")).collect();
                    sh.remark(g, format!("combine: {}", list.join(", ")));
                    combines.lock().unwrap().merge(&stats);
                }
            };
            // A few rounds of CFG simplification, each followed by the
            // combiner on what it touched, which may fold more branches.
            let simplify_cfg = |g: GlobalId, f: &mut Function| {
                if !opts.simplifycfg {
                    return;
                }
                let block_addresses = cg.node(g).is_some_and(|n| cg.has_blockaddress[n]);
                for _ in 0..3 {
                    let out = crate::simplifycfg::run(sh, f, block_addresses);
                    let s = out.stats;
                    if s.total() == 0 {
                        break;
                    }
                    sh.remark(
                            g,
                            format!(
                                "simplifycfg: {} unreachable blocks removed, {} empty blocks bypassed, {} selects made, {} blocks merged, {} edges into unreachable dropped",
                                s.unreachable, s.bypassed, s.selects, s.merged, s.dead_edges
                            ),
                        );
                    {
                        let mut all = cfg_stats.lock().unwrap();
                        all.unreachable += s.unreachable;
                        all.bypassed += s.bypassed;
                        all.selects += s.selects;
                        all.speculated += s.speculated;
                        all.merged += s.merged;
                        all.dead_edges += s.dead_edges;
                    }
                    if !opts.combine || out.touched.is_empty() {
                        break;
                    }
                    combine(g, f, Some(&out.touched));
                }
            };
            // Everything after inlining and recursion, for one function.
            let simplify = |g: GlobalId, f: &mut Function| {
                if opts.combine {
                    combine(g, f, None);
                    // Calls on constants that can be worked out, now that
                    // the arguments are folded.
                    let n = crate::constcall::run(sh, g, f);
                    if n > 0 {
                        sh.remark(g, format!("constcall: {n} calls worked out"));
                        combine(g, f, None);
                    }
                    // Allocations nothing reads (`allocopt.rs`), and `malloc`
                    // then `memset` to zero as `calloc`.
                    let n = crate::allocopt::run(sh, f);
                    if n > 0 {
                        sh.remark(g, format!("allocopt: {n} allocation changes"));
                        combine(g, f, None);
                    }
                    // Library calls on constant strings.
                    let n = crate::libfold::run(sh, f);
                    if n > 0 {
                        sh.remark(g, format!("libfold: {n} library calls worked out"));
                        combine(g, f, None);
                    }
                }
                // Then the CFG, and the combiner again on what that touched,
                // which may fold more branches.
                simplify_cfg(g, f);
                // What the branches on the way to each block imply: bounds
                // checks under a loop's test, before rotation moves the
                // test to the bottom.
                if opts.implied {
                    let s = crate::implied::run(sh, f);
                    if s.changed() {
                        sh.remark(
                            g,
                            format!(
                                "implied: {} comparisons folded, {} selects resolved, {} flags set",
                                s.folded, s.selects, s.flags
                            ),
                        );
                        {
                            let mut all = implied_stats.lock().unwrap();
                            all.folded += s.folded;
                            all.selects += s.selects;
                            all.flags += s.flags;
                        }
                        if opts.combine {
                            combine(g, f, None);
                        }
                        simplify_cfg(g, f);
                    }
                }
                // Loops: rotate them to test at the bottom, tidy what that
                // copied, then work out counters and trip counts.
                if opts.loops {
                    let r = crate::rotate::run(sh, f);
                    if r.rotated > 0 {
                        sh.remark(g, format!("rotate: {} loops rotated", r.rotated));
                        rotated.fetch_add(r.rotated, Ordering::Relaxed);
                        if opts.combine {
                            combine(g, f, None);
                        }
                        simplify_cfg(g, f);
                    }
                    // What does not change round a loop, out of it.
                    let h = crate::licm::run(sh, f);
                    if h.hoisted > 0 {
                        sh.remark(g, format!("licm: {} moved out of loops ({} loads)", h.hoisted, h.loads));
                        let mut all = licm_stats.lock().unwrap();
                        all.hoisted += h.hoisted;
                        all.loads += h.loads;
                    }
                    let s = crate::indvars::run(sh, f);
                    for (h, n) in &s.trip_counts {
                        sh.remark(g, format!("indvars: loop {h} runs {n} times when entered"));
                    }
                    if s.changed() {
                        sh.remark(
                            g,
                            format!(
                                "indvars: {} exact exit tests, {} exit values, {} counters widened",
                                s.exact_exits, s.exit_values, s.widened
                            ),
                        );
                        if opts.combine {
                            combine(g, f, None);
                        }
                    }
                    // A loop that does nothing and ends, gone.
                    let d = crate::loopdel::run(sh, f);
                    if d.deleted > 0 {
                        sh.remark(g, format!("loopdel: {} loops that do nothing deleted", d.deleted));
                        if opts.combine {
                            combine(g, f, None);
                        }
                        simplify_cfg(g, f);
                    }
                    // Loops that only set memory to a byte, as memsets; then
                    // the loop around them, once what is left of the inner one
                    // is folded away.
                    if opts.memory {
                        for _ in 0..4 {
                            let s = crate::loopidiom::run(sh, f);
                            if s.memsets == 0 {
                                break;
                            }
                            sh.remark(g, format!("loopidiom: {} loops made memsets", s.memsets));
                            if opts.combine {
                                combine(g, f, None);
                            }
                            simplify_cfg(g, f);
                        }
                    }
                    let r = crate::lsr::run(sh, f);
                    if r.changed() {
                        sh.remark(
                            g,
                            format!(
                                "lsr: {} arrays stepped by pointer, {} counters counting down",
                                r.pointers, r.countdowns
                            ),
                        );
                        if opts.combine {
                            combine(g, f, None);
                        }
                    }
                    // (Strength reduction makes a counter that counts down to
                    // zero of many loops: one that does nothing now ends in a way
                    // that can be seen.)
                    let d = crate::loopdel::run(sh, f);
                    if d.deleted > 0 {
                        sh.remark(g, format!("loopdel: {} loops that do nothing deleted", d.deleted));
                        if opts.combine {
                            combine(g, f, None);
                        }
                        simplify_cfg(g, f);
                    }
                    let mut all = iv_stats.lock().unwrap();
                    all.trip_counts.extend(s.trip_counts);
                    all.exact_exits += s.exact_exits;
                    all.exit_values += s.exit_values;
                    all.widened += s.widened;
                }
                if opts.cse {
                    let crate::cse::Outcome { stats: s, changed } = crate::cse::run(sh, f);
                    if s.total() > 0 {
                        sh.remark(
                            g,
                            format!(
                                "cse: {} merged, {} loads reused, {} stores forwarded",
                                s.merged, s.loads, s.forwarded
                            ),
                        );
                        let mut all = cse_stats.lock().unwrap();
                        all.merged += s.merged;
                        all.loads += s.loads;
                        all.forwarded += s.forwarded;
                        drop(all);
                        if opts.combine {
                            combine(g, f, Some(&changed));
                        }
                    }
                }
                // Allocas again, now that the combiner and CSE have folded
                // what kept some in memory: their addresses stored in other
                // allocas that are gone, or offsets now constant.
                if opts.mem2reg || opts.sroa {
                    promote(g, f);
                    if opts.combine {
                        combine(g, f, None);
                    }
                }
                // Runs of stores as memsets, once the stores that were dead
                // or forwarded are gone.
                if opts.memory {
                    let s = crate::memcpyopt::run(sh, f);
                    if s.memsets > 0 {
                        sh.remark(g, format!("memcpyopt: {} stores made {} memsets", s.stores, s.memsets));
                        // The stores' addresses may now be unused.
                        if opts.combine {
                            combine(g, f, None);
                        }
                        let mut all = memcpy_stats.lock().unwrap();
                        all.memsets += s.memsets;
                        all.stores += s.stores;
                    }
                }
                // Last, once the allocas that could go are gone: which calls
                // may reuse the frame.
                if opts.tailmark {
                    let n = crate::tailmark::run(sh, f);
                    tail_marked.fetch_add(n, Ordering::Relaxed);
                }
            };
            for (g, f) in &mut bodies {
                let _counted = counted(*g);
                simplify(*g, f);
            }
            // The passes above may have deleted calls that were all that
            // held the cycle together: a check behind a constant, say, on
            // the way to the panic machinery. Split what is left into its
            // SCCs and treat each piece as a task of its own, callees
            // first: publish it once its calls to the pieces before it are
            // inlined and it is simplified again, and split it in turn if
            // it is still a cycle and changed.
            let mut next_piece = 0u32;
            // Pieces to finish, the next on top: its members, how many
            // splits deep it is, and whether its calls are still to inline.
            let mut stack: Vec<(Vec<(GlobalId, Box<Function>)>, usize, bool)> = vec![(bodies, 0, false)];
            while let Some((mut piece, depth, fresh)) = stack.pop() {
                let mut changed = false;
                if fresh && opts.inline {
                    for (g, f) in &mut piece {
                        let _counted = counted(*g);
                        let n = inliner.run_on(sh, *g, f);
                        inlined.fetch_add(n, Ordering::Relaxed);
                        if n > 0 {
                            if opts.mem2reg || opts.sroa {
                                promote(*g, f);
                            }
                            simplify(*g, f);
                            changed = true;
                        }
                    }
                }
                let parts = if piece.len() > 1 && depth < MAX_SPLITS && (!fresh || changed) {
                    split_cycle(sh, &piece)
                } else {
                    vec![]
                };
                if parts.len() <= 1 && piece.len() > 1 && opts.inline {
                    // Still a cycle: cut the calls that close it, and finish
                    // the members in the order the rest allows, each
                    // inlining the uncut calls to those before it.
                    let cut = crate::cut::choose(sh, &mut piece);
                    sh.remark(
                        piece[0].0,
                        format!(
                            "recursion: cut {} calls ({} cold) and {} self-calls to order the cycle of {}",
                            cut.calls,
                            cut.cold,
                            cut.self_calls,
                            piece.len()
                        ),
                    );
                    cuts.lock().unwrap().push((piece.len(), cut.calls, cut.cold));
                    cycles_left.lock().unwrap().push(piece.len());
                    next_piece += 1;
                    for (g, _) in &piece {
                        inliner.set_piece(*g, next_piece);
                    }
                    let mut slots: Vec<Option<(GlobalId, Box<Function>)>> = piece.into_iter().map(Some).collect();
                    for k in cut.order {
                        let (g, mut f) = slots[k].take().unwrap();
                        let _counted = counted(g);
                        let n = inliner.run_on(sh, g, &mut f);
                        inlined.fetch_add(n, Ordering::Relaxed);
                        if n > 0 {
                            if opts.mem2reg || opts.sroa {
                                promote(g, &mut f);
                            }
                            // Inlining a member whose cut call leads back
                            // here makes a self-call.
                            let calls_itself = f
                                .insts_in_order()
                                .any(|i| f.insts[i.index()].op.call().and_then(|c| sh.direct_callee(c)) == Some(g));
                            if calls_itself && opts.recursion != RecursionMode::Off {
                                remove(g, &mut f);
                            }
                            simplify(g, &mut f);
                        }
                        sh.publish(g, f);
                    }
                    continue;
                }
                if parts.len() <= 1 {
                    let calls_itself = |(g, f): &(GlobalId, Box<Function>)| {
                        f.insts_in_order()
                            .any(|i| f.insts[i.index()].op.call().and_then(|c| sh.direct_callee(c)) == Some(*g))
                    };
                    if cg.is_recursive(s) && (piece.len() > 1 || calls_itself(&piece[0])) {
                        cycles_left.lock().unwrap().push(piece.len());
                    }
                    for (g, f) in piece {
                        sh.publish(g, f);
                    }
                    continue;
                }
                let sizes: Vec<String> = parts.iter().map(|p| p.len().to_string()).collect();
                let line = format!("recursion: the cycle splits into pieces of {}", sizes.join(", "));
                sh.remark(piece[0].0, line);
                let mut slots: Vec<Option<(GlobalId, Box<Function>)>> = piece.into_iter().map(Some).collect();
                for part in parts.into_iter().rev() {
                    next_piece += 1;
                    let members: Vec<(GlobalId, Box<Function>)> =
                        part.iter().map(|&k| slots[k].take().unwrap()).collect();
                    for (g, _) in &members {
                        inliner.set_piece(*g, next_piece);
                    }
                    stack.push((members, depth + 1, true));
                }
            }
            task_nanos[s].store(started.elapsed().as_nanos() as u64, Ordering::Relaxed);
        });
    });

    lap("inline and recursion (parallel)");
    // Longest chain by measured time. Callees come first in `sccs`.
    let nanos: Vec<u64> = task_nanos.iter().map(|t| t.load(Ordering::Relaxed)).collect();
    let mut finish = vec![0u64; nanos.len()];
    for s in 0..nanos.len() {
        finish[s] = nanos[s] + deps[s].iter().map(|&d| finish[d]).max().unwrap_or(0);
    }
    // `EPITOME_OPT_SLOW`: the slowest tasks, and the chain that decides the time.
    if std::env::var_os("EPITOME_OPT_SLOW").is_some() {
        let name = |s: usize| {
            let g = cg.nodes[cg.sccs[s][0]];
            m.global(g).name.clone().unwrap_or_else(|| g.0.to_string())
        };
        let mut order: Vec<usize> = (0..nanos.len()).collect();
        order.sort_by_key(|&s| std::cmp::Reverse(nanos[s]));
        eprintln!("; slowest tasks (SCCs of the call graph):");
        for &s in order.iter().take(12) {
            let insts: usize = cg.sccs[s].iter().map(|&v| match &m.global(cg.nodes[v]).kind { epitome_ir::module::GlobalKind::Function(f) => f.insts.len(), _ => 0 }).sum();
            eprintln!(";   {:9.0} ms  {:4} functions  {:8} instructions  @{}", nanos[s] as f64 / 1e6, cg.sccs[s].len(), insts, name(s));
        }
        let mut at = (0..nanos.len()).max_by_key(|&s| finish[s]).unwrap_or(0);
        eprintln!("; the longest chain, last first:");
        for _ in 0..12 {
            eprintln!(";   finishes at {:9.0} ms, takes {:9.0} ms  @{}", finish[at] as f64 / 1e6, nanos[at] as f64 / 1e6, name(at));
            match deps[at].iter().copied().max_by_key(|&d| finish[d]) {
                Some(d) => at = d,
                None => break,
            }
        }
    }
    report.task_time = std::time::Duration::from_nanos(nanos.iter().sum());
    report.task_critical_path = std::time::Duration::from_nanos(finish.iter().copied().max().unwrap_or(0));
    report.inlined = inlined.into_inner();
    report.cycles_left = cycles_left.into_inner().unwrap();
    report.cycles_left.sort_unstable_by(|a, b| b.cmp(a));
    report.cuts = cuts.into_inner().unwrap();
    report.cuts.sort_unstable_by(|a, b| b.cmp(a));
    // The cut marks were only for the inliner.
    crate::cut::strip(m);
    report.combines = combines.into_inner().unwrap();
    report.cse = cse_stats.into_inner().unwrap();
    report.memcpyopt = memcpy_stats.into_inner().unwrap();
    report.licm = licm_stats.into_inner().unwrap();
    report.mem2reg = m2r_stats.into_inner().unwrap();
    report.sroa = sroa_stats.into_inner().unwrap();
    report.simplifycfg = cfg_stats.into_inner().unwrap();
    report.implied = implied_stats.into_inner().unwrap();
    report.rotated = rotated.into_inner();
    report.indvars = iv_stats.into_inner().unwrap();
    report.tail_calls = tail_calls.into_inner();
    report.tail_marked = tail_marked.into_inner();
    report.accumulator_calls = accumulator_calls.into_inner();
    report.frame_calls = frame_calls.into_inner();
    report.remarks = remarks
        .into_iter()
        .map(|(g, list)| (m.global(g).name.clone().unwrap_or_else(|| g.0.to_string()), list))
        .collect();
    // What the bottom-up order cannot see: calls within a cycle, and what
    // callers know about their callees' arguments.
    if opts.ipo && opts.combine {
        // Most functions are dead by now, inlined wherever they were called;
        // their calls would only hide which arguments are constant.
        report.deleted = delete_dead_functions(m, threads, &chop, &chop_index);
        let cx = crate::ipo::Context {
            threads,
            intrinsics,
            matcher,
            memory: opts.memory,
            sroa: opts.sroa,
            mem2reg: opts.mem2reg,
            simplifycfg: opts.simplifycfg,
            inline: opts.inline,
            chop: &chop,
            chop_index: &chop_index,
        };
        let (stats, remarks) = crate::ipo::run(m, &cx);
        for (g, list) in remarks {
            let name = m.global(g).name.clone().unwrap_or_else(|| g.0.to_string());
            match report.remarks.iter_mut().find(|(n, _)| *n == name) {
                Some((_, l)) => l.extend(list),
                None => report.remarks.push((name, list)),
            }
        }
        report.ipo = stats;
        lap("interprocedural");
    }
    metadata::unique_metadata(m);
    lap("merge metadata");
    report.deleted.extend(delete_dead_functions(m, threads, &chop, &chop_index));
    lap("delete dead functions");
    // Identical functions, once each is as simple as it will get; the
    // merged ones are then unused, as are the constants merged.
    if opts.merge {
        let (stats, remarks) = crate::merge::run(m, &chop, &chop_index);
        for (g, line) in remarks {
            let name = m.global(g).name.clone().unwrap_or_else(|| g.0.to_string());
            match report.remarks.iter_mut().find(|(n, _)| *n == name) {
                Some((_, l)) => l.push(line),
                None => report.remarks.push((name, vec![line])),
            }
        }
        let merged = stats.functions() + stats.constants > 0;
        report.merge = stats;
        lap("merge functions");
        if merged {
            report.deleted.extend(delete_dead_functions(m, threads, &chop, &chop_index));
            lap("delete dead functions");
        }
    }
    report.chop_names =
        chop_order.iter().map(|&g| m.global(g).name.clone().unwrap_or_else(|| g.0.to_string())).collect();
    report.chop_counts = chop.counts();
    report.chop_stopped = chop.stopped_at();
    report.chop_next = chop.refused_first();
    report.timings = timings;
    report
}

/// The most inlines `recursion::collapse_scc` makes into each member.
const COLLAPSE_INLINES: usize = 64;

/// How many times a cycle may split into pieces, and each piece again.
const MAX_SPLITS: usize = 4;

/// The SCCs of the calls among `members` as their bodies are now, callees
/// first, as indices into `members`.
fn split_cycle(sh: &crate::ctx::Shared, members: &[(GlobalId, Box<Function>)]) -> Vec<Vec<usize>> {
    let index: crate::fx::FxHashMap<GlobalId, usize> = members.iter().enumerate().map(|(k, (g, _))| (*g, k)).collect();
    let succ: Vec<Vec<usize>> = members
        .iter()
        .map(|(_, f)| {
            let mut out: Vec<usize> = f
                .insts_in_order()
                .filter_map(|i| f.insts[i.index()].op.call().and_then(|c| sh.direct_callee(c)))
                .filter_map(|t| index.get(&t).copied())
                .collect();
            out.sort_unstable();
            out.dedup();
            out
        })
        .collect();
    crate::callgraph::tarjan(&succ)
}

/// Finds or declares `llvm.stacksave.p0` and `llvm.stackrestore.p0`.
/// Unused declarations are deleted at the end of the pipeline.
fn declare_intrinsics(m: &mut Module) -> Intrinsics {
    let ptr = m.types.ptr(0);
    let void = m.types.void();
    let save_ty = m.types.intern(Type::Function { ret: ptr, params: vec![], varargs: false });
    let restore_ty = m.types.intern(Type::Function { ret: void, params: vec![ptr], varargs: false });
    let (i8t, i64t, i1t) = (m.types.int(8), m.types.int(64), m.types.int(1));
    let memset_ty = m.types.intern(Type::Function { ret: void, params: vec![ptr, i8t, i64t, i1t], varargs: false });
    let fsh = [8u32, 16, 32, 64].map(|w| {
        let t = m.types.int(w);
        (w, t, m.types.intern(Type::Function { ret: t, params: vec![t, t, t], varargs: false }))
    });
    let mut declare = |name: &str, ty, params: &[epitome_ir::types::TypeId]| -> GlobalId {
        if let Some(i) = m.globals.iter().position(|g| g.name.as_deref() == Some(name)) {
            return GlobalId(i as u32);
        }
        let mut f = Function { ty, ..Default::default() };
        for (k, &t) in params.iter().enumerate() {
            let local = f.add_local(None, t, LocalDef::Param(k as u32));
            f.params.push(Param { local, attrs: vec![] });
        }
        let g = GlobalId(m.globals.len() as u32);
        m.globals.push(Global {
            name: Some(name.to_string()),
            props: GlobalProps::default(),
            attachments: vec![],
            kind: GlobalKind::Function(Box::new(f)),
        });
        m.global_order.push(g);
        g
    };
    Intrinsics {
        libs: Default::default(),
        calloc: None,
        stacksave: Some(declare("llvm.stacksave.p0", save_ty, &[])),
        stackrestore: Some(declare("llvm.stackrestore.p0", restore_ty, &[ptr])),
        memset: Some(declare("llvm.memset.p0.i64", memset_ty, &[ptr, i8t, i64t, i1t])),
        fshl: fsh.map(|(w, t, ty)| Some(declare(&format!("llvm.fshl.i{w}"), ty, &[t, t, t]))),
    }
}

/// Deletes the internal functions and variables nothing can reach, and
/// unused intrinsic declarations. What is kept is found from the globals
/// other modules can see (and those named by metadata), through what each
/// function's body and each variable's initialiser mentions, so a vtable
/// that nothing uses goes with the functions only it named. Internal
/// aliases nothing uses go too (those `merge.rs` leaves). Returns the
/// names of the deleted functions, intrinsics aside.
///
/// Deleting a function with a body is an elective change of that function
/// (autochop); one refused is kept, with what it mentions. Variables and
/// declarations go without asking.
fn delete_dead_functions(
    m: &mut Module,
    threads: usize,
    chop: &epitome_ir::chop::Session,
    chop_index: &[usize],
) -> Vec<String> {
    let cg = CallGraph::build(m, threads);
    let mentions = crate::callgraph::const_mentions(&m.consts);
    let n = m.globals.len();
    // What each global mentions.
    let mut edges: Vec<Vec<GlobalId>> = vec![Vec::new(); n];
    for &g in &m.global_order {
        let consts: Vec<ConstId> = match &m.global(g).kind {
            GlobalKind::Variable(v) => v.init.into_iter().collect(),
            GlobalKind::Alias { aliasee, .. } => vec![*aliasee],
            GlobalKind::IFunc { resolver, .. } => vec![*resolver],
            GlobalKind::Function(f) => [f.prefix, f.prologue, f.personality].into_iter().flatten().collect(),
            GlobalKind::Forward => vec![],
        };
        let e = &mut edges[g.index()];
        consts.iter().for_each(|c| e.extend_from_slice(&mentions[c.index()]));
        if let Some(i) = cg.node(g) {
            e.extend(cg.callees[i].iter().map(|&j| cg.nodes[j]));
            e.extend_from_slice(&cg.refs[i]);
        }
    }
    let deletable = |g: GlobalId| -> bool {
        let global = m.global(g);
        let local = matches!(global.props.linkage, Linkage::Internal | Linkage::Private);
        let blockaddress = cg.node(g).is_some_and(|i| cg.has_blockaddress[i]);
        match &global.kind {
            GlobalKind::Function(f) => {
                // (And `calloc`, which `libfuncs::declare_calloc` adds where a
                // module has `malloc`: an unused declaration of it goes.)
                let intrinsic = global.name.as_deref().is_some_and(|s| s.starts_with("llvm.") || s == "calloc");
                !blockaddress && (local || (intrinsic && !f.has_body))
            }
            GlobalKind::Variable(_) | GlobalKind::Alias { .. } => local,
            _ => false,
        }
    };
    let mut live = vec![false; n];
    let mut work: Vec<GlobalId> = m.global_order.iter().copied().filter(|&g| !deletable(g)).collect();
    // Globals metadata names.
    for node in &m.metadata {
        let mut values = Vec::new();
        match &node.data {
            Metadata::Value(v) => values.push(*v),
            Metadata::Node { fields, .. } => fields.iter().for_each(|f| {
                if let MdFieldValue::Value(v) = f.value {
                    values.push(v)
                }
            }),
            _ => {}
        }
        for v in values {
            if let Value::Const(c) = v {
                work.extend_from_slice(&mentions[c.index()]);
            }
        }
    }
    let mut asked = vec![false; n];
    loop {
        while let Some(g) = work.pop() {
            if !std::mem::replace(&mut live[g.index()], true) {
                work.extend(edges[g.index()].iter().copied().filter(|h| !live[h.index()]));
            }
        }
        // A function with a body that autochop will not let go is kept.
        for &g in &m.global_order {
            if live[g.index()] || asked[g.index()] {
                continue;
            }
            asked[g.index()] = true;
            if let GlobalKind::Function(f) = &m.global(g).kind
                && f.has_body
                && chop_index[g.index()] != usize::MAX
            {
                let _counted = chop.enter(chop_index[g.index()]);
                let name = m.global(g).name.clone().unwrap_or_default();
                if !epitome_ir::chop::allow(|| format!("delete @{name}, no longer used")) {
                    work.push(g);
                }
            }
        }
        if work.is_empty() {
            break;
        }
    }
    let mut deleted = Vec::new();
    for &g in &m.global_order {
        if !live[g.index()] && matches!(m.global(g).kind, GlobalKind::Function(_)) {
            let name = m.global(g).name.clone().unwrap_or_default();
            if !name.starts_with("llvm.") {
                deleted.push(name);
            }
        }
    }
    // A deleted function is out of the module's order, but its slot in
    // `globals` keeps what it was: the body is freed (the code generator
    // copies the module for each thread, and the dead ones were most of it).
    for &g in &m.global_order {
        if !live[g.index()]
            && let GlobalKind::Function(f) = &mut m.globals[g.index()].kind
        {
            f.has_body = false;
            f.locals = Vec::new();
            f.insts = Vec::new();
            f.blocks = Vec::new();
            f.layout = Vec::new();
        }
    }
    m.global_order.retain(|g| live[g.index()]);
    deleted
}
