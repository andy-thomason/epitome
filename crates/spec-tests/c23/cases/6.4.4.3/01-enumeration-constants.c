// clause: 6.4.4.3
// expect: run
// gcc: yes
// 6.4.4.3: an enumeration constant has type int (when its value fits), is
// an integer constant expression, and can use earlier constants.
enum E { A = 1, B, C = B + 5, D = -3, E_ = sizeof(int) };
int arr[C];
int main(void) {
  if (A != 1 || B != 2 || C != 7 || D != -3 || E_ != 4) return __LINE__;
  if (sizeof(A) != sizeof(int) || sizeof(arr) != 7 * sizeof(int)) return __LINE__;
  switch (7) { case C: break; default: return __LINE__; }
  return 0;
}
