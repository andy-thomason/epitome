// clause: 6.5.2.2
// expect: error
// gcc: yes
// 6.5.2.2: with a prototype, the number of arguments must match the parameters.
int f(int a);
int main(void) {
  return f(1, 2);
}
