// clause: 6.8.6.1
// expect: run
// gcc: yes
// 6.8.6.1: goto jumps to a label in the function: forward, backward, out
// of nested statements, to a label before a declaration.
int main(void) {
  int n = 0;
again:
  n++;
  if (n < 3) goto again;
  for (int i = 0; i < 10; i++)
    for (int j = 0; j < 10; j++)
      if (i * j == 12) { n += 100; goto out; }
out:
  return n == 103 ? 0 : __LINE__;
}
