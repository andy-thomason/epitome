//! The instructions that use each local, in two arrays: every local's users
//! one after another, and where each local's run of them begins.

use epitome_ir::module::{Function, InstId, LocalId, Value};

pub(crate) struct Users {
    starts: Vec<u32>,
    list: Vec<InstId>,
}

impl Users {
    /// The users, in program order and once per use, of the locals `wanted`,
    /// among the instructions not in `skip` (indexed by instruction, and
    /// short or empty where nothing is).
    pub fn new(f: &Function, skip: &[bool], wanted: impl Fn(LocalId) -> bool) -> Users {
        let mut uses: Vec<(LocalId, InstId)> = Vec::new();
        // Each local's count, two places on: the fill below moves each
        // start along to the next.
        let mut starts = vec![0u32; f.locals.len() + 2];
        for i in f.insts_in_order() {
            if skip.get(i.index()) == Some(&true) {
                continue;
            }
            f.insts[i.index()].op.for_each_value(|v| {
                if let Value::Local(l) = v
                    && wanted(*l)
                {
                    uses.push((*l, i));
                    starts[l.index() + 2] += 1;
                }
            });
        }
        for k in 2..starts.len() {
            starts[k] += starts[k - 1];
        }
        let mut list = vec![InstId(0); uses.len()];
        for (l, i) in uses {
            let at = &mut starts[l.index() + 1];
            list[*at as usize] = i;
            *at += 1;
        }
        Users { starts, list }
    }

    pub fn of(&self, l: LocalId) -> &[InstId] {
        match self.starts.get(l.index()..l.index() + 2) {
            Some(&[from, to]) => &self.list[from as usize..to as usize],
            _ => &[],
        }
    }
}
