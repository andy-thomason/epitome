// clause: 6.2.2
// expect: run
// gcc: yes
// 6.2.2: static gives internal linkage; a later declaration without a
// storage class keeps it; extern at block scope names the file-scope object.
static int counter = 5;
static int bump(void);
int bump(void) { return ++counter; }
int shared = 11;
int main(void) {
  extern int shared;
  extern int counter;      // refers to the static one above
  if (bump() != 6 || counter != 6) return __LINE__;
  if (shared != 11) return __LINE__;
  { extern int shared; shared = 12; }
  return shared == 12 ? 0 : __LINE__;
}
