// clause: 6.10
// expect: run
// gcc: yes
// 6.10: a directive starts with # as the first token on a line (comments
// and white space may come before it); a null directive does nothing; an
// unknown directive in a skipped group is not an error.
#define A 1
  #define B 2
/* a comment first */ #define C 3
#  define D 4
#
#if 0
#unknown_directive here
#endif
int main(void) { return A + B + C + D == 10 ? 0 : __LINE__; }
