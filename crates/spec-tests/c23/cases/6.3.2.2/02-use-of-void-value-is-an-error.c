// clause: 6.3.2.2
// expect: error
// gcc: yes
// 6.3.2.2: a void expression has no value that can be used.
void nothing(void) {}
int main(void) {
  int x = nothing();
  return x;
}
