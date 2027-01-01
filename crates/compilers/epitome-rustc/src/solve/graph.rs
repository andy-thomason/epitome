//! The search graph (design 4.5 / 11.3; the guide's caching and coinduction
//! pages). (Not used by the checker yet.)
//!
//! A stack of the canonical goals being evaluated, a global cache and a
//! provisional cache, behind one entry point, `SearchGraph::evaluate_goal`.
//! What a goal *means* is left to a `Delegate`, so the graph is tested (and
//! fuzzed) without the solver.
//!
//! * **Depth.** A goal may nest `max_depth` levels; below that the answer
//!   is `Maybe(Overflow)` (no abort). A cache entry records how deep its
//!   evaluation went (`reached_depth`): one that did not overflow serves a
//!   goal with more `available_depth` than that; one that did serves only
//!   the exact `available_depth` it was made with.
//! * **Cycles.** A goal equal to one on the stack is a cycle to that
//!   *head*. The answer is provisional: for a coinductive cycle (every goal
//!   on the path coinductive) `Yes` at first, and the head is evaluated
//!   again with its own last result in its place until that result no
//!   longer changes; an inductive cycle answers with a fixed `policy`
//!   result (`No` or `Maybe(Overflow)`), which needs no iteration.
//! * **Caching.** Only cycle *roots* (goals depending on no head below
//!   them) go to the global cache, with the goals that took part in a
//!   cycle inside them; such an entry is not used while one of those is on
//!   the stack. Goals that depend on a head still on the stack (the
//!   *participants*) go to a provisional cache, dropped when that head is
//!   popped or iterates.

use super::canon::{CanonicalGoal, CanonicalResponse};
use super::response::{MaybeCause, Response};
use crate::hash::FastMap;

/// What the graph needs from the solver.
pub trait Delegate {
    /// Whether a cycle through `goal` may be proven coinductively.
    fn is_coinductive(&self, goal: &CanonicalGoal) -> bool;
    /// Evaluates `goal` for real; nested goals go through `graph`.
    fn compute(&mut self, graph: &mut SearchGraph, goal: CanonicalGoal) -> CanonicalResponse;
}

/// What an inductive cycle answers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InductiveCycle {
    No,
    Overflow,
}

/// How often a head is recomputed before giving up (`Maybe(Overflow)`).
pub const MAX_ITERATIONS: u32 = 32;

#[derive(Clone, Debug)]
struct StackEntry {
    goal: CanonicalGoal,
    depth: u32,
    available_depth: u32,
    provisional_result: Option<CanonicalResponse>,
    /// Stack indices of the heads this entry's result depends on (never its own).
    heads: Vec<usize>,
    /// Goals that took part in a cycle below this entry.
    participants: Vec<CanonicalGoal>,
    /// A cycle used this entry's provisional result in this iteration.
    head_used: bool,
    coinductive: bool,
    encountered_overflow: bool,
    /// How many levels below this entry were used.
    reached_depth: u32,
}

#[derive(Clone, Debug)]
struct CacheEntry {
    resp: CanonicalResponse,
    reached_depth: u32,
    encountered_overflow: bool,
    available_depth: u32,
    participants: Vec<CanonicalGoal>,
}

#[derive(Clone, Debug)]
struct ProvEntry {
    resp: CanonicalResponse,
    heads: Vec<usize>,
    reached_depth: u32,
    encountered_overflow: bool,
    available_depth: u32,
}

/// Counters, for tests.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Stats {
    pub global_hits: u32,
    pub provisional_hits: u32,
    pub cycles: u32,
    pub overflows: u32,
    pub iterations: u32,
}

pub struct SearchGraph {
    stack: Vec<StackEntry>,
    global: FastMap<CanonicalGoal, CacheEntry>,
    provisional: Vec<(CanonicalGoal, ProvEntry)>,
    max_depth: u32,
    policy: InductiveCycle,
    pub stats: Stats,
}

impl Default for SearchGraph {
    fn default() -> Self {
        SearchGraph::new(crate::solve::eval::MAX_DEPTH)
    }
}

fn overflow() -> CanonicalResponse {
    CanonicalResponse::new(Response::maybe(MaybeCause::Overflow))
}

/// Whether a result made with `at` available levels, and `reached` used, serves `available`.
fn depth_fits(reached: u32, overflowed: bool, at: u32, available: u32) -> bool {
    if overflowed { available == at } else { available > reached }
}

impl SearchGraph {
    /// A graph allowing `max_depth` nested goals; inductive cycles overflow
    /// (as the guide says).
    pub fn new(max_depth: u32) -> SearchGraph {
        SearchGraph { stack: Vec::new(), global: FastMap::default(), provisional: Vec::new(), max_depth, policy: InductiveCycle::Overflow, stats: Stats::default() }
    }

    pub fn with_policy(mut self, p: InductiveCycle) -> SearchGraph {
        self.policy = p;
        self
    }

    pub fn max_depth(&self) -> u32 {
        self.max_depth
    }
    pub fn stack_len(&self) -> usize {
        self.stack.len()
    }
    pub fn global_len(&self) -> usize {
        self.global.len()
    }
    pub fn provisional_len(&self) -> usize {
        self.provisional.len()
    }
    pub fn in_global_cache(&self, g: &CanonicalGoal) -> bool {
        self.global.contains_key(g)
    }
    pub fn in_provisional_cache(&self, g: &CanonicalGoal) -> bool {
        self.provisional.iter().any(|(k, _)| k == g)
    }
    pub fn on_stack(&self, g: &CanonicalGoal) -> bool {
        self.stack.iter().any(|e| &e.goal == g)
    }
    /// The depth and available depth of the innermost goal.
    pub fn current_depths(&self) -> Option<(u32, u32)> {
        self.stack.last().map(|e| (e.depth, e.available_depth))
    }
    pub fn clear_cache(&mut self) {
        self.global.clear();
        self.provisional.clear();
    }

    /// The answer for `goal`: from a cache, as a cycle, as overflow, or
    /// computed by `d`.
    pub fn evaluate_goal<D: Delegate>(&mut self, d: &mut D, goal: CanonicalGoal) -> CanonicalResponse {
        if let Some(i) = self.stack.iter().position(|e| e.goal == goal) {
            return self.on_cycle(i);
        }
        let depth = self.stack.len() as u32;
        let available = self.max_depth.saturating_sub(depth);
        if available == 0 {
            self.stats.overflows += 1;
            if let Some(t) = self.stack.last_mut() {
                t.encountered_overflow = true;
                t.reached_depth = t.reached_depth.max(1);
            }
            return overflow();
        }
        if let Some(r) = self.lookup(&goal, available) {
            return r;
        }
        let coinductive = d.is_coinductive(&goal);
        self.stack.push(StackEntry {
            goal: goal.clone(),
            depth,
            available_depth: available,
            provisional_result: None,
            heads: Vec::new(),
            participants: Vec::new(),
            head_used: false,
            coinductive,
            encountered_overflow: false,
            reached_depth: 0,
        });
        let idx = depth as usize;
        let mut iterations = 0;
        let result = loop {
            self.stack[idx].head_used = false;
            let r = d.compute(self, goal.clone());
            debug_assert_eq!(self.stack.len(), idx + 1, "compute left the stack unbalanced");
            let e = &mut self.stack[idx];
            if e.head_used && e.provisional_result.as_ref() != Some(&r) {
                iterations += 1;
                self.stats.iterations += 1;
                if iterations >= MAX_ITERATIONS {
                    e.encountered_overflow = true;
                    break overflow();
                }
                e.provisional_result = Some(r);
                self.provisional.retain(|(_, p)| !p.heads.contains(&idx));
                continue;
            }
            break r;
        };
        self.finish(idx, result)
    }

    fn finish(&mut self, idx: usize, resp: CanonicalResponse) -> CanonicalResponse {
        let e = self.stack.pop().unwrap();
        self.provisional.retain(|(_, p)| p.heads.iter().all(|&h| h < idx));
        if let Some(p) = self.stack.last_mut() {
            let pidx = p.depth as usize;
            p.reached_depth = p.reached_depth.max(e.reached_depth + 1);
            p.encountered_overflow |= e.encountered_overflow;
            for &h in &e.heads {
                if h != pidx && !p.heads.contains(&h) {
                    p.heads.push(h);
                }
            }
            for g in &e.participants {
                if !p.participants.contains(g) {
                    p.participants.push(g.clone());
                }
            }
            if !e.heads.is_empty() && !p.participants.contains(&e.goal) {
                p.participants.push(e.goal.clone());
            }
        }
        if e.heads.is_empty() {
            self.global.insert(
                e.goal,
                CacheEntry { resp: resp.clone(), reached_depth: e.reached_depth, encountered_overflow: e.encountered_overflow, available_depth: e.available_depth, participants: e.participants },
            );
        } else {
            self.provisional.retain(|(k, _)| k != &e.goal);
            self.provisional.push((
                e.goal,
                ProvEntry { resp: resp.clone(), heads: e.heads, reached_depth: e.reached_depth, encountered_overflow: e.encountered_overflow, available_depth: e.available_depth },
            ));
        }
        resp
    }

    fn on_cycle(&mut self, i: usize) -> CanonicalResponse {
        self.stats.cycles += 1;
        let top = self.stack.len() - 1;
        let coinductive = self.stack[i..].iter().all(|e| e.coinductive);
        let head_goal = self.stack[i].goal.clone();
        let t = &mut self.stack[top];
        if i < top && !t.heads.contains(&i) {
            t.heads.push(i);
        }
        if !t.participants.contains(&head_goal) {
            t.participants.push(head_goal);
        }
        if coinductive {
            let e = &mut self.stack[i];
            e.head_used = true;
            e.provisional_result.get_or_insert_with(|| CanonicalResponse::new(Response::yes())).clone()
        } else {
            match self.policy {
                InductiveCycle::No => CanonicalResponse::new(Response::No),
                InductiveCycle::Overflow => overflow(),
            }
        }
    }

    fn lookup(&mut self, goal: &CanonicalGoal, available: u32) -> Option<CanonicalResponse> {
        if let Some(pos) = self.provisional.iter().position(|(k, p)| k == goal && depth_fits(p.reached_depth, p.encountered_overflow, p.available_depth, available)) {
            let (_, p) = self.provisional[pos].clone();
            self.stats.provisional_hits += 1;
            let t = self.stack.last_mut()?;
            let tidx = t.depth as usize;
            t.reached_depth = t.reached_depth.max(p.reached_depth + 1);
            t.encountered_overflow |= p.encountered_overflow;
            for &h in &p.heads {
                if h != tidx && !t.heads.contains(&h) {
                    t.heads.push(h);
                }
            }
            if !t.participants.contains(goal) {
                t.participants.push(goal.clone());
            }
            return Some(p.resp);
        }
        let e = self.global.get(goal)?;
        if !depth_fits(e.reached_depth, e.encountered_overflow, e.available_depth, available) {
            return None;
        }
        if e.participants.iter().any(|g| self.stack.iter().any(|s| &s.goal == g)) {
            return None;
        }
        let e = e.clone();
        self.stats.global_hits += 1;
        if let Some(t) = self.stack.last_mut() {
            t.reached_depth = t.reached_depth.max(e.reached_depth + 1);
            t.encountered_overflow |= e.encountered_overflow;
            for g in &e.participants {
                if !t.participants.contains(g) {
                    t.participants.push(g.clone());
                }
            }
        }
        Some(e.resp)
    }
}
