// Calls each function of @table with different inputs, and prints what it
// writes.
#include <stdio.h>
#include <string.h>

extern void (*const table[])(void *out, const void *in);
extern const int count;

int main(void) {
    static _Alignas(64) unsigned char in[320], out[192];
    unsigned seed = 1;
    for (int k = 0; k < count; k++) {
        printf("%d:", k);
        for (int round = 0; round < 12; round++) {
            for (unsigned i = 0; i < sizeof in; i++) {
                seed = seed * 1103515245 + 12345;
                in[i] = seed >> 16;
            }
            // Some values near each other, and some small.
            if (round % 3 == 1) memcpy(in + 64, in, 64);
            if (round % 3 == 2)
                for (unsigned i = 0; i < sizeof in; i++) in[i] = i % 8 ? 0 : in[i] % 8;
            if (round > 8) {
                double x = (round - 10) * 3.75;
                memcpy(in, &x, sizeof x);
            }
            memset(out, 0xaa, sizeof out);
            table[k](out, in);
            unsigned long h = 14695981039346656037ul;
            for (unsigned i = 0; i < sizeof out; i++) h = (h ^ out[i]) * 1099511628211ul;
            printf(" %lx", h);
        }
        // (The x87 stack is as it was.)
        long double one = 1;
        printf(" %Lg\n", one + k);
    }
}
