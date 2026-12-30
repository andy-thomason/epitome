// clause: 6.10.7
// expect: run
// gcc: yes
// 6.10.7: an unrecognised #pragma is ignored; the standard pragmas
// (STDC FP_CONTRACT, FENV_ACCESS, CX_LIMITED_RANGE) are accepted.
#pragma STDC FP_CONTRACT ON
#pragma STDC FENV_ACCESS OFF
#pragma STDC CX_LIMITED_RANGE DEFAULT
#pragma not_a_known_pragma with some tokens
#pragma once_not_really
#pragma
int main(void) {
#pragma STDC FP_CONTRACT OFF
  double d = 1.5;
  return d == 1.5 ? 0 : __LINE__;
}
