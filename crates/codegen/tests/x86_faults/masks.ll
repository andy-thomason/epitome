; Masks whose lanes are of different widths, or of none (constants, splats
; and integers' bits), combined, chosen between, merged by phis and used.
; Each function reads %in and writes %out (table_main.c calls them).
target triple = "x86_64-unknown-linux-gnu"

declare { <8 x i32>, <8 x i1> } @llvm.sadd.with.overflow.v8i32(<8 x i32>, <8 x i32>)
declare { <8 x i32>, <8 x i1> } @llvm.umul.with.overflow.v8i32(<8 x i32>, <8 x i32>)
declare { <16 x i16>, <16 x i1> } @llvm.sadd.with.overflow.v16i16(<16 x i16>, <16 x i16>)
declare { <16 x i16>, <16 x i1> } @llvm.umul.with.overflow.v16i16(<16 x i16>, <16 x i16>)

define void @const_select_2xi32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <2 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <2 x i32>, ptr %pb, align 1
  %r = select <2 x i1> <i1 false, i1 true>, <2 x i32> %a, <2 x i32> %b
  store <2 x i32> %r, ptr %out, align 1
  ret void
}

define void @const_phi_2xi32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <2 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <2 x i32>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <2 x i32> %a, %b
  br i1 %k, label %A, label %B
A:
  br label %B
B:
  %q = phi <2 x i1> [ %m, %A ], [ <i1 false, i1 true>, %0 ]
  %z = zext <2 x i1> %q to <2 x i8>
  store <2 x i8> %z, ptr %out, align 1
  ret void
}

define void @chosen_2xi32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <2 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <2 x i32>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <2 x i32> %a, %b
  %q = select i1 %k, <2 x i1> %m, <2 x i1> <i1 false, i1 true>
  %r = select <2 x i1> %q, <2 x i32> %a, <2 x i32> %b
  store <2 x i32> %r, ptr %out, align 1
  ret void
}

define void @two_widths_phi_2xi32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <2 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <2 x i32>, ptr %pb, align 1
  %pd = getelementptr i8, ptr %in, i64 192
  %d = load <2 x i64>, ptr %pd, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <2 x i32> %a, %b
  %m2 = icmp slt <2 x i64> %d, zeroinitializer
  br i1 %k, label %A, label %B
A:
  br label %B
B:
  %q = phi <2 x i1> [ %m, %A ], [ %m2, %0 ]
  %r = select <2 x i1> %q, <2 x i32> %a, <2 x i32> %b
  store <2 x i32> %r, ptr %out, align 1
  ret void
}

define void @loop_2xi32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <2 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <2 x i32>, ptr %pb, align 1
  %pd = getelementptr i8, ptr %in, i64 192
  %d = load <2 x i64>, ptr %pd, align 1
  %m = icmp sgt <2 x i32> %a, %b
  %m2 = icmp slt <2 x i64> %d, zeroinitializer
  br label %H
H:
  %i = phi i64 [ 0, %0 ], [ %i2, %H ]
  %q = phi <2 x i1> [ %q2, %H ], [ %m, %0 ]
  %q2 = phi <2 x i1> [ %q, %H ], [ %m2, %0 ]
  %i2 = add i64 %i, 1
  %d2 = icmp eq i64 %i2, 3
  br i1 %d2, label %E, label %H
E:
  %r = select <2 x i1> %q, <2 x i32> %a, <2 x i32> %b
  store <2 x i32> %r, ptr %out, align 1
  ret void
}

define void @splat_and_2xi32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <2 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <2 x i32>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <2 x i32> %a, %b
  %s0 = insertelement <2 x i1> poison, i1 %k, i64 0
  %s = shufflevector <2 x i1> %s0, <2 x i1> poison, <2 x i32> zeroinitializer
  %q = xor <2 x i1> %s, %m
  %r = select <2 x i1> %q, <2 x i32> %a, <2 x i32> %b
  store <2 x i32> %r, ptr %out, align 1
  ret void
}

define void @bits_2xi32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <2 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <2 x i32>, ptr %pb, align 1
  %pw = getelementptr i8, ptr %in, i64 136
  %w = load i64, ptr %pw, align 1
  %m = icmp sgt <2 x i32> %a, %b
  %wn = trunc i64 %w to i2
  %bm = bitcast i2 %wn to <2 x i1>
  %q = or <2 x i1> %bm, %m
  %r = select <2 x i1> %q, <2 x i32> %a, <2 x i32> %b
  store <2 x i32> %r, ptr %out, align 1
  ret void
}

define void @bits_alone_2xi32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <2 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <2 x i32>, ptr %pb, align 1
  %pw = getelementptr i8, ptr %in, i64 136
  %w = load i64, ptr %pw, align 1
  %wn = trunc i64 %w to i2
  %bm = bitcast i2 %wn to <2 x i1>
  %r = select <2 x i1> %bm, <2 x i32> %a, <2 x i32> %b
  store <2 x i32> %r, ptr %out, align 1
  ret void
}

define void @const_ext_2xi32(ptr %out, ptr %in) {
  %r = zext <2 x i1> <i1 false, i1 true> to <2 x i32>
  store <2 x i32> %r, ptr %out, align 1
  ret void
}

define void @const_select_4xi16(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x i16>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x i16>, ptr %pb, align 1
  %r = select <4 x i1> <i1 false, i1 true, i1 true, i1 false>, <4 x i16> %a, <4 x i16> %b
  store <4 x i16> %r, ptr %out, align 1
  ret void
}

define void @const_phi_4xi16(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x i16>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x i16>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <4 x i16> %a, %b
  br i1 %k, label %A, label %B
A:
  br label %B
B:
  %q = phi <4 x i1> [ %m, %A ], [ <i1 false, i1 true, i1 true, i1 false>, %0 ]
  %z = zext <4 x i1> %q to <4 x i8>
  store <4 x i8> %z, ptr %out, align 1
  ret void
}

define void @chosen_4xi16(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x i16>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x i16>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <4 x i16> %a, %b
  %q = select i1 %k, <4 x i1> %m, <4 x i1> <i1 false, i1 true, i1 true, i1 false>
  %r = select <4 x i1> %q, <4 x i16> %a, <4 x i16> %b
  store <4 x i16> %r, ptr %out, align 1
  ret void
}

define void @two_widths_phi_4xi16(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x i16>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x i16>, ptr %pb, align 1
  %pd = getelementptr i8, ptr %in, i64 192
  %d = load <4 x i32>, ptr %pd, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <4 x i16> %a, %b
  %m2 = icmp slt <4 x i32> %d, zeroinitializer
  br i1 %k, label %A, label %B
A:
  br label %B
B:
  %q = phi <4 x i1> [ %m, %A ], [ %m2, %0 ]
  %r = select <4 x i1> %q, <4 x i16> %a, <4 x i16> %b
  store <4 x i16> %r, ptr %out, align 1
  ret void
}

define void @loop_4xi16(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x i16>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x i16>, ptr %pb, align 1
  %pd = getelementptr i8, ptr %in, i64 192
  %d = load <4 x i32>, ptr %pd, align 1
  %m = icmp sgt <4 x i16> %a, %b
  %m2 = icmp slt <4 x i32> %d, zeroinitializer
  br label %H
H:
  %i = phi i64 [ 0, %0 ], [ %i2, %H ]
  %q = phi <4 x i1> [ %q2, %H ], [ %m, %0 ]
  %q2 = phi <4 x i1> [ %q, %H ], [ %m2, %0 ]
  %i2 = add i64 %i, 1
  %d2 = icmp eq i64 %i2, 3
  br i1 %d2, label %E, label %H
E:
  %r = select <4 x i1> %q, <4 x i16> %a, <4 x i16> %b
  store <4 x i16> %r, ptr %out, align 1
  ret void
}

define void @splat_and_4xi16(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x i16>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x i16>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <4 x i16> %a, %b
  %s0 = insertelement <4 x i1> poison, i1 %k, i64 0
  %s = shufflevector <4 x i1> %s0, <4 x i1> poison, <4 x i32> zeroinitializer
  %q = xor <4 x i1> %s, %m
  %r = select <4 x i1> %q, <4 x i16> %a, <4 x i16> %b
  store <4 x i16> %r, ptr %out, align 1
  ret void
}

define void @bits_4xi16(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x i16>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x i16>, ptr %pb, align 1
  %pw = getelementptr i8, ptr %in, i64 136
  %w = load i64, ptr %pw, align 1
  %m = icmp sgt <4 x i16> %a, %b
  %wn = trunc i64 %w to i4
  %bm = bitcast i4 %wn to <4 x i1>
  %q = or <4 x i1> %bm, %m
  %r = select <4 x i1> %q, <4 x i16> %a, <4 x i16> %b
  store <4 x i16> %r, ptr %out, align 1
  ret void
}

define void @bits_alone_4xi16(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x i16>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x i16>, ptr %pb, align 1
  %pw = getelementptr i8, ptr %in, i64 136
  %w = load i64, ptr %pw, align 1
  %wn = trunc i64 %w to i4
  %bm = bitcast i4 %wn to <4 x i1>
  %r = select <4 x i1> %bm, <4 x i16> %a, <4 x i16> %b
  store <4 x i16> %r, ptr %out, align 1
  ret void
}

define void @const_ext_4xi16(ptr %out, ptr %in) {
  %r = zext <4 x i1> <i1 false, i1 true, i1 true, i1 false> to <4 x i16>
  store <4 x i16> %r, ptr %out, align 1
  ret void
}

define void @const_select_4xi32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x i32>, ptr %pb, align 1
  %r = select <4 x i1> <i1 false, i1 true, i1 true, i1 false>, <4 x i32> %a, <4 x i32> %b
  store <4 x i32> %r, ptr %out, align 1
  ret void
}

define void @const_phi_4xi32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x i32>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <4 x i32> %a, %b
  br i1 %k, label %A, label %B
A:
  br label %B
B:
  %q = phi <4 x i1> [ %m, %A ], [ <i1 false, i1 true, i1 true, i1 false>, %0 ]
  %z = zext <4 x i1> %q to <4 x i8>
  store <4 x i8> %z, ptr %out, align 1
  ret void
}

define void @chosen_4xi32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x i32>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <4 x i32> %a, %b
  %q = select i1 %k, <4 x i1> %m, <4 x i1> <i1 false, i1 true, i1 true, i1 false>
  %r = select <4 x i1> %q, <4 x i32> %a, <4 x i32> %b
  store <4 x i32> %r, ptr %out, align 1
  ret void
}

define void @two_widths_phi_4xi32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x i32>, ptr %pb, align 1
  %pd = getelementptr i8, ptr %in, i64 192
  %d = load <4 x i16>, ptr %pd, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <4 x i32> %a, %b
  %m2 = icmp slt <4 x i16> %d, zeroinitializer
  br i1 %k, label %A, label %B
A:
  br label %B
B:
  %q = phi <4 x i1> [ %m, %A ], [ %m2, %0 ]
  %r = select <4 x i1> %q, <4 x i32> %a, <4 x i32> %b
  store <4 x i32> %r, ptr %out, align 1
  ret void
}

define void @loop_4xi32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x i32>, ptr %pb, align 1
  %pd = getelementptr i8, ptr %in, i64 192
  %d = load <4 x i16>, ptr %pd, align 1
  %m = icmp sgt <4 x i32> %a, %b
  %m2 = icmp slt <4 x i16> %d, zeroinitializer
  br label %H
H:
  %i = phi i64 [ 0, %0 ], [ %i2, %H ]
  %q = phi <4 x i1> [ %q2, %H ], [ %m, %0 ]
  %q2 = phi <4 x i1> [ %q, %H ], [ %m2, %0 ]
  %i2 = add i64 %i, 1
  %d2 = icmp eq i64 %i2, 3
  br i1 %d2, label %E, label %H
E:
  %r = select <4 x i1> %q, <4 x i32> %a, <4 x i32> %b
  store <4 x i32> %r, ptr %out, align 1
  ret void
}

define void @splat_and_4xi32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x i32>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <4 x i32> %a, %b
  %s0 = insertelement <4 x i1> poison, i1 %k, i64 0
  %s = shufflevector <4 x i1> %s0, <4 x i1> poison, <4 x i32> zeroinitializer
  %q = xor <4 x i1> %s, %m
  %r = select <4 x i1> %q, <4 x i32> %a, <4 x i32> %b
  store <4 x i32> %r, ptr %out, align 1
  ret void
}

define void @bits_4xi32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x i32>, ptr %pb, align 1
  %pw = getelementptr i8, ptr %in, i64 136
  %w = load i64, ptr %pw, align 1
  %m = icmp sgt <4 x i32> %a, %b
  %wn = trunc i64 %w to i4
  %bm = bitcast i4 %wn to <4 x i1>
  %q = or <4 x i1> %bm, %m
  %r = select <4 x i1> %q, <4 x i32> %a, <4 x i32> %b
  store <4 x i32> %r, ptr %out, align 1
  ret void
}

define void @bits_alone_4xi32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x i32>, ptr %pb, align 1
  %pw = getelementptr i8, ptr %in, i64 136
  %w = load i64, ptr %pw, align 1
  %wn = trunc i64 %w to i4
  %bm = bitcast i4 %wn to <4 x i1>
  %r = select <4 x i1> %bm, <4 x i32> %a, <4 x i32> %b
  store <4 x i32> %r, ptr %out, align 1
  ret void
}

define void @const_ext_4xi32(ptr %out, ptr %in) {
  %r = zext <4 x i1> <i1 false, i1 true, i1 true, i1 false> to <4 x i32>
  store <4 x i32> %r, ptr %out, align 1
  ret void
}

define void @const_select_8xi8(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i8>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i8>, ptr %pb, align 1
  %r = select <8 x i1> <i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true>, <8 x i8> %a, <8 x i8> %b
  store <8 x i8> %r, ptr %out, align 1
  ret void
}

define void @const_phi_8xi8(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i8>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i8>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <8 x i8> %a, %b
  br i1 %k, label %A, label %B
A:
  br label %B
B:
  %q = phi <8 x i1> [ %m, %A ], [ <i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true>, %0 ]
  %z = zext <8 x i1> %q to <8 x i8>
  store <8 x i8> %z, ptr %out, align 1
  ret void
}

define void @chosen_8xi8(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i8>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i8>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <8 x i8> %a, %b
  %q = select i1 %k, <8 x i1> %m, <8 x i1> <i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true>
  %r = select <8 x i1> %q, <8 x i8> %a, <8 x i8> %b
  store <8 x i8> %r, ptr %out, align 1
  ret void
}

define void @two_widths_phi_8xi8(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i8>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i8>, ptr %pb, align 1
  %pd = getelementptr i8, ptr %in, i64 192
  %d = load <8 x i16>, ptr %pd, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <8 x i8> %a, %b
  %m2 = icmp slt <8 x i16> %d, zeroinitializer
  br i1 %k, label %A, label %B
A:
  br label %B
B:
  %q = phi <8 x i1> [ %m, %A ], [ %m2, %0 ]
  %r = select <8 x i1> %q, <8 x i8> %a, <8 x i8> %b
  store <8 x i8> %r, ptr %out, align 1
  ret void
}

define void @loop_8xi8(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i8>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i8>, ptr %pb, align 1
  %pd = getelementptr i8, ptr %in, i64 192
  %d = load <8 x i16>, ptr %pd, align 1
  %m = icmp sgt <8 x i8> %a, %b
  %m2 = icmp slt <8 x i16> %d, zeroinitializer
  br label %H
H:
  %i = phi i64 [ 0, %0 ], [ %i2, %H ]
  %q = phi <8 x i1> [ %q2, %H ], [ %m, %0 ]
  %q2 = phi <8 x i1> [ %q, %H ], [ %m2, %0 ]
  %i2 = add i64 %i, 1
  %d2 = icmp eq i64 %i2, 3
  br i1 %d2, label %E, label %H
E:
  %r = select <8 x i1> %q, <8 x i8> %a, <8 x i8> %b
  store <8 x i8> %r, ptr %out, align 1
  ret void
}

define void @splat_and_8xi8(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i8>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i8>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <8 x i8> %a, %b
  %s0 = insertelement <8 x i1> poison, i1 %k, i64 0
  %s = shufflevector <8 x i1> %s0, <8 x i1> poison, <8 x i32> zeroinitializer
  %q = xor <8 x i1> %s, %m
  %r = select <8 x i1> %q, <8 x i8> %a, <8 x i8> %b
  store <8 x i8> %r, ptr %out, align 1
  ret void
}

define void @bits_8xi8(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i8>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i8>, ptr %pb, align 1
  %pw = getelementptr i8, ptr %in, i64 136
  %w = load i64, ptr %pw, align 1
  %m = icmp sgt <8 x i8> %a, %b
  %wn = trunc i64 %w to i8
  %bm = bitcast i8 %wn to <8 x i1>
  %q = or <8 x i1> %bm, %m
  %r = select <8 x i1> %q, <8 x i8> %a, <8 x i8> %b
  store <8 x i8> %r, ptr %out, align 1
  ret void
}

define void @bits_alone_8xi8(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i8>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i8>, ptr %pb, align 1
  %pw = getelementptr i8, ptr %in, i64 136
  %w = load i64, ptr %pw, align 1
  %wn = trunc i64 %w to i8
  %bm = bitcast i8 %wn to <8 x i1>
  %r = select <8 x i1> %bm, <8 x i8> %a, <8 x i8> %b
  store <8 x i8> %r, ptr %out, align 1
  ret void
}

define void @const_ext_8xi8(ptr %out, ptr %in) {
  %r = zext <8 x i1> <i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true> to <8 x i8>
  store <8 x i8> %r, ptr %out, align 1
  ret void
}

define void @const_select_8xi16(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i16>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i16>, ptr %pb, align 1
  %r = select <8 x i1> <i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true>, <8 x i16> %a, <8 x i16> %b
  store <8 x i16> %r, ptr %out, align 1
  ret void
}

define void @const_phi_8xi16(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i16>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i16>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <8 x i16> %a, %b
  br i1 %k, label %A, label %B
A:
  br label %B
B:
  %q = phi <8 x i1> [ %m, %A ], [ <i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true>, %0 ]
  %z = zext <8 x i1> %q to <8 x i8>
  store <8 x i8> %z, ptr %out, align 1
  ret void
}

define void @chosen_8xi16(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i16>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i16>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <8 x i16> %a, %b
  %q = select i1 %k, <8 x i1> %m, <8 x i1> <i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true>
  %r = select <8 x i1> %q, <8 x i16> %a, <8 x i16> %b
  store <8 x i16> %r, ptr %out, align 1
  ret void
}

define void @two_widths_phi_8xi16(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i16>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i16>, ptr %pb, align 1
  %pd = getelementptr i8, ptr %in, i64 192
  %d = load <8 x i32>, ptr %pd, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <8 x i16> %a, %b
  %m2 = icmp slt <8 x i32> %d, zeroinitializer
  br i1 %k, label %A, label %B
A:
  br label %B
B:
  %q = phi <8 x i1> [ %m, %A ], [ %m2, %0 ]
  %r = select <8 x i1> %q, <8 x i16> %a, <8 x i16> %b
  store <8 x i16> %r, ptr %out, align 1
  ret void
}

define void @loop_8xi16(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i16>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i16>, ptr %pb, align 1
  %pd = getelementptr i8, ptr %in, i64 192
  %d = load <8 x i32>, ptr %pd, align 1
  %m = icmp sgt <8 x i16> %a, %b
  %m2 = icmp slt <8 x i32> %d, zeroinitializer
  br label %H
H:
  %i = phi i64 [ 0, %0 ], [ %i2, %H ]
  %q = phi <8 x i1> [ %q2, %H ], [ %m, %0 ]
  %q2 = phi <8 x i1> [ %q, %H ], [ %m2, %0 ]
  %i2 = add i64 %i, 1
  %d2 = icmp eq i64 %i2, 3
  br i1 %d2, label %E, label %H
E:
  %r = select <8 x i1> %q, <8 x i16> %a, <8 x i16> %b
  store <8 x i16> %r, ptr %out, align 1
  ret void
}

define void @splat_and_8xi16(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i16>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i16>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <8 x i16> %a, %b
  %s0 = insertelement <8 x i1> poison, i1 %k, i64 0
  %s = shufflevector <8 x i1> %s0, <8 x i1> poison, <8 x i32> zeroinitializer
  %q = xor <8 x i1> %s, %m
  %r = select <8 x i1> %q, <8 x i16> %a, <8 x i16> %b
  store <8 x i16> %r, ptr %out, align 1
  ret void
}

define void @bits_8xi16(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i16>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i16>, ptr %pb, align 1
  %pw = getelementptr i8, ptr %in, i64 136
  %w = load i64, ptr %pw, align 1
  %m = icmp sgt <8 x i16> %a, %b
  %wn = trunc i64 %w to i8
  %bm = bitcast i8 %wn to <8 x i1>
  %q = or <8 x i1> %bm, %m
  %r = select <8 x i1> %q, <8 x i16> %a, <8 x i16> %b
  store <8 x i16> %r, ptr %out, align 1
  ret void
}

define void @bits_alone_8xi16(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i16>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i16>, ptr %pb, align 1
  %pw = getelementptr i8, ptr %in, i64 136
  %w = load i64, ptr %pw, align 1
  %wn = trunc i64 %w to i8
  %bm = bitcast i8 %wn to <8 x i1>
  %r = select <8 x i1> %bm, <8 x i16> %a, <8 x i16> %b
  store <8 x i16> %r, ptr %out, align 1
  ret void
}

define void @const_ext_8xi16(ptr %out, ptr %in) {
  %r = zext <8 x i1> <i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true> to <8 x i16>
  store <8 x i16> %r, ptr %out, align 1
  ret void
}

define void @const_select_8xi32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i32>, ptr %pb, align 1
  %r = select <8 x i1> <i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true>, <8 x i32> %a, <8 x i32> %b
  store <8 x i32> %r, ptr %out, align 1
  ret void
}

define void @const_phi_8xi32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i32>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <8 x i32> %a, %b
  br i1 %k, label %A, label %B
A:
  br label %B
B:
  %q = phi <8 x i1> [ %m, %A ], [ <i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true>, %0 ]
  %z = zext <8 x i1> %q to <8 x i8>
  store <8 x i8> %z, ptr %out, align 1
  ret void
}

define void @chosen_8xi32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i32>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <8 x i32> %a, %b
  %q = select i1 %k, <8 x i1> %m, <8 x i1> <i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true>
  %r = select <8 x i1> %q, <8 x i32> %a, <8 x i32> %b
  store <8 x i32> %r, ptr %out, align 1
  ret void
}

define void @two_widths_phi_8xi32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i32>, ptr %pb, align 1
  %pd = getelementptr i8, ptr %in, i64 192
  %d = load <8 x i8>, ptr %pd, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <8 x i32> %a, %b
  %m2 = icmp slt <8 x i8> %d, zeroinitializer
  br i1 %k, label %A, label %B
A:
  br label %B
B:
  %q = phi <8 x i1> [ %m, %A ], [ %m2, %0 ]
  %r = select <8 x i1> %q, <8 x i32> %a, <8 x i32> %b
  store <8 x i32> %r, ptr %out, align 1
  ret void
}

define void @loop_8xi32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i32>, ptr %pb, align 1
  %pd = getelementptr i8, ptr %in, i64 192
  %d = load <8 x i8>, ptr %pd, align 1
  %m = icmp sgt <8 x i32> %a, %b
  %m2 = icmp slt <8 x i8> %d, zeroinitializer
  br label %H
H:
  %i = phi i64 [ 0, %0 ], [ %i2, %H ]
  %q = phi <8 x i1> [ %q2, %H ], [ %m, %0 ]
  %q2 = phi <8 x i1> [ %q, %H ], [ %m2, %0 ]
  %i2 = add i64 %i, 1
  %d2 = icmp eq i64 %i2, 3
  br i1 %d2, label %E, label %H
E:
  %r = select <8 x i1> %q, <8 x i32> %a, <8 x i32> %b
  store <8 x i32> %r, ptr %out, align 1
  ret void
}

define void @splat_and_8xi32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i32>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <8 x i32> %a, %b
  %s0 = insertelement <8 x i1> poison, i1 %k, i64 0
  %s = shufflevector <8 x i1> %s0, <8 x i1> poison, <8 x i32> zeroinitializer
  %q = xor <8 x i1> %s, %m
  %r = select <8 x i1> %q, <8 x i32> %a, <8 x i32> %b
  store <8 x i32> %r, ptr %out, align 1
  ret void
}

define void @bits_8xi32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i32>, ptr %pb, align 1
  %pw = getelementptr i8, ptr %in, i64 136
  %w = load i64, ptr %pw, align 1
  %m = icmp sgt <8 x i32> %a, %b
  %wn = trunc i64 %w to i8
  %bm = bitcast i8 %wn to <8 x i1>
  %q = or <8 x i1> %bm, %m
  %r = select <8 x i1> %q, <8 x i32> %a, <8 x i32> %b
  store <8 x i32> %r, ptr %out, align 1
  ret void
}

define void @bits_alone_8xi32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i32>, ptr %pb, align 1
  %pw = getelementptr i8, ptr %in, i64 136
  %w = load i64, ptr %pw, align 1
  %wn = trunc i64 %w to i8
  %bm = bitcast i8 %wn to <8 x i1>
  %r = select <8 x i1> %bm, <8 x i32> %a, <8 x i32> %b
  store <8 x i32> %r, ptr %out, align 1
  ret void
}

define void @const_ext_8xi32(ptr %out, ptr %in) {
  %r = zext <8 x i1> <i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true> to <8 x i32>
  store <8 x i32> %r, ptr %out, align 1
  ret void
}

define void @const_select_4xi64(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x i64>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x i64>, ptr %pb, align 1
  %r = select <4 x i1> <i1 false, i1 true, i1 true, i1 false>, <4 x i64> %a, <4 x i64> %b
  store <4 x i64> %r, ptr %out, align 1
  ret void
}

define void @const_phi_4xi64(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x i64>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x i64>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <4 x i64> %a, %b
  br i1 %k, label %A, label %B
A:
  br label %B
B:
  %q = phi <4 x i1> [ %m, %A ], [ <i1 false, i1 true, i1 true, i1 false>, %0 ]
  %z = zext <4 x i1> %q to <4 x i8>
  store <4 x i8> %z, ptr %out, align 1
  ret void
}

define void @chosen_4xi64(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x i64>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x i64>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <4 x i64> %a, %b
  %q = select i1 %k, <4 x i1> %m, <4 x i1> <i1 false, i1 true, i1 true, i1 false>
  %r = select <4 x i1> %q, <4 x i64> %a, <4 x i64> %b
  store <4 x i64> %r, ptr %out, align 1
  ret void
}

define void @two_widths_phi_4xi64(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x i64>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x i64>, ptr %pb, align 1
  %pd = getelementptr i8, ptr %in, i64 192
  %d = load <4 x i32>, ptr %pd, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <4 x i64> %a, %b
  %m2 = icmp slt <4 x i32> %d, zeroinitializer
  br i1 %k, label %A, label %B
A:
  br label %B
B:
  %q = phi <4 x i1> [ %m, %A ], [ %m2, %0 ]
  %r = select <4 x i1> %q, <4 x i64> %a, <4 x i64> %b
  store <4 x i64> %r, ptr %out, align 1
  ret void
}

define void @loop_4xi64(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x i64>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x i64>, ptr %pb, align 1
  %pd = getelementptr i8, ptr %in, i64 192
  %d = load <4 x i32>, ptr %pd, align 1
  %m = icmp sgt <4 x i64> %a, %b
  %m2 = icmp slt <4 x i32> %d, zeroinitializer
  br label %H
H:
  %i = phi i64 [ 0, %0 ], [ %i2, %H ]
  %q = phi <4 x i1> [ %q2, %H ], [ %m, %0 ]
  %q2 = phi <4 x i1> [ %q, %H ], [ %m2, %0 ]
  %i2 = add i64 %i, 1
  %d2 = icmp eq i64 %i2, 3
  br i1 %d2, label %E, label %H
E:
  %r = select <4 x i1> %q, <4 x i64> %a, <4 x i64> %b
  store <4 x i64> %r, ptr %out, align 1
  ret void
}

define void @splat_and_4xi64(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x i64>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x i64>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <4 x i64> %a, %b
  %s0 = insertelement <4 x i1> poison, i1 %k, i64 0
  %s = shufflevector <4 x i1> %s0, <4 x i1> poison, <4 x i32> zeroinitializer
  %q = xor <4 x i1> %s, %m
  %r = select <4 x i1> %q, <4 x i64> %a, <4 x i64> %b
  store <4 x i64> %r, ptr %out, align 1
  ret void
}

define void @bits_4xi64(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x i64>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x i64>, ptr %pb, align 1
  %pw = getelementptr i8, ptr %in, i64 136
  %w = load i64, ptr %pw, align 1
  %m = icmp sgt <4 x i64> %a, %b
  %wn = trunc i64 %w to i4
  %bm = bitcast i4 %wn to <4 x i1>
  %q = or <4 x i1> %bm, %m
  %r = select <4 x i1> %q, <4 x i64> %a, <4 x i64> %b
  store <4 x i64> %r, ptr %out, align 1
  ret void
}

define void @bits_alone_4xi64(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x i64>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x i64>, ptr %pb, align 1
  %pw = getelementptr i8, ptr %in, i64 136
  %w = load i64, ptr %pw, align 1
  %wn = trunc i64 %w to i4
  %bm = bitcast i4 %wn to <4 x i1>
  %r = select <4 x i1> %bm, <4 x i64> %a, <4 x i64> %b
  store <4 x i64> %r, ptr %out, align 1
  ret void
}

define void @const_ext_4xi64(ptr %out, ptr %in) {
  %r = zext <4 x i1> <i1 false, i1 true, i1 true, i1 false> to <4 x i64>
  store <4 x i64> %r, ptr %out, align 1
  ret void
}

define void @const_select_8xi64(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i64>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i64>, ptr %pb, align 1
  %r = select <8 x i1> <i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true>, <8 x i64> %a, <8 x i64> %b
  store <8 x i64> %r, ptr %out, align 1
  ret void
}

define void @const_phi_8xi64(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i64>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i64>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <8 x i64> %a, %b
  br i1 %k, label %A, label %B
A:
  br label %B
B:
  %q = phi <8 x i1> [ %m, %A ], [ <i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true>, %0 ]
  %z = zext <8 x i1> %q to <8 x i8>
  store <8 x i8> %z, ptr %out, align 1
  ret void
}

define void @chosen_8xi64(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i64>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i64>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <8 x i64> %a, %b
  %q = select i1 %k, <8 x i1> %m, <8 x i1> <i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true>
  %r = select <8 x i1> %q, <8 x i64> %a, <8 x i64> %b
  store <8 x i64> %r, ptr %out, align 1
  ret void
}

define void @two_widths_phi_8xi64(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i64>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i64>, ptr %pb, align 1
  %pd = getelementptr i8, ptr %in, i64 192
  %d = load <8 x i16>, ptr %pd, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <8 x i64> %a, %b
  %m2 = icmp slt <8 x i16> %d, zeroinitializer
  br i1 %k, label %A, label %B
A:
  br label %B
B:
  %q = phi <8 x i1> [ %m, %A ], [ %m2, %0 ]
  %r = select <8 x i1> %q, <8 x i64> %a, <8 x i64> %b
  store <8 x i64> %r, ptr %out, align 1
  ret void
}

define void @loop_8xi64(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i64>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i64>, ptr %pb, align 1
  %pd = getelementptr i8, ptr %in, i64 192
  %d = load <8 x i16>, ptr %pd, align 1
  %m = icmp sgt <8 x i64> %a, %b
  %m2 = icmp slt <8 x i16> %d, zeroinitializer
  br label %H
H:
  %i = phi i64 [ 0, %0 ], [ %i2, %H ]
  %q = phi <8 x i1> [ %q2, %H ], [ %m, %0 ]
  %q2 = phi <8 x i1> [ %q, %H ], [ %m2, %0 ]
  %i2 = add i64 %i, 1
  %d2 = icmp eq i64 %i2, 3
  br i1 %d2, label %E, label %H
E:
  %r = select <8 x i1> %q, <8 x i64> %a, <8 x i64> %b
  store <8 x i64> %r, ptr %out, align 1
  ret void
}

define void @splat_and_8xi64(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i64>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i64>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <8 x i64> %a, %b
  %s0 = insertelement <8 x i1> poison, i1 %k, i64 0
  %s = shufflevector <8 x i1> %s0, <8 x i1> poison, <8 x i32> zeroinitializer
  %q = xor <8 x i1> %s, %m
  %r = select <8 x i1> %q, <8 x i64> %a, <8 x i64> %b
  store <8 x i64> %r, ptr %out, align 1
  ret void
}

define void @bits_8xi64(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i64>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i64>, ptr %pb, align 1
  %pw = getelementptr i8, ptr %in, i64 136
  %w = load i64, ptr %pw, align 1
  %m = icmp sgt <8 x i64> %a, %b
  %wn = trunc i64 %w to i8
  %bm = bitcast i8 %wn to <8 x i1>
  %q = or <8 x i1> %bm, %m
  %r = select <8 x i1> %q, <8 x i64> %a, <8 x i64> %b
  store <8 x i64> %r, ptr %out, align 1
  ret void
}

define void @bits_alone_8xi64(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i64>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i64>, ptr %pb, align 1
  %pw = getelementptr i8, ptr %in, i64 136
  %w = load i64, ptr %pw, align 1
  %wn = trunc i64 %w to i8
  %bm = bitcast i8 %wn to <8 x i1>
  %r = select <8 x i1> %bm, <8 x i64> %a, <8 x i64> %b
  store <8 x i64> %r, ptr %out, align 1
  ret void
}

define void @const_ext_8xi64(ptr %out, ptr %in) {
  %r = zext <8 x i1> <i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true> to <8 x i64>
  store <8 x i64> %r, ptr %out, align 1
  ret void
}

define void @const_select_16xi8(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <16 x i8>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <16 x i8>, ptr %pb, align 1
  %r = select <16 x i1> <i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false>, <16 x i8> %a, <16 x i8> %b
  store <16 x i8> %r, ptr %out, align 1
  ret void
}

define void @const_phi_16xi8(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <16 x i8>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <16 x i8>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <16 x i8> %a, %b
  br i1 %k, label %A, label %B
A:
  br label %B
B:
  %q = phi <16 x i1> [ %m, %A ], [ <i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false>, %0 ]
  %z = zext <16 x i1> %q to <16 x i8>
  store <16 x i8> %z, ptr %out, align 1
  ret void
}

define void @chosen_16xi8(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <16 x i8>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <16 x i8>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <16 x i8> %a, %b
  %q = select i1 %k, <16 x i1> %m, <16 x i1> <i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false>
  %r = select <16 x i1> %q, <16 x i8> %a, <16 x i8> %b
  store <16 x i8> %r, ptr %out, align 1
  ret void
}

define void @two_widths_phi_16xi8(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <16 x i8>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <16 x i8>, ptr %pb, align 1
  %pd = getelementptr i8, ptr %in, i64 192
  %d = load <16 x i16>, ptr %pd, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <16 x i8> %a, %b
  %m2 = icmp slt <16 x i16> %d, zeroinitializer
  br i1 %k, label %A, label %B
A:
  br label %B
B:
  %q = phi <16 x i1> [ %m, %A ], [ %m2, %0 ]
  %r = select <16 x i1> %q, <16 x i8> %a, <16 x i8> %b
  store <16 x i8> %r, ptr %out, align 1
  ret void
}

define void @loop_16xi8(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <16 x i8>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <16 x i8>, ptr %pb, align 1
  %pd = getelementptr i8, ptr %in, i64 192
  %d = load <16 x i16>, ptr %pd, align 1
  %m = icmp sgt <16 x i8> %a, %b
  %m2 = icmp slt <16 x i16> %d, zeroinitializer
  br label %H
H:
  %i = phi i64 [ 0, %0 ], [ %i2, %H ]
  %q = phi <16 x i1> [ %q2, %H ], [ %m, %0 ]
  %q2 = phi <16 x i1> [ %q, %H ], [ %m2, %0 ]
  %i2 = add i64 %i, 1
  %d2 = icmp eq i64 %i2, 3
  br i1 %d2, label %E, label %H
E:
  %r = select <16 x i1> %q, <16 x i8> %a, <16 x i8> %b
  store <16 x i8> %r, ptr %out, align 1
  ret void
}

define void @splat_and_16xi8(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <16 x i8>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <16 x i8>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = icmp sgt <16 x i8> %a, %b
  %s0 = insertelement <16 x i1> poison, i1 %k, i64 0
  %s = shufflevector <16 x i1> %s0, <16 x i1> poison, <16 x i32> zeroinitializer
  %q = xor <16 x i1> %s, %m
  %r = select <16 x i1> %q, <16 x i8> %a, <16 x i8> %b
  store <16 x i8> %r, ptr %out, align 1
  ret void
}

define void @bits_16xi8(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <16 x i8>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <16 x i8>, ptr %pb, align 1
  %pw = getelementptr i8, ptr %in, i64 136
  %w = load i64, ptr %pw, align 1
  %m = icmp sgt <16 x i8> %a, %b
  %wn = trunc i64 %w to i16
  %bm = bitcast i16 %wn to <16 x i1>
  %q = or <16 x i1> %bm, %m
  %r = select <16 x i1> %q, <16 x i8> %a, <16 x i8> %b
  store <16 x i8> %r, ptr %out, align 1
  ret void
}

define void @bits_alone_16xi8(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <16 x i8>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <16 x i8>, ptr %pb, align 1
  %pw = getelementptr i8, ptr %in, i64 136
  %w = load i64, ptr %pw, align 1
  %wn = trunc i64 %w to i16
  %bm = bitcast i16 %wn to <16 x i1>
  %r = select <16 x i1> %bm, <16 x i8> %a, <16 x i8> %b
  store <16 x i8> %r, ptr %out, align 1
  ret void
}

define void @const_ext_16xi8(ptr %out, ptr %in) {
  %r = zext <16 x i1> <i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false, i1 true, i1 true, i1 false> to <16 x i8>
  store <16 x i8> %r, ptr %out, align 1
  ret void
}

define void @const_select_4xfloat(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x float>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x float>, ptr %pb, align 1
  %r = select <4 x i1> <i1 false, i1 true, i1 true, i1 false>, <4 x float> %a, <4 x float> %b
  store <4 x float> %r, ptr %out, align 1
  ret void
}

define void @const_phi_4xfloat(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x float>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x float>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = fcmp ogt <4 x float> %a, %b
  br i1 %k, label %A, label %B
A:
  br label %B
B:
  %q = phi <4 x i1> [ %m, %A ], [ <i1 false, i1 true, i1 true, i1 false>, %0 ]
  %z = zext <4 x i1> %q to <4 x i8>
  store <4 x i8> %z, ptr %out, align 1
  ret void
}

define void @chosen_4xfloat(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x float>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x float>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = fcmp ogt <4 x float> %a, %b
  %q = select i1 %k, <4 x i1> %m, <4 x i1> <i1 false, i1 true, i1 true, i1 false>
  %r = select <4 x i1> %q, <4 x float> %a, <4 x float> %b
  store <4 x float> %r, ptr %out, align 1
  ret void
}

define void @two_widths_phi_4xfloat(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x float>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x float>, ptr %pb, align 1
  %pd = getelementptr i8, ptr %in, i64 192
  %d = load <4 x i16>, ptr %pd, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = fcmp ogt <4 x float> %a, %b
  %m2 = icmp slt <4 x i16> %d, zeroinitializer
  br i1 %k, label %A, label %B
A:
  br label %B
B:
  %q = phi <4 x i1> [ %m, %A ], [ %m2, %0 ]
  %r = select <4 x i1> %q, <4 x float> %a, <4 x float> %b
  store <4 x float> %r, ptr %out, align 1
  ret void
}

define void @loop_4xfloat(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x float>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x float>, ptr %pb, align 1
  %pd = getelementptr i8, ptr %in, i64 192
  %d = load <4 x i16>, ptr %pd, align 1
  %m = fcmp ogt <4 x float> %a, %b
  %m2 = icmp slt <4 x i16> %d, zeroinitializer
  br label %H
H:
  %i = phi i64 [ 0, %0 ], [ %i2, %H ]
  %q = phi <4 x i1> [ %q2, %H ], [ %m, %0 ]
  %q2 = phi <4 x i1> [ %q, %H ], [ %m2, %0 ]
  %i2 = add i64 %i, 1
  %d2 = icmp eq i64 %i2, 3
  br i1 %d2, label %E, label %H
E:
  %r = select <4 x i1> %q, <4 x float> %a, <4 x float> %b
  store <4 x float> %r, ptr %out, align 1
  ret void
}

define void @splat_and_4xfloat(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x float>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x float>, ptr %pb, align 1
  %pc = getelementptr i8, ptr %in, i64 128
  %c = load i8, ptr %pc, align 1
  %k = icmp sgt i8 %c, 0
  %m = fcmp ogt <4 x float> %a, %b
  %s0 = insertelement <4 x i1> poison, i1 %k, i64 0
  %s = shufflevector <4 x i1> %s0, <4 x i1> poison, <4 x i32> zeroinitializer
  %q = xor <4 x i1> %s, %m
  %r = select <4 x i1> %q, <4 x float> %a, <4 x float> %b
  store <4 x float> %r, ptr %out, align 1
  ret void
}

define void @bits_4xfloat(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x float>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x float>, ptr %pb, align 1
  %pw = getelementptr i8, ptr %in, i64 136
  %w = load i64, ptr %pw, align 1
  %m = fcmp ogt <4 x float> %a, %b
  %wn = trunc i64 %w to i4
  %bm = bitcast i4 %wn to <4 x i1>
  %q = or <4 x i1> %bm, %m
  %r = select <4 x i1> %q, <4 x float> %a, <4 x float> %b
  store <4 x float> %r, ptr %out, align 1
  ret void
}

define void @bits_alone_4xfloat(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <4 x float>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <4 x float>, ptr %pb, align 1
  %pw = getelementptr i8, ptr %in, i64 136
  %w = load i64, ptr %pw, align 1
  %wn = trunc i64 %w to i4
  %bm = bitcast i4 %wn to <4 x i1>
  %r = select <4 x i1> %bm, <4 x float> %a, <4 x float> %b
  store <4 x float> %r, ptr %out, align 1
  ret void
}

define void @sadd_overflow_v8i32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i32>, ptr %pb, align 1
  %s = call { <8 x i32>, <8 x i1> } @llvm.sadd.with.overflow.v8i32(<8 x i32> %a, <8 x i32> %b)
  %o = extractvalue { <8 x i32>, <8 x i1> } %s, 1
  %z = zext <8 x i1> %o to <8 x i8>
  store <8 x i8> %z, ptr %out, align 1
  ret void
}

define void @umul_overflow_v8i32(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <8 x i32>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <8 x i32>, ptr %pb, align 1
  %s = call { <8 x i32>, <8 x i1> } @llvm.umul.with.overflow.v8i32(<8 x i32> %a, <8 x i32> %b)
  %o = extractvalue { <8 x i32>, <8 x i1> } %s, 1
  %z = zext <8 x i1> %o to <8 x i8>
  store <8 x i8> %z, ptr %out, align 1
  ret void
}

define void @sadd_overflow_v16i16(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <16 x i16>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <16 x i16>, ptr %pb, align 1
  %s = call { <16 x i16>, <16 x i1> } @llvm.sadd.with.overflow.v16i16(<16 x i16> %a, <16 x i16> %b)
  %o = extractvalue { <16 x i16>, <16 x i1> } %s, 1
  %z = zext <16 x i1> %o to <16 x i8>
  store <16 x i8> %z, ptr %out, align 1
  ret void
}

define void @umul_overflow_v16i16(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %a = load <16 x i16>, ptr %pa, align 1
  %pb = getelementptr i8, ptr %in, i64 64
  %b = load <16 x i16>, ptr %pb, align 1
  %s = call { <16 x i16>, <16 x i1> } @llvm.umul.with.overflow.v16i16(<16 x i16> %a, <16 x i16> %b)
  %o = extractvalue { <16 x i16>, <16 x i1> } %s, 1
  %z = zext <16 x i1> %o to <16 x i8>
  store <16 x i8> %z, ptr %out, align 1
  ret void
}

@table = constant [93 x ptr] [ptr @const_select_2xi32, ptr @const_phi_2xi32, ptr @chosen_2xi32, ptr @two_widths_phi_2xi32, ptr @loop_2xi32, ptr @splat_and_2xi32, ptr @bits_2xi32, ptr @bits_alone_2xi32, ptr @const_ext_2xi32, ptr @const_select_4xi16, ptr @const_phi_4xi16, ptr @chosen_4xi16, ptr @two_widths_phi_4xi16, ptr @loop_4xi16, ptr @splat_and_4xi16, ptr @bits_4xi16, ptr @bits_alone_4xi16, ptr @const_ext_4xi16, ptr @const_select_4xi32, ptr @const_phi_4xi32, ptr @chosen_4xi32, ptr @two_widths_phi_4xi32, ptr @loop_4xi32, ptr @splat_and_4xi32, ptr @bits_4xi32, ptr @bits_alone_4xi32, ptr @const_ext_4xi32, ptr @const_select_8xi8, ptr @const_phi_8xi8, ptr @chosen_8xi8, ptr @two_widths_phi_8xi8, ptr @loop_8xi8, ptr @splat_and_8xi8, ptr @bits_8xi8, ptr @bits_alone_8xi8, ptr @const_ext_8xi8, ptr @const_select_8xi16, ptr @const_phi_8xi16, ptr @chosen_8xi16, ptr @two_widths_phi_8xi16, ptr @loop_8xi16, ptr @splat_and_8xi16, ptr @bits_8xi16, ptr @bits_alone_8xi16, ptr @const_ext_8xi16, ptr @const_select_8xi32, ptr @const_phi_8xi32, ptr @chosen_8xi32, ptr @two_widths_phi_8xi32, ptr @loop_8xi32, ptr @splat_and_8xi32, ptr @bits_8xi32, ptr @bits_alone_8xi32, ptr @const_ext_8xi32, ptr @const_select_4xi64, ptr @const_phi_4xi64, ptr @chosen_4xi64, ptr @two_widths_phi_4xi64, ptr @loop_4xi64, ptr @splat_and_4xi64, ptr @bits_4xi64, ptr @bits_alone_4xi64, ptr @const_ext_4xi64, ptr @const_select_8xi64, ptr @const_phi_8xi64, ptr @chosen_8xi64, ptr @two_widths_phi_8xi64, ptr @loop_8xi64, ptr @splat_and_8xi64, ptr @bits_8xi64, ptr @bits_alone_8xi64, ptr @const_ext_8xi64, ptr @const_select_16xi8, ptr @const_phi_16xi8, ptr @chosen_16xi8, ptr @two_widths_phi_16xi8, ptr @loop_16xi8, ptr @splat_and_16xi8, ptr @bits_16xi8, ptr @bits_alone_16xi8, ptr @const_ext_16xi8, ptr @const_select_4xfloat, ptr @const_phi_4xfloat, ptr @chosen_4xfloat, ptr @two_widths_phi_4xfloat, ptr @loop_4xfloat, ptr @splat_and_4xfloat, ptr @bits_4xfloat, ptr @bits_alone_4xfloat, ptr @sadd_overflow_v8i32, ptr @umul_overflow_v8i32, ptr @sadd_overflow_v16i16, ptr @umul_overflow_v16i16]
@count = constant i32 93
