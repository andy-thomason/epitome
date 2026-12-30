// clause: 6.8.6.3
// expect: error
// gcc: yes
// 6.8.6.3: break appears in a loop or switch.
int main(void) {
  break;
  return 0;
}
