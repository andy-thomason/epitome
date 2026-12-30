// clause: 6.4.4
// expect: error
// gcc: yes
// 6.4.4: the value of a constant must be in the range of its type.
int main(void) {
  unsigned long long x = 99999999999999999999999999;
  return (int)x;
}
