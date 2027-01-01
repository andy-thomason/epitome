// Drives variadic_after_struct.ll.
#include <stdio.h>
typedef struct { double a, b, c; } hfa;
typedef struct { long a, b; } pair;
double floats(double, double, double, double, double, double, hfa, ...);
long ints(long, long, long, long, long, long, long, pair, ...);
double both(pair, double, hfa, hfa, hfa, ...);
int main(void) {
  printf("%g\n", floats(1, 2, 3, 4, 5, 6, (hfa){7, 8, 0.5}, 2.0, 4.0));
  printf("%ld\n", ints(1, 2, 3, 4, 5, 6, 7, (pair){8, 9}, 2L, 4));
  printf("%g\n", both((pair){1, 2}, 3, (hfa){4, 5, 6}, (hfa){7, 8, 9}, (hfa){0.25, 11, 12}, 2.0, 4, 6.0));
  return 0;
}
