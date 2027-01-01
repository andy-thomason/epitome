; `sshl.sat` of integers wider than 64 bits, past their limits both ways.
target triple = "arm64-apple-macosx14.0.0"

declare i100 @llvm.sshl.sat.i100(i100, i100)
declare i128 @llvm.sshl.sat.i128(i128, i128)
declare i72 @llvm.sshl.sat.i72(i72, i72)
declare i96 @llvm.sshl.sat.i96(i96, i96)

define void @f0(ptr %a, ptr %b, ptr %o) {
  %l = load i128, ptr %a
  %y = trunc i128 %l to i72
  %x = ashr i72 %y, 20
  %n = xor i72 %x, -1
  %b8 = load i8, ptr %b
  %s8 = and i8 %b8, 31
  %s = zext i8 %s8 to i72
  %r = call i72 @llvm.sshl.sat.i72(i72 %x, i72 %s)
  %z = zext i72 %r to i128
  store i128 %z, ptr %o
  ret void
}

define void @f1(ptr %a, ptr %b, ptr %o) {
  %l = load i128, ptr %a
  %y = trunc i128 %l to i72
  %x = ashr i72 %y, 20
  %n = xor i72 %x, -1
  %b8 = load i8, ptr %b
  %s8 = and i8 %b8, 31
  %s = zext i8 %s8 to i72
  %r = call i72 @llvm.sshl.sat.i72(i72 %n, i72 %s)
  %z = zext i72 %r to i128
  store i128 %z, ptr %o
  ret void
}

define void @f2(ptr %a, ptr %b, ptr %o) {
  %l = load i128, ptr %a
  %y = trunc i128 %l to i96
  %x = ashr i96 %y, 20
  %n = xor i96 %x, -1
  %b8 = load i8, ptr %b
  %s8 = and i8 %b8, 31
  %s = zext i8 %s8 to i96
  %r = call i96 @llvm.sshl.sat.i96(i96 %x, i96 %s)
  %z = zext i96 %r to i128
  store i128 %z, ptr %o
  ret void
}

define void @f3(ptr %a, ptr %b, ptr %o) {
  %l = load i128, ptr %a
  %y = trunc i128 %l to i96
  %x = ashr i96 %y, 20
  %n = xor i96 %x, -1
  %b8 = load i8, ptr %b
  %s8 = and i8 %b8, 31
  %s = zext i8 %s8 to i96
  %r = call i96 @llvm.sshl.sat.i96(i96 %n, i96 %s)
  %z = zext i96 %r to i128
  store i128 %z, ptr %o
  ret void
}

define void @f4(ptr %a, ptr %b, ptr %o) {
  %l = load i128, ptr %a
  %y = trunc i128 %l to i100
  %x = ashr i100 %y, 20
  %n = xor i100 %x, -1
  %b8 = load i8, ptr %b
  %s8 = and i8 %b8, 31
  %s = zext i8 %s8 to i100
  %r = call i100 @llvm.sshl.sat.i100(i100 %x, i100 %s)
  %z = zext i100 %r to i128
  store i128 %z, ptr %o
  ret void
}

define void @f5(ptr %a, ptr %b, ptr %o) {
  %l = load i128, ptr %a
  %y = trunc i128 %l to i100
  %x = ashr i100 %y, 20
  %n = xor i100 %x, -1
  %b8 = load i8, ptr %b
  %s8 = and i8 %b8, 31
  %s = zext i8 %s8 to i100
  %r = call i100 @llvm.sshl.sat.i100(i100 %n, i100 %s)
  %z = zext i100 %r to i128
  store i128 %z, ptr %o
  ret void
}

define void @f6(ptr %a, ptr %b, ptr %o) {
  %l = load i128, ptr %a
  %y = add i128 %l, 0
  %x = ashr i128 %y, 20
  %n = xor i128 %x, -1
  %b8 = load i8, ptr %b
  %s8 = and i8 %b8, 31
  %s = zext i8 %s8 to i128
  %r = call i128 @llvm.sshl.sat.i128(i128 %x, i128 %s)
  %z = add i128 %r, 0
  store i128 %z, ptr %o
  ret void
}

define void @f7(ptr %a, ptr %b, ptr %o) {
  %l = load i128, ptr %a
  %y = add i128 %l, 0
  %x = ashr i128 %y, 20
  %n = xor i128 %x, -1
  %b8 = load i8, ptr %b
  %s8 = and i8 %b8, 31
  %s = zext i8 %s8 to i128
  %r = call i128 @llvm.sshl.sat.i128(i128 %n, i128 %s)
  %z = add i128 %r, 0
  store i128 %z, ptr %o
  ret void
}
