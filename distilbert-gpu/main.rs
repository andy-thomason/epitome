//! DistilBERT sentiment classification on an emulated AMD MI355X (gfx950), from one Rust program built
//! by `epitome-rustc`: the host side (files, the tokenizer, the weights, the printing) is ordinary
//! `std` Rust for the machine the compiler runs on, and the network's kernels (`kernels.rs`, from
//! `gen_kernels.py`) are `asm!` for the GPU, assembled with Epitome's description of the machine and run
//! by the emulator behind `epitome_gpu::launch!`. The weights go to device buffers once.
//!
//! ```text
//! epitome-rustc --std --edition 2024 -o distilbert-gpu distilbert-gpu/main.rs
//! distilbert-gpu <model dir> "text" ...            classify each text
//! distilbert-gpu <model dir> --check golden.json   compare with the reference outputs
//! ```
//! The CPU program (`../distilbert`) is the reference: this is the same network, and its tokenizer.

#[path = "../distilbert/src/json.rs"]
mod json;
#[path = "../distilbert/src/model.rs"]
mod model;
#[path = "../distilbert/src/ops.rs"]
mod ops;
#[path = "../distilbert/src/safetensors.rs"]
mod safetensors;
#[path = "../distilbert/src/tokenizer.rs"]
mod tokenizer;
#[path = "../distilbert/src/unicode_tables.rs"]
mod unicode_tables;

mod kernels;

use epitome_gpu::DeviceBuf;
use json::Json;
use model::{Config, Model, Output, probabilities};
use tokenizer::Tokenizer;

const LABELS: [&str; 2] = ["NEGATIVE", "POSITIVE"];
/// The most tokens a sentence may have here: the attention kernels take a row of 64 scores.
const MAX_TOKENS: usize = 64;
const DIM: usize = 768;
const FFN: usize = 3072;
const HEADS: u32 = 12;

struct GLin {
    w: DeviceBuf<f32>,
    b: DeviceBuf<f32>,
}

struct GNorm {
    g: DeviceBuf<f32>,
    b: DeviceBuf<f32>,
}

struct GLayer {
    q: GLin,
    k: GLin,
    v: GLin,
    out: GLin,
    sa_norm: GNorm,
    lin1: GLin,
    lin2: GLin,
    out_norm: GNorm,
}

/// The network in device memory, and the buffers its kernels work in (rows padded to 16: the matrix
/// unit's tile; at most 64 rows).
struct GpuModel {
    words: DeviceBuf<f32>,
    pos: DeviceBuf<f32>,
    emb_norm: GNorm,
    layers: Vec<GLayer>,
    pre: GLin,
    cls: GLin,
    ids: DeviceBuf<u32>,
    x: DeviceBuf<f32>,
    q: DeviceBuf<f32>,
    k: DeviceBuf<f32>,
    vt: DeviceBuf<f32>,
    scores: DeviceBuf<f32>,
    ctx: DeviceBuf<f32>,
    attn: DeviceBuf<f32>,
    sa: DeviceBuf<f32>,
    ff: DeviceBuf<f32>,
    ff2: DeviceBuf<f32>,
    pre_out: DeviceBuf<f32>,
    logits: DeviceBuf<f32>,
    scratch: DeviceBuf<f32>,
    zeros: DeviceBuf<f32>,
    invd: u32,
    eps: u32,
}

fn lin(l: &model::Lin) -> GLin {
    GLin { w: DeviceBuf::from_slice(&l.w), b: DeviceBuf::from_slice(&l.b) }
}

fn norm(n: &model::Norm) -> GNorm {
    GNorm { g: DeviceBuf::from_slice(&n.g), b: DeviceBuf::from_slice(&n.b) }
}

/// `C = A·Bᵀ + bias` by 16×16 tiles (`kernels::gemm`): `grid` is the tiles' columns, rows, and heads.
fn gemm(a: u64, b: u64, c: u64, bias: u64, sam: usize, sbn: usize, ldc: usize, k: usize, z: [usize; 3], grid: (usize, usize, usize)) {
    let g = (grid.0 as u32, grid.1 as u32, grid.2 as u32);
    epitome_gpu::launch!(kernels::gemm(a, b, c, bias, sam as u32, sbn as u32, ldc as u32, k as u32, z[0] as u32, z[1] as u32, z[2] as u32), grid = g, block = 64);
}

/// As `gemm`, with the bias along the rows of C.
fn gemm_row_bias(a: u64, b: u64, c: u64, bias: u64, sam: usize, sbn: usize, ldc: usize, k: usize, grid: (usize, usize, usize)) {
    let g = (grid.0 as u32, grid.1 as u32, grid.2 as u32);
    epitome_gpu::launch!(kernels::gemm_row_bias(a, b, c, bias, sam as u32, sbn as u32, ldc as u32, k as u32, 0, 0, 0), grid = g, block = 64);
}

impl GpuModel {
    fn new(m: &Model) -> GpuModel {
        let layers = m
            .layers
            .iter()
            .map(|l| GLayer {
                q: lin(&l.q),
                k: lin(&l.k),
                v: lin(&l.v),
                out: lin(&l.out),
                sa_norm: norm(&l.sa_norm),
                lin1: lin(&l.lin1),
                lin2: lin(&l.lin2),
                out_norm: norm(&l.out_norm),
            })
            .collect();
        // The classifier has 2 outputs: padded to a tile of 16 (zeros).
        let mut w = vec![0f32; 16 * DIM];
        w[..m.classifier.w.len()].copy_from_slice(&m.classifier.w);
        let mut b = vec![0f32; 16];
        b[..m.classifier.b.len()].copy_from_slice(&m.classifier.b);
        let rows = MAX_TOKENS;
        GpuModel {
            words: DeviceBuf::from_slice(&m.words),
            pos: DeviceBuf::from_slice(&m.positions),
            emb_norm: norm(&m.emb_norm),
            layers,
            pre: lin(&m.pre_classifier),
            cls: GLin { w: DeviceBuf::from_slice(&w), b: DeviceBuf::from_slice(&b) },
            ids: DeviceBuf::new(rows),
            x: DeviceBuf::new(rows * DIM),
            q: DeviceBuf::new(rows * DIM),
            k: DeviceBuf::new(rows * DIM),
            vt: DeviceBuf::new(DIM * 64),
            scores: DeviceBuf::new(HEADS as usize * 64 * 64),
            ctx: DeviceBuf::new(rows * DIM),
            attn: DeviceBuf::new(rows * DIM),
            sa: DeviceBuf::new(rows * DIM),
            ff: DeviceBuf::new(rows * FFN),
            ff2: DeviceBuf::new(rows * DIM),
            pre_out: DeviceBuf::new(16 * DIM),
            logits: DeviceBuf::new(16 * 16),
            scratch: DeviceBuf::new(HEADS as usize * 64 * 64),
            zeros: DeviceBuf::new(rows * DIM),
            invd: (1.0f32 / DIM as f32).to_bits(),
            eps: m.cfg.eps.to_bits(),
        }
    }

    fn norm_rows(&self, y: &DeviceBuf<f32>, a: &DeviceBuf<f32>, b: &DeviceBuf<f32>, g: &GNorm, n: usize) {
        epitome_gpu::launch!(kernels::layer_norm(y.addr(), a.addr(), b.addr(), g.g.addr(), g.b.addr(), self.scratch.addr(), self.invd, self.eps), grid = n as u32, block = 64);
    }

    fn forward(&self, ids: &[u32]) -> Result<Output, String> {
        let n = ids.len();
        if n == 0 || n > MAX_TOKENS {
            return Err(format!("{n} tokens: the GPU kernels take 1 to {MAX_TOKENS}"));
        }
        let mt = n.div_ceil(16);
        let np = mt * 16;
        for &id in ids {
            if id as usize >= self.words.len() / DIM {
                return Err(format!("token id {id} is outside the vocabulary"));
            }
        }
        let mut host_ids = vec![0u32; MAX_TOKENS];
        host_ids[..n].copy_from_slice(ids);
        self.ids.upload(&host_ids);

        epitome_gpu::launch!(kernels::embed(self.x.addr(), self.words.addr(), self.pos.addr(), self.ids.addr()), grid = n as u32, block = 64);
        self.norm_rows(&self.x, &self.x, &self.zeros, &self.emb_norm, n);
        let mut hidden = vec![self.read(&self.x, n * DIM)];
        for l in &self.layers {
            let (x, d) = (self.x.addr(), DIM);
            let z0 = [0, 0, 0];
            gemm(x, l.q.w.addr(), self.q.addr(), l.q.b.addr(), d, d, d, d, z0, (d / 16, mt, 1));
            gemm(x, l.k.w.addr(), self.k.addr(), l.k.b.addr(), d, d, d, d, z0, (d / 16, mt, 1));
            // V comes transposed (a row a feature, a column a token): the context's product reads it along the tokens.
            gemm_row_bias(l.v.w.addr(), x, self.vt.addr(), l.v.b.addr(), d, d, 64, d, (mt, d / 16, 1));
            // Scores, a head at a time (z): q·kᵀ over the head's 64 features.
            gemm(self.q.addr(), self.k.addr(), self.scores.addr(), self.zeros.addr(), d, d, 64, 64, [256, 256, 16384], (mt, mt, HEADS as usize));
            epitome_gpu::launch!(kernels::softmax(self.scores.addr(), self.scratch.addr(), n as u32), grid = (n as u32, HEADS), block = 64);
            // The context: probabilities · v, into the head's columns.
            gemm(self.scores.addr(), self.vt.addr(), self.ctx.addr(), self.zeros.addr(), 64, 64, d, np, [16384, 16384, 256], (4, mt, HEADS as usize));
            gemm(self.ctx.addr(), l.out.w.addr(), self.attn.addr(), l.out.b.addr(), d, d, d, d, z0, (d / 16, mt, 1));
            self.norm_rows(&self.sa, &self.x, &self.attn, &l.sa_norm, n);
            gemm(self.sa.addr(), l.lin1.w.addr(), self.ff.addr(), l.lin1.b.addr(), d, d, FFN, d, z0, (FFN / 16, mt, 1));
            epitome_gpu::launch!(kernels::gelu(self.ff.addr(), (FFN * 4) as u32), grid = ((FFN / 64) as u32, n as u32), block = 64);
            gemm(self.ff.addr(), l.lin2.w.addr(), self.ff2.addr(), l.lin2.b.addr(), FFN, FFN, d, FFN, z0, (d / 16, mt, 1));
            self.norm_rows(&self.x, &self.sa, &self.ff2, &l.out_norm, n);
            hidden.push(self.read(&self.x, n * DIM));
        }
        // The classifier reads the first token: a linear layer, ReLU, a linear layer.
        gemm(self.x.addr(), self.pre.w.addr(), self.pre_out.addr(), self.pre.b.addr(), DIM, DIM, DIM, DIM, [0, 0, 0], (DIM / 16, 1, 1));
        epitome_gpu::launch!(kernels::relu(self.pre_out.addr()), grid = (DIM / 64) as u32, block = 64);
        gemm(self.pre_out.addr(), self.cls.w.addr(), self.logits.addr(), self.cls.b.addr(), DIM, DIM, 16, DIM, [0, 0, 0], (1, 1, 1));
        let all = self.read(&self.logits, 16 * 16);
        Ok(Output { hidden, logits: vec![all[0], all[1]] })
    }

    fn read(&self, b: &DeviceBuf<f32>, n: usize) -> Vec<f32> {
        let mut out = vec![0f32; n];
        b.download(&mut out);
        out
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: distilbert-gpu <model dir> \"text\" ...\n       distilbert-gpu <model dir> --check golden.json");
        std::process::exit(2);
    }
    if let Err(e) = run(&args[1], &args[2..]) {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run(dir: &str, rest: &[String]) -> Result<(), String> {
    let tok = Tokenizer::load(&format!("{dir}/vocab.txt"))?;
    let model = Model::load(&format!("{dir}/model.safetensors"), Config::distilbert_base(2))?;
    let t0 = std::time::Instant::now();
    let gpu = GpuModel::new(&model);
    eprintln!("weights on the device: {:.1} s", t0.elapsed().as_secs_f64());
    if rest[0] == "--check" {
        return check(&tok, &gpu, rest.get(1).ok_or("--check needs a file")?);
    }
    for text in rest {
        let ids = tok.encode(text, MAX_TOKENS);
        let t = std::time::Instant::now();
        let out = gpu.forward(&ids)?;
        let p = probabilities(&out.logits);
        let best = if p[1] > p[0] { 1 } else { 0 };
        println!("{text:?}\n  {} ({:.4})  logits [{:.4}, {:.4}]   ({} tokens, {:.1} s)", LABELS[best], p[best], out.logits[0], out.logits[1], ids.len(), t.elapsed().as_secs_f64());
    }
    Ok(())
}

/// Compares ids, logits and hidden states with the reference outputs (`../distilbert/oracle.py`).
fn check(tok: &Tokenizer, gpu: &GpuModel, path: &str) -> Result<(), String> {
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
        if want_ids.len() > MAX_TOKENS {
            println!("skip  {sentence:?}: {} tokens, over the {MAX_TOKENS} the kernels take", want_ids.len());
            continue;
        }
        let t = std::time::Instant::now();
        let out = gpu.forward(&want_ids)?;
        let secs = t.elapsed().as_secs_f64();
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
            println!("ok    {sentence:?}  logits [{:.5}, {:.5}]  worst hidden sum error {worst:.1e}  ({secs:.1} s)", out.logits[0], out.logits[1]);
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

fn nums(case: &Json, key: &str) -> Result<Vec<f64>, String> {
    let a = case.get(key).and_then(Json::as_arr).ok_or(format!("a case has no {key}"))?;
    Ok(a.iter().map(|v| v.as_f64().unwrap_or(f64::NAN)).collect())
}
