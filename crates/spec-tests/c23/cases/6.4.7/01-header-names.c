// clause: 6.4.7
// expect: run
// gcc: yes
// 6.4.7: a header name in <> or "" in an #include, including one made by
// macro replacement.
#define LIMITS <limits.h>
#define STDLIB_H "stdlib.h"
#include <stddef.h>
#include LIMITS
#include STDLIB_H
int main(void) { return INT_MAX == 2147483647 && sizeof(size_t) == 8 ? 0 : __LINE__; }
