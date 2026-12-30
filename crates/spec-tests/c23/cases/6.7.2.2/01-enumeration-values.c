// clause: 6.7.2.2
// expect: run
// gcc: yes
// 6.7.2.2: enumerators count up from 0 or from the previous value; an
// enumerator is visible after its own definition.
enum A { A0, A1, A2 };
enum B { B5 = 5, B6, B10 = 10, B11 };
enum C { C0 = -1, C1 = C0 + 2, C2 = sizeof(enum A) };
enum D { D_ = 1, D2 = D_ + D_, D3 };
int main(void) {
  if (A0 != 0 || A1 != 1 || A2 != 2 || B5 != 5 || B6 != 6 || B10 != 10 || B11 != 11) return __LINE__;
  if (C0 != -1 || C1 != 1 || C2 != 4 || D2 != 2 || D3 != 3) return __LINE__;
  enum A a = A2;
  if (a != 2) return __LINE__;
  return 0;
}
