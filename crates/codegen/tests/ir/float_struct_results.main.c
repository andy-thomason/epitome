// Drives float_struct_results.ll.
#include <stdio.h>
typedef struct { double x, y; } point;
typedef struct { point o, s; } rect;
typedef struct { double m[4]; } row;
typedef struct { float m[2]; float n; } three;
rect c_rect(double d) { return (rect){{d, d + 1}, {d + 2, d + 3}}; }
row c_row(double d) { return (row){{d, d * 2, d * 3, d * 4}}; }
three c_three(float d) { return (three){{d, -d}, d * d}; }
rect our_rect(const rect *);
row our_row(const row *);
three our_three(const three *);
void from_c(rect *, row *, three *);
static void show(const char *what, rect r, row w, three t) {
  printf("%s: %g %g %g %g / %g %g %g %g / %g %g %g\n", what, r.o.x, r.o.y, r.s.x, r.s.y, w.m[0], w.m[1], w.m[2],
         w.m[3], t.m[0], t.m[1], t.n);
}
int main(void) {
  rect r = {{1, 2}, {3, 4}};
  row w = {{5, 6, 7, 8}};
  three t = {{9, 10}, 11};
  show("ours", our_rect(&r), our_row(&w), our_three(&t));
  from_c(&r, &w, &t);
  show("C's", r, w, t);
  return 0;
}
