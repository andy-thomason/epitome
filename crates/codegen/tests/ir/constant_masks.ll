; Masks that are constants, mixed: chosen by, extended and shuffled with
; others, of vectors of 64 bits and fewer as well as 128; and masks of
; narrow comparisons shuffled into wider ones.
target triple = "arm64-apple-macosx14.0.0"

define void @f0(ptr %a, ptr %b, ptr %o) {
  %x = load <8 x i8>, ptr %a
  %y = load <8 x i8>, ptr %b
  %r = select <8 x i1> <i1 1, i1 0, i1 1, i1 1, i1 0, i1 0, i1 0, i1 1>, <8 x i8> %x, <8 x i8> %y
  store <8 x i8> %r, ptr %o
  ret void
}

define void @f1(ptr %a, ptr %b, ptr %o) {
  %r = sext <8 x i1> <i1 1, i1 0, i1 1, i1 1, i1 0, i1 0, i1 0, i1 1> to <8 x i8>
  store <8 x i8> %r, ptr %o
  ret void
}

define void @f2(ptr %a, ptr %b, ptr %o) {
  %r = zext <8 x i1> <i1 1, i1 0, i1 1, i1 1, i1 0, i1 0, i1 0, i1 1> to <8 x i8>
  store <8 x i8> %r, ptr %o
  ret void
}

define void @f3(ptr %a, ptr %b, ptr %o) {
  %x = load <8 x i8>, ptr %a
  %y = load <8 x i8>, ptr %b
  %c = icmp slt <8 x i8> %x, %y
  %m = shufflevector <8 x i1> %c, <8 x i1> <i1 1, i1 0, i1 1, i1 1, i1 0, i1 0, i1 0, i1 1>, <8 x i32> <i32 1, i32 4, i32 7, i32 10, i32 13, i32 0, i32 3, i32 6>
  %r = select <8 x i1> %m, <8 x i8> %x, <8 x i8> %y
  store <8 x i8> %r, ptr %o
  ret void
}

define void @f4(ptr %a, ptr %b, ptr %o) {
  %x = load <8 x i8>, ptr %a
  %c = trunc <8 x i8> %x to <8 x i1>
  %m = shufflevector <8 x i1> %c, <8 x i1> <i1 1, i1 0, i1 1, i1 1, i1 0, i1 0, i1 0, i1 1>, <8 x i32> <i32 1, i32 4, i32 7, i32 10, i32 13, i32 0, i32 3, i32 6>
  %r = sext <8 x i1> %m to <8 x i8>
  store <8 x i8> %r, ptr %o
  ret void
}

define void @f5(ptr %a, ptr %b, ptr %o) {
  %x = load <4 x i16>, ptr %a
  %y = load <4 x i16>, ptr %b
  %r = select <4 x i1> <i1 1, i1 0, i1 0, i1 1>, <4 x i16> %x, <4 x i16> %y
  store <4 x i16> %r, ptr %o
  ret void
}

define void @f6(ptr %a, ptr %b, ptr %o) {
  %r = sext <4 x i1> <i1 1, i1 0, i1 0, i1 1> to <4 x i16>
  store <4 x i16> %r, ptr %o
  ret void
}

define void @f7(ptr %a, ptr %b, ptr %o) {
  %r = zext <4 x i1> <i1 1, i1 0, i1 0, i1 1> to <4 x i16>
  store <4 x i16> %r, ptr %o
  ret void
}

define void @f8(ptr %a, ptr %b, ptr %o) {
  %x = load <4 x i16>, ptr %a
  %y = load <4 x i16>, ptr %b
  %c = icmp slt <4 x i16> %x, %y
  %m = shufflevector <4 x i1> %c, <4 x i1> <i1 1, i1 0, i1 0, i1 1>, <4 x i32> <i32 1, i32 4, i32 7, i32 2>
  %r = select <4 x i1> %m, <4 x i16> %x, <4 x i16> %y
  store <4 x i16> %r, ptr %o
  ret void
}

define void @f9(ptr %a, ptr %b, ptr %o) {
  %x = load <4 x i16>, ptr %a
  %c = trunc <4 x i16> %x to <4 x i1>
  %m = shufflevector <4 x i1> %c, <4 x i1> <i1 1, i1 0, i1 0, i1 1>, <4 x i32> <i32 1, i32 4, i32 7, i32 2>
  %r = sext <4 x i1> %m to <4 x i16>
  store <4 x i16> %r, ptr %o
  ret void
}

define void @f10(ptr %a, ptr %b, ptr %o) {
  %x = load <2 x i32>, ptr %a
  %y = load <2 x i32>, ptr %b
  %r = select <2 x i1> <i1 0, i1 1>, <2 x i32> %x, <2 x i32> %y
  store <2 x i32> %r, ptr %o
  ret void
}

define void @f11(ptr %a, ptr %b, ptr %o) {
  %r = sext <2 x i1> <i1 0, i1 1> to <2 x i32>
  store <2 x i32> %r, ptr %o
  ret void
}

define void @f12(ptr %a, ptr %b, ptr %o) {
  %r = zext <2 x i1> <i1 0, i1 1> to <2 x i32>
  store <2 x i32> %r, ptr %o
  ret void
}

define void @f13(ptr %a, ptr %b, ptr %o) {
  %x = load <2 x i32>, ptr %a
  %y = load <2 x i32>, ptr %b
  %c = icmp slt <2 x i32> %x, %y
  %m = shufflevector <2 x i1> %c, <2 x i1> <i1 0, i1 1>, <2 x i32> <i32 1, i32 0>
  %r = select <2 x i1> %m, <2 x i32> %x, <2 x i32> %y
  store <2 x i32> %r, ptr %o
  ret void
}

define void @f14(ptr %a, ptr %b, ptr %o) {
  %x = load <2 x i32>, ptr %a
  %c = trunc <2 x i32> %x to <2 x i1>
  %m = shufflevector <2 x i1> %c, <2 x i1> <i1 0, i1 1>, <2 x i32> <i32 1, i32 0>
  %r = sext <2 x i1> %m to <2 x i32>
  store <2 x i32> %r, ptr %o
  ret void
}

define void @f15(ptr %a, ptr %b, ptr %o) {
  %x = load <2 x float>, ptr %a
  %y = load <2 x float>, ptr %b
  %r = select <2 x i1> <i1 0, i1 1>, <2 x float> %x, <2 x float> %y
  store <2 x float> %r, ptr %o
  ret void
}

define void @f16(ptr %a, ptr %b, ptr %o) {
  %x = load <8 x i16>, ptr %a
  %y = load <8 x i16>, ptr %b
  %r = select <8 x i1> <i1 1, i1 0, i1 1, i1 1, i1 0, i1 0, i1 0, i1 1>, <8 x i16> %x, <8 x i16> %y
  store <8 x i16> %r, ptr %o
  ret void
}

define void @f17(ptr %a, ptr %b, ptr %o) {
  %r = sext <8 x i1> <i1 1, i1 0, i1 1, i1 1, i1 0, i1 0, i1 0, i1 1> to <8 x i16>
  store <8 x i16> %r, ptr %o
  ret void
}

define void @f18(ptr %a, ptr %b, ptr %o) {
  %r = zext <8 x i1> <i1 1, i1 0, i1 1, i1 1, i1 0, i1 0, i1 0, i1 1> to <8 x i16>
  store <8 x i16> %r, ptr %o
  ret void
}

define void @f19(ptr %a, ptr %b, ptr %o) {
  %x = load <8 x i16>, ptr %a
  %y = load <8 x i16>, ptr %b
  %c = icmp slt <8 x i16> %x, %y
  %m = shufflevector <8 x i1> %c, <8 x i1> <i1 1, i1 0, i1 1, i1 1, i1 0, i1 0, i1 0, i1 1>, <8 x i32> <i32 1, i32 4, i32 7, i32 10, i32 13, i32 0, i32 3, i32 6>
  %r = select <8 x i1> %m, <8 x i16> %x, <8 x i16> %y
  store <8 x i16> %r, ptr %o
  ret void
}

define void @f20(ptr %a, ptr %b, ptr %o) {
  %x = load <8 x i16>, ptr %a
  %c = trunc <8 x i16> %x to <8 x i1>
  %m = shufflevector <8 x i1> %c, <8 x i1> <i1 1, i1 0, i1 1, i1 1, i1 0, i1 0, i1 0, i1 1>, <8 x i32> <i32 1, i32 4, i32 7, i32 10, i32 13, i32 0, i32 3, i32 6>
  %r = sext <8 x i1> %m to <8 x i16>
  store <8 x i16> %r, ptr %o
  ret void
}

define void @f21(ptr %a, ptr %b, ptr %o) {
  %x = load <4 x i32>, ptr %a
  %y = load <4 x i32>, ptr %b
  %r = select <4 x i1> <i1 1, i1 0, i1 0, i1 1>, <4 x i32> %x, <4 x i32> %y
  store <4 x i32> %r, ptr %o
  ret void
}

define void @f22(ptr %a, ptr %b, ptr %o) {
  %r = sext <4 x i1> <i1 1, i1 0, i1 0, i1 1> to <4 x i32>
  store <4 x i32> %r, ptr %o
  ret void
}

define void @f23(ptr %a, ptr %b, ptr %o) {
  %r = zext <4 x i1> <i1 1, i1 0, i1 0, i1 1> to <4 x i32>
  store <4 x i32> %r, ptr %o
  ret void
}

define void @f24(ptr %a, ptr %b, ptr %o) {
  %x = load <4 x i32>, ptr %a
  %y = load <4 x i32>, ptr %b
  %c = icmp slt <4 x i32> %x, %y
  %m = shufflevector <4 x i1> %c, <4 x i1> <i1 1, i1 0, i1 0, i1 1>, <4 x i32> <i32 1, i32 4, i32 7, i32 2>
  %r = select <4 x i1> %m, <4 x i32> %x, <4 x i32> %y
  store <4 x i32> %r, ptr %o
  ret void
}

define void @f25(ptr %a, ptr %b, ptr %o) {
  %x = load <4 x i32>, ptr %a
  %c = trunc <4 x i32> %x to <4 x i1>
  %m = shufflevector <4 x i1> %c, <4 x i1> <i1 1, i1 0, i1 0, i1 1>, <4 x i32> <i32 1, i32 4, i32 7, i32 2>
  %r = sext <4 x i1> %m to <4 x i32>
  store <4 x i32> %r, ptr %o
  ret void
}

define void @f26(ptr %a, ptr %b, ptr %o) {
  %x = load <4 x i8>, ptr %a
  %y = load <4 x i8>, ptr %b
  %r = select <4 x i1> <i1 1, i1 0, i1 0, i1 1>, <4 x i8> %x, <4 x i8> %y
  store <4 x i8> %r, ptr %o
  ret void
}

define void @f27(ptr %a, ptr %b, ptr %o) {
  %r = sext <4 x i1> <i1 1, i1 0, i1 0, i1 1> to <4 x i8>
  store <4 x i8> %r, ptr %o
  ret void
}

define void @f28(ptr %a, ptr %b, ptr %o) {
  %r = zext <4 x i1> <i1 1, i1 0, i1 0, i1 1> to <4 x i8>
  store <4 x i8> %r, ptr %o
  ret void
}

define void @f29(ptr %a, ptr %b, ptr %o) {
  %x = load <4 x i8>, ptr %a
  %y = load <4 x i8>, ptr %b
  %c = icmp slt <4 x i8> %x, %y
  %m = shufflevector <4 x i1> %c, <4 x i1> <i1 1, i1 0, i1 0, i1 1>, <4 x i32> <i32 1, i32 4, i32 7, i32 2>
  %r = select <4 x i1> %m, <4 x i8> %x, <4 x i8> %y
  store <4 x i8> %r, ptr %o
  ret void
}

define void @f30(ptr %a, ptr %b, ptr %o) {
  %x = load <4 x i8>, ptr %a
  %c = trunc <4 x i8> %x to <4 x i1>
  %m = shufflevector <4 x i1> %c, <4 x i1> <i1 1, i1 0, i1 0, i1 1>, <4 x i32> <i32 1, i32 4, i32 7, i32 2>
  %r = sext <4 x i1> %m to <4 x i8>
  store <4 x i8> %r, ptr %o
  ret void
}

define void @f31(ptr %a, ptr %b, ptr %o) {
  %x = load <2 x i16>, ptr %a
  %y = load <2 x i16>, ptr %b
  %r = select <2 x i1> <i1 0, i1 1>, <2 x i16> %x, <2 x i16> %y
  store <2 x i16> %r, ptr %o
  ret void
}

define void @f32(ptr %a, ptr %b, ptr %o) {
  %r = sext <2 x i1> <i1 0, i1 1> to <2 x i16>
  store <2 x i16> %r, ptr %o
  ret void
}

define void @f33(ptr %a, ptr %b, ptr %o) {
  %r = zext <2 x i1> <i1 0, i1 1> to <2 x i16>
  store <2 x i16> %r, ptr %o
  ret void
}

define void @f34(ptr %a, ptr %b, ptr %o) {
  %x = load <2 x i16>, ptr %a
  %y = load <2 x i16>, ptr %b
  %c = icmp slt <2 x i16> %x, %y
  %m = shufflevector <2 x i1> %c, <2 x i1> <i1 0, i1 1>, <2 x i32> <i32 1, i32 0>
  %r = select <2 x i1> %m, <2 x i16> %x, <2 x i16> %y
  store <2 x i16> %r, ptr %o
  ret void
}

define void @f35(ptr %a, ptr %b, ptr %o) {
  %x = load <2 x i16>, ptr %a
  %c = trunc <2 x i16> %x to <2 x i1>
  %m = shufflevector <2 x i1> %c, <2 x i1> <i1 0, i1 1>, <2 x i32> <i32 1, i32 0>
  %r = sext <2 x i1> %m to <2 x i16>
  store <2 x i16> %r, ptr %o
  ret void
}

define void @f36(ptr %a, ptr %b, ptr %o) {
  %x = load <3 x i8>, ptr %a
  %c = icmp slt <3 x i8> %x, <i8 1, i8 1, i8 1>
  %m = shufflevector <3 x i1> %c, <3 x i1> poison, <8 x i32> <i32 2, i32 1, i32 0, i32 2, i32 1, i32 0, i32 2, i32 1>
  %r = zext <8 x i1> %m to <8 x i32>
  store <8 x i32> %r, ptr %o
  ret void
}
