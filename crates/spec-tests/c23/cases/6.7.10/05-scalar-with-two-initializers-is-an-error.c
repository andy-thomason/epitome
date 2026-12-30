// clause: 6.7.10
// expect: error
// gcc: yes
// 6.7.10: a scalar's brace-enclosed initialiser has one expression.
int main(void) {
  int x = { 1, 2 };
  return x;
}
