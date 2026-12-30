// clause: 6.8.4.2
// expect: run
// gcc: yes
// 6.8.4.2: switch on an integer expression (promoted); case labels are
// converted to its type; default can be anywhere; control falls through;
// break leaves; case labels may be inside nested statements (Duff's device).
static int grade(char c) {
  switch (c) {
  case 'a': case 'A': return 4;
  default: return 0;
  case 'b': return 3;
  }
}
static int fall(int v) {
  int r = 0;
  switch (v) { case 1: r += 1; case 2: r += 2; case 3: r += 3; break; case 4: r += 4; }
  return r;
}
static void duff(char *to, const char *from, int count) {
  int n = (count + 3) / 4;
  switch (count % 4) {
  case 0: do { *to++ = *from++;
  case 3:      *to++ = *from++;
  case 2:      *to++ = *from++;
  case 1:      *to++ = *from++;
          } while (--n > 0);
  }
}
int main(void) {
  if (grade('a') != 4 || grade('A') != 4 || grade('b') != 3 || grade('z') != 0) return __LINE__;
  if (fall(1) != 6 || fall(2) != 5 || fall(3) != 3 || fall(4) != 4 || fall(9) != 0) return __LINE__;
  char dst[8] = { 0 };
  duff(dst, "abcdefg", 7);
  if (dst[6] != 'g' || dst[0] != 'a') return __LINE__;
  unsigned char u = 200;
  switch (u) { case 200: break; default: return __LINE__; }
  switch (-1L) { case -1: break; default: return __LINE__; }
  switch (3) { }                                   // no labels: nothing runs
  return 0;
}
