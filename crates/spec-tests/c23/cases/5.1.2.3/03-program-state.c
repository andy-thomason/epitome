// clause: 5.1.2.3
// expect: run
// gcc: yes
// 5.1.2.3: the values of objects at the end of each full expression are
// those the side effects left.
int main(void) {
  int a = 1, b = 2;
  a = b; b = a + 1;
  if (a != 2 || b != 3) return __LINE__;
  int arr[3] = {0, 0, 0};
  int i = 0;
  arr[i] = i + 1;
  i++;
  arr[i] = i + 1;
  if (arr[0] != 1 || arr[1] != 2 || arr[2] != 0) return __LINE__;
  return 0;
}
