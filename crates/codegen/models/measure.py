#!/usr/bin/env python3
"""Measures latency and reciprocal throughput on the host, in core cycles,
with perf's cycle counter (x86-64 Linux). Minimum of several runs.

Usage: measure.py [cpu-number]
"""
import os, subprocess, sys, tempfile

N, UNROLL, RUNS = 200000, 96, 5
CPU = sys.argv[1] if len(sys.argv) > 1 else '2'
GPR = ['%r8', '%r9', '%r10', '%r11', '%r12', '%r13', '%r14', '%r15']
GPR32 = [r + 'd' for r in GPR]
XMM = ['%%xmm%d' % k for k in range(8)]


def run(tmp, body):
    """Cycles for one pass of `body`."""
    def cycles(lines):
        src = os.path.join(tmp, 'm.s')
        with open(src, 'w') as f:
            f.write('.globl _start\n_start:\n lea buf(%rip), %rsi\n xor %edx, %edx\n')
            f.write(''.join(' mov $1, %s\n' % r for r in GPR))
            f.write(' mov $%d, %%ecx\n.p2align 6\n1:\n' % N)
            f.write(''.join(' %s\n' % x for x in lines))
            f.write(' dec %ecx\n jnz 1b\n mov $60, %eax\n xor %edi, %edi\n syscall\n')
            f.write('.bss\n.p2align 6\nbuf: .zero 4096\n')
        exe = os.path.join(tmp, 'm')
        subprocess.run(['clang', '-nostdlib', '-static', src, '-o', exe], check=True)
        best = None
        for _ in range(RUNS):
            out = subprocess.run(['perf', 'stat', '-x,', '-e', 'cycles:u', 'taskset', '-c', CPU, exe],
                                 capture_output=True, text=True, check=True).stderr
            v = next(int(l.split(',')[0]) for l in out.splitlines() if 'cycles' in l)
            best = v if best is None else min(best, v)
        return best
    return cycles(body) / N


def measure(tmp, lat, thr):
    """`lat` is one instruction depending on itself; `thr` gives the k'th of
    several independent ones."""
    l = run(tmp, [lat] * UNROLL) / UNROLL if lat else None
    t = run(tmp, [thr(k % 8) for k in range(UNROLL)]) / UNROLL
    return l, t


def cases():
    two = lambda m, regs: (m + ' %s, %s' % (regs[0], regs[0]), lambda k: m + ' %s, %s' % (regs[k], regs[k]))
    for m in ['addq', 'xorq', 'imulq']:
        # (xor of a register with itself is a zeroing idiom: use two.)
        yield m + ' r r', m + ' %rdx, %r8', lambda k, m=m: m + ' %%rdx, %s' % GPR[k]
    for m in ['addl', 'imull']:
        yield m + ' r r', m + ' %edx, %r8d', lambda k, m=m: m + ' %%edx, %s' % GPR32[k]
    yield 'addq i r', 'addq $3, %r8', lambda k: 'addq $3, %s' % GPR[k]
    yield 'incq r', 'incq %r8', lambda k: 'incq %s' % GPR[k]
    yield 'shrl i r', 'shrl $3, %r8d', lambda k: 'shrl $3, %s' % GPR32[k]
    yield 'leaq m r', 'leaq 4(%r8), %r8', lambda k: 'leaq 4(%%rsi), %s' % GPR[k]
    yield 'leal m r', 'leal 7(%r8,%r8,2), %r8d', lambda k: 'leal 7(%%rsi,%%rdx,2), %s' % GPR32[k]
    yield 'movq m r', None, lambda k: 'movq 0(%%rsi), %s' % GPR[k]
    yield 'movss m x', None, lambda k: 'movss 0(%%rsi), %s' % XMM[k]
    yield 'movss x m', None, lambda k: 'movss %%xmm0, %d(%%rsi)' % (64 * k)
    for m in ['addss', 'addsd', 'mulss', 'mulsd']:
        yield (m + ' x x',) + two(m, XMM)
    for m in ['vfmadd213ss', 'vfmadd213sd']:
        yield (m + ' x x x', m + ' %xmm9, %xmm9, %xmm0',
               lambda k, m=m: m + ' %%xmm9, %%xmm9, %s' % XMM[k])


with tempfile.TemporaryDirectory() as tmp:
    print('%-22s %8s %12s' % ('form', 'latency', 'rthroughput'))
    for name, lat, thr in cases():
        l, t = measure(tmp, lat, thr)
        print('%-22s %8s %12.2f' % (name, '-' if l is None else '%.2f' % l, t))
    # Load latency: two pointers, each to the other.
    setup = ['lea 64(%rsi), %rax', 'mov %rax, (%rsi)', 'mov %rsi, (%rax)']
    l = (run(tmp, setup + ['mov (%rsi), %rsi'] * UNROLL) - run(tmp, setup)) / UNROLL
    print('%-22s %8.2f' % ('load to use', l))
