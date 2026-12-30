// clause: 6.8.5.3
// expect: run
// gcc: yes
// 6.8.5.3: for (init; cond; step) body; init may be a declaration whose
// scope is the loop; every clause may be omitted (an omitted condition is
// true); a comma expression in the clauses.
int main(void) {
  int sum = 0;
  for (int i = 1; i <= 4; i++) sum += i;
  if (sum != 10) return __LINE__;
  int j = 0;
  for (; j < 3; ) j++;
  if (j != 3) return __LINE__;
  int k = 0;
  for (;;) { if (++k == 5) break; }
  if (k != 5) return __LINE__;
  int a, b;
  for (a = 0, b = 10; a < b; a++, b--) ;
  if (a != 5 || b != 5) return __LINE__;
  int count = 0;
  for (int x = 0, y = 3; x < y; x++) count++;
  if (count != 3) return __LINE__;
  return 0;
}
