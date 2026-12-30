// clause: 6.4.1
// expect: error
// gcc: yes
// 6.4.1 (C23): bool, true and false are keywords now.
int main(void) {
  int bool = 1;
  return bool;
}
