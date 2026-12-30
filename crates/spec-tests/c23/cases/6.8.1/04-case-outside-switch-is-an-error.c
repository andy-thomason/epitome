// clause: 6.8.1
// expect: error
// gcc: yes
// 6.8.1: a case label appears only in a switch.
int main(void) {
  case 1: return 0;
}
