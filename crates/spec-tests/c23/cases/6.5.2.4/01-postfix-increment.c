// clause: 6.5.2.4
// expect: run
// gcc: yes
// 6.5.2.4: the value of x++ is that of x before; the side effect adds 1
// (to a pointer, the size of the object); applies to floating and bool.
int main(void) {
  int x = 5;
  int y = x++;
  if (x != 6 || y != 5) return __LINE__;
  int a[3] = { 1, 2, 3 }; int *p = a;
  int z = *p++;
  if (z != 1 || p != a + 1) return __LINE__;
  double d = 1.5; d--;
  if (d != 0.5) return __LINE__;
  unsigned char u = 255; u++;
  if (u != 0) return __LINE__;
  char c = 'a'; c++;
  if (c != 'b') return __LINE__;
  bool b = false; b++;
  if (b != true) return __LINE__;
  return 0;
}
