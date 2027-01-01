"""Token ids from Hugging Face's tokenizer for one string per character of the Basic
Multilingual Plane, to check the Rust tokenizer's Unicode handling.

    python3 oracle_tokens.py <model dir> cases.json
    distilbert <model dir> --check-tokens cases.json 115

Each string is `ab<c>cd <c>`: the character inside a word and after a space.
"""
import json
import sys

from transformers import AutoTokenizer

tok = AutoTokenizer.from_pretrained(sys.argv[1])
cases = []
for cp in range(0x20, 0x10000):
    if 0xD800 <= cp < 0xE000:
        continue
    text = f"ab{chr(cp)}cd {chr(cp)}"
    cases.append({"text": text, "ids": tok(text)["input_ids"]})
json.dump(cases, open(sys.argv[2], "w"), ensure_ascii=False)
print(f"{len(cases)} cases written to {sys.argv[2]}")
