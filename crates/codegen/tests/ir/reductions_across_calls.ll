; Reductions of vectors that live across a call, so come back from a spill
; slot: `smaxv` and the rest have no form that reads memory (a plain load
; was once taken for one).
target triple = "arm64-apple-macosx14.0.0"
declare void @clobber()
declare i32 @llvm.vector.reduce.add.v4i32(<4 x i32>)

define i32 @add_v4i32(ptr %p) noinline {
  %v = load <4 x i32>, ptr %p
  call void @clobber()
  %r = call i32 @llvm.vector.reduce.add.v4i32(<4 x i32> %v)
  ret i32 %r
}
declare i32 @llvm.vector.reduce.smax.v4i32(<4 x i32>)

define i32 @smax_v4i32(ptr %p) noinline {
  %v = load <4 x i32>, ptr %p
  call void @clobber()
  %r = call i32 @llvm.vector.reduce.smax.v4i32(<4 x i32> %v)
  ret i32 %r
}
declare i32 @llvm.vector.reduce.smin.v4i32(<4 x i32>)

define i32 @smin_v4i32(ptr %p) noinline {
  %v = load <4 x i32>, ptr %p
  call void @clobber()
  %r = call i32 @llvm.vector.reduce.smin.v4i32(<4 x i32> %v)
  ret i32 %r
}
declare i32 @llvm.vector.reduce.umax.v4i32(<4 x i32>)

define i32 @umax_v4i32(ptr %p) noinline {
  %v = load <4 x i32>, ptr %p
  call void @clobber()
  %r = call i32 @llvm.vector.reduce.umax.v4i32(<4 x i32> %v)
  ret i32 %r
}
declare i32 @llvm.vector.reduce.umin.v4i32(<4 x i32>)

define i32 @umin_v4i32(ptr %p) noinline {
  %v = load <4 x i32>, ptr %p
  call void @clobber()
  %r = call i32 @llvm.vector.reduce.umin.v4i32(<4 x i32> %v)
  ret i32 %r
}
declare i16 @llvm.vector.reduce.add.v8i16(<8 x i16>)

define i16 @add_v8i16(ptr %p) noinline {
  %v = load <8 x i16>, ptr %p
  call void @clobber()
  %r = call i16 @llvm.vector.reduce.add.v8i16(<8 x i16> %v)
  ret i16 %r
}
declare i16 @llvm.vector.reduce.smax.v8i16(<8 x i16>)

define i16 @smax_v8i16(ptr %p) noinline {
  %v = load <8 x i16>, ptr %p
  call void @clobber()
  %r = call i16 @llvm.vector.reduce.smax.v8i16(<8 x i16> %v)
  ret i16 %r
}
declare i16 @llvm.vector.reduce.smin.v8i16(<8 x i16>)

define i16 @smin_v8i16(ptr %p) noinline {
  %v = load <8 x i16>, ptr %p
  call void @clobber()
  %r = call i16 @llvm.vector.reduce.smin.v8i16(<8 x i16> %v)
  ret i16 %r
}
declare i16 @llvm.vector.reduce.umax.v8i16(<8 x i16>)

define i16 @umax_v8i16(ptr %p) noinline {
  %v = load <8 x i16>, ptr %p
  call void @clobber()
  %r = call i16 @llvm.vector.reduce.umax.v8i16(<8 x i16> %v)
  ret i16 %r
}
declare i16 @llvm.vector.reduce.umin.v8i16(<8 x i16>)

define i16 @umin_v8i16(ptr %p) noinline {
  %v = load <8 x i16>, ptr %p
  call void @clobber()
  %r = call i16 @llvm.vector.reduce.umin.v8i16(<8 x i16> %v)
  ret i16 %r
}
declare i8 @llvm.vector.reduce.add.v16i8(<16 x i8>)

define i8 @add_v16i8(ptr %p) noinline {
  %v = load <16 x i8>, ptr %p
  call void @clobber()
  %r = call i8 @llvm.vector.reduce.add.v16i8(<16 x i8> %v)
  ret i8 %r
}
declare i8 @llvm.vector.reduce.smax.v16i8(<16 x i8>)

define i8 @smax_v16i8(ptr %p) noinline {
  %v = load <16 x i8>, ptr %p
  call void @clobber()
  %r = call i8 @llvm.vector.reduce.smax.v16i8(<16 x i8> %v)
  ret i8 %r
}
declare i8 @llvm.vector.reduce.smin.v16i8(<16 x i8>)

define i8 @smin_v16i8(ptr %p) noinline {
  %v = load <16 x i8>, ptr %p
  call void @clobber()
  %r = call i8 @llvm.vector.reduce.smin.v16i8(<16 x i8> %v)
  ret i8 %r
}
declare i8 @llvm.vector.reduce.umax.v16i8(<16 x i8>)

define i8 @umax_v16i8(ptr %p) noinline {
  %v = load <16 x i8>, ptr %p
  call void @clobber()
  %r = call i8 @llvm.vector.reduce.umax.v16i8(<16 x i8> %v)
  ret i8 %r
}
declare i8 @llvm.vector.reduce.umin.v16i8(<16 x i8>)

define i8 @umin_v16i8(ptr %p) noinline {
  %v = load <16 x i8>, ptr %p
  call void @clobber()
  %r = call i8 @llvm.vector.reduce.umin.v16i8(<16 x i8> %v)
  ret i8 %r
}
declare i64 @llvm.vector.reduce.add.v2i64(<2 x i64>)

define i64 @add_v2i64(ptr %p) noinline {
  %v = load <2 x i64>, ptr %p
  call void @clobber()
  %r = call i64 @llvm.vector.reduce.add.v2i64(<2 x i64> %v)
  ret i64 %r
}
declare i64 @llvm.vector.reduce.smax.v2i64(<2 x i64>)

define i64 @smax_v2i64(ptr %p) noinline {
  %v = load <2 x i64>, ptr %p
  call void @clobber()
  %r = call i64 @llvm.vector.reduce.smax.v2i64(<2 x i64> %v)
  ret i64 %r
}
declare i64 @llvm.vector.reduce.smin.v2i64(<2 x i64>)

define i64 @smin_v2i64(ptr %p) noinline {
  %v = load <2 x i64>, ptr %p
  call void @clobber()
  %r = call i64 @llvm.vector.reduce.smin.v2i64(<2 x i64> %v)
  ret i64 %r
}
declare i64 @llvm.vector.reduce.umax.v2i64(<2 x i64>)

define i64 @umax_v2i64(ptr %p) noinline {
  %v = load <2 x i64>, ptr %p
  call void @clobber()
  %r = call i64 @llvm.vector.reduce.umax.v2i64(<2 x i64> %v)
  ret i64 %r
}
declare i64 @llvm.vector.reduce.umin.v2i64(<2 x i64>)

define i64 @umin_v2i64(ptr %p) noinline {
  %v = load <2 x i64>, ptr %p
  call void @clobber()
  %r = call i64 @llvm.vector.reduce.umin.v2i64(<2 x i64> %v)
  ret i64 %r
}
declare i16 @llvm.vector.reduce.add.v4i16(<4 x i16>)

define i16 @add_v4i16(ptr %p) noinline {
  %v = load <4 x i16>, ptr %p
  call void @clobber()
  %r = call i16 @llvm.vector.reduce.add.v4i16(<4 x i16> %v)
  ret i16 %r
}
declare i16 @llvm.vector.reduce.smax.v4i16(<4 x i16>)

define i16 @smax_v4i16(ptr %p) noinline {
  %v = load <4 x i16>, ptr %p
  call void @clobber()
  %r = call i16 @llvm.vector.reduce.smax.v4i16(<4 x i16> %v)
  ret i16 %r
}
declare i16 @llvm.vector.reduce.smin.v4i16(<4 x i16>)

define i16 @smin_v4i16(ptr %p) noinline {
  %v = load <4 x i16>, ptr %p
  call void @clobber()
  %r = call i16 @llvm.vector.reduce.smin.v4i16(<4 x i16> %v)
  ret i16 %r
}
declare i16 @llvm.vector.reduce.umax.v4i16(<4 x i16>)

define i16 @umax_v4i16(ptr %p) noinline {
  %v = load <4 x i16>, ptr %p
  call void @clobber()
  %r = call i16 @llvm.vector.reduce.umax.v4i16(<4 x i16> %v)
  ret i16 %r
}
declare i16 @llvm.vector.reduce.umin.v4i16(<4 x i16>)

define i16 @umin_v4i16(ptr %p) noinline {
  %v = load <4 x i16>, ptr %p
  call void @clobber()
  %r = call i16 @llvm.vector.reduce.umin.v4i16(<4 x i16> %v)
  ret i16 %r
}
declare i8 @llvm.vector.reduce.add.v8i8(<8 x i8>)

define i8 @add_v8i8(ptr %p) noinline {
  %v = load <8 x i8>, ptr %p
  call void @clobber()
  %r = call i8 @llvm.vector.reduce.add.v8i8(<8 x i8> %v)
  ret i8 %r
}
declare i8 @llvm.vector.reduce.smax.v8i8(<8 x i8>)

define i8 @smax_v8i8(ptr %p) noinline {
  %v = load <8 x i8>, ptr %p
  call void @clobber()
  %r = call i8 @llvm.vector.reduce.smax.v8i8(<8 x i8> %v)
  ret i8 %r
}
declare i8 @llvm.vector.reduce.smin.v8i8(<8 x i8>)

define i8 @smin_v8i8(ptr %p) noinline {
  %v = load <8 x i8>, ptr %p
  call void @clobber()
  %r = call i8 @llvm.vector.reduce.smin.v8i8(<8 x i8> %v)
  ret i8 %r
}
declare i8 @llvm.vector.reduce.umax.v8i8(<8 x i8>)

define i8 @umax_v8i8(ptr %p) noinline {
  %v = load <8 x i8>, ptr %p
  call void @clobber()
  %r = call i8 @llvm.vector.reduce.umax.v8i8(<8 x i8> %v)
  ret i8 %r
}
declare i8 @llvm.vector.reduce.umin.v8i8(<8 x i8>)

define i8 @umin_v8i8(ptr %p) noinline {
  %v = load <8 x i8>, ptr %p
  call void @clobber()
  %r = call i8 @llvm.vector.reduce.umin.v8i8(<8 x i8> %v)
  ret i8 %r
}
declare float @llvm.vector.reduce.fmax.v4f32(<4 x float>)

define float @fmax_v4f32(ptr %p) noinline {
  %v = load <4 x float>, ptr %p
  call void @clobber()
  %r = call float @llvm.vector.reduce.fmax.v4f32(<4 x float> %v)
  ret float %r
}
declare float @llvm.vector.reduce.fmin.v4f32(<4 x float>)

define float @fmin_v4f32(ptr %p) noinline {
  %v = load <4 x float>, ptr %p
  call void @clobber()
  %r = call float @llvm.vector.reduce.fmin.v4f32(<4 x float> %v)
  ret float %r
}

define void @f(ptr %in, ptr %out) {
  %r0 = call i32 @add_v4i32(ptr %in)
  %o0 = getelementptr i64, ptr %out, i64 0
  store i32 %r0, ptr %o0
  %r1 = call i32 @smax_v4i32(ptr %in)
  %o1 = getelementptr i64, ptr %out, i64 1
  store i32 %r1, ptr %o1
  %r2 = call i32 @smin_v4i32(ptr %in)
  %o2 = getelementptr i64, ptr %out, i64 2
  store i32 %r2, ptr %o2
  %r3 = call i32 @umax_v4i32(ptr %in)
  %o3 = getelementptr i64, ptr %out, i64 3
  store i32 %r3, ptr %o3
  %r4 = call i32 @umin_v4i32(ptr %in)
  %o4 = getelementptr i64, ptr %out, i64 4
  store i32 %r4, ptr %o4
  %r5 = call i16 @add_v8i16(ptr %in)
  %o5 = getelementptr i64, ptr %out, i64 5
  store i16 %r5, ptr %o5
  %r6 = call i16 @smax_v8i16(ptr %in)
  %o6 = getelementptr i64, ptr %out, i64 6
  store i16 %r6, ptr %o6
  %r7 = call i16 @smin_v8i16(ptr %in)
  %o7 = getelementptr i64, ptr %out, i64 7
  store i16 %r7, ptr %o7
  %r8 = call i16 @umax_v8i16(ptr %in)
  %o8 = getelementptr i64, ptr %out, i64 8
  store i16 %r8, ptr %o8
  %r9 = call i16 @umin_v8i16(ptr %in)
  %o9 = getelementptr i64, ptr %out, i64 9
  store i16 %r9, ptr %o9
  %r10 = call i8 @add_v16i8(ptr %in)
  %o10 = getelementptr i64, ptr %out, i64 10
  store i8 %r10, ptr %o10
  %r11 = call i8 @smax_v16i8(ptr %in)
  %o11 = getelementptr i64, ptr %out, i64 11
  store i8 %r11, ptr %o11
  %r12 = call i8 @smin_v16i8(ptr %in)
  %o12 = getelementptr i64, ptr %out, i64 12
  store i8 %r12, ptr %o12
  %r13 = call i8 @umax_v16i8(ptr %in)
  %o13 = getelementptr i64, ptr %out, i64 13
  store i8 %r13, ptr %o13
  %r14 = call i8 @umin_v16i8(ptr %in)
  %o14 = getelementptr i64, ptr %out, i64 14
  store i8 %r14, ptr %o14
  %r15 = call i64 @add_v2i64(ptr %in)
  %o15 = getelementptr i64, ptr %out, i64 15
  store i64 %r15, ptr %o15
  %r16 = call i64 @smax_v2i64(ptr %in)
  %o16 = getelementptr i64, ptr %out, i64 16
  store i64 %r16, ptr %o16
  %r17 = call i64 @smin_v2i64(ptr %in)
  %o17 = getelementptr i64, ptr %out, i64 17
  store i64 %r17, ptr %o17
  %r18 = call i64 @umax_v2i64(ptr %in)
  %o18 = getelementptr i64, ptr %out, i64 18
  store i64 %r18, ptr %o18
  %r19 = call i64 @umin_v2i64(ptr %in)
  %o19 = getelementptr i64, ptr %out, i64 19
  store i64 %r19, ptr %o19
  %r20 = call i16 @add_v4i16(ptr %in)
  %o20 = getelementptr i64, ptr %out, i64 20
  store i16 %r20, ptr %o20
  %r21 = call i16 @smax_v4i16(ptr %in)
  %o21 = getelementptr i64, ptr %out, i64 21
  store i16 %r21, ptr %o21
  %r22 = call i16 @smin_v4i16(ptr %in)
  %o22 = getelementptr i64, ptr %out, i64 22
  store i16 %r22, ptr %o22
  %r23 = call i16 @umax_v4i16(ptr %in)
  %o23 = getelementptr i64, ptr %out, i64 23
  store i16 %r23, ptr %o23
  %r24 = call i16 @umin_v4i16(ptr %in)
  %o24 = getelementptr i64, ptr %out, i64 24
  store i16 %r24, ptr %o24
  %r25 = call i8 @add_v8i8(ptr %in)
  %o25 = getelementptr i64, ptr %out, i64 25
  store i8 %r25, ptr %o25
  %r26 = call i8 @smax_v8i8(ptr %in)
  %o26 = getelementptr i64, ptr %out, i64 26
  store i8 %r26, ptr %o26
  %r27 = call i8 @smin_v8i8(ptr %in)
  %o27 = getelementptr i64, ptr %out, i64 27
  store i8 %r27, ptr %o27
  %r28 = call i8 @umax_v8i8(ptr %in)
  %o28 = getelementptr i64, ptr %out, i64 28
  store i8 %r28, ptr %o28
  %r29 = call i8 @umin_v8i8(ptr %in)
  %o29 = getelementptr i64, ptr %out, i64 29
  store i8 %r29, ptr %o29
  %r30 = call float @fmax_v4f32(ptr %in)
  %o30 = getelementptr i64, ptr %out, i64 30
  store float %r30, ptr %o30
  %r31 = call float @fmin_v4f32(ptr %in)
  %o31 = getelementptr i64, ptr %out, i64 31
  store float %r31, ptr %o31
  ret void
}
