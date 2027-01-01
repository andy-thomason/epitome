#include <stdio.h>

double to_double(unsigned);
float to_float(unsigned);
double low_half(unsigned long);
double sum(unsigned, unsigned);
double narrow(unsigned char, unsigned short);
double array(const unsigned *, int);

// As functions of whole registers.
typedef double D1(unsigned long);
typedef float F1(unsigned long);
typedef double D2(unsigned long, unsigned long);

int main(void) {
    static const unsigned long v[] = {0, 1, 0x7fffffff, 0x80000000, 0xffffffff, 0xdeadbeef00000005, 0xffffffff80000001,
                                      0x123456789abcdef0};
    D1 *volatile d = (D1 *)to_double;
    F1 *volatile f = (F1 *)to_float;
    D2 *volatile s = (D2 *)sum;
    unsigned a[9];
    for (int i = 0; i < 8; i++) {
        printf("%.1f %.1f %.1f %.1f\n", d(v[i]), f(v[i]), low_half(v[i]), s(v[i], v[7 - i]));
        a[i] = v[i];
    }
    printf("%.1f %.1f\n", narrow(200, 60000), array(a, 8));
}
