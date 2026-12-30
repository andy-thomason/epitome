// clause: 6.8.1
// expect: run
// gcc: yes
// 6.8.1: a label names a statement for goto; its scope is the function;
// (C23) a label may come before a declaration and at the end of a block.
int main(void) {
  int n = 0;
  goto first;
second:
  n += 10;
  goto third;
first:
  n += 1;
  goto second;
third:
  int after = n + 5;               // a label before a declaration: C23
  if (after != 16) return __LINE__;
  goto end;
  n = 99;
end:
  return 0;
}
