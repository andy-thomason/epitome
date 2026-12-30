// clause: 6.7.2.1
// expect: run
// gcc: yes
// 6.7.2.1: bit-fields: width, signedness, unnamed fields, a zero-width
// field that starts a new unit.
struct F { unsigned a : 3; int b : 5; unsigned : 0; unsigned c : 7; signed d : 1; bool e : 1; };
int main(void) {
  struct F f = { 0 };
  f.a = 9;                 // 9 wraps to 1 in 3 bits
  f.b = -3;
  f.c = 127;
  f.d = 1;                 // one bit, signed: -1
  f.e = 5;                 // bool: 1
  if (f.a != 1 || f.b != -3 || f.c != 127 || f.d != -1 || f.e != 1) return __LINE__;
  f.b++;
  if (f.b != -2 || f.a != 1) return __LINE__;
  if (sizeof(struct F) != 8) return __LINE__;
  return 0;
}
