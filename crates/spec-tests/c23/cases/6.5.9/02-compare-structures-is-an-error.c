// clause: 6.5.9
// expect: error
// gcc: yes
// 6.5.9: structures cannot be compared with ==.
struct S { int a; };
int main(void) {
  struct S a = { 1 }, b = { 1 };
  return a == b;
}
