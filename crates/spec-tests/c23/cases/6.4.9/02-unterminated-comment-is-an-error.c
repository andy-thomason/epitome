// clause: 6.4.9
// expect: error
// gcc: yes
// 6.4.9: a comment that is never closed is an error.
int main(void) {
  return 0; /* never closed
}
