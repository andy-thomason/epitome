// clause: 6.10.1
// expect: run
// gcc: yes
// 6.10.1 (C23): #elifdef and #elifndef; __has_include with <> and "";
// __has_c_attribute.
#define PRESENT
#if 0
#error one
#elifdef PRESENT
int a = 1;
#else
#error two
#endif
#if 1
#elifndef PRESENT
#error three
#endif
#ifdef UNDEFINED
#elifndef UNDEFINED
int b = 2;
#endif
#if __has_include(<stdio.h>) && !__has_include(<no_such_header_at_all.h>) && __has_include("02-elifdef-and-has-include.c")
int c = 3;
#endif
#ifdef __has_include
int d = 4;
#endif
#if defined(__has_c_attribute) && __has_c_attribute(deprecated)
int e = 5;
#endif
int main(void) { return a + b + c + d + e == 15 ? 0 : __LINE__; }
