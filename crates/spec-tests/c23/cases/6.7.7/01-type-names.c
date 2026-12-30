// clause: 6.7.7
// expect: run
// gcc: yes
// 6.7.7: a type name is the specifiers and an abstract declarator.
int main(void) {
  if (sizeof(int *) != 8 || sizeof(int[10]) != 40 || sizeof(int *[3]) != 24) return __LINE__;
  if (sizeof(int (*)[3]) != 8 || sizeof(int (*)(void)) != 8 || sizeof(char (*(*)(void))[4]) != 8) return __LINE__;
  int arr[3][4];
  char (*pc)[4] = (char (*)[4])arr;
  if ((void *)pc != (void *)arr) return __LINE__;
  int (*fp)(int, ...) = (int (*)(int, ...))0;
  if (fp) return __LINE__;
  if (sizeof(const volatile unsigned long *const) != 8) return __LINE__;
  return 0;
}
