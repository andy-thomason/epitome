//! `epitome-mca`: the cycles each loop of some x86-64 code takes.

use std::process::ExitCode;

use epitome_codegen::assembler::Assembler;
use epitome_codegen::mca::{self, Model};
use epitome_codegen::objdump::Image;
use epitome_codegen::target::Target;

const USAGE: &str = "usage: epitome-mca [options] <file.s|file.o>

Analyses each innermost loop of x86-64 assembly or an object file.

  --mcpu=znver5          the CPU (the only one built in)
  --model=<file.yaml>    read the CPU's model from a file instead";

fn run() -> Result<(), String> {
    let (mut file, mut model) = (None, mca::ZNVER5.to_string());
    for a in std::env::args().skip(1) {
        if let Some(path) = a.strip_prefix("--model=") {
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
            let r = mca::simulate(&m, body);
            for i in &r.instructions {
                println!("    {}", i.text);
            }
            println!("  {} instructions, {} operations", r.instructions.len(), r.ops);
            println!("  {:.2} cycles an iteration ({:.2} from dependences alone)", r.cycles, r.dependences);
            let used: Vec<String> = m
                .ports
                .iter()
                .zip(&r.pressure)
                .filter(|(_, p)| **p > 0.0)
                .map(|(n, p)| format!("{n} {p:.2}"))
                .collect();
            println!("  port pressure: {}", used.join(", "));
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
