// clause: 6.10.4.5
// expect: run
// gcc: yes
// 6.10.4.5: a macro is defined from its #define to its #undef or the end;
// it can be redefined after #undef; #undef of a name not defined is fine.
#define V 1
int a = V;
#undef V
#define V 2
int b = V;
#undef V
#undef NEVER_DEFINED
#ifdef V
#error still defined
#endif
#define V(x) ((x) * 10)
int c = V(3);
int main(void) { return a == 1 && b == 2 && c == 30 ? 0 : __LINE__; }
