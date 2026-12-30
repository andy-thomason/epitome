// clause: 5.1.1.2
// expect: run
// gcc: yes
// 5.1.1.2 phase 3: a comment is replaced by one space character, so it
// separates tokens: x-/**/-1 is x - -1, not the (invalid) x--1.
int main(void) {
  int x = 3;
  int y = x-/**/-1;
  return y == 4 ? 0 : __LINE__;
}
