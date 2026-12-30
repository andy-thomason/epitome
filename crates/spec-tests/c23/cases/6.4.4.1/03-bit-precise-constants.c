// clause: 6.4.4.1
// expect: run
// gcc: no: gcc 13 has no _BitInt
// 6.4.4.1 (C23): the suffix wb makes a _BitInt constant of the least width
// that holds the value (and a sign bit); uwb an unsigned one.
int main(void) {
  if (sizeof(5wb) != 1 || sizeof(5uwb) != 1) return __LINE__;
  if (5wb + 3wb != 8wb) return __LINE__;
  if (_Generic(1wb, _BitInt(2): 1, default: 0) != 1) return __LINE__;
  return 0;
}
