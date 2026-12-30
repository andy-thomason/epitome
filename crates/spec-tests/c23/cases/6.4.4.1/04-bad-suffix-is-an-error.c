// clause: 6.4.4.1
// expect: error
// gcc: yes
// 6.4.4.1: only the listed suffixes (in either case, in either order for u
// and l) are permitted.
int main(void) {
  return 12abc;
}
