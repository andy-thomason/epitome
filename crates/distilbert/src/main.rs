//! DistilBERT sentiment classification (`distilbert-base-uncased-finetuned-sst-2-english`)
//! on the CPU, in plain Rust with nothing but `std`. Builds with rustc and with
//! `epitome-rustc`, and must give the same answers.
//!
//! ```text
//! distilbert <model dir> "text" ...        classify each text
//! distilbert <model dir> --check golden.json   compare with the reference outputs
//! distilbert <model dir> --check-tokens cases.json [allowed]   compare token ids only
//! distilbert <model dir> --tokens "text" ...  show the tokens and ids
//! ```
//! The model directory holds `model.safetensors` and `vocab.txt`.

mod json;
mod model;
mod ops;
mod safetensors;
mod tokenizer;
mod unicode_tables;

use json::Json;
use model::{Config, Model, probabilities};
use tokenizer::Tokenizer;

const LABELS: [&str; 2] = ["NEGATIVE", "POSITIVE"];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: distilbert <model dir> \"text\" ...\n       distilbert <model dir> --check golden.json");
        std::process::exit(2);
    }
    if let Err(e) = run(&args[1], &args[2..]) {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run(dir: &str, rest: &[String]) -> Result<(), String> {
    let tok = Tokenizer::load(&format!("{dir}/vocab.txt"))?;
    if rest[0] == "--tokens" {
        for text in &rest[1..] {
            let ids = tok.encode(text, 512);
            println!("{text:?}\n  {:?}\n  {ids:?}", tok.tokens(text));
        }
        return Ok(());
    }
    if rest[0] == "--check-tokens" {
        let allow = rest.get(2).map(|n| n.parse::<usize>().map_err(|e| e.to_string())).transpose()?.unwrap_or(0);
        return check_tokens(&tok, rest.get(1).ok_or("--check-tokens needs a file")?, allow);
    }
    let model = Model::load(&format!("{dir}/model.safetensors"), Config::distilbert_base(2))?;
    if rest[0] == "--check" {
        return check(&tok, &model, rest.get(1).ok_or("--check needs a file")?);
    }
    for text in rest {
        let ids = tok.encode(text, model.cfg.positions);
        let out = model.forward(&ids)?;
        let p = probabilities(&out.logits);
        let best = if p[1] > p[0] { 1 } else { 0 };
        println!("{text:?}\n  {} ({:.4})  logits [{:.4}, {:.4}]", LABELS[best], p[best], out.logits[0], out.logits[1]);
    }
    Ok(())
}

/// Compares ids, logits and hidden states with the reference outputs (`oracle.py`).
fn check(tok: &Tokenizer, model: &Model, path: &str) -> Result<(), String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let golden = Json::parse(&text)?;
    let cases = golden.as_arr().ok_or("the reference file is not a list")?;
    let mut failures = 0;
    for case in cases {
        let sentence = case.get("text").and_then(Json::as_str).ok_or("a case has no text")?;
        let want_ids: Vec<u32> = nums(case, "ids")?.iter().map(|&v| v as u32).collect();
        let ids = tok.encode(sentence, 512);
        let mut bad = Vec::new();
        if ids != want_ids {
            bad.push(format!("ids {ids:?}, wanted {want_ids:?}"));
        }
        // (Run on the reference's ids, so that a tokenizer difference does not hide the model's.)
        let out = model.forward(&want_ids)?;
        let want_logits = nums(case, "logits")?;
        for (g, w) in out.logits.iter().zip(&want_logits) {
            if (*g as f64 - w).abs() > 2e-4 {
                bad.push(format!("logits {:?}, wanted {want_logits:?}", out.logits));
                break;
            }
        }
        let sums = nums(case, "hidden_sums")?;
        let firsts = case.get("hidden_first").and_then(Json::as_arr).ok_or("no hidden_first")?;
        let mut worst = 0f64;
        for (l, h) in out.hidden.iter().enumerate() {
            let sum: f64 = h.iter().map(|&v| v as f64).sum();
            let err = (sum - sums[l]).abs() / (sums[l].abs() + 1.0);
            worst = worst.max(err);
            let first = firsts[l].as_arr().ok_or("hidden_first is not a list of lists")?;
            for (i, w) in first.iter().enumerate() {
                let w = w.as_f64().unwrap_or(0.0);
                if (h[i] as f64 - w).abs() > 2e-4 {
                    bad.push(format!("layer {l}: element {i} is {}, wanted {w}", h[i]));
                    break;
                }
            }
            if err > 2e-4 {
                bad.push(format!("layer {l}: sum {sum}, wanted {}", sums[l]));
            }
        }
        if bad.is_empty() {
            println!("ok    {sentence:?}  logits [{:.5}, {:.5}]  worst hidden sum error {worst:.1e}", out.logits[0], out.logits[1]);
        } else {
            failures += 1;
            println!("FAIL  {sentence:?}");
            for b in bad {
                println!("      {b}");
            }
        }
    }
    if failures > 0 {
        return Err(format!("{failures} of {} cases differ", cases.len()));
    }
    println!("all {} cases agree", cases.len());
    Ok(())
}

/// Compares the ids of many texts with the reference tokenizer's; prints the first few
/// differences and how many there were.
fn check_tokens(tok: &Tokenizer, path: &str, allow: usize) -> Result<(), String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let cases = Json::parse(&text)?;
    let cases = cases.as_arr().ok_or("the file is not a list")?;
    let mut bad = 0;
    for case in cases {
        let t = case.get("text").and_then(Json::as_str).ok_or("a case has no text")?;
        let want: Vec<u32> = nums(case, "ids")?.iter().map(|&v| v as u32).collect();
        let got = tok.encode(t, 512);
        if got != want {
            if bad < 5 {
                let cps: Vec<String> = t.chars().skip(2).take(1).map(|c| format!("U+{:04X}", c as u32)).collect();
                println!("differs {:?} {}: {:?}, wanted {:?}", t, cps.join(""), got, want);
            }
            bad += 1;
        }
    }
    println!("{} of {} texts tokenize differently", bad, cases.len());
    if bad > allow { Err(format!("{bad} differences, more than the {allow} allowed")) } else { Ok(()) }
}

fn nums(case: &Json, key: &str) -> Result<Vec<f64>, String> {
    let a = case.get(key).and_then(Json::as_arr).ok_or(format!("a case has no {key}"))?;
    Ok(a.iter().map(|v| v.as_f64().unwrap_or(f64::NAN)).collect())
}

#[cfg(test)]
mod tests {
    /// With `DISTILBERT_DIR` (a directory with `model.safetensors` and `vocab.txt`) set: the
    /// reference outputs in `golden.json` (from `oracle.py`) and Hugging Face's tokenizer on
    /// every character of the Basic Multilingual Plane, up to the characters Unicode
    /// assigned after the reference tokenizer's tables (115).
    #[test]
    fn matches_hugging_face() {
        let Ok(dir) = std::env::var("DISTILBERT_DIR") else {
            eprintln!("skipped: DISTILBERT_DIR is not set");
            return;
        };
        let here = env!("CARGO_MANIFEST_DIR");
        super::run(&dir, &["--check".to_string(), format!("{here}/golden.json")]).unwrap();
        if let Ok(cases) = std::env::var("DISTILBERT_TOKEN_CASES") {
            super::run(&dir, &["--check-tokens".to_string(), cases, "115".to_string()]).unwrap();
        }
    }
}
