// Locals aligned to more than the stack pointer is, in functions that also
// keep values over calls, take arguments on the stack, and have memory of
// a size known only when they run.
extern long see(const void *p, int align);
extern int depth(void);

typedef float v8f __attribute__((vector_size(32)));

long one(void) {
    _Alignas(64) char a[64];
    for (int i = 0; i < 64; i++) a[i] = i;
    return see(a, 64) + a[63];
}

long several(long a, long b, long c, long d, long e, long f, long g, long h) {
    _Alignas(32) long x[4] = {a, b, c, d};
    _Alignas(128) int y[5] = {1, 2, 3, 4, 5};
    char z[3] = {7, 8, 9};
    long s = see(x, 32);
    s += see(y, 128) * e;
    s += see(z, 1) * f;
    return s + g * 1000 + h * 100000 + x[3] + y[4] + z[2] + depth();
}

long variable(int n, long a, long b, long c, long d, long e, long f) {
    _Alignas(64) long x[8] = {0};
    long s = 0;
    for (int i = 1; i <= n; i++) {
        char *p = __builtin_alloca(i * 7);
        char *q = __builtin_alloca_with_align(i * 5, 256 * 8);
        p[0] = i;
        q[0] = -i;
        q[i * 5 - 1] = i;
        x[i & 7] = p[0] + q[i * 5 - 1];
        s += see(p, 16) + see(q, 256) + see(x, 64) + x[i & 7];
    }
    return s + a + b * 2 + c * 3 + d * 4 + e * 5 + f * 6 + depth();
}

long deep(int n) {
    _Alignas(32) char a[40] = {3};
    a[n] = n;
    long s = see(a, 32);
    return n ? s + deep(n - 1) + a[n] : s;
}

// 256-bit vectors spilt and looked at in memory. (As arguments: see
// tests/x86_faults/wide_args.ll.)
void vector(float *p, int i) {
    v8f a;
    __builtin_memcpy(&a, p, sizeof a);
    volatile v8f b = a + 1;
    long s = see((const void *)&b, 32);
    v8f r = b * (float)(s + b[i]);
    __builtin_memcpy(p, &r, sizeof r);
}
