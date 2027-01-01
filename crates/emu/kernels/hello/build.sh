#!/bin/sh
# Compiles the kernel for the MI355X and writes its assembly to hello.s.
set -e
cd "$(dirname "$0")"
RUSTFLAGS="-C target-cpu=gfx950" cargo +nightly rustc --release -Zbuild-std=core \
    --target amdgcn-amd-amdhsa -- --emit asm=hello.s
