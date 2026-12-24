"""Reference outputs for the Rust DistilBERT: Hugging Face's model on a set of sentences.

    python3 oracle.py <model dir> golden.json

Needs torch and transformers. For each sentence it records the token ids, the logits,
and (for the embeddings and each of the six layers) the sum of the hidden state and its
first eight values for the first token: enough to find which layer first disagrees.
"""
import json
import sys

import torch
from transformers import AutoModelForSequenceClassification, AutoTokenizer

SENTENCES = [
    "I loved this film.",
    "This movie was a complete waste of time.",
    "The service was slow, but the food was excellent!",
    "It's not bad.",
    "Café au lait, naïve façade, Zoë's résumé",
    "UPPER and lower CASE   with   extra   spaces\tand\ttabs",
    "Costs $5.99 (approx.) -- really?!",
    "supercalifragilisticexpialidocious unbelievability",
    "東京は日本の首都です。",
    "a" * 120,
    "The quick brown fox jumps over the lazy dog. " * 6,
    "",
]

model_dir, out = sys.argv[1], sys.argv[2]
tok = AutoTokenizer.from_pretrained(model_dir)
model = AutoModelForSequenceClassification.from_pretrained(model_dir).eval()
cases = []
with torch.no_grad():
    for text in SENTENCES:
        enc = tok(text, return_tensors="pt", truncation=True, max_length=512)
        r = model(**enc, output_hidden_states=True)
        hs = [h[0] for h in r.hidden_states]
        cases.append({
            "text": text,
            "tokens": tok.convert_ids_to_tokens(enc["input_ids"][0]),
            "ids": enc["input_ids"][0].tolist(),
            "logits": r.logits[0].tolist(),
            "hidden_sums": [float(h.double().sum()) for h in hs],
            "hidden_first": [h[0, :8].tolist() for h in hs],
        })
json.dump(cases, open(out, "w"), ensure_ascii=False, indent=1)
print(f"{len(cases)} cases written to {out}")
for c in cases:
    print(f"{c['logits'][0]:8.4f} {c['logits'][1]:8.4f}  {len(c['ids']):4d} tokens  {c['text'][:50]!r}")
