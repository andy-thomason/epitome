// clause: 6.10.1
// expect: run
// gcc: yes
// 6.10.1: #if, #ifdef, #ifndef, #elif, #else, #endif; the expression is an
// integer constant expression in intmax_t/uintmax_t arithmetic where
// identifiers are 0, defined is an operator, and the groups nest.
#define ONE 1
#define EMPTY
#if ONE + 1 == 2 && !defined(UNDEFINED) && defined ONE && UNDEF_IDENT == 0
int a = 1;
#else
#error wrong
#endif
#if 0
#error skipped
#elif ONE
int b = 2;
#elif 1/0
#error never evaluated
#else
#error nor this
#endif
#ifdef ONE
int c = 3;
#endif
#ifndef MISSING
int d = 4;
#endif
#if -1 > 0u
int e = 5;
#endif
#if (2 || 1/0) && !(0 && 1/0)
int f = 6;
#endif
#if 'a' == 97 && 0x10 == 16 && 010 == 8 && (1 ? 2 : 3) == 2 && (3 > 2 > 1) == 0
int g = 7;
#endif
#if 0
#if 1
#error nested skipped
#else
#error nested skipped too
#endif
#endif
#if true && !false
int h = 8;
#endif
int main(void) { return a + b + c + d + e + f + g + h == 36 ? 0 : __LINE__; }
