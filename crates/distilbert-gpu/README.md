# distilbert-gpu

DistilBERT sentiment classification (`distilbert-base-uncased-finetuned-sst-2-english`) on an
**emulated AMD MI355X (gfx950)**, from one Rust program built by `epitome-rustc`: the host side (files,
tokenizer, weights, printing) is ordinary `std` Rust for the machine you run it on, and the network's
kernels are `asm!` for the GPU, assembled with Epitome's description of the machine and run by
Epitome's emulator of it. Nothing here uses LLVM or ROCm.

```sh
cargo build --release -p epitome-rustc -p epitome-emu-launch
D=/path/to/distilbert-model          # model.safetensors, vocab.txt
target/release/epitome-rustc --std --edition 2024 -o distilbert-gpu crates/distilbert-gpu/main.rs   # ~2 minutes
./distilbert-gpu $D "I loved this film."
#   POSITIVE (0.9999)  logits [-4.3482, 4.6845]   (7 tokens, 0.8 s)
./distilbert-gpu $D --check crates/distilbert/golden.json                  # the 12 Hugging Face reference cases
#   all 12 cases agree
```

It gives the CPU program's answers (`../distilbert`), and Hugging Face's to the 5th digit (hidden
states to about 1e-5; the reference check allows 2e-4). A 7-token sentence takes about 3.4 million
emulated instructions in 77 launches and 0.8 s; the 62-token one 3 s.

## How it is built

- `gen_kernels.py` writes `kernels.rs` (generated, checked in): seven kernels as `asm!`.
  - `gemm`, `gemm_row_bias`: `C = A·Bᵀ + bias` by 16×16 tiles on the matrix unit
    (`v_mfma_f32_16x16x4_f32`; the bias is the accumulator's start). Every linear layer, the attention
    scores (a launch for all 12 heads: `z` is the head) and the context product are this.
  - `embed`, `layer_norm` (with the residual add), `attention` (flash attention: scores, online softmax and context in one launch, keys a tile of 16 at a time), `gelu` (erf by Abramowitz–Stegun
    7.1.26), `relu`: one wave a row, twelve 64-lane chunks a row of 768. A sum across lanes goes
    through memory (the description has no `v_readlane` yet): see `crates/emu/DESIGN.md`.
- `main.rs` reuses the CPU program's modules by `#[path]` (tokenizer, safetensors, JSON, the weights
  loader), uploads the weights once into `epitome_gpu::DeviceBuf`s, and for each sentence launches
  about 11 launches a layer with `epitome_gpu::launch!`.
- V is computed transposed (a row a feature) so that the context product reads it along the tokens.
  Rows are padded to 16; the padding rows hold values that no real row reads.

## Limits

- At most 512 tokens (the model's positions); longer inputs are an error. The attention kernel keeps no row of scores, so the length is not limited by it.
- One sentence at a time; `f32` throughout; the weights are copied to the emulator once (268 MB).
- The matrix unit's register layout is AMD's documented one and is checked against a plain matrix
  multiply, not against silicon.
