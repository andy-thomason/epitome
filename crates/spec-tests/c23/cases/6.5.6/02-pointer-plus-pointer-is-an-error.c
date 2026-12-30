// clause: 6.5.6
// expect: error
// gcc: yes
// 6.5.6: two pointers cannot be added.
int main(void) {
  int a[2];
  int *p = a, *q = a + 1;
  return (int)(long)(p + q);
}
