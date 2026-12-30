// clause: 6.2.7
// expect: run
// gcc: yes
// 6.2.7: two declarations with compatible types give a composite type:
// an incomplete array type is completed, and a parameter list added.
extern int a[];
extern int a[3];
int a[3] = { 1, 2, 3 };
int f();
int f(void);
int f(void) { return 1; }
int g(int (*)[]);
int g(int (*p)[4]) { return (*p)[3]; }
int main(void) {
  if (sizeof a != 3 * sizeof(int)) return __LINE__;
  int arr[4] = { 0, 0, 0, 9 };
  if (g(&arr) != 9 || f() != 1) return __LINE__;
  return 0;
}
