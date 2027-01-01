; Arguments wider than the stack pointer's alignment, past the registers
; (256-bit vectors from the ninth on, in 32-byte slots aligned to 32), and
; small aggregates where one register is left: its first half there, the
; other on the stack. Compiled with avx2.
target triple = "x86_64-unknown-linux-gnu"

define void @many(ptr %out, i32 %a, <8 x float> %v0, <8 x float> %v1, <8 x float> %v2, <8 x float> %v3, <8 x float> %v4, <8 x float> %v5, <8 x float> %v6, <8 x float> %v7, <8 x float> %v8, i32 %b, <8 x float> %v9, i64 %c, [2 x i64] %d, [2 x i64] %e, <4 x float> %w, ptr byval([5 x i64]) align 32 %y, <8 x float> %v10) {
  %s0 = fadd <8 x float> %v0, %v8
  %s1 = fmul <8 x float> %v9, %s0
  %s2 = fsub <8 x float> %s1, %v10
  store <8 x float> %s2, ptr %out, align 1
  %o1 = getelementptr i8, ptr %out, i64 32
  store <4 x float> %w, ptr %o1, align 1
  %d0 = extractvalue [2 x i64] %d, 0
  %d1 = extractvalue [2 x i64] %d, 1
  %e0 = extractvalue [2 x i64] %e, 0
  %e1 = extractvalue [2 x i64] %e, 1
  %y4 = getelementptr i64, ptr %y, i64 4
  %yv = load i64, ptr %y4
  %a8 = zext i32 %a to i64
  %b8 = zext i32 %b to i64
  %al = ptrtoint ptr %y to i64
  %am = and i64 %al, 31
  %q0 = getelementptr i8, ptr %out, i64 48
  store i64 %d0, ptr %q0, align 1
  %q1 = getelementptr i8, ptr %out, i64 56
  store i64 %d1, ptr %q1, align 1
  %q2 = getelementptr i8, ptr %out, i64 64
  store i64 %e0, ptr %q2, align 1
  %q3 = getelementptr i8, ptr %out, i64 72
  store i64 %e1, ptr %q3, align 1
  %q4 = getelementptr i8, ptr %out, i64 80
  store i64 %yv, ptr %q4, align 1
  %q5 = getelementptr i8, ptr %out, i64 88
  store i64 %a8, ptr %q5, align 1
  %q6 = getelementptr i8, ptr %out, i64 96
  store i64 %b8, ptr %q6, align 1
  %q7 = getelementptr i8, ptr %out, i64 104
  store i64 %c, ptr %q7, align 1
  %q8 = getelementptr i8, ptr %out, i64 112
  store i64 %am, ptr %q8, align 1
  ret void
}

define i64 @halves(i64 %a, i64 %b, i64 %c, i64 %d, i64 %e, [2 x i64] %f, [2 x i64] %g) {
  %f0 = extractvalue [2 x i64] %f, 0
  %f1 = extractvalue [2 x i64] %f, 1
  %g1 = extractvalue [2 x i64] %g, 1
  %x = shl i64 %f0, 8
  %y = xor i64 %x, %f1
  %z = shl i64 %y, 8
  %r = xor i64 %z, %g1
  ret i64 %r
}
