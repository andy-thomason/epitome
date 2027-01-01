; Integers of odd widths: a constant on the left of a comparison, shift or
; division; conversions to and from floating point.
target triple = "arm64-apple-macosx14.0.0"

define void @f0(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i3
  %c = icmp ult i3 -3, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f1(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i3
  %c = icmp ugt i3 -3, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f2(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i3
  %c = icmp slt i3 -3, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f3(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i3
  %c = icmp sge i3 -3, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f4(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i3
  %s = and i3 %x, 1
  %r = lshr i3 -3, %s
  %z = zext i3 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f5(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i3
  %s = and i3 %x, 1
  %r = ashr i3 -3, %s
  %z = zext i3 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f6(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i3
  %s = or i3 %x, 1
  %r = udiv i3 -3, %s
  %z = zext i3 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f7(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i3
  %s = or i3 %x, 1
  %r = urem i3 -3, %s
  %z = zext i3 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f8(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i3
  %s = or i3 %x, 1
  %r = sdiv i3 -3, %s
  %z = zext i3 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f9(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i3
  %r = sitofp i3 %x to double
  store double %r, ptr %o
  ret void
}

define void @f10(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i3
  %r = sitofp i3 %x to float
  store float %r, ptr %o
  ret void
}

define void @f11(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i3
  %r = uitofp i3 %x to double
  store double %r, ptr %o
  ret void
}

define void @f12(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i3
  %r = uitofp i3 %x to float
  store float %r, ptr %o
  ret void
}

define void @f13(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to double
  %r = fptosi double %d to i3
  %z = zext i3 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f14(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to float
  %r = fptosi float %d to i3
  %z = zext i3 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f15(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to double
  %r = fptoui double %d to i3
  %z = zext i3 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f16(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to float
  %r = fptoui float %d to i3
  %z = zext i3 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f17(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i7
  %c = icmp ult i7 -5, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f18(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i7
  %c = icmp ugt i7 -5, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f19(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i7
  %c = icmp slt i7 -5, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f20(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i7
  %c = icmp sge i7 -5, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f21(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i7
  %s = and i7 %x, 1
  %r = lshr i7 -5, %s
  %z = zext i7 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f22(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i7
  %s = and i7 %x, 1
  %r = ashr i7 -5, %s
  %z = zext i7 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f23(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i7
  %s = or i7 %x, 1
  %r = udiv i7 -5, %s
  %z = zext i7 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f24(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i7
  %s = or i7 %x, 1
  %r = urem i7 -5, %s
  %z = zext i7 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f25(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i7
  %s = or i7 %x, 1
  %r = sdiv i7 -5, %s
  %z = zext i7 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f26(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i7
  %r = sitofp i7 %x to double
  store double %r, ptr %o
  ret void
}

define void @f27(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i7
  %r = sitofp i7 %x to float
  store float %r, ptr %o
  ret void
}

define void @f28(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i7
  %r = uitofp i7 %x to double
  store double %r, ptr %o
  ret void
}

define void @f29(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i7
  %r = uitofp i7 %x to float
  store float %r, ptr %o
  ret void
}

define void @f30(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to double
  %r = fptosi double %d to i7
  %z = zext i7 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f31(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to float
  %r = fptosi float %d to i7
  %z = zext i7 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f32(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to double
  %r = fptoui double %d to i7
  %z = zext i7 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f33(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to float
  %r = fptoui float %d to i7
  %z = zext i7 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f34(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i12
  %c = icmp ult i12 -5, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f35(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i12
  %c = icmp ugt i12 -5, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f36(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i12
  %c = icmp slt i12 -5, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f37(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i12
  %c = icmp sge i12 -5, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f38(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i12
  %s = and i12 %x, 3
  %r = lshr i12 -5, %s
  %z = zext i12 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f39(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i12
  %s = and i12 %x, 3
  %r = ashr i12 -5, %s
  %z = zext i12 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f40(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i12
  %s = or i12 %x, 1
  %r = udiv i12 -5, %s
  %z = zext i12 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f41(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i12
  %s = or i12 %x, 1
  %r = urem i12 -5, %s
  %z = zext i12 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f42(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i12
  %s = or i12 %x, 1
  %r = sdiv i12 -5, %s
  %z = zext i12 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f43(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i12
  %r = sitofp i12 %x to double
  store double %r, ptr %o
  ret void
}

define void @f44(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i12
  %r = sitofp i12 %x to float
  store float %r, ptr %o
  ret void
}

define void @f45(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i12
  %r = uitofp i12 %x to double
  store double %r, ptr %o
  ret void
}

define void @f46(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i12
  %r = uitofp i12 %x to float
  store float %r, ptr %o
  ret void
}

define void @f47(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to double
  %r = fptosi double %d to i12
  %z = zext i12 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f48(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to float
  %r = fptosi float %d to i12
  %z = zext i12 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f49(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to double
  %r = fptoui double %d to i12
  %z = zext i12 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f50(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to float
  %r = fptoui float %d to i12
  %z = zext i12 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f51(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i24
  %c = icmp ult i24 -5, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f52(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i24
  %c = icmp ugt i24 -5, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f53(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i24
  %c = icmp slt i24 -5, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f54(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i24
  %c = icmp sge i24 -5, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f55(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i24
  %s = and i24 %x, 3
  %r = lshr i24 -5, %s
  %z = zext i24 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f56(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i24
  %s = and i24 %x, 3
  %r = ashr i24 -5, %s
  %z = zext i24 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f57(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i24
  %s = or i24 %x, 1
  %r = udiv i24 -5, %s
  %z = zext i24 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f58(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i24
  %s = or i24 %x, 1
  %r = urem i24 -5, %s
  %z = zext i24 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f59(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i24
  %s = or i24 %x, 1
  %r = sdiv i24 -5, %s
  %z = zext i24 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f60(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i24
  %r = sitofp i24 %x to double
  store double %r, ptr %o
  ret void
}

define void @f61(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i24
  %r = sitofp i24 %x to float
  store float %r, ptr %o
  ret void
}

define void @f62(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i24
  %r = uitofp i24 %x to double
  store double %r, ptr %o
  ret void
}

define void @f63(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i24
  %r = uitofp i24 %x to float
  store float %r, ptr %o
  ret void
}

define void @f64(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to double
  %r = fptosi double %d to i24
  %z = zext i24 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f65(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to float
  %r = fptosi float %d to i24
  %z = zext i24 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f66(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to double
  %r = fptoui double %d to i24
  %z = zext i24 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f67(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to float
  %r = fptoui float %d to i24
  %z = zext i24 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f68(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i33
  %c = icmp ult i33 -5, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f69(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i33
  %c = icmp ugt i33 -5, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f70(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i33
  %c = icmp slt i33 -5, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f71(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i33
  %c = icmp sge i33 -5, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f72(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i33
  %s = and i33 %x, 3
  %r = lshr i33 -5, %s
  %z = zext i33 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f73(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i33
  %s = and i33 %x, 3
  %r = ashr i33 -5, %s
  %z = zext i33 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f74(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i33
  %s = or i33 %x, 1
  %r = udiv i33 -5, %s
  %z = zext i33 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f75(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i33
  %s = or i33 %x, 1
  %r = urem i33 -5, %s
  %z = zext i33 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f76(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i33
  %s = or i33 %x, 1
  %r = sdiv i33 -5, %s
  %z = zext i33 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f77(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i33
  %r = sitofp i33 %x to double
  store double %r, ptr %o
  ret void
}

define void @f78(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i33
  %r = sitofp i33 %x to float
  store float %r, ptr %o
  ret void
}

define void @f79(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i33
  %r = uitofp i33 %x to double
  store double %r, ptr %o
  ret void
}

define void @f80(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i33
  %r = uitofp i33 %x to float
  store float %r, ptr %o
  ret void
}

define void @f81(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to double
  %r = fptosi double %d to i33
  %z = zext i33 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f82(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to float
  %r = fptosi float %d to i33
  %z = zext i33 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f83(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to double
  %r = fptoui double %d to i33
  %z = zext i33 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f84(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to float
  %r = fptoui float %d to i33
  %z = zext i33 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f85(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i48
  %c = icmp ult i48 -5, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f86(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i48
  %c = icmp ugt i48 -5, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f87(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i48
  %c = icmp slt i48 -5, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f88(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i48
  %c = icmp sge i48 -5, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f89(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i48
  %s = and i48 %x, 3
  %r = lshr i48 -5, %s
  %z = zext i48 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f90(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i48
  %s = and i48 %x, 3
  %r = ashr i48 -5, %s
  %z = zext i48 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f91(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i48
  %s = or i48 %x, 1
  %r = udiv i48 -5, %s
  %z = zext i48 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f92(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i48
  %s = or i48 %x, 1
  %r = urem i48 -5, %s
  %z = zext i48 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f93(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i48
  %s = or i48 %x, 1
  %r = sdiv i48 -5, %s
  %z = zext i48 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f94(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i48
  %r = sitofp i48 %x to double
  store double %r, ptr %o
  ret void
}

define void @f95(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i48
  %r = sitofp i48 %x to float
  store float %r, ptr %o
  ret void
}

define void @f96(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i48
  %r = uitofp i48 %x to double
  store double %r, ptr %o
  ret void
}

define void @f97(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i48
  %r = uitofp i48 %x to float
  store float %r, ptr %o
  ret void
}

define void @f98(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to double
  %r = fptosi double %d to i48
  %z = zext i48 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f99(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to float
  %r = fptosi float %d to i48
  %z = zext i48 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f100(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to double
  %r = fptoui double %d to i48
  %z = zext i48 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f101(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to float
  %r = fptoui float %d to i48
  %z = zext i48 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f102(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i63
  %c = icmp ult i63 -5, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f103(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i63
  %c = icmp ugt i63 -5, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f104(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i63
  %c = icmp slt i63 -5, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f105(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i63
  %c = icmp sge i63 -5, %x
  %r = zext i1 %c to i32
  store i32 %r, ptr %o
  ret void
}

define void @f106(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i63
  %s = and i63 %x, 3
  %r = lshr i63 -5, %s
  %z = zext i63 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f107(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i63
  %s = and i63 %x, 3
  %r = ashr i63 -5, %s
  %z = zext i63 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f108(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i63
  %s = or i63 %x, 1
  %r = udiv i63 -5, %s
  %z = zext i63 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f109(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i63
  %s = or i63 %x, 1
  %r = urem i63 -5, %s
  %z = zext i63 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f110(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i63
  %s = or i63 %x, 1
  %r = sdiv i63 -5, %s
  %z = zext i63 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f111(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i63
  %r = sitofp i63 %x to double
  store double %r, ptr %o
  ret void
}

define void @f112(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i63
  %r = sitofp i63 %x to float
  store float %r, ptr %o
  ret void
}

define void @f113(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i63
  %r = uitofp i63 %x to double
  store double %r, ptr %o
  ret void
}

define void @f114(ptr %a, ptr %b, ptr %o) {
  %l = load i64, ptr %a
  %x = trunc i64 %l to i63
  %r = uitofp i63 %x to float
  store float %r, ptr %o
  ret void
}

define void @f115(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to double
  %r = fptosi double %d to i63
  %z = zext i63 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f116(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to float
  %r = fptosi float %d to i63
  %z = zext i63 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f117(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to double
  %r = fptoui double %d to i63
  %z = zext i63 %r to i64
  store i64 %z, ptr %o
  ret void
}

define void @f118(ptr %a, ptr %b, ptr %o) {
  %b8 = load i8, ptr %b
  %s = and i8 %b8, 3
  %d = uitofp i8 %s to float
  %r = fptoui float %d to i63
  %z = zext i63 %r to i64
  store i64 %z, ptr %o
  ret void
}
