// clause: 6.4.8
// expect: error
// gcc: yes
// 6.4.8: 0x1e+1 is one preprocessing number which is not a valid
// constant, so using it as one is an error.
int main(void) {
  int x = 0x1e+1;
  return x;
}
