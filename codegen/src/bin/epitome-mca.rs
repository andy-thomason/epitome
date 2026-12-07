//! `epitome-mca`: the cycles each loop of some x86-64 code takes.

use std::process::ExitCode;

use epitome_codegen::assembler::Assembler;
use epitome_codegen::mca::{self, Model, Report, Times};
use epitome_codegen::objdump::Image;
use epitome_codegen::target::Target;

const USAGE: &str = "usage: epitome-mca [options] <file.s|file.o>

Analyses each innermost loop of x86-64 assembly or an object file.

  --mcpu=znver5          the CPU (the only one built in)
  --model=<file.yaml>    read the CPU's model from a file instead
  --iterations=<n>       how many to simulate (default 100)
  --timeline             when each instruction was dispatched (D), waited
                         (=), executed (e, E), waited to retire (-) and
                         retired (R)
  --timeline-max-iterations=<n>   how many it shows (default 3)
  --dispatch-stats       why and how often dispatch stalled
  --scheduler-stats      operations issued a cycle, and queue use
  --all-stats            all three

As in llvm-mca, an option may start with one dash.";

#[derive(Default)]
struct Views {
    timeline: bool,
    shown: usize,
    dispatch: bool,
    scheduler: bool,
}

fn print(m: &Model, r: &Report, v: &Views) {
    let total_ops = r.ops as u64 * r.iterations as u64;
    let instructions = r.instructions.len() * r.iterations;
    println!("Iterations:        {}", r.iterations);
    println!("Instructions:      {instructions}");
    println!("Total Cycles:      {}", r.total_cycles);
    println!("Total uOps:        {total_ops}\n");
    println!("Dispatch Width:    {}", m.dispatch_width);
    println!("uOps Per Cycle:    {:.2}", total_ops as f64 / r.total_cycles as f64);
    println!("IPC:               {:.2}", instructions as f64 / r.total_cycles as f64);
    println!("Block RThroughput: {:.2}", r.block_throughput);
    println!("Cycles/Iteration:  {:.2} (steady; {:.2} from dependences alone)\n", r.cycles, r.dependences);

    println!("Instruction Info:\n[1]: #uOps\n[2]: Latency\n[3]: RThroughput\n[4]: MayLoad\n[5]: MayStore\n");
    println!("[1]    [2]    [3]    [4]    [5]    Instructions:");
    for (i, x) in r.info.iter().zip(&r.instructions) {
        let mark = |b: bool| if b { "*" } else { "" };
        println!(
            " {:<6} {:<5} {:<7.2} {:<6} {:<6} {}",
            i.ops,
            i.latency,
            i.throughput,
            mark(i.load),
            mark(i.store),
            x.text
        );
    }

    if v.dispatch {
        println!("\n\nDynamic Dispatch Stall Cycles:");
        for (why, n) in &r.stalls {
            println!("{:<24}{n:>8}  ({:.1}%)", why, 100.0 * *n as f64 / r.total_cycles as f64);
        }
        println!("\n\nDispatch Logic - number of cycles where we saw N micro opcodes dispatched:");
        histogram("dispatched", &r.dispatched, r.total_cycles);
    }
    if v.scheduler {
        println!("\n\nSchedulers - number of cycles where we saw N micro opcodes issued:");
        histogram("issued", &r.issued, r.total_cycles);
        println!("\nScheduler's queue usage:\nName     Average  Maximum  Size");
        for (name, mean, most, size) in &r.queues {
            println!("{name:<8}{mean:>8.1}{most:>9}{size:>6}");
        }
    }

    let ports: Vec<usize> = (0..m.ports.len()).filter(|&p| r.pressure[p] > 0.0).collect();
    let row = |values: &[f64]| -> String {
        ports.iter().map(|&p| if values[p] > 0.0 { format!("{:<7.2}", values[p]) } else { " -     ".into() }).collect()
    };
    let head: String = ports.iter().map(|&p| format!("{:<7}", m.ports[p])).collect();
    println!("\n\nResource pressure per iteration:\n{head}\n{}", row(&r.pressure));
    println!("\nResource pressure by instruction:\n{head}Instructions:");
    for (use_, x) in r.by_instruction.iter().zip(&r.instructions) {
        println!("{}{}", row(use_), x.text);
    }
    if v.timeline {
        timeline(r, v.shown);
    }
}

fn histogram(what: &str, counts: &[u64], cycles: u64) {
    println!("[# {what}], [# cycles]");
    for (n, c) in counts.iter().enumerate().filter(|(_, c)| **c > 0) {
        println!(" {n},{c:>16}  ({:.1}%)", 100.0 * *c as f64 / cycles as f64);
    }
}

fn timeline(r: &Report, shown: usize) {
    let shown = shown.clamp(1, r.iterations);
    let rows = &r.timeline[..shown];
    let end = rows.iter().flatten().map(|t| t.retire).max().unwrap_or(0) as usize + 1;
    // A very long one is cut off.
    let columns = end.min(100);
    let ruler: String = (0..columns).map(|c| char::from(b'0' + (c % 10) as u8)).collect();
    println!("\n\nTimeline view:\n{:<10}{ruler}\nIndex", "");
    for (it, row) in rows.iter().enumerate() {
        for (k, (t, x)) in row.iter().zip(&r.instructions).enumerate() {
            let line: String = (0..columns as u64)
                .map(|c| match c {
                    c if c == t.dispatch => 'D',
                    c if c == t.retire => 'R',
                    c if c < t.dispatch || c > t.retire => {
                        if c % 5 == 0 {
                            '.'
                        } else {
                            ' '
                        }
                    }
                    c if c < t.issue => '=',
                    c if c + 1 < t.done => 'e',
                    c if c + 1 == t.done => 'E',
                    _ => '-',
                })
                .collect();
            println!("{:<10}{line}   {}", format!("[{it},{k}]"), x.text);
        }
    }
    if end > columns {
        println!("(cut off at cycle {columns} of {end})");
    }
    println!("\n\nAverage Wait times (over all {} iterations):", r.iterations);
    println!("[1]: waiting in a scheduler queue\n[2]: of that, with its inputs ready (a port busy)");
    println!("[3]: from executed to retired\n\n      [1]     [2]     [3]");
    for (k, x) in r.instructions.iter().enumerate() {
        let mean = |f: &dyn Fn(&Times) -> u64| {
            r.timeline.iter().map(|row| f(&row[k])).sum::<u64>() as f64 / r.iterations as f64
        };
        println!(
            "{k}.{:>7.1} {:>7.1} {:>7.1}    {}",
            mean(&|t| t.issue.saturating_sub(t.dispatch)),
            mean(&|t| t.issue.saturating_sub(t.ready)),
            mean(&|t| t.retire.saturating_sub(t.done)),
            x.text
        );
    }
}

fn run() -> Result<(), String> {
    let (mut file, mut model) = (None, mca::ZNVER5.to_string());
    let mut views = Views { shown: 3, ..Views::default() };
    let mut iterations = 100;
    for arg in std::env::args().skip(1) {
        let a = match arg.strip_prefix('-') {
            Some(rest) if !rest.starts_with('-') && rest.len() > 1 => format!("--{rest}"),
            _ => arg.clone(),
        };
        let number = |s: &str| s.parse::<usize>().map_err(|_| format!("{arg}: not a number"));
        if a == "--timeline" {
            views.timeline = true;
        } else if a == "--dispatch-stats" {
            views.dispatch = true;
        } else if a == "--scheduler-stats" {
            views.scheduler = true;
        } else if a == "--all-stats" {
            (views.timeline, views.dispatch, views.scheduler) = (true, true, true);
        } else if let Some(n) = a.strip_prefix("--timeline-max-iterations=") {
            (views.timeline, views.shown) = (true, number(n)?);
        } else if let Some(n) = a.strip_prefix("--iterations=") {
            iterations = number(n)?.min(10_000);
        } else if let Some(path) = a.strip_prefix("--model=") {
            model = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        } else if a.starts_with('-') && a != "--mcpu=znver5" {
            return Err(format!("unknown option {a}\n\n{USAGE}"));
        } else if !a.starts_with('-') {
            file = Some(a);
        }
    }
    let file = file.ok_or(USAGE)?;
    let t = Target::x86_64();
    let m = Model::new(mca::ACCESS, &model)?;
    let mut bytes = std::fs::read(&file).map_err(|e| format!("{file}: {e}"))?;
    if !bytes.starts_with(b"\x7fELF") {
        let text = String::from_utf8(bytes).map_err(|_| format!("{file}: not assembly or ELF"))?;
        // Directives of clang's that say nothing about the code.
        let text: Vec<&str> = text
            .lines()
            .filter(|l| {
                ![".file", ".ident", ".addrsig", ".size", ".cfi_"].iter().any(|d| l.trim_start().starts_with(d))
            })
            .collect();
        bytes = Assembler::new(&t).assemble(&(text.join("\n") + "\n"), None)?.file(&t)?;
    }
    let image = Image::read(&bytes, &t.machine)?;
    for (k, section) in image.sections.iter().enumerate().filter(|(_, s)| s.code) {
        for (from, to) in mca::loops(&t, &section.data) {
            let name = image
                .symbols
                .iter()
                .filter(|s| s.section == Some(k) && !s.name.is_empty() && !s.name.starts_with(".L"))
                .filter(|s| s.value <= from)
                .max_by_key(|s| s.value)
                .map_or("?", |s| &s.name);
            println!("\nLoop in {name} at {from:#x}");
            let mut body = Vec::new();
            let mut at = from;
            let read = loop {
                if at >= to {
                    break Ok(());
                }
                match mca::read(&t, &m, &section.data, at) {
                    Ok((inst, len)) => {
                        body.push(inst);
                        at += len as u64;
                    }
                    Err(e) => break Err(e),
                }
            };
            if let Err(e) = read {
                println!("  not analysed: {e}");
                continue;
            }
            print(&m, &mca::simulate(&m, body, iterations), &views);
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("epitome-mca: {e}");
            ExitCode::FAILURE
        }
    }
}
