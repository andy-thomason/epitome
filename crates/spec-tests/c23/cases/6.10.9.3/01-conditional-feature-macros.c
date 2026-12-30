// clause: 6.10.9.3
// expect: run
// gcc: yes
// 6.10.9.3: a feature macro __STDC_NO_x__ that is not defined means the
// feature is there: so the feature must work.
int main(void) {
#ifndef __STDC_NO_VLA__
  int n = 4; int v[n]; v[3] = 1;
  if (sizeof v != 4 * sizeof(int)) return __LINE__;
#endif
#ifndef __STDC_NO_ATOMICS__
  _Atomic int a = 3; a++;
  if (a != 4) return __LINE__;
#endif
#ifndef __STDC_NO_COMPLEX__
  _Complex double z = 1.0;
  if (sizeof z != 16) return __LINE__;
#endif
#ifndef __STDC_NO_THREADS__
  { extern int thrd_equal(); }
#endif
  return 0;
}
