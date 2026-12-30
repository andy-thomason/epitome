// clause: 6.5.3.2
// expect: error
// gcc: yes
// 6.5.3.2: nor a bit-field.
struct B { int f : 3; } b;
int main(void) {
  int *p = &b.f;
  return p != 0;
}
