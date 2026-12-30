// clause: 6.6
// expect: error
// gcc: yes
// 6.6 and 6.8.4.2: a case label is an integer constant expression.
int main(void) {
  int k = 1;
  switch (k) { case k: return 1; }
  return 0;
}
