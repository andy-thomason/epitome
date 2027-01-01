// 32-bit unsigned integers as floating point, where what is above them in
// their registers is not zero (the main passes them so, as gcc does).
double to_double(unsigned x) { return x; }
float to_float(unsigned x) { return x; }
double low_half(unsigned long x) { return (unsigned)x; }
double sum(unsigned a, unsigned b) { return a + b; }
double narrow(unsigned char a, unsigned short b) { return (double)a + (float)b; }

double array(const unsigned *p, int n) {
    double s = 0;
    for (int i = 0; i < n; i++) s += p[i];
    return s;
}
