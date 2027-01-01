# distilbert

DistilBERT sentiment classification (`distilbert-base-uncased-finetuned-sst-2-english`) on
the CPU, in plain Rust with nothing but `std`: a JSON reader, a safetensors reader, BERT's
tokenizer, and the network. It is written to be built by `rustc` **and** by `epitome-rustc`,
and the two builds give the same answers.

```sh
# The model (about 260 MB): model.safetensors, vocab.txt (config.json says dim 768, 6 layers).
D=/path/to/distilbert-model

cargo build --release -p distilbert
target/release/distilbert $D "I loved this film." "What a dreadful, boring mess."
#   POSITIVE (0.9999)  logits [-4.3482, 4.6845]
#   NEGATIVE (0.9998)  logits [4.7721, -3.8297]

# By Epitome's own compiler:
target/release/epitome-rustc --std --edition 2024 -o distilbert-epitome crates/distilbert/src/main.rs
./distilbert-epitome $D "I loved this film."
```

## Checking it

`oracle.py` runs Hugging Face's model (torch and transformers) on twelve sentences (accents,
CJK, a 120-letter word, an empty string, a long text) and writes `golden.json`: token ids,
logits, and for the embeddings and each layer the sum of the hidden state and its first eight
values. `distilbert <dir> --check golden.json` compares, to 2e-4 (the logits agree to about
1e-5); a layer that disagrees is named.

```sh
DISTILBERT_DIR=$D cargo test --release -p distilbert      # also runs the check above
```

The tokenizer is also checked on one string for each character of the Basic Multilingual Plane
(`oracle_tokens.py` writes them; `--check-tokens file 115`). It agrees on all but 115: the
characters Unicode assigned after the reference tokenizer's tables (U+2E43 to U+2E5D, U+1ABF to
U+1ACE, and so on). Python's `unicodedata` is the source of `src/unicode_tables.rs`
(`gen_unicode.py`): which characters are marks, punctuation or controls, and what each
decomposes to once marks are removed.

## What is not done

- One sequence at a time, with no padding or mask, and no batching.
- Sums are `f32` in order; the matrix multiplies are plain loops (a 12-token sentence takes
  about 0.25 s built by rustc).
- Special tokens written in the text (`[MASK]`) are split like other text.
