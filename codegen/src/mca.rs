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
    dispatch_width: u32,
    retire_width: u32,
    reorder_buffer: u32,
    load_latency: u32,
    fuse_branches: bool,
    load_ports: u32,
    fp_load_ports: u32,
    store_ports: u32,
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
                let a = Access { dest, reads_flags: flags == Some("read"), writes_flags: flags == Some("write") };
                forms.insert(f.str()?.to_string(), a);
            }
        }
        let n = |key: &str| doc.need(key).and_then(Yaml::num);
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
        let mut kind = if part.contains('(') { "m" } else { "i" };
        for hole in part.split('{').skip(1).filter_map(|h| h.split('}').next()) {
            let name = hole.split(':').next().unwrap_or(hole);
            let Some(o) = ins.operands.iter().find(|o| o.name == name) else { continue };
            match o.kind {
                Kind::Reg(c) => {
                    let r = t.machine.phys(c, env[&o.name]);
                    here.push(u16::from(r));
                    if kind != "m" {
                        let written = t.machine.def(c).name.as_str();
                        kind = if written.starts_with('r') { "r" } else { "x" };
                        vector |= kind == "x";
                    }
                }
                Kind::Label => kind = "l",
                _ => {}
            }
        }
        kinds.push(kind);
        regs.push(here);
    }
    let form = std::iter::once(mnemonic).chain(kinds.iter().copied()).collect::<Vec<_>>().join(" ");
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
    /// Operations dispatched each iteration.
    pub ops: u32,
    pub cycles: f64,
    /// Cycles an iteration if there were ports and width to spare: what the
    /// chains of dependences allow.
    pub dependences: f64,
    /// Operations on each port each iteration.
    pub pressure: Vec<f64>,
}

struct Op {
    ports: u32,
    latency: u32,
    /// Operations whose results it needs.
    needs: Vec<usize>,
}

const ITERATIONS: usize = 400;

/// Runs `body` over and over, as a loop whose last branch is taken.
pub fn simulate(m: &Model, body: Vec<Inst>) -> Report {
    // The operations of every iteration, each after those it needs, and
    // how many of the dispatch width each takes (a load joined to its
    // arithmetic takes none).
    let mut ops: Vec<Op> = Vec::new();
    let mut slots: Vec<u32> = Vec::new();
    let mut ends: Vec<usize> = Vec::new();
    // The operation that last wrote each register.
    let mut last: HashMap<u16, usize> = HashMap::new();
    for _ in 0..ITERATIONS {
        let mut previous: Option<usize> = None;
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
                && let Some(p) = previous
            {
                ops[p].ports = timing.ops[0];
                continue;
            }
            let needs = |regs: &[u16]| regs.iter().filter_map(|r| last.get(r).copied()).collect::<Vec<_>>();
            let mut inputs = needs(&inst.reads);
            let first = ops.len();
            if inst.load {
                let ports = if inst.vector { m.fp_load_ports } else { m.load_ports };
                ops.push(Op { ports, latency: m.load_latency, needs: needs(&inst.address) });
                slots.push(1);
                inputs.push(ops.len() - 1);
            }
            let mut result = inst.load.then_some(first);
            for (n, &ports) in timing.ops.iter().enumerate() {
                ops.push(Op { ports, latency: timing.latency, needs: inputs.clone() });
                slots.push(u32::from(!(n == 0 && inst.load)));
                result = Some(ops.len() - 1);
            }
            if inst.store {
                let mut data = needs(&inst.address);
                data.extend(if timing.ops.is_empty() { inputs.clone() } else { result.into_iter().collect() });
                ops.push(Op { ports: m.store_ports, latency: 1, needs: data });
                slots.push(u32::from(timing.ops.is_empty()));
            }
            // A move eliminated passes on what made its source.
            if timing.ops.is_empty() && !inst.load && !inst.store {
                let source = inputs.first().copied();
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
            previous = (ops.len() > first).then(|| ops.len() - 1);
        }
        ends.push(ops.len());
    }

    // The longest chains, with nothing else in the way.
    let mut ready = vec![0u64; ops.len()];
    let mut finish = vec![0u64; ITERATIONS];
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
    let mut done: Vec<Option<u64>> = vec![None; ops.len()];
    let mut waiting: Vec<usize> = Vec::new();
    let mut used = vec![0u64; m.ports.len()];
    let mut retired_at = vec![0u64; ITERATIONS];
    let (mut head, mut next, mut cycle, mut iteration) = (0, 0, 0u64, 0);
    while head < ops.len() {
        let mut width = m.retire_width;
        while head < next && done[head].is_some_and(|d| d <= cycle) && slots[head] <= width {
            width -= slots[head];
            head += 1;
            while iteration < ITERATIONS && head >= ends[iteration] {
                retired_at[iteration] = cycle;
                iteration += 1;
            }
        }
        let mut free: u32 = u32::MAX >> (32 - m.ports.len());
        waiting.retain(|&k| {
            let op = &ops[k];
            let can = op.ports & free;
            if can == 0 || !op.needs.iter().all(|&n| done[n].is_some_and(|d| d <= cycle)) {
                return true;
            }
            // The least used of the ports it may take.
            let port = (0..m.ports.len()).filter(|&p| can & 1 << p != 0).min_by_key(|&p| used[p]).unwrap();
            free &= !(1 << port);
            used[port] += 1;
            done[k] = Some(cycle + u64::from(op.latency));
            false
        });
        let mut width = m.dispatch_width;
        while next < ops.len() && (next - head) < m.reorder_buffer as usize && slots[next] <= width {
            width -= slots[next];
            waiting.push(next);
            next += 1;
            // A taken branch ends the cycle's dispatch.
            if ends.binary_search(&next).is_ok() {
                break;
            }
        }
        cycle += 1;
    }

    // The steady state: the second half.
    let (a, b) = (ITERATIONS / 2, ITERATIONS - 1);
    let span = (b - a) as f64;
    Report {
        ops: slots[..ends[0]].iter().sum(),
        cycles: (retired_at[b] - retired_at[a]) as f64 / span,
        dependences: (finish[b] - finish[a]) as f64 / span,
        pressure: used.iter().map(|&u| u as f64 / ITERATIONS as f64).collect(),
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
        simulate(&m, body)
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
        let e = read(&t, &m, &[0x48, 0x29, 0xc8], 0).err().unwrap();
        assert!(e.contains("subq r r"), "{e}");
    }
}
