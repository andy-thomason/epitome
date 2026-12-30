// clause: 6.8
// expect: run
// gcc: yes
// 6.8: a statement is a compound statement, expression, selection,
// iteration, jump or labeled statement; a selection or iteration statement
// and its body are each blocks, so what they declare ends with them.
int main(void) {
  int total = 0;
  { total += 1; { total += 2; } }
  if (total == 3) { int total = 100; total++; }
  for (int total = 0; total < 2; total++) { int inner = total; (void)inner; }
  while (total < 5) { int total2 = 1; total += total2; }
  switch (total) { case 5: { int sw = 7; total += sw; } }
  if (total != 12) return __LINE__;
  return 0;
}
