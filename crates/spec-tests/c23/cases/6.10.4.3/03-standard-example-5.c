// clause: 6.10.4.3
// expect: run
// gcc: yes
// 6.10.4.3 (the standard's EXAMPLE 5): ## with empty arguments.
#define t(x,y,z) x ## y ## z
int j[] = { t(1,2,3), t(,4,5), t(6,,7), t(8,9,),
            t(10,,), t(,11,), t(,,12), t(,,) };
int main(void) {
  int expect[] = { 123, 45, 67, 89, 10, 11, 12 };
  if (sizeof j != 7 * sizeof(int)) return __LINE__;           // the last t(,,) is empty
  for (int k = 0; k < 7; k++) if (j[k] != expect[k]) return __LINE__;
  return 0;
}
