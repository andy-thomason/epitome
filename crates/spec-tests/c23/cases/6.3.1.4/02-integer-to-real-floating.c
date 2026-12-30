// clause: 6.3.1.4
// expect: run
// gcc: yes
// 6.3.1.4: an integer converts exactly if the type can represent it, else
// to a nearby representable value.
int main(void) {
  if ((double)16777217 != 16777217.0) return __LINE__;
  if ((float)16777216 != 16777216.0f) return __LINE__;
  if ((float)16777217 != 16777216.0f) return __LINE__;     // rounds to even
  if ((double)9007199254740993LL != 9007199254740992.0) return __LINE__;
  if ((double)(unsigned long long)-1 != 18446744073709551616.0) return __LINE__;
  return 0;
}
