//! A region solver, in shadow mode (docs/borrowck-region-solver.md, step 0).
//!
//! `Problem` is a set of region variables (the first `nu` are universal),
//! outlives edges and liveness points; `solve` condenses the edges into
//! strongly connected components and propagates point sets (and which
//! universal regions' ends a region must cover) to a fixpoint. `shadow`
//! builds a `Problem` from a body and compares what it would report with
//! what the checker reports; it never changes the checker's results.

pub mod shadow;

/// A set of small integers, as bits.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct BitSet {
    w: Vec<u64>,
    n: usize,
}

impl BitSet {
    pub fn new(n: usize) -> BitSet {
        BitSet { w: vec![0; n.div_ceil(64)], n }
    }

    pub fn len(&self) -> usize {
        self.n
    }

    pub fn is_empty(&self) -> bool {
        self.w.iter().all(|&x| x == 0)
    }

    /// Adds `i`; whether it was new.
    pub fn insert(&mut self, i: usize) -> bool {
        debug_assert!(i < self.n);
        let (w, b) = (i / 64, 1u64 << (i % 64));
        let new = self.w[w] & b == 0;
        self.w[w] |= b;
        new
    }

    pub fn contains(&self, i: usize) -> bool {
        i < self.n && self.w[i / 64] & (1 << (i % 64)) != 0
    }

    pub fn insert_all(&mut self) {
        for x in self.w.iter_mut() {
            *x = !0;
        }
        if self.n % 64 != 0
            && let Some(l) = self.w.last_mut()
        {
            *l = (1u64 << (self.n % 64)) - 1;
        }
    }

    /// Adds all of `o`; whether anything was new.
    pub fn union(&mut self, o: &BitSet) -> bool {
        let mut ch = false;
        for (a, b) in self.w.iter_mut().zip(&o.w) {
            let n = *a | *b;
            ch |= n != *a;
            *a = n;
        }
        ch
    }

    pub fn count(&self) -> usize {
        self.w.iter().map(|x| x.count_ones() as usize).sum()
    }

    pub fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        self.w.iter().enumerate().flat_map(|(i, &x)| {
            let mut x = x;
            std::iter::from_fn(move || {
                if x == 0 {
                    return None;
                }
                let b = x.trailing_zeros() as usize;
                x &= x - 1;
                Some(i * 64 + b)
            })
        })
    }
}

/// The relation between a fn's universal regions: `outlives(a, b)` is `a: b`.
#[derive(Clone, Debug)]
pub struct Universals {
    n: usize,
    bits: Vec<u64>,
}

impl Universals {
    /// `n` regions, each outliving itself; region 0 is `'static`, which outlives all.
    pub fn new(n: usize) -> Universals {
        let mut u = Universals { n, bits: vec![0; (n * n).div_ceil(64)] };
        for a in 0..n {
            u.add(a, a);
            u.add(0, a);
        }
        u
    }

    pub fn add(&mut self, a: usize, b: usize) {
        let i = a * self.n + b;
        self.bits[i / 64] |= 1 << (i % 64);
    }

    pub fn outlives(&self, a: usize, b: usize) -> bool {
        let i = a * self.n + b;
        self.bits[i / 64] & (1 << (i % 64)) != 0
    }

    /// The transitive closure (Warshall).
    pub fn close(&mut self) {
        for k in 0..self.n {
            for a in 0..self.n {
                if self.outlives(a, k) {
                    for b in 0..self.n {
                        if self.outlives(k, b) {
                            self.add(a, b);
                        }
                    }
                }
            }
        }
    }
}

/// The constraints of one body.
#[derive(Default, Debug)]
pub struct Problem {
    /// Universal regions are variables `0..nu`.
    pub nu: usize,
    pub nv: usize,
    pub np: usize,
    /// `(a, b, witness)`: `a: b`, `witness` a node to name in an error (0: none).
    pub edges: Vec<(u32, u32, u32)>,
    /// `(vid, point)`: the point is in the region.
    pub live: Vec<(u32, u32)>,
}

/// The values of the variables: for each, its points, and the universal
/// regions whose end it must cover.
pub struct Solution {
    comp: Vec<u32>,
    points: Vec<BitSet>,
    ends: Vec<BitSet>,
}

impl Solution {
    pub fn points(&self, v: usize) -> &BitSet {
        &self.points[self.comp[v] as usize]
    }

    pub fn ends(&self, v: usize) -> &BitSet {
        &self.ends[self.comp[v] as usize]
    }

    pub fn same_component(&self, a: usize, b: usize) -> bool {
        self.comp[a] == self.comp[b]
    }

    pub fn components(&self) -> usize {
        self.points.len()
    }
}

/// `edges` is `a: b`, so the value of `b` is inside the value of `a`.
pub fn solve(p: &Problem) -> Solution {
    let nv = p.nv;
    // CSR of the successors (`b`s) of each `a`.
    let mut start = vec![0u32; nv + 1];
    for e in &p.edges {
        start[e.0 as usize + 1] += 1;
    }
    for i in 0..nv {
        start[i + 1] += start[i];
    }
    let mut fill = start.clone();
    let mut adj = vec![0u32; p.edges.len()];
    for e in &p.edges {
        adj[fill[e.0 as usize] as usize] = e.1;
        fill[e.0 as usize] += 1;
    }
    // Tarjan, iterative. Components come out sinks first.
    const NONE: u32 = u32::MAX;
    let mut index = vec![NONE; nv];
    let mut low = vec![0u32; nv];
    let mut on = vec![false; nv];
    let mut comp = vec![NONE; nv];
    let mut stack: Vec<u32> = Vec::new();
    let mut members: Vec<Vec<u32>> = Vec::new();
    let mut next = 0u32;
    let mut call: Vec<(u32, u32)> = Vec::new();
    for root in 0..nv as u32 {
        if index[root as usize] != NONE {
            continue;
        }
        call.push((root, start[root as usize]));
        index[root as usize] = next;
        low[root as usize] = next;
        next += 1;
        stack.push(root);
        on[root as usize] = true;
        while let Some(&mut (v, ref mut k)) = call.last_mut() {
            if *k < start[v as usize + 1] {
                let w = adj[*k as usize];
                *k += 1;
                if index[w as usize] == NONE {
                    index[w as usize] = next;
                    low[w as usize] = next;
                    next += 1;
                    stack.push(w);
                    on[w as usize] = true;
                    call.push((w, start[w as usize]));
                } else if on[w as usize] {
                    low[v as usize] = low[v as usize].min(index[w as usize]);
                }
            } else {
                call.pop();
                if let Some(&(u, _)) = call.last() {
                    low[u as usize] = low[u as usize].min(low[v as usize]);
                }
                if low[v as usize] == index[v as usize] {
                    let id = members.len() as u32;
                    let mut m = Vec::new();
                    loop {
                        let w = stack.pop().unwrap();
                        on[w as usize] = false;
                        comp[w as usize] = id;
                        m.push(w);
                        if w == v {
                            break;
                        }
                    }
                    members.push(m);
                }
            }
        }
    }
    let nc = members.len();
    let mut points: Vec<BitSet> = (0..nc).map(|_| BitSet::new(p.np)).collect();
    let mut ends: Vec<BitSet> = (0..nc).map(|_| BitSet::new(p.nu)).collect();
    for &(v, pt) in &p.live {
        points[comp[v as usize] as usize].insert(pt as usize);
    }
    for u in 0..p.nu {
        let c = comp[u] as usize;
        ends[c].insert(u);
        points[c].insert_all();
    }
    for c in 0..nc {
        for &v in &members[c] {
            for k in start[v as usize]..start[v as usize + 1] {
                let d = comp[adj[k as usize] as usize] as usize;
                if d == c {
                    continue;
                }
                // (A sink comes out first: `d < c`.)
                debug_assert!(d < c);
                let (lo, hi) = points.split_at_mut(c);
                hi[0].union(&lo[d]);
                let (lo, hi) = ends.split_at_mut(c);
                hi[0].union(&lo[d]);
            }
        }
    }
    Solution { comp, points, ends }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitset_basics() {
        let mut a = BitSet::new(130);
        assert!(a.insert(0) && a.insert(64) && a.insert(129));
        assert!(!a.insert(64));
        assert!(a.contains(129) && !a.contains(5) && !a.contains(500));
        assert_eq!(a.iter().collect::<Vec<_>>(), vec![0, 64, 129]);
        let mut b = BitSet::new(130);
        b.insert(5);
        assert!(a.union(&b));
        assert!(!a.union(&b));
        assert_eq!(a.count(), 4);
        let mut c = BitSet::new(70);
        c.insert_all();
        assert_eq!(c.count(), 70);
        assert!(BitSet::new(3).is_empty());
    }

    #[test]
    fn universals_close() {
        let mut u = Universals::new(4);
        u.add(1, 2);
        u.add(2, 3);
        assert!(!u.outlives(1, 3));
        u.close();
        assert!(u.outlives(1, 3) && u.outlives(0, 3) && !u.outlives(3, 1));
    }

    fn problem(nu: usize, nv: usize, np: usize, edges: &[(u32, u32)], live: &[(u32, u32)]) -> Problem {
        Problem { nu, nv, np, edges: edges.iter().map(|&(a, b)| (a, b, 0)).collect(), live: live.to_vec() }
    }

    #[test]
    fn chain_propagates_to_outliver() {
        // 2: 3: 4; 4 is live at point 1, 3 at point 2.
        let s = solve(&problem(0, 5, 4, &[(2, 3), (3, 4)], &[(4, 1), (3, 2)]));
        assert_eq!(s.points(4).iter().collect::<Vec<_>>(), vec![1]);
        assert_eq!(s.points(3).iter().collect::<Vec<_>>(), vec![1, 2]);
        assert_eq!(s.points(2).iter().collect::<Vec<_>>(), vec![1, 2]);
        assert!(s.points(0).is_empty());
    }

    #[test]
    fn cycle_is_one_component() {
        let s = solve(&problem(0, 4, 3, &[(0, 1), (1, 2), (2, 0), (3, 0)], &[(2, 2), (1, 0)]));
        assert!(s.same_component(0, 1) && s.same_component(1, 2) && !s.same_component(0, 3));
        assert_eq!(s.points(0).iter().collect::<Vec<_>>(), vec![0, 2]);
        assert_eq!(s.points(3).iter().collect::<Vec<_>>(), vec![0, 2]);
        assert_eq!(s.components(), 2);
    }

    #[test]
    fn universal_ends_flow_to_outliver_and_hold_all_points() {
        // Universals 0 ('static) and 1; variable 2 outlives 1; 3 is outlived by 2.
        let s = solve(&problem(2, 4, 3, &[(2, 1), (3, 2)], &[]));
        assert!(s.ends(2).contains(1) && !s.ends(2).contains(0));
        assert!(s.ends(1).contains(1));
        assert_eq!(s.points(2).count(), 3);
        // 3 outlives 2, which outlives 1: 3 covers the end of 1 too.
        assert!(s.ends(3).contains(1));
    }

    #[test]
    fn deep_chain_does_not_recurse() {
        let n = 200_000u32;
        let edges: Vec<(u32, u32)> = (0..n - 1).map(|i| (i, i + 1)).collect();
        let s = solve(&problem(0, n as usize, 2, &edges, &[(n - 1, 1)]));
        assert!(s.points(0).contains(1));
    }
}
