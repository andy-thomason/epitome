// clause: 6.7.2.5
// expect: error
// gcc: yes
// 6.7.2.5: typeof keeps the qualifiers, so assigning to it is an error.
int main(void) {
  const int c = 4;
  typeof(c) z = 6;
  z = 7;
  return z;
}
