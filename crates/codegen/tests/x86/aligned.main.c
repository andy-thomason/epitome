#include <stdio.h>
#include <unwind.h>

long one(void);
long several(long, long, long, long, long, long, long, long);
long variable(int, long, long, long, long, long, long);
long deep(int);
void vector(float *, int);

long see(const void *p, int align) {
    if ((unsigned long)p % align) printf("misaligned (%d)\n", align);
    return *(const signed char *)p;
}

// How many frames up main is: what each function says of its own is right.
static _Unwind_Reason_Code step(struct _Unwind_Context *c, void *n) {
    extern int main(void);
    ++*(int *)n;
    return _Unwind_FindEnclosingFunction((void *)_Unwind_GetIP(c)) == (void *)main ? _URC_NORMAL_STOP : _URC_NO_REASON;
}
int depth(void) {
    int n = 0;
    _Unwind_Backtrace(step, &n);
    return n;
}

int main(void) {
    // At each alignment of the stack's that a caller may leave.
    for (int k = 0; k < 9; k++) {
        volatile char *p = __builtin_alloca(k * 16 + 1);
        p[0] = k;
        printf("%ld %ld %ld %ld\n", one(), several(1, 2, 3, 4, 5, 6, 7, k), variable(9, 1, 2, 3, 4, 5, k), deep(5));
        float v[8] = {1, 2, 3, 4, 5, 6, 7, k};
        vector(v, k & 7);
        for (int i = 0; i < 8; i++) printf("%g ", v[i]);
        printf("\n");
    }
}
