//! A machine code analyser: how many cycles an iteration of a loop takes,
//! by simulating a CPU's dispatch, execution ports and retirement.
//!
//! Instructions are those the description's disassembler reads. What each
//! reads and writes is in `models/x86_64.yaml`, a CPU's timings in a file
//! such as `models/znver5.yaml`. Not modelled: instruction fetch and decode,
//! caches (every load hits L1), and dependences through memory.

use std::collections::HashMap;

use crate::mir;
use crate::target::{Kind, Target};

pub const ACCESS: &str = include_str!("../models/x86_64.yaml");
pub const ZNVER5: &str = include_str!("../models/znver5.yaml");

// ---------------------------------------------------------------------------
// The part of YAML the models use: maps and lists by indentation, `[a, b]`
// (which may run over lines), scalars and comments.

#[derive(Debug)]
enum Yaml {
    Str(String),
    List(Vec<Yaml>),
    Map(Vec<(String, Yaml)>),
}

impl Yaml {
    fn get(&self, key: &str) -> Option<&Yaml> {
        match self {
            Yaml::Map(m) => m.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    fn need(&self, key: &str) -> Result<&Yaml, String> {
        self.get(key).ok_or_else(|| format!("model: no `{key}`"))
    }

    fn str(&self) -> Result<&str, String> {
        match self {
            Yaml::Str(s) => Ok(s),
            other => Err(format!("model: expected a value, not {other:?}")),
        }
    }

    fn num(&self) -> Result<u32, String> {
        let s = self.str()?;
        s.parse().map_err(|_| format!("model: `{s}` is not a number"))
    }

    fn list(&self) -> Result<&[Yaml], String> {
        match self {
            Yaml::List(l) => Ok(l),
            other => Err(format!("model: expected a list, not {other:?}")),
        }
    }
}

fn brackets(s: &str) -> i32 {
    s.chars().map(|c| i32::from(c == '[') - i32::from(c == ']')).sum()
}

/// `[a, [b, c]]` or a scalar.
fn flow(s: &str) -> Result<Yaml, String> {
    let s = s.trim();
    let Some(inner) = s.strip_prefix('[') else { return Ok(Yaml::Str(s.to_string())) };
    let inner = inner.strip_suffix(']').ok_or_else(|| format!("model: unclosed `{s}`"))?;
    let (mut items, mut depth, mut from) = (Vec::new(), 0, 0);
    for (at, c) in inner.char_indices() {
        depth += brackets(c.encode_utf8(&mut [0; 4]));
        if c == ',' && depth == 0 {
            items.push(flow(&inner[from..at])?);
            from = at + 1;
        }
    }
    if !inner[from..].trim().is_empty() {
        items.push(flow(&inner[from..])?);
    }
    Ok(Yaml::List(items))
}

fn block(lines: &[(usize, String)], at: &mut usize) -> Result<Yaml, String> {
    let indent = lines[*at].0;
    if lines[*at].1.starts_with("- ") {
        let mut items = Vec::new();
        while *at < lines.len() && lines[*at].0 == indent && lines[*at].1.starts_with("- ") {
            // The item's first key is as far in as its later ones.
            let mut item = lines[*at..].iter().take(1).map(|l| (indent + 2, l.1[2..].to_string())).collect::<Vec<_>>();
            *at += 1;
            while *at < lines.len() && lines[*at].0 > indent {
                item.push(lines[*at].clone());
                *at += 1;
            }
            items.push(block(&item, &mut 0)?);
        }
        return Ok(Yaml::List(items));
    }
    let mut map = Vec::new();
    while *at < lines.len() && lines[*at].0 == indent {
        let line = &lines[*at].1;
        let (key, value) = line.split_once(':').ok_or_else(|| format!("model: no `:` in `{line}`"))?;
        *at += 1;
        let value = if !value.trim().is_empty() {
            flow(value)?
        } else if *at < lines.len() && lines[*at].0 > indent {
            block(lines, at)?
        } else {
            return Err(format!("model: `{key}` has no value"));
        };
        map.push((key.trim().to_string(), value));
    }
    Ok(Yaml::Map(map))
}

fn yaml(text: &str) -> Result<Yaml, String> {
    let mut lines: Vec<(usize, String)> = Vec::new();
    let mut open = 0;
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim_end();
        let body = line.trim_start();
        if body.is_empty() {
            continue;
        }
        match lines.last_mut() {
            Some(last) if open > 0 => last.1.push_str(body),
            _ => lines.push((line.len() - body.len(), body.to_string())),
        }
        open += brackets(body);
    }
    if lines.is_empty() {
        return Err("model: empty".into());
    }
    let mut at = 0;
    let doc = block(&lines, &mut at)?;
    match lines.get(at) {
        Some((_, l)) => Err(format!("model: bad indentation at `{l}`")),
        None => Ok(doc),
    }
}

// ---------------------------------------------------------------------------
// The model

#[derive(Clone, Copy, PartialEq, Eq)]
enum Dest {
    Write,
    Update,
    Read,
}

struct Access {
    dest: Dest,
    reads_flags: bool,
    writes_flags: bool,
}

struct Timing {
    latency: u32,
    /// For each operation, the ports it may use, as a bit set.
    ops: Vec<u32>,
}

pub struct Model {
    pub cpu: String,
    pub ports: Vec<String>,
    pub dispatch_width: u32,
    retire_width: u32,
    reorder_buffer: u32,
    load_latency: u32,
    fuse_branches: bool,
    load_ports: u32,
    fp_load_ports: u32,
    store_ports: u32,
    /// Scheduler queues: name, size, and the ports it feeds.
    queues: Vec<(String, u32, u32)>,
    access: HashMap<String, Access>,
    timing: HashMap<String, Timing>,
}

impl Model {
    pub fn new(access: &str, cpu: &str) -> Result<Model, String> {
        let doc = yaml(cpu)?;
        let ports =
            doc.need("ports")?.list()?.iter().map(|p| p.str().map(str::to_string)).collect::<Result<Vec<_>, _>>()?;
        if ports.len() > 32 {
            return Err("model: more than 32 ports".into());
        }
        let set = |y: &Yaml| -> Result<u32, String> {
            y.list()?.iter().try_fold(0, |bits, p| {
                let name = p.str()?;
                let k = ports.iter().position(|x| x == name).ok_or_else(|| format!("model: no port `{name}`"))?;
                Ok(bits | 1 << k)
            })
        };
        let mut timing = HashMap::new();
        for entry in doc.need("instructions")?.list()? {
            let latency = entry.need("latency")?.num()?;
            let ops = entry.need("ops")?.list()?.iter().map(set).collect::<Result<Vec<_>, _>>()?;
            for f in entry.need("forms")?.list()? {
                let t = Timing { latency, ops: ops.clone() };
                if timing.insert(f.str()?.to_string(), t).is_some() {
                    return Err(format!("model: `{}` is timed twice", f.str()?));
                }
            }
        }
        let mut forms = HashMap::new();
        for entry in yaml(access)?.list()? {
            let dest = match entry.need("dest")?.str()? {
                "write" => Dest::Write,
                "update" => Dest::Update,
                "read" => Dest::Read,
                other => return Err(format!("model: dest `{other}`")),
            };
            let flags = entry.get("flags").map(Yaml::str).transpose()?;
            for f in entry.need("forms")?.list()? {
                let a = Access { dest, reads_flags: matches!(flags, Some("read" | "both")), writes_flags: matches!(flags, Some("write" | "both")) };
                forms.insert(f.str()?.to_string(), a);
            }
        }
        let n = |key: &str| doc.need(key).and_then(Yaml::num);
        let queues = doc
            .need("queues")?
            .list()?
            .iter()
            .map(|q| Ok((q.need("name")?.str()?.to_string(), q.need("size")?.num()?.max(1), set(q.need("ports")?)?)))
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Model {
            cpu: doc.need("cpu")?.str()?.to_string(),
            dispatch_width: n("dispatch_width")?.max(1),
            retire_width: n("retire_width")?.max(1),
            reorder_buffer: n("reorder_buffer")?.max(1),
            load_latency: n("load_latency")?,
            fuse_branches: doc.need("fuse_branches")?.str()? == "true",
            load_ports: set(doc.need("load_ports")?)?,
            fp_load_ports: set(doc.need("fp_load_ports")?)?,
            store_ports: set(doc.need("store_ports")?)?,
            access: forms,
            queues,
            timing,
            ports,
        })
    }
}

// ---------------------------------------------------------------------------
// Reading instructions

/// The flags, as one more register.
const FLAGS: u16 = 256;

pub struct Inst {
    pub text: String,
    form: String,
    /// Registers read to compute the result, and to form the address.
    reads: Vec<u16>,
    address: Vec<u16>,
    writes: Vec<u16>,
    load: bool,
    store: bool,
    vector: bool,
}

/// The instruction at `offset` of `code`, and its length.
pub fn read(t: &Target, m: &Model, code: &[u8], offset: u64) -> Result<(Inst, usize), String> {
    let rest = &code[offset as usize..];
    let (i, env, len) = mir::decode(t, rest).ok_or_else(|| format!("{offset:#x}: not an instruction"))?;
    let ins = &t.instrs[i];
    let label = |a: u64| format!("{a:#x}");
    let (text, _) = crate::objdump::instruction(t, rest, offset, None, false, &label, &|_| ());
    // The template's operands, split at the commas outside parentheses.
    let (mnemonic, args) = ins.asm.split_once(' ').unwrap_or((&ins.asm, ""));
    let mut parts = Vec::new();
    let (mut depth, mut from) = (0, 0);
    for (at, c) in args.char_indices() {
        depth += i32::from(c == '(') - i32::from(c == ')');
        if c == ',' && depth == 0 {
            parts.push(args[from..at].trim());
            from = at + 1;
        }
    }
    if !args.is_empty() {
        parts.push(args[from..].trim());
    }
    // Each part's kind, and the registers its holes name.
    let mut kinds = Vec::new();
    let mut regs: Vec<Vec<u16>> = Vec::new();
    let mut vector = false;
    for part in &parts {
        let mut here = Vec::new();
        let mut kind = match part {
            p if p.contains('(') => "m",
            p if p.starts_with('%') => "r",
            _ => "i",
        };
        for hole in part.split('{').skip(1).filter_map(|h| h.split('}').next()) {
            let name = hole.split(':').next().unwrap_or(hole);
            let Some(o) = ins.operands.iter().find(|o| o.name == name) else { continue };
            match o.kind {
                Kind::Reg(c) => {
                    let r = t.machine.phys(c, env[&o.name]);
                    here.push(u16::from(r));
                    if kind != "m" {
                        let written = t.machine.def(c).name.as_str();
                        kind = match written.chars().next() {
                            Some('r') => "r",
                            Some('y') => "y",
                            Some('z') => "z",
                            Some('k') => "k",
                            _ => "x",
                        };
                        vector |= kind != "r";
                    }
                }
                Kind::Label => kind = "l",
                _ => {}
            }
        }
        kinds.push(kind);
        regs.push(here);
    }
    // `lea` of a base, an index and a displacement is slower: `lea3q`.
    let address_text = text.split('(').next().and_then(|t| t.split_whitespace().nth(1));
    let three = mnemonic.starts_with("lea")
        && text.split('(').nth(1).is_some_and(|t| t.split(')').next().is_some_and(|a| a.contains(',')))
        && address_text.is_some_and(|d| d != "0");
    let name = if three { mnemonic.replacen("lea", "lea3", 1) } else { mnemonic.to_string() };
    let form = std::iter::once(name.as_str()).chain(kinds.iter().copied()).collect::<Vec<_>>().join(" ");
    let access = m.access.get(&form).ok_or_else(|| format!("`{text}`: no `{form}` in the access table"))?;
    if !m.timing.contains_key(&form) {
        return Err(format!("`{text}`: no `{form}` in the model of {}", m.cpu));
    }
    let (mut reads, mut address, mut writes) = (Vec::new(), Vec::new(), Vec::new());
    let (mut load, mut store) = (false, false);
    for (k, (kind, here)) in kinds.iter().zip(&regs).enumerate() {
        let dest = k + 1 == kinds.len();
        let role = if dest { access.dest } else { Dest::Read };
        if *kind == "m" {
            address.extend(here);
            if !mnemonic.starts_with("lea") {
                load |= role != Dest::Write;
                store |= dest && role != Dest::Read;
            }
        } else {
            if role != Dest::Write {
                reads.extend(here);
            }
            if role != Dest::Read {
                writes.extend(here);
            }
        }
    }
    // A register xored with itself is zero, whatever it held.
    if mnemonic.contains("xor") && regs.len() >= 2 && regs[0] == regs[1] {
        reads.clear();
    }
    if access.reads_flags {
        reads.push(FLAGS);
    }
    if access.writes_flags {
        writes.push(FLAGS);
    }
    Ok((Inst { text, form, reads, address, writes, load, store, vector }, len))
}

/// The loops of `code`: for each branch backwards, the instructions from its
/// target to it. A loop holding another is left out.
pub fn loops(t: &Target, code: &[u8]) -> Vec<(u64, u64)> {
    let mut found: Vec<(u64, u64)> = Vec::new();
    let mut at = 0;
    while at < code.len() {
        let Some((i, env, len)) = mir::decode(t, &code[at..]) else {
            at += 1;
            continue;
        };
        if let Some(o) = t.instrs[i].operands.iter().find(|o| o.kind == Kind::Label)
            && env[&o.name] <= 0
            && !t.instrs[i].asm.starts_with("call")
        {
            found.push(((at as i64 + env[&o.name]) as u64, (at + len) as u64));
        }
        at += len;
    }
    let all = found.clone();
    found.retain(|&(a, b)| !all.iter().any(|&(c, d)| (c, d) != (a, b) && a <= c && d <= b));
    found
}

// ---------------------------------------------------------------------------
// Simulation

pub struct Report {
    pub instructions: Vec<Inst>,
    /// Facts of each instruction, in order.
    pub info: Vec<Info>,
    pub iterations: usize,
    /// Operations dispatched each iteration.
    pub ops: u32,
    /// Cycles all the iterations took.
    pub total_cycles: u64,
    /// Cycles an iteration once running steadily.
    pub cycles: f64,
    /// Cycles an iteration if there were ports and width to spare: what the
    /// chains of dependences allow.
    pub dependences: f64,
    /// Cycles an iteration needs for its ports and width alone.
    pub block_throughput: f64,
    /// Operations on each port each iteration, and by instruction.
    pub pressure: Vec<f64>,
    pub by_instruction: Vec<Vec<f64>>,
    /// Cycles in which dispatch stopped for want of room: in the reorder
    /// buffer, then in each queue.
    pub stalls: Vec<(String, u64)>,
    /// How many cycles dispatched, and issued, 0, 1, 2... operations.
    pub dispatched: Vec<u64>,
    pub issued: Vec<u64>,
    /// For each queue: name, mean and most entries used, and its size.
    pub queues: Vec<(String, f64, u32, u32)>,
    /// When each instruction of each iteration did what.
    pub timeline: Vec<Vec<Times>>,
}

pub struct Info {
    pub ops: u32,
    pub latency: u32,
    pub throughput: f64,
    pub load: bool,
    pub store: bool,
}

#[derive(Clone, Copy, Default)]
pub struct Times {
    pub dispatch: u64,
    /// The first cycle all its inputs were there, and the first of its
    /// operations issued.
    pub ready: u64,
    pub issue: u64,
    pub done: u64,
    pub retire: u64,
}

struct Op {
    /// None: handled at dispatch (a move eliminated).
    ports: u32,
    latency: u32,
    /// Operations whose results it needs.
    needs: Vec<usize>,
    /// How much of the dispatch width it takes (a load joined to its
    /// arithmetic takes none).
    slots: u32,
    inst: usize,
}

/// The operations of `iterations` runs of `body`, each after those it needs,
/// where each iteration ends, and the operations of each instruction.
fn operations(m: &Model, body: &[Inst], iterations: usize) -> (Vec<Op>, Vec<usize>, Vec<Vec<std::ops::Range<usize>>>) {
    let mut ops: Vec<Op> = Vec::new();
    let mut ends: Vec<usize> = Vec::new();
    let mut spans = Vec::new();
    // The operation that last wrote each register.
    let mut last: HashMap<u16, usize> = HashMap::new();
    for _ in 0..iterations {
        let mut span: Vec<std::ops::Range<usize>> = Vec::new();
        for (k, inst) in body.iter().enumerate() {
            let timing = &m.timing[&inst.form];
            // A conditional branch joins the operation setting its flags,
            // just before it.
            if m.fuse_branches
                && inst.reads == [FLAGS]
                && k > 0
                && body[k - 1].writes.contains(&FLAGS)
                && !body[k - 1].load
                && !body[k - 1].store
            {
                let p = ops.len() - 1;
                ops[p].ports = timing.ops[0];
                span.push(p..ops.len());
                continue;
            }
            let needs = |regs: &[u16]| regs.iter().filter_map(|r| last.get(r).copied()).collect::<Vec<_>>();
            let mut inputs = needs(&inst.reads);
            let first = ops.len();
            if inst.load {
                let ports = if inst.vector { m.fp_load_ports } else { m.load_ports };
                ops.push(Op { ports, latency: m.load_latency, needs: needs(&inst.address), slots: 1, inst: k });
                inputs.push(ops.len() - 1);
            }
            let mut result = inst.load.then_some(first);
            for (n, &ports) in timing.ops.iter().enumerate() {
                let slots = u32::from(!(n == 0 && inst.load));
                ops.push(Op { ports, latency: timing.latency, needs: inputs.clone(), slots, inst: k });
                result = Some(ops.len() - 1);
            }
            if inst.store {
                let mut data = needs(&inst.address);
                data.extend(if timing.ops.is_empty() { inputs.clone() } else { result.into_iter().collect() });
                let slots = u32::from(timing.ops.is_empty());
                ops.push(Op { ports: m.store_ports, latency: 1, needs: data, slots, inst: k });
            }
            if ops.len() == first {
                // A move eliminated passes on what made its source.
                let source = inputs.first().copied();
                ops.push(Op { ports: 0, latency: 0, needs: Vec::new(), slots: 1, inst: k });
                for &w in &inst.writes {
                    match source {
                        Some(s) => last.insert(w, s),
                        None => last.remove(&w),
                    };
                }
            } else if let Some(r) = result {
                for &w in &inst.writes {
                    last.insert(w, r);
                }
            }
            span.push(first..ops.len());
        }
        spans.push(span);
        ends.push(ops.len());
    }
    (ops, ends, spans)
}

/// Runs `body` over and over, as a loop whose last branch is taken.
pub fn simulate(m: &Model, body: Vec<Inst>, iterations: usize) -> Report {
    let iterations = iterations.max(2);
    let (ops, ends, spans) = operations(m, &body, iterations);

    // The longest chains, with nothing else in the way.
    let mut ready = vec![0u64; ops.len()];
    let mut finish = vec![0u64; iterations];
    let mut from = 0;
    for (it, &end) in ends.iter().enumerate() {
        for k in from..end {
            let start = ops[k].needs.iter().map(|&n| ready[n]).max().unwrap_or(0);
            ready[k] = start + u64::from(ops[k].latency);
            finish[it] = finish[it].max(ready[k]);
        }
        from = end;
    }

    // Cycle by cycle: retire, issue the oldest ready, then dispatch.
    let queue_of = |op: &Op| m.queues.iter().position(|q| q.2 & op.ports != 0);
    let mut done: Vec<Option<u64>> = vec![None; ops.len()];
    let mut at = vec![Times::default(); ops.len()];
    let mut waiting: Vec<usize> = Vec::new();
    let mut used = vec![0u64; m.ports.len()];
    let mut by_instruction = vec![vec![0u64; m.ports.len()]; body.len()];
    let mut stalls = vec![0u64; m.queues.len() + 1];
    let mut dispatched = vec![0u64; m.dispatch_width as usize + 1];
    let mut issued = vec![0u64; m.ports.len() + 1];
    let mut held = vec![0u32; m.queues.len()];
    let mut held_sum = vec![0u64; m.queues.len()];
    let mut held_most = vec![0u32; m.queues.len()];
    let mut retired_at = vec![0u64; iterations];
    let (mut head, mut next, mut cycle, mut iteration) = (0, 0, 0u64, 0);
    while head < ops.len() {
        let mut width = m.retire_width;
        while head < next && done[head].is_some_and(|d| d <= cycle) && ops[head].slots <= width {
            width -= ops[head].slots;
            at[head].retire = cycle;
            head += 1;
            while iteration < iterations && head >= ends[iteration] {
                retired_at[iteration] = cycle;
                iteration += 1;
            }
        }
        let mut free: u32 = u32::MAX >> (32 - m.ports.len());
        let mut count = 0;
        waiting.retain(|&k| {
            let op = &ops[k];
            if !op.needs.iter().all(|&n| done[n].is_some_and(|d| d <= cycle)) {
                return true;
            }
            let can = op.ports & free;
            if can == 0 {
                return true;
            }
            // The least used of the ports it may take.
            let port = (0..m.ports.len()).filter(|&p| can & 1 << p != 0).min_by_key(|&p| used[p]).unwrap();
            free &= !(1 << port);
            used[port] += 1;
            by_instruction[op.inst][port] += 1;
            count += 1;
            if let Some(q) = queue_of(op) {
                held[q] -= 1;
            }
            at[k].ready = op.needs.iter().filter_map(|&n| done[n]).max().unwrap_or(0).max(at[k].dispatch + 1);
            at[k].issue = cycle;
            done[k] = Some(cycle + u64::from(op.latency));
            at[k].done = cycle + u64::from(op.latency);
            false
        });
        issued[count] += 1;
        let mut width = m.dispatch_width;
        while next < ops.len() && ops[next].slots <= width {
            let op = &ops[next];
            if next - head >= m.reorder_buffer as usize {
                stalls[0] += 1;
                break;
            }
            at[next].dispatch = cycle;
            if op.ports == 0 {
                done[next] = Some(cycle);
                (at[next].ready, at[next].issue, at[next].done) = (cycle, cycle, cycle);
            } else {
                if let Some(q) = queue_of(op) {
                    if held[q] >= m.queues[q].1 {
                        stalls[q + 1] += 1;
                        break;
                    }
                    held[q] += 1;
                }
                waiting.push(next);
            }
            width -= op.slots;
            next += 1;
            // A taken branch ends the cycle's dispatch.
            if ends.binary_search(&next).is_ok() {
                break;
            }
        }
        dispatched[(m.dispatch_width - width) as usize] += 1;
        for q in 0..held.len() {
            held_sum[q] += u64::from(held[q]);
            held_most[q] = held_most[q].max(held[q]);
        }
        cycle += 1;
    }

    let times = |r: &std::ops::Range<usize>| {
        let ops = &at[r.clone()];
        Times {
            dispatch: ops.iter().map(|t| t.dispatch).min().unwrap_or(0),
            ready: ops.iter().map(|t| t.ready).min().unwrap_or(0),
            issue: ops.iter().map(|t| t.issue).min().unwrap_or(0),
            done: ops.iter().map(|t| t.done).max().unwrap_or(0),
            retire: ops.iter().map(|t| t.retire).max().unwrap_or(0),
        }
    };
    let per = |n: u64| n as f64 / iterations as f64;
    let pressure: Vec<f64> = used.iter().map(|&u| per(u)).collect();
    let width: u32 = ops[..ends[0]].iter().map(|o| o.slots).sum();
    let block_throughput =
        pressure.iter().copied().fold(f64::from(width) / f64::from(m.dispatch_width), f64::max).max(1.0);
    let info = body
        .iter()
        .enumerate()
        .map(|(k, i)| {
            let own: Vec<&Op> = ops[spans[0][k].clone()].iter().filter(|o| o.inst == k).collect();
            // The most any port is wanted by this instruction alone.
            let throughput = own
                .iter()
                .filter(|o| o.ports != 0)
                .map(|o| own.iter().filter(|p| p.ports == o.ports).count() as f64 / f64::from(o.ports.count_ones()))
                .fold(own.iter().map(|o| o.slots).sum::<u32>() as f64 / f64::from(m.dispatch_width), f64::max);
            let latency = m.timing[&i.form].latency + if i.load { m.load_latency } else { 0 };
            Info { ops: own.iter().map(|o| o.slots).sum(), latency, throughput, load: i.load, store: i.store }
        })
        .collect();

    // The steady state: the second half.
    let (a, b) = (iterations / 2, iterations - 1);
    let span = (b - a).max(1) as f64;
    Report {
        iterations,
        ops: width,
        total_cycles: cycle,
        cycles: (retired_at[b] - retired_at[a]) as f64 / span,
        dependences: (finish[b] - finish[a]) as f64 / span,
        block_throughput,
        pressure,
        by_instruction: by_instruction.iter().map(|row| row.iter().map(|&u| per(u)).collect()).collect(),
        stalls: std::iter::once("reorder buffer full".to_string())
            .chain(m.queues.iter().map(|q| format!("{} scheduler full", q.0)))
            .zip(stalls)
            .collect(),
        dispatched,
        issued,
        queues: (0..m.queues.len())
            .map(|q| (m.queues[q].0.clone(), held_sum[q] as f64 / cycle as f64, held_most[q], m.queues[q].1))
            .collect(),
        timeline: spans.iter().map(|s| s.iter().map(times).collect()).collect(),
        info,
        instructions: body,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(asm: &str) -> Report {
        let t = Target::x86_64();
        let m = Model::new(ACCESS, ZNVER5).unwrap();
        let a = crate::assembler::Assembler::new(&t).assemble(asm, None).unwrap();
        let file = a.file(&t).unwrap();
        let image = crate::objdump::Image::read(&file, &t.machine).unwrap();
        let code = &image.sections.iter().find(|s| s.code && !s.data.is_empty()).unwrap().data;
        let &(from, to) = loops(&t, code).first().unwrap();
        let (mut at, mut body) = (from, Vec::new());
        while at < to {
            let (inst, len) = read(&t, &m, code, at).unwrap();
            body.push(inst);
            at += len as u64;
        }
        simulate(&m, body, 400)
    }

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 0.05, "{a} is not {b}");
    }

    #[test]
    fn a_chain_runs_at_its_latency() {
        let r = run("\t.text\n.L:\n\tvfmadd213ss %xmm1, %xmm2, %xmm0\n\tincq %rax\n\tjne .L\n");
        close(r.cycles, 4.0);
        close(r.dependences, 4.0);
    }

    #[test]
    fn an_eliminated_move_keeps_its_chain() {
        let r = run("\t.text\n.L:\n\txorq %rdx, %rax\n\timulq %r8, %rax\n\tmovq %rax, %rdx\n\tjne .L\n");
        close(r.cycles, 4.0);
    }

    #[test]
    fn a_loop_takes_a_cycle_at_least() {
        close(run("\t.text\n.L:\n\tincq %rax\n\tjne .L\n").cycles, 1.0);
    }

    #[test]
    fn an_unknown_form_is_named() {
        let t = Target::x86_64();
        let m = Model::new(ACCESS, ZNVER5).unwrap();
        let e = read(&t, &m, &[0xf4], 0).err().unwrap();
        assert!(e.contains("hlt"), "{e}");
    }
}
