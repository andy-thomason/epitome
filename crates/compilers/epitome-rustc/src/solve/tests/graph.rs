//! The search graph on abstract goal graphs, without the solver: a node is a
//! goal, `And`/`Or`/`Not` of its successors. Includes a seeded fuzz test
//! against a brute-force fixpoint oracle.

use crate::resolve::DefId;
use crate::solve::graph::MAX_ITERATIONS;
use crate::solve::*;
use crate::ty::{TyCtxt, TyKind};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Op {
    And,
    Or,
    /// Not monotone: the opposite of its only successor (for the iteration cap).
    Not,
}

#[derive(Clone, Debug)]
struct Node {
    op: Op,
    coind: bool,
    succ: Vec<usize>,
}

struct Fix {
    tcx: &'static TyCtxt<'static>,
    nodes: Vec<Node>,
    computes: Vec<u32>,
    /// `(depth, available_depth)` seen at each compute, by node.
    depths: Vec<Vec<(u32, u32)>>,
}

impl Fix {
    fn new(spec: &[(Op, bool, &[usize])]) -> Fix {
        let nodes: Vec<Node> = spec.iter().map(|&(op, coind, s)| Node { op, coind, succ: s.to_vec() }).collect();
        Fix::from_nodes(nodes)
    }
    fn from_nodes(nodes: Vec<Node>) -> Fix {
        let n = nodes.len();
        Fix { tcx: Box::leak(Box::new(TyCtxt::new(0))), nodes, computes: vec![0; n], depths: vec![Vec::new(); n] }
    }
    fn goal(&self, n: usize) -> CanonicalGoal {
        let t = self.tcx.mk(TyKind::Adt(DefId(n as u32 + 1), self.tcx.list(vec![])));
        CanonicalGoal { goal: Goal::trait_goal(EnvId(0), t, DefId(1000), self.tcx.list(vec![])), vars: vec![] }
    }
    fn node_of(&self, g: &CanonicalGoal) -> usize {
        let PredKind::Trait { self_ty, .. } = g.goal.pred else { panic!() };
        let TyKind::Adt(d, _) = self.tcx.kind(self_ty) else { panic!() };
        d.0 as usize - 1
    }
    fn run(&mut self, g: &mut SearchGraph, n: usize) -> Response {
        let goal = self.goal(n);
        let r = g.evaluate_goal(self, goal);
        assert_eq!(g.stack_len(), 0);
        r.resp
    }
}

fn of(b: bool) -> Response {
    if b { Response::yes() } else { Response::No }
}

impl Delegate for Fix {
    fn is_coinductive(&self, g: &CanonicalGoal) -> bool {
        self.nodes[self.node_of(g)].coind
    }
    fn compute(&mut self, graph: &mut SearchGraph, goal: CanonicalGoal) -> CanonicalResponse {
        let n = self.node_of(&goal);
        self.computes[n] += 1;
        self.depths[n].push(graph.current_depths().unwrap());
        let succ = self.nodes[n].succ.clone();
        let rs: Vec<Response> = succ.iter().map(|&c| {
            let g = self.goal(c);
            graph.evaluate_goal(self, g).resp
        }).collect();
        let resp = match self.nodes[n].op {
            Op::And => {
                if rs.iter().any(|r| r.is_no()) { Response::No }
                else if rs.iter().all(|r| r.is_yes()) { Response::yes() }
                else { Response::maybe(MaybeCause::Overflow) }
            }
            Op::Or => {
                if rs.iter().any(|r| r.is_yes()) { Response::yes() }
                else if rs.iter().all(|r| r.is_no()) { Response::No }
                else { Response::maybe(MaybeCause::Overflow) }
            }
            Op::Not => of(rs[0].is_no()),
        };
        CanonicalResponse::new(resp)
    }
}

use Op::*;
const OV: Response = Response::Ok(Solution { certainty: Certainty::Maybe(MaybeCause::Overflow), var_values: Vec::new(), nested: Vec::new() });

fn graph(policy: InductiveCycle) -> SearchGraph {
    SearchGraph::new(32).with_policy(policy)
}

#[test]
fn a_result_is_computed_once_and_then_cached() {
    let mut f = Fix::new(&[(And, false, &[1]), (And, false, &[])]);
    let mut g = graph(InductiveCycle::No);
    assert!(f.run(&mut g, 0).is_yes());
    assert!(f.run(&mut g, 0).is_yes());
    assert_eq!(f.computes, vec![1, 1]);
    assert_eq!(g.stats.global_hits, 1);
    assert!(g.in_global_cache(&f.goal(0)) && g.in_global_cache(&f.goal(1)));
    // A goal seen below is served too, at the top.
    assert!(f.run(&mut g, 1).is_yes());
    assert_eq!(f.computes, vec![1, 1]);
}

#[test]
fn a_coinductive_self_cycle_is_yes() {
    let mut f = Fix::new(&[(And, true, &[0])]);
    let mut g = graph(InductiveCycle::No);
    assert!(f.run(&mut g, 0).is_yes());
    assert_eq!(f.computes, vec![1]);
    assert_eq!(g.stats.cycles, 1);
}

#[test]
fn a_longer_coinductive_cycle_is_yes() {
    let mut f = Fix::new(&[(And, true, &[1]), (And, true, &[2]), (And, true, &[0])]);
    let mut g = graph(InductiveCycle::No);
    assert!(f.run(&mut g, 0).is_yes());
    assert!(f.run(&mut g, 1).is_yes());
    assert!(f.run(&mut g, 2).is_yes());
}

#[test]
fn an_inductive_cycle_is_no_or_overflow_by_policy_never_yes() {
    let spec: &[(Op, bool, &[usize])] = &[(And, false, &[1]), (And, false, &[0])];
    let mut f = Fix::new(spec);
    assert!(f.run(&mut graph(InductiveCycle::No), 0).is_no());
    let mut f = Fix::new(spec);
    assert_eq!(f.run(&mut graph(InductiveCycle::Overflow), 0), OV);
    // The default is the guide's: overflow.
    let mut f = Fix::new(spec);
    assert_eq!(f.run(&mut SearchGraph::new(8), 0), OV);
    // A self-cycle too.
    let mut f = Fix::new(&[(And, false, &[0])]);
    assert!(f.run(&mut graph(InductiveCycle::No), 0).is_no());
}

#[test]
fn an_inductive_cycle_does_not_need_iterating() {
    let mut f = Fix::new(&[(And, false, &[1]), (And, false, &[0])]);
    let mut g = graph(InductiveCycle::No);
    f.run(&mut g, 0);
    assert_eq!(f.computes, vec![1, 1]);
    assert_eq!(g.stats.iterations, 0);
}

#[test]
fn one_inductive_goal_makes_the_whole_cycle_inductive() {
    // 0 (coinductive) -> 1 (inductive) -> 0.
    let mut f = Fix::new(&[(And, true, &[1]), (And, false, &[0])]);
    assert!(f.run(&mut graph(InductiveCycle::No), 0).is_no());
    // But a coinductive cycle reached through an inductive goal stays coinductive:
    // 0 (inductive) -> 1 <-> 2 (coinductive).
    let mut f = Fix::new(&[(And, false, &[1]), (And, true, &[2]), (And, true, &[1])]);
    assert!(f.run(&mut graph(InductiveCycle::No), 0).is_yes());
}

#[test]
fn the_head_is_iterated_until_its_result_is_stable() {
    // 0 = 1 and no; 1 = 0. Provisional Yes gives No, then No gives No.
    let mut f = Fix::new(&[(And, true, &[1, 2]), (And, true, &[0]), (Or, true, &[])]);
    let mut g = graph(InductiveCycle::No);
    assert!(f.run(&mut g, 0).is_no());
    assert_eq!(f.computes[0], 2);
    assert_eq!(g.stats.iterations, 1);
}

#[test]
fn a_stable_provisional_result_is_not_recomputed() {
    let mut f = Fix::new(&[(And, true, &[1]), (And, true, &[0])]);
    let mut g = graph(InductiveCycle::No);
    assert!(f.run(&mut g, 0).is_yes());
    assert_eq!(f.computes, vec![1, 1]);
    assert_eq!(g.stats.iterations, 0);
}

#[test]
fn only_the_cycle_root_is_cached_globally() {
    let mut f = Fix::new(&[(And, true, &[1]), (And, true, &[0])]);
    let mut g = graph(InductiveCycle::No);
    f.run(&mut g, 0);
    assert!(g.in_global_cache(&f.goal(0)));
    assert!(!g.in_global_cache(&f.goal(1)), "a participant is not cached globally");
    // Its provisional entry went when the head was popped.
    assert_eq!(g.provisional_len(), 0);
    // So asking for it does compute it, as a root of its own (and 0, whose entry
    // lists 1 as a participant, cannot be reused below it).
    f.run(&mut g, 1);
    assert_eq!(f.computes, vec![2, 2]);
    assert!(g.in_global_cache(&f.goal(1)));
}

#[test]
fn a_participant_is_cached_while_its_head_is_on_the_stack() {
    // 0 = 1 and 2; 1 = 0; 2 = 1. Node 1 is a participant of head 0; node 2 reuses it.
    let mut f = Fix::new(&[(And, true, &[1, 2]), (And, true, &[0]), (And, true, &[1])]);
    let mut g = graph(InductiveCycle::No);
    assert!(f.run(&mut g, 0).is_yes());
    assert_eq!(f.computes, vec![1, 1, 1]);
    assert_eq!(g.stats.provisional_hits, 1);
    // 2 depends on head 0 too: not global either.
    assert!(!g.in_global_cache(&f.goal(2)) && !g.in_global_cache(&f.goal(1)));
}

#[test]
fn provisional_entries_are_dropped_when_the_head_iterates() {
    // As above, with 0 also needing a No: 0 iterates; 1 and 2 must be recomputed with the new provisional.
    let mut f = Fix::new(&[(And, true, &[1, 2, 3]), (And, true, &[0]), (And, true, &[1]), (Or, true, &[])]);
    let mut g = graph(InductiveCycle::No);
    assert!(f.run(&mut g, 0).is_no());
    assert_eq!(f.computes[0], 2);
    assert_eq!(f.computes[1], 2, "recomputed in the second iteration");
    assert_eq!(f.computes[2], 2);
}

#[test]
fn a_root_entry_is_not_used_while_one_of_its_participants_is_on_the_stack() {
    // 0 <-> 1 (coinductive), 2 -> 1.
    let mut f = Fix::new(&[(And, true, &[1]), (And, true, &[0]), (And, true, &[1])]);
    let mut g = graph(InductiveCycle::No);
    f.run(&mut g, 0);
    assert_eq!(f.computes, vec![1, 1, 0]);
    // 2 -> 1 -> 0: 0's global entry has participant 1, which is on the stack, so it is recomputed.
    assert!(f.run(&mut g, 2).is_yes());
    assert_eq!(f.computes[0], 2);
    // With nothing on the stack it is used.
    let h = g.stats.global_hits;
    f.run(&mut g, 0);
    assert_eq!(g.stats.global_hits, h + 1);
}

#[test]
fn depth_is_tracked_per_entry() {
    let mut f = Fix::new(&[(And, false, &[1]), (And, false, &[2]), (And, false, &[])]);
    let mut g = SearchGraph::new(10);
    f.run(&mut g, 0);
    assert_eq!(f.depths[0], vec![(0, 10)]);
    assert_eq!(f.depths[1], vec![(1, 9)]);
    assert_eq!(f.depths[2], vec![(2, 8)]);
}

/// A chain `0 -> 1 -> ... -> n`, the last a leaf (`Yes`).
fn chain(n: usize) -> Fix {
    let spec: Vec<Node> = (0..=n).map(|i| Node { op: And, coind: false, succ: if i < n { vec![i + 1] } else { vec![] } }).collect();
    Fix::from_nodes(spec)
}

#[test]
fn too_deep_is_overflow_not_an_abort() {
    let mut f = chain(5);
    let mut g = SearchGraph::new(4);
    assert_eq!(f.run(&mut g, 0), OV);
    // It did not get to node 4.
    assert_eq!(f.computes, vec![1, 1, 1, 1, 0, 0]);
    assert_eq!(g.stats.overflows, 1);
    // Within the limit the same chain is proven.
    let mut f = chain(5);
    assert!(f.run(&mut SearchGraph::new(6), 0).is_yes());
}

#[test]
fn an_overflow_result_is_not_reused_at_a_shallower_depth() {
    let mut f = chain(5);
    let mut g = SearchGraph::new(4);
    assert_eq!(f.run(&mut g, 0), OV);
    // Node 3 was evaluated with 1 level available and overflowed. At the top it has 4: recomputed, proven.
    assert!(f.run(&mut g, 3).is_yes());
    assert_eq!(f.computes[3], 2);
}

#[test]
fn an_overflow_result_is_reused_at_the_same_depth() {
    let mut f = chain(5);
    let mut g = SearchGraph::new(4);
    assert_eq!(f.run(&mut g, 0), OV);
    assert_eq!(f.run(&mut g, 0), OV);
    assert_eq!(f.computes[0], 1);
    assert_eq!(g.stats.global_hits, 1);
}

#[test]
fn a_result_is_reused_only_when_it_fits_the_available_depth() {
    // Node 4 proven at the top: it reached 1 level (node 5). Used where it has 2 levels, not where it has 1.
    let mut f = chain(5);
    let mut g = SearchGraph::new(6);
    assert!(f.run(&mut g, 4).is_yes());
    assert!(f.run(&mut g, 0).is_yes()); // node 4 is then at available 2 > 1: a hit
    assert_eq!(f.computes[4], 1);
    let mut f = chain(5);
    let mut g = SearchGraph::new(5);
    assert!(f.run(&mut g, 4).is_yes());
    // Node 4 is at available 1 below node 0: the entry (reached 1) does not fit: recomputed, and node 5 overflows.
    assert_eq!(f.run(&mut g, 0), OV);
    assert_eq!(f.computes[4], 2);
}

#[test]
fn a_non_monotone_cycle_gives_up_with_overflow() {
    let mut f = Fix::new(&[(Not, true, &[0])]);
    let mut g = graph(InductiveCycle::No);
    assert_eq!(f.run(&mut g, 0), OV);
    assert!(f.computes[0] <= MAX_ITERATIONS);
    assert_eq!(g.stats.iterations, MAX_ITERATIONS);
}

#[test]
fn a_cycle_below_an_overflow_keeps_the_overflow() {
    // 0 (coinductive) -> 1 -> 2 -> 3 -> 0 with max depth 3: overflow before the cycle closes.
    let mut f = Fix::new(&[(And, true, &[1]), (And, true, &[2]), (And, true, &[3]), (And, true, &[0])]);
    let mut g = SearchGraph::new(3);
    assert_eq!(f.run(&mut g, 0), OV);
}

#[test]
fn nested_heads_both_settle() {
    // 0 -> 1 -> 2 -> {1, 0}: an inner cycle (1,2) and the outer (0,1,2), all coinductive.
    let mut f = Fix::new(&[(And, true, &[1]), (And, true, &[2]), (And, true, &[1, 0])]);
    let mut g = graph(InductiveCycle::No);
    assert!(f.run(&mut g, 0).is_yes());
    assert_eq!(g.stack_len(), 0);
    assert_eq!(g.provisional_len(), 0);
}

// ---- fuzz against a brute-force oracle ----

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) as u32
    }
    fn below(&mut self, n: u32) -> u32 {
        self.next() % n
    }
}

/// The fixpoint of the nodes' equations from `start` (all `false`: least; all `true`: greatest).
fn oracle(nodes: &[Node], start: bool) -> Vec<bool> {
    let mut v = vec![start; nodes.len()];
    loop {
        let w: Vec<bool> = nodes
            .iter()
            .map(|n| match n.op {
                And => n.succ.iter().all(|&c| v[c]),
                Or => n.succ.iter().any(|&c| v[c]),
                Not => unreachable!(),
            })
            .collect();
        if w == v {
            return v;
        }
        v = w;
    }
}

fn random_nodes(r: &mut Lcg, coind: impl Fn(&mut Lcg) -> bool) -> Vec<Node> {
    let n = 2 + r.below(7) as usize;
    (0..n)
        .map(|_| {
            let k = r.below(4) as usize;
            Node { op: if r.below(2) == 0 { And } else { Or }, coind: coind(r), succ: (0..k).map(|_| r.below(n as u32) as usize).collect() }
        })
        .collect()
}

fn fuzz(seed: u64, mode: u32) {
    let mut r = Lcg(seed);
    for case in 0..1500 {
        let nodes = random_nodes(&mut r, |r| match mode {
            0 => false,
            1 => true,
            _ => r.below(2) == 0,
        });
        let (lfp, gfp) = (oracle(&nodes, false), oracle(&nodes, true));
        let mut f = Fix::from_nodes(nodes.clone());
        let mut g = SearchGraph::new(64).with_policy(InductiveCycle::No);
        // All queries, in a random order, in one graph (the cache persists).
        let mut order: Vec<usize> = (0..nodes.len()).collect();
        for i in (1..order.len()).rev() {
            order.swap(i, r.below(i as u32 + 1) as usize);
        }
        for q in order {
            let got = f.run(&mut g, q);
            assert!(got.is_yes() || got.is_no(), "no overflow expected");
            let got = got.is_yes();
            let ctx = format!("seed {seed} mode {mode} case {case} node {q}: {nodes:?}");
            match mode {
                0 => assert_eq!(got, lfp[q], "{ctx}"),
                1 => assert_eq!(got, gfp[q], "{ctx}"),
                _ => assert!(lfp[q] <= got && got <= gfp[q], "{ctx}"),
            }
        }
    }
}

#[test]
fn fuzz_inductive_graphs_give_the_least_fixpoint() {
    fuzz(1, 0);
    fuzz(2, 0);
}

#[test]
fn fuzz_coinductive_graphs_give_the_greatest_fixpoint() {
    fuzz(3, 1);
    fuzz(4, 1);
}

#[test]
fn fuzz_mixed_graphs_stay_between_the_two_fixpoints() {
    fuzz(5, 2);
    fuzz(6, 2);
}

#[test]
fn fuzz_with_a_small_depth_only_ever_overflows_never_lies() {
    // With a small limit an answer is a true one or an overflow: a `Yes` is in the least fixpoint
    // (for inductive graphs), a `No` is not.
    let mut r = Lcg(7);
    for case in 0..1500 {
        let nodes = random_nodes(&mut r, |_| false);
        let lfp = oracle(&nodes, false);
        let mut f = Fix::from_nodes(nodes.clone());
        let mut g = SearchGraph::new(3).with_policy(InductiveCycle::No);
        for q in 0..nodes.len() {
            let got = f.run(&mut g, q);
            if got.is_yes() {
                assert!(lfp[q], "case {case} node {q}: {nodes:?}");
            }
            if got.is_no() {
                assert!(!lfp[q], "case {case} node {q}: {nodes:?}");
            }
        }
    }
}
