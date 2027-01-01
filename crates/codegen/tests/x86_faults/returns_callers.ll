; Results of several values, where the convention puts some in rcx, in
; xmm2 and xmm3, on the x87 stack or in memory: their callers
; (by call, and by invoke), linked with returns.ll compiled by another.
target triple = "x86_64-unknown-linux-gnu"

declare { double, double, double } @r0(i64, ptr, double)
declare { float, double, float, double } @r1(i64, ptr, double)
declare { i64, i64, i64 } @r2(i64, ptr, double)
declare { i32, i32, i32 } @r3(i64, ptr, double)
declare [3 x i32] @r4(i64, ptr, double)
declare { i128, i32 } @r5(i64, ptr, double)
declare { i64, i64, i64, i64 } @r6(i64, ptr, double)
declare { { i64, i64 }, i32 } @r7(i64, ptr, double)
declare { <4 x float>, double, <4 x float> } @r8(i64, ptr, double)
declare { <4 x float>, <4 x float>, double } @r9(i64, ptr, double)
declare { <4 x i32>, <4 x i32>, <2 x i64>, <4 x float> } @r10(i64, ptr, double)
declare { double, double, double, double, double } @r11(i64, ptr, double)
declare { i64, double, ptr, float, i16, double } @r12(i64, ptr, double)
declare [4 x i8] @r13(i64, ptr, double)
declare <16 x float> @r14(i64, ptr, double)
declare { i64, i64 } @r15(i64, ptr, double)
declare { double, i64 } @r16(i64, ptr, double)
declare [2 x i64] @r17(i64, ptr, double)
declare i32 @__gcc_personality_v0(...)

define void @call0(ptr %out, ptr %in) {
  %r = call { double, double, double } @r0(i64 7, ptr %in, double 1.0)
  store { double, double, double } %r, ptr %out, align 1
  %p = getelementptr i8, ptr %in, i64 3
  %q = call { double, double, double } @r0(i64 7, ptr %p, double 1.0)
  %o = getelementptr i8, ptr %out, i64 80
  store { double, double, double } %q, ptr %o, align 1
  ret void
}

define void @invoke0(ptr %out, ptr %in) personality ptr @__gcc_personality_v0 {
  %r = invoke { double, double, double } @r0(i64 7, ptr %in, double 1.0) to label %ok unwind label %bad
bad:
  %e = landingpad { ptr, i32 } cleanup
  resume { ptr, i32 } %e
ok:
  store { double, double, double } %r, ptr %out, align 1
  ret void
}

define void @call1(ptr %out, ptr %in) {
  %r = call { float, double, float, double } @r1(i64 7, ptr %in, double 1.0)
  store { float, double, float, double } %r, ptr %out, align 1
  %p = getelementptr i8, ptr %in, i64 3
  %q = call { float, double, float, double } @r1(i64 7, ptr %p, double 1.0)
  %o = getelementptr i8, ptr %out, i64 80
  store { float, double, float, double } %q, ptr %o, align 1
  ret void
}

define void @invoke1(ptr %out, ptr %in) personality ptr @__gcc_personality_v0 {
  %r = invoke { float, double, float, double } @r1(i64 7, ptr %in, double 1.0) to label %ok unwind label %bad
bad:
  %e = landingpad { ptr, i32 } cleanup
  resume { ptr, i32 } %e
ok:
  store { float, double, float, double } %r, ptr %out, align 1
  ret void
}

define void @call2(ptr %out, ptr %in) {
  %r = call { i64, i64, i64 } @r2(i64 7, ptr %in, double 1.0)
  store { i64, i64, i64 } %r, ptr %out, align 1
  %p = getelementptr i8, ptr %in, i64 3
  %q = call { i64, i64, i64 } @r2(i64 7, ptr %p, double 1.0)
  %o = getelementptr i8, ptr %out, i64 80
  store { i64, i64, i64 } %q, ptr %o, align 1
  ret void
}

define void @invoke2(ptr %out, ptr %in) personality ptr @__gcc_personality_v0 {
  %r = invoke { i64, i64, i64 } @r2(i64 7, ptr %in, double 1.0) to label %ok unwind label %bad
bad:
  %e = landingpad { ptr, i32 } cleanup
  resume { ptr, i32 } %e
ok:
  store { i64, i64, i64 } %r, ptr %out, align 1
  ret void
}

define void @call3(ptr %out, ptr %in) {
  %r = call { i32, i32, i32 } @r3(i64 7, ptr %in, double 1.0)
  store { i32, i32, i32 } %r, ptr %out, align 1
  %p = getelementptr i8, ptr %in, i64 3
  %q = call { i32, i32, i32 } @r3(i64 7, ptr %p, double 1.0)
  %o = getelementptr i8, ptr %out, i64 80
  store { i32, i32, i32 } %q, ptr %o, align 1
  ret void
}

define void @invoke3(ptr %out, ptr %in) personality ptr @__gcc_personality_v0 {
  %r = invoke { i32, i32, i32 } @r3(i64 7, ptr %in, double 1.0) to label %ok unwind label %bad
bad:
  %e = landingpad { ptr, i32 } cleanup
  resume { ptr, i32 } %e
ok:
  store { i32, i32, i32 } %r, ptr %out, align 1
  ret void
}

define void @call4(ptr %out, ptr %in) {
  %r = call [3 x i32] @r4(i64 7, ptr %in, double 1.0)
  store [3 x i32] %r, ptr %out, align 1
  %p = getelementptr i8, ptr %in, i64 3
  %q = call [3 x i32] @r4(i64 7, ptr %p, double 1.0)
  %o = getelementptr i8, ptr %out, i64 80
  store [3 x i32] %q, ptr %o, align 1
  ret void
}

define void @invoke4(ptr %out, ptr %in) personality ptr @__gcc_personality_v0 {
  %r = invoke [3 x i32] @r4(i64 7, ptr %in, double 1.0) to label %ok unwind label %bad
bad:
  %e = landingpad { ptr, i32 } cleanup
  resume { ptr, i32 } %e
ok:
  store [3 x i32] %r, ptr %out, align 1
  ret void
}

define void @call5(ptr %out, ptr %in) {
  %r = call { i128, i32 } @r5(i64 7, ptr %in, double 1.0)
  store { i128, i32 } %r, ptr %out, align 1
  %p = getelementptr i8, ptr %in, i64 3
  %q = call { i128, i32 } @r5(i64 7, ptr %p, double 1.0)
  %o = getelementptr i8, ptr %out, i64 80
  store { i128, i32 } %q, ptr %o, align 1
  ret void
}

define void @invoke5(ptr %out, ptr %in) personality ptr @__gcc_personality_v0 {
  %r = invoke { i128, i32 } @r5(i64 7, ptr %in, double 1.0) to label %ok unwind label %bad
bad:
  %e = landingpad { ptr, i32 } cleanup
  resume { ptr, i32 } %e
ok:
  store { i128, i32 } %r, ptr %out, align 1
  ret void
}

define void @call6(ptr %out, ptr %in) {
  %r = call { i64, i64, i64, i64 } @r6(i64 7, ptr %in, double 1.0)
  store { i64, i64, i64, i64 } %r, ptr %out, align 1
  %p = getelementptr i8, ptr %in, i64 3
  %q = call { i64, i64, i64, i64 } @r6(i64 7, ptr %p, double 1.0)
  %o = getelementptr i8, ptr %out, i64 80
  store { i64, i64, i64, i64 } %q, ptr %o, align 1
  ret void
}

define void @invoke6(ptr %out, ptr %in) personality ptr @__gcc_personality_v0 {
  %r = invoke { i64, i64, i64, i64 } @r6(i64 7, ptr %in, double 1.0) to label %ok unwind label %bad
bad:
  %e = landingpad { ptr, i32 } cleanup
  resume { ptr, i32 } %e
ok:
  store { i64, i64, i64, i64 } %r, ptr %out, align 1
  ret void
}

define void @call7(ptr %out, ptr %in) {
  %r = call { { i64, i64 }, i32 } @r7(i64 7, ptr %in, double 1.0)
  store { { i64, i64 }, i32 } %r, ptr %out, align 1
  %p = getelementptr i8, ptr %in, i64 3
  %q = call { { i64, i64 }, i32 } @r7(i64 7, ptr %p, double 1.0)
  %o = getelementptr i8, ptr %out, i64 80
  store { { i64, i64 }, i32 } %q, ptr %o, align 1
  ret void
}

define void @invoke7(ptr %out, ptr %in) personality ptr @__gcc_personality_v0 {
  %r = invoke { { i64, i64 }, i32 } @r7(i64 7, ptr %in, double 1.0) to label %ok unwind label %bad
bad:
  %e = landingpad { ptr, i32 } cleanup
  resume { ptr, i32 } %e
ok:
  store { { i64, i64 }, i32 } %r, ptr %out, align 1
  ret void
}

define void @call8(ptr %out, ptr %in) {
  %r = call { <4 x float>, double, <4 x float> } @r8(i64 7, ptr %in, double 1.0)
  store { <4 x float>, double, <4 x float> } %r, ptr %out, align 1
  %p = getelementptr i8, ptr %in, i64 3
  %q = call { <4 x float>, double, <4 x float> } @r8(i64 7, ptr %p, double 1.0)
  %o = getelementptr i8, ptr %out, i64 80
  store { <4 x float>, double, <4 x float> } %q, ptr %o, align 1
  ret void
}

define void @invoke8(ptr %out, ptr %in) personality ptr @__gcc_personality_v0 {
  %r = invoke { <4 x float>, double, <4 x float> } @r8(i64 7, ptr %in, double 1.0) to label %ok unwind label %bad
bad:
  %e = landingpad { ptr, i32 } cleanup
  resume { ptr, i32 } %e
ok:
  store { <4 x float>, double, <4 x float> } %r, ptr %out, align 1
  ret void
}

define void @call9(ptr %out, ptr %in) {
  %r = call { <4 x float>, <4 x float>, double } @r9(i64 7, ptr %in, double 1.0)
  store { <4 x float>, <4 x float>, double } %r, ptr %out, align 1
  %p = getelementptr i8, ptr %in, i64 3
  %q = call { <4 x float>, <4 x float>, double } @r9(i64 7, ptr %p, double 1.0)
  %o = getelementptr i8, ptr %out, i64 80
  store { <4 x float>, <4 x float>, double } %q, ptr %o, align 1
  ret void
}

define void @invoke9(ptr %out, ptr %in) personality ptr @__gcc_personality_v0 {
  %r = invoke { <4 x float>, <4 x float>, double } @r9(i64 7, ptr %in, double 1.0) to label %ok unwind label %bad
bad:
  %e = landingpad { ptr, i32 } cleanup
  resume { ptr, i32 } %e
ok:
  store { <4 x float>, <4 x float>, double } %r, ptr %out, align 1
  ret void
}

define void @call10(ptr %out, ptr %in) {
  %r = call { <4 x i32>, <4 x i32>, <2 x i64>, <4 x float> } @r10(i64 7, ptr %in, double 1.0)
  store { <4 x i32>, <4 x i32>, <2 x i64>, <4 x float> } %r, ptr %out, align 1
  %p = getelementptr i8, ptr %in, i64 3
  %q = call { <4 x i32>, <4 x i32>, <2 x i64>, <4 x float> } @r10(i64 7, ptr %p, double 1.0)
  %o = getelementptr i8, ptr %out, i64 80
  store { <4 x i32>, <4 x i32>, <2 x i64>, <4 x float> } %q, ptr %o, align 1
  ret void
}

define void @invoke10(ptr %out, ptr %in) personality ptr @__gcc_personality_v0 {
  %r = invoke { <4 x i32>, <4 x i32>, <2 x i64>, <4 x float> } @r10(i64 7, ptr %in, double 1.0) to label %ok unwind label %bad
bad:
  %e = landingpad { ptr, i32 } cleanup
  resume { ptr, i32 } %e
ok:
  store { <4 x i32>, <4 x i32>, <2 x i64>, <4 x float> } %r, ptr %out, align 1
  ret void
}

define void @call11(ptr %out, ptr %in) {
  %r = call { double, double, double, double, double } @r11(i64 7, ptr %in, double 1.0)
  store { double, double, double, double, double } %r, ptr %out, align 1
  %p = getelementptr i8, ptr %in, i64 3
  %q = call { double, double, double, double, double } @r11(i64 7, ptr %p, double 1.0)
  %o = getelementptr i8, ptr %out, i64 80
  store { double, double, double, double, double } %q, ptr %o, align 1
  ret void
}

define void @invoke11(ptr %out, ptr %in) personality ptr @__gcc_personality_v0 {
  %r = invoke { double, double, double, double, double } @r11(i64 7, ptr %in, double 1.0) to label %ok unwind label %bad
bad:
  %e = landingpad { ptr, i32 } cleanup
  resume { ptr, i32 } %e
ok:
  store { double, double, double, double, double } %r, ptr %out, align 1
  ret void
}

define void @call12(ptr %out, ptr %in) {
  %r = call { i64, double, ptr, float, i16, double } @r12(i64 7, ptr %in, double 1.0)
  store { i64, double, ptr, float, i16, double } %r, ptr %out, align 1
  %p = getelementptr i8, ptr %in, i64 3
  %q = call { i64, double, ptr, float, i16, double } @r12(i64 7, ptr %p, double 1.0)
  %o = getelementptr i8, ptr %out, i64 80
  store { i64, double, ptr, float, i16, double } %q, ptr %o, align 1
  ret void
}

define void @invoke12(ptr %out, ptr %in) personality ptr @__gcc_personality_v0 {
  %r = invoke { i64, double, ptr, float, i16, double } @r12(i64 7, ptr %in, double 1.0) to label %ok unwind label %bad
bad:
  %e = landingpad { ptr, i32 } cleanup
  resume { ptr, i32 } %e
ok:
  store { i64, double, ptr, float, i16, double } %r, ptr %out, align 1
  ret void
}

define void @call13(ptr %out, ptr %in) {
  %r = call [4 x i8] @r13(i64 7, ptr %in, double 1.0)
  store [4 x i8] %r, ptr %out, align 1
  %p = getelementptr i8, ptr %in, i64 3
  %q = call [4 x i8] @r13(i64 7, ptr %p, double 1.0)
  %o = getelementptr i8, ptr %out, i64 80
  store [4 x i8] %q, ptr %o, align 1
  ret void
}

define void @invoke13(ptr %out, ptr %in) personality ptr @__gcc_personality_v0 {
  %r = invoke [4 x i8] @r13(i64 7, ptr %in, double 1.0) to label %ok unwind label %bad
bad:
  %e = landingpad { ptr, i32 } cleanup
  resume { ptr, i32 } %e
ok:
  store [4 x i8] %r, ptr %out, align 1
  ret void
}

define void @call14(ptr %out, ptr %in) {
  %r = call <16 x float> @r14(i64 7, ptr %in, double 1.0)
  store <16 x float> %r, ptr %out, align 1
  %p = getelementptr i8, ptr %in, i64 3
  %q = call <16 x float> @r14(i64 7, ptr %p, double 1.0)
  %o = getelementptr i8, ptr %out, i64 80
  store <16 x float> %q, ptr %o, align 1
  ret void
}

define void @invoke14(ptr %out, ptr %in) personality ptr @__gcc_personality_v0 {
  %r = invoke <16 x float> @r14(i64 7, ptr %in, double 1.0) to label %ok unwind label %bad
bad:
  %e = landingpad { ptr, i32 } cleanup
  resume { ptr, i32 } %e
ok:
  store <16 x float> %r, ptr %out, align 1
  ret void
}

define void @call15(ptr %out, ptr %in) {
  %r = call { i64, i64 } @r15(i64 7, ptr %in, double 1.0)
  store { i64, i64 } %r, ptr %out, align 1
  %p = getelementptr i8, ptr %in, i64 3
  %q = call { i64, i64 } @r15(i64 7, ptr %p, double 1.0)
  %o = getelementptr i8, ptr %out, i64 80
  store { i64, i64 } %q, ptr %o, align 1
  ret void
}

define void @invoke15(ptr %out, ptr %in) personality ptr @__gcc_personality_v0 {
  %r = invoke { i64, i64 } @r15(i64 7, ptr %in, double 1.0) to label %ok unwind label %bad
bad:
  %e = landingpad { ptr, i32 } cleanup
  resume { ptr, i32 } %e
ok:
  store { i64, i64 } %r, ptr %out, align 1
  ret void
}

define void @call16(ptr %out, ptr %in) {
  %r = call { double, i64 } @r16(i64 7, ptr %in, double 1.0)
  store { double, i64 } %r, ptr %out, align 1
  %p = getelementptr i8, ptr %in, i64 3
  %q = call { double, i64 } @r16(i64 7, ptr %p, double 1.0)
  %o = getelementptr i8, ptr %out, i64 80
  store { double, i64 } %q, ptr %o, align 1
  ret void
}

define void @invoke16(ptr %out, ptr %in) personality ptr @__gcc_personality_v0 {
  %r = invoke { double, i64 } @r16(i64 7, ptr %in, double 1.0) to label %ok unwind label %bad
bad:
  %e = landingpad { ptr, i32 } cleanup
  resume { ptr, i32 } %e
ok:
  store { double, i64 } %r, ptr %out, align 1
  ret void
}

define void @call17(ptr %out, ptr %in) {
  %r = call [2 x i64] @r17(i64 7, ptr %in, double 1.0)
  store [2 x i64] %r, ptr %out, align 1
  %p = getelementptr i8, ptr %in, i64 3
  %q = call [2 x i64] @r17(i64 7, ptr %p, double 1.0)
  %o = getelementptr i8, ptr %out, i64 80
  store [2 x i64] %q, ptr %o, align 1
  ret void
}

define void @invoke17(ptr %out, ptr %in) personality ptr @__gcc_personality_v0 {
  %r = invoke [2 x i64] @r17(i64 7, ptr %in, double 1.0) to label %ok unwind label %bad
bad:
  %e = landingpad { ptr, i32 } cleanup
  resume { ptr, i32 } %e
ok:
  store [2 x i64] %r, ptr %out, align 1
  ret void
}

@table = constant [36 x ptr] [ptr @call0, ptr @invoke0, ptr @call1, ptr @invoke1, ptr @call2, ptr @invoke2, ptr @call3, ptr @invoke3, ptr @call4, ptr @invoke4, ptr @call5, ptr @invoke5, ptr @call6, ptr @invoke6, ptr @call7, ptr @invoke7, ptr @call8, ptr @invoke8, ptr @call9, ptr @invoke9, ptr @call10, ptr @invoke10, ptr @call11, ptr @invoke11, ptr @call12, ptr @invoke12, ptr @call13, ptr @invoke13, ptr @call14, ptr @invoke14, ptr @call15, ptr @invoke15, ptr @call16, ptr @invoke16, ptr @call17, ptr @invoke17]
@count = constant i32 36
