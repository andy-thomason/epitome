; Results of several values, where the convention puts some in rcx, in
; xmm2 and xmm3, on the x87 stack or in memory: the functions.
target triple = "x86_64-unknown-linux-gnu"

define { double, double, double } @r0(i64 %x, ptr %p, double %d) {
  %r = load { double, double, double }, ptr %p, align 1
  ret { double, double, double } %r
}

define { float, double, float, double } @r1(i64 %x, ptr %p, double %d) {
  %r = load { float, double, float, double }, ptr %p, align 1
  ret { float, double, float, double } %r
}

define { i64, i64, i64 } @r2(i64 %x, ptr %p, double %d) {
  %r = load { i64, i64, i64 }, ptr %p, align 1
  ret { i64, i64, i64 } %r
}

define { i32, i32, i32 } @r3(i64 %x, ptr %p, double %d) {
  %r = load { i32, i32, i32 }, ptr %p, align 1
  ret { i32, i32, i32 } %r
}

define [3 x i32] @r4(i64 %x, ptr %p, double %d) {
  %r = load [3 x i32], ptr %p, align 1
  ret [3 x i32] %r
}

define { i128, i32 } @r5(i64 %x, ptr %p, double %d) {
  %r = load { i128, i32 }, ptr %p, align 1
  ret { i128, i32 } %r
}

define { i64, i64, i64, i64 } @r6(i64 %x, ptr %p, double %d) {
  %r = load { i64, i64, i64, i64 }, ptr %p, align 1
  ret { i64, i64, i64, i64 } %r
}

define { { i64, i64 }, i32 } @r7(i64 %x, ptr %p, double %d) {
  %r = load { { i64, i64 }, i32 }, ptr %p, align 1
  ret { { i64, i64 }, i32 } %r
}

define { <4 x float>, double, <4 x float> } @r8(i64 %x, ptr %p, double %d) {
  %r = load { <4 x float>, double, <4 x float> }, ptr %p, align 1
  ret { <4 x float>, double, <4 x float> } %r
}

define { <4 x float>, <4 x float>, double } @r9(i64 %x, ptr %p, double %d) {
  %r = load { <4 x float>, <4 x float>, double }, ptr %p, align 1
  ret { <4 x float>, <4 x float>, double } %r
}

define { <4 x i32>, <4 x i32>, <2 x i64>, <4 x float> } @r10(i64 %x, ptr %p, double %d) {
  %r = load { <4 x i32>, <4 x i32>, <2 x i64>, <4 x float> }, ptr %p, align 1
  ret { <4 x i32>, <4 x i32>, <2 x i64>, <4 x float> } %r
}

define { double, double, double, double, double } @r11(i64 %x, ptr %p, double %d) {
  %r = load { double, double, double, double, double }, ptr %p, align 1
  ret { double, double, double, double, double } %r
}

define { i64, double, ptr, float, i16, double } @r12(i64 %x, ptr %p, double %d) {
  %r = load { i64, double, ptr, float, i16, double }, ptr %p, align 1
  ret { i64, double, ptr, float, i16, double } %r
}

define [4 x i8] @r13(i64 %x, ptr %p, double %d) {
  %r = load [4 x i8], ptr %p, align 1
  ret [4 x i8] %r
}

define <16 x float> @r14(i64 %x, ptr %p, double %d) {
  %r = load <16 x float>, ptr %p, align 1
  ret <16 x float> %r
}

define { i64, i64 } @r15(i64 %x, ptr %p, double %d) {
  %r = load { i64, i64 }, ptr %p, align 1
  ret { i64, i64 } %r
}

define { double, i64 } @r16(i64 %x, ptr %p, double %d) {
  %r = load { double, i64 }, ptr %p, align 1
  ret { double, i64 } %r
}

define [2 x i64] @r17(i64 %x, ptr %p, double %d) {
  %r = load [2 x i64], ptr %p, align 1
  ret [2 x i64] %r
}
