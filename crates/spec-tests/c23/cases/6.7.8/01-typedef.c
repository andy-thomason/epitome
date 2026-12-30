// clause: 6.7.8
// expect: run
// gcc: yes
// 6.7.8: a typedef name is a synonym, not a new type; typedefs of arrays,
// pointers and functions; one can be redeclared to the same type (C11).
typedef int T;
typedef T T;
typedef int Arr[3];
typedef int (*Fn)(int);
typedef struct Pt { int x, y; } Pt, *PtP;
static int inc(int x) { return x + 1; }
int main(void) {
  T a = 1; int *pa = &a;                         // T is int
  Arr arr = { 1, 2, 3 };
  Fn f = inc;
  Pt p = { 1, 2 }; PtP pp = &p;
  { typedef long T; if (sizeof(T) != 8) return __LINE__; }   // a new T in a block
  if (*pa != 1 || sizeof arr != 12 || f(1) != 2 || pp->y != 2 || sizeof(Pt) != 8) return __LINE__;
  struct Pt same = p;
  return same.x == 1 ? 0 : __LINE__;
}
