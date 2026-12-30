// clause: 6.8.5
// expect: run
// gcc: yes
// 6.8.5: an iteration statement is a block and so is its body: a variable
// declared in the loop or body is new at each iteration.
int main(void) {
  int sum = 0;
  for (int i = 0; i < 3; i++) {
    int fresh = i * 2;           // initialised each time round
    int copy = fresh;
    fresh += 100;
    sum += copy;
  }
  if (sum != 6) return __LINE__;
  int i = 50;
  for (int i = 0; i < 2; i++) { int i = 9; sum += i; }   // the body hides the loop's i
  if (i != 50 || sum != 24) return __LINE__;
  return 0;
}
