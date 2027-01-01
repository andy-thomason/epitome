; Integers of widths no register has: to and from floating point, and with
; a constant as the first operand, where the bits above the width count.
; Each function reads %in and writes %out (table_main.c calls them).
target triple = "x86_64-unknown-linux-gnu"

declare i24 @llvm.fptosi.sat.i24.f64(double)
declare i24 @llvm.fptoui.sat.i24.f64(double)
declare i3 @llvm.fptosi.sat.i3.f64(double)
declare i3 @llvm.fptoui.sat.i3.f64(double)
declare i33 @llvm.fptosi.sat.i33.f64(double)
declare i33 @llvm.fptoui.sat.i33.f64(double)
declare i48 @llvm.fptosi.sat.i48.f64(double)
declare i48 @llvm.fptoui.sat.i48.f64(double)
declare i63 @llvm.fptosi.sat.i63.f64(double)
declare i63 @llvm.fptoui.sat.i63.f64(double)
declare i9 @llvm.fptosi.sat.i9.f64(double)
declare i9 @llvm.fptoui.sat.i9.f64(double)
declare { i24, i1 } @llvm.umul.with.overflow.i24(i24, i24)
declare { i24, i1 } @llvm.usub.with.overflow.i24(i24, i24)
declare { i3, i1 } @llvm.umul.with.overflow.i3(i3, i3)
declare { i3, i1 } @llvm.usub.with.overflow.i3(i3, i3)
declare { i33, i1 } @llvm.umul.with.overflow.i33(i33, i33)
declare { i33, i1 } @llvm.usub.with.overflow.i33(i33, i33)
declare { i48, i1 } @llvm.umul.with.overflow.i48(i48, i48)
declare { i48, i1 } @llvm.usub.with.overflow.i48(i48, i48)
declare { i63, i1 } @llvm.umul.with.overflow.i63(i63, i63)
declare { i63, i1 } @llvm.usub.with.overflow.i63(i63, i63)
declare { i9, i1 } @llvm.umul.with.overflow.i9(i9, i9)
declare { i9, i1 } @llvm.usub.with.overflow.i9(i9, i9)

define void @sitofp_i3_float(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i3
  %pb = getelementptr i8, ptr %in, i64 8
  %bw = load i64, ptr %pb, align 1
  %b = trunc i64 %bw to i3
  %c = add i3 %a, %b
  %r = sitofp i3 %c to float
  store float %r, ptr %out, align 1
  ret void
}

define void @sitofp_i3_double(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i3
  %pb = getelementptr i8, ptr %in, i64 8
  %bw = load i64, ptr %pb, align 1
  %b = trunc i64 %bw to i3
  %c = add i3 %a, %b
  %r = sitofp i3 %c to double
  store double %r, ptr %out, align 1
  ret void
}

define void @uitofp_i3_float(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i3
  %pb = getelementptr i8, ptr %in, i64 8
  %bw = load i64, ptr %pb, align 1
  %b = trunc i64 %bw to i3
  %c = add i3 %a, %b
  %r = uitofp i3 %c to float
  store float %r, ptr %out, align 1
  ret void
}

define void @uitofp_i3_double(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i3
  %pb = getelementptr i8, ptr %in, i64 8
  %bw = load i64, ptr %pb, align 1
  %b = trunc i64 %bw to i3
  %c = add i3 %a, %b
  %r = uitofp i3 %c to double
  store double %r, ptr %out, align 1
  ret void
}

define void @fptosi_sat_i3(ptr %out, ptr %in) {
  %px = getelementptr i8, ptr %in, i64 0
  %x = load double, ptr %px, align 1
  %r = call i3 @llvm.fptosi.sat.i3.f64(double %x)
  %z = zext i3 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @fptoui_sat_i3(ptr %out, ptr %in) {
  %px = getelementptr i8, ptr %in, i64 0
  %x = load double, ptr %px, align 1
  %r = call i3 @llvm.fptoui.sat.i3.f64(double %x)
  %z = zext i3 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @udiv_of_const_i3(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i3
  %h = lshr i3 %a, 1
  %n = or i3 %h, 1
  %r = udiv i3 -2, %n
  %z = zext i3 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @urem_of_const_i3(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i3
  %h = lshr i3 %a, 1
  %n = or i3 %h, 1
  %r = urem i3 -2, %n
  %z = zext i3 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @sdiv_of_const_i3(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i3
  %h = lshr i3 %a, 1
  %n = or i3 %h, 1
  %r = sdiv i3 -2, %n
  %z = zext i3 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @srem_of_const_i3(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i3
  %h = lshr i3 %a, 1
  %n = or i3 %h, 1
  %r = srem i3 -2, %n
  %z = zext i3 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @lshr_of_const_i3(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i3
  %s = and i3 %a, 1
  %r = lshr i3 -2, %s
  %z = zext i3 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @icmp_ult_const_i3(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i3
  %c = icmp ult i3 -2, %a
  %r = zext i1 %c to i8
  store i8 %r, ptr %out
  ret void
}

define void @icmp_slt_const_i3(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i3
  %c = icmp slt i3 -2, %a
  %r = zext i1 %c to i8
  store i8 %r, ptr %out
  ret void
}

define void @icmp_eq_const_i3(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i3
  %c = icmp eq i3 -2, %a
  %r = zext i1 %c to i8
  store i8 %r, ptr %out
  ret void
}

define void @umul_overflow_const_i3(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i3
  %s = call { i3, i1 } @llvm.umul.with.overflow.i3(i3 -2, i3 %a)
  %v = extractvalue { i3, i1 } %s, 1
  %e = zext i1 %v to i8
  store i8 %e, ptr %out
  ret void
}

define void @usub_overflow_const_i3(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i3
  %s = call { i3, i1 } @llvm.usub.with.overflow.i3(i3 -2, i3 %a)
  %v = extractvalue { i3, i1 } %s, 1
  %e = zext i1 %v to i8
  store i8 %e, ptr %out
  ret void
}

define void @sitofp_i9_float(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i9
  %pb = getelementptr i8, ptr %in, i64 8
  %bw = load i64, ptr %pb, align 1
  %b = trunc i64 %bw to i9
  %c = add i9 %a, %b
  %r = sitofp i9 %c to float
  store float %r, ptr %out, align 1
  ret void
}

define void @sitofp_i9_double(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i9
  %pb = getelementptr i8, ptr %in, i64 8
  %bw = load i64, ptr %pb, align 1
  %b = trunc i64 %bw to i9
  %c = add i9 %a, %b
  %r = sitofp i9 %c to double
  store double %r, ptr %out, align 1
  ret void
}

define void @uitofp_i9_float(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i9
  %pb = getelementptr i8, ptr %in, i64 8
  %bw = load i64, ptr %pb, align 1
  %b = trunc i64 %bw to i9
  %c = add i9 %a, %b
  %r = uitofp i9 %c to float
  store float %r, ptr %out, align 1
  ret void
}

define void @uitofp_i9_double(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i9
  %pb = getelementptr i8, ptr %in, i64 8
  %bw = load i64, ptr %pb, align 1
  %b = trunc i64 %bw to i9
  %c = add i9 %a, %b
  %r = uitofp i9 %c to double
  store double %r, ptr %out, align 1
  ret void
}

define void @fptosi_sat_i9(ptr %out, ptr %in) {
  %px = getelementptr i8, ptr %in, i64 0
  %x = load double, ptr %px, align 1
  %r = call i9 @llvm.fptosi.sat.i9.f64(double %x)
  %z = zext i9 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @fptoui_sat_i9(ptr %out, ptr %in) {
  %px = getelementptr i8, ptr %in, i64 0
  %x = load double, ptr %px, align 1
  %r = call i9 @llvm.fptoui.sat.i9.f64(double %x)
  %z = zext i9 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @udiv_of_const_i9(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i9
  %h = lshr i9 %a, 1
  %n = or i9 %h, 1
  %r = udiv i9 -86, %n
  %z = zext i9 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @urem_of_const_i9(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i9
  %h = lshr i9 %a, 1
  %n = or i9 %h, 1
  %r = urem i9 -86, %n
  %z = zext i9 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @sdiv_of_const_i9(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i9
  %h = lshr i9 %a, 1
  %n = or i9 %h, 1
  %r = sdiv i9 -86, %n
  %z = zext i9 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @srem_of_const_i9(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i9
  %h = lshr i9 %a, 1
  %n = or i9 %h, 1
  %r = srem i9 -86, %n
  %z = zext i9 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @lshr_of_const_i9(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i9
  %s = and i9 %a, 1
  %r = lshr i9 -86, %s
  %z = zext i9 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @icmp_ult_const_i9(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i9
  %c = icmp ult i9 -86, %a
  %r = zext i1 %c to i8
  store i8 %r, ptr %out
  ret void
}

define void @icmp_slt_const_i9(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i9
  %c = icmp slt i9 -86, %a
  %r = zext i1 %c to i8
  store i8 %r, ptr %out
  ret void
}

define void @icmp_eq_const_i9(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i9
  %c = icmp eq i9 -86, %a
  %r = zext i1 %c to i8
  store i8 %r, ptr %out
  ret void
}

define void @umul_overflow_const_i9(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i9
  %s = call { i9, i1 } @llvm.umul.with.overflow.i9(i9 -86, i9 %a)
  %v = extractvalue { i9, i1 } %s, 1
  %e = zext i1 %v to i8
  store i8 %e, ptr %out
  ret void
}

define void @usub_overflow_const_i9(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i9
  %s = call { i9, i1 } @llvm.usub.with.overflow.i9(i9 -86, i9 %a)
  %v = extractvalue { i9, i1 } %s, 1
  %e = zext i1 %v to i8
  store i8 %e, ptr %out
  ret void
}

define void @sitofp_i24_float(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i24
  %pb = getelementptr i8, ptr %in, i64 8
  %bw = load i64, ptr %pb, align 1
  %b = trunc i64 %bw to i24
  %c = add i24 %a, %b
  %r = sitofp i24 %c to float
  store float %r, ptr %out, align 1
  ret void
}

define void @sitofp_i24_double(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i24
  %pb = getelementptr i8, ptr %in, i64 8
  %bw = load i64, ptr %pb, align 1
  %b = trunc i64 %bw to i24
  %c = add i24 %a, %b
  %r = sitofp i24 %c to double
  store double %r, ptr %out, align 1
  ret void
}

define void @uitofp_i24_float(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i24
  %pb = getelementptr i8, ptr %in, i64 8
  %bw = load i64, ptr %pb, align 1
  %b = trunc i64 %bw to i24
  %c = add i24 %a, %b
  %r = uitofp i24 %c to float
  store float %r, ptr %out, align 1
  ret void
}

define void @uitofp_i24_double(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i24
  %pb = getelementptr i8, ptr %in, i64 8
  %bw = load i64, ptr %pb, align 1
  %b = trunc i64 %bw to i24
  %c = add i24 %a, %b
  %r = uitofp i24 %c to double
  store double %r, ptr %out, align 1
  ret void
}

define void @fptosi_sat_i24(ptr %out, ptr %in) {
  %px = getelementptr i8, ptr %in, i64 0
  %x = load double, ptr %px, align 1
  %r = call i24 @llvm.fptosi.sat.i24.f64(double %x)
  %z = zext i24 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @fptoui_sat_i24(ptr %out, ptr %in) {
  %px = getelementptr i8, ptr %in, i64 0
  %x = load double, ptr %px, align 1
  %r = call i24 @llvm.fptoui.sat.i24.f64(double %x)
  %z = zext i24 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @udiv_of_const_i24(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i24
  %h = lshr i24 %a, 1
  %n = or i24 %h, 1
  %r = udiv i24 -2796203, %n
  %z = zext i24 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @urem_of_const_i24(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i24
  %h = lshr i24 %a, 1
  %n = or i24 %h, 1
  %r = urem i24 -2796203, %n
  %z = zext i24 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @sdiv_of_const_i24(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i24
  %h = lshr i24 %a, 1
  %n = or i24 %h, 1
  %r = sdiv i24 -2796203, %n
  %z = zext i24 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @srem_of_const_i24(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i24
  %h = lshr i24 %a, 1
  %n = or i24 %h, 1
  %r = srem i24 -2796203, %n
  %z = zext i24 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @lshr_of_const_i24(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i24
  %s = and i24 %a, 1
  %r = lshr i24 -2796203, %s
  %z = zext i24 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @icmp_ult_const_i24(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i24
  %c = icmp ult i24 -2796203, %a
  %r = zext i1 %c to i8
  store i8 %r, ptr %out
  ret void
}

define void @icmp_slt_const_i24(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i24
  %c = icmp slt i24 -2796203, %a
  %r = zext i1 %c to i8
  store i8 %r, ptr %out
  ret void
}

define void @icmp_eq_const_i24(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i24
  %c = icmp eq i24 -2796203, %a
  %r = zext i1 %c to i8
  store i8 %r, ptr %out
  ret void
}

define void @umul_overflow_const_i24(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i24
  %s = call { i24, i1 } @llvm.umul.with.overflow.i24(i24 -2796203, i24 %a)
  %v = extractvalue { i24, i1 } %s, 1
  %e = zext i1 %v to i8
  store i8 %e, ptr %out
  ret void
}

define void @usub_overflow_const_i24(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i24
  %s = call { i24, i1 } @llvm.usub.with.overflow.i24(i24 -2796203, i24 %a)
  %v = extractvalue { i24, i1 } %s, 1
  %e = zext i1 %v to i8
  store i8 %e, ptr %out
  ret void
}

define void @sitofp_i33_float(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i33
  %pb = getelementptr i8, ptr %in, i64 8
  %bw = load i64, ptr %pb, align 1
  %b = trunc i64 %bw to i33
  %c = add i33 %a, %b
  %r = sitofp i33 %c to float
  store float %r, ptr %out, align 1
  ret void
}

define void @sitofp_i33_double(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i33
  %pb = getelementptr i8, ptr %in, i64 8
  %bw = load i64, ptr %pb, align 1
  %b = trunc i64 %bw to i33
  %c = add i33 %a, %b
  %r = sitofp i33 %c to double
  store double %r, ptr %out, align 1
  ret void
}

define void @uitofp_i33_float(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i33
  %pb = getelementptr i8, ptr %in, i64 8
  %bw = load i64, ptr %pb, align 1
  %b = trunc i64 %bw to i33
  %c = add i33 %a, %b
  %r = uitofp i33 %c to float
  store float %r, ptr %out, align 1
  ret void
}

define void @uitofp_i33_double(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i33
  %pb = getelementptr i8, ptr %in, i64 8
  %bw = load i64, ptr %pb, align 1
  %b = trunc i64 %bw to i33
  %c = add i33 %a, %b
  %r = uitofp i33 %c to double
  store double %r, ptr %out, align 1
  ret void
}

define void @fptosi_sat_i33(ptr %out, ptr %in) {
  %px = getelementptr i8, ptr %in, i64 0
  %x = load double, ptr %px, align 1
  %r = call i33 @llvm.fptosi.sat.i33.f64(double %x)
  %z = zext i33 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @fptoui_sat_i33(ptr %out, ptr %in) {
  %px = getelementptr i8, ptr %in, i64 0
  %x = load double, ptr %px, align 1
  %r = call i33 @llvm.fptoui.sat.i33.f64(double %x)
  %z = zext i33 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @udiv_of_const_i33(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i33
  %h = lshr i33 %a, 1
  %n = or i33 %h, 1
  %r = udiv i33 -1431655766, %n
  %z = zext i33 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @urem_of_const_i33(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i33
  %h = lshr i33 %a, 1
  %n = or i33 %h, 1
  %r = urem i33 -1431655766, %n
  %z = zext i33 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @sdiv_of_const_i33(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i33
  %h = lshr i33 %a, 1
  %n = or i33 %h, 1
  %r = sdiv i33 -1431655766, %n
  %z = zext i33 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @srem_of_const_i33(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i33
  %h = lshr i33 %a, 1
  %n = or i33 %h, 1
  %r = srem i33 -1431655766, %n
  %z = zext i33 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @lshr_of_const_i33(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i33
  %s = and i33 %a, 1
  %r = lshr i33 -1431655766, %s
  %z = zext i33 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @icmp_ult_const_i33(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i33
  %c = icmp ult i33 -1431655766, %a
  %r = zext i1 %c to i8
  store i8 %r, ptr %out
  ret void
}

define void @icmp_slt_const_i33(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i33
  %c = icmp slt i33 -1431655766, %a
  %r = zext i1 %c to i8
  store i8 %r, ptr %out
  ret void
}

define void @icmp_eq_const_i33(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i33
  %c = icmp eq i33 -1431655766, %a
  %r = zext i1 %c to i8
  store i8 %r, ptr %out
  ret void
}

define void @umul_overflow_const_i33(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i33
  %s = call { i33, i1 } @llvm.umul.with.overflow.i33(i33 -1431655766, i33 %a)
  %v = extractvalue { i33, i1 } %s, 1
  %e = zext i1 %v to i8
  store i8 %e, ptr %out
  ret void
}

define void @usub_overflow_const_i33(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i33
  %s = call { i33, i1 } @llvm.usub.with.overflow.i33(i33 -1431655766, i33 %a)
  %v = extractvalue { i33, i1 } %s, 1
  %e = zext i1 %v to i8
  store i8 %e, ptr %out
  ret void
}

define void @sitofp_i48_float(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i48
  %pb = getelementptr i8, ptr %in, i64 8
  %bw = load i64, ptr %pb, align 1
  %b = trunc i64 %bw to i48
  %c = add i48 %a, %b
  %r = sitofp i48 %c to float
  store float %r, ptr %out, align 1
  ret void
}

define void @sitofp_i48_double(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i48
  %pb = getelementptr i8, ptr %in, i64 8
  %bw = load i64, ptr %pb, align 1
  %b = trunc i64 %bw to i48
  %c = add i48 %a, %b
  %r = sitofp i48 %c to double
  store double %r, ptr %out, align 1
  ret void
}

define void @uitofp_i48_float(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i48
  %pb = getelementptr i8, ptr %in, i64 8
  %bw = load i64, ptr %pb, align 1
  %b = trunc i64 %bw to i48
  %c = add i48 %a, %b
  %r = uitofp i48 %c to float
  store float %r, ptr %out, align 1
  ret void
}

define void @uitofp_i48_double(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i48
  %pb = getelementptr i8, ptr %in, i64 8
  %bw = load i64, ptr %pb, align 1
  %b = trunc i64 %bw to i48
  %c = add i48 %a, %b
  %r = uitofp i48 %c to double
  store double %r, ptr %out, align 1
  ret void
}

define void @fptosi_sat_i48(ptr %out, ptr %in) {
  %px = getelementptr i8, ptr %in, i64 0
  %x = load double, ptr %px, align 1
  %r = call i48 @llvm.fptosi.sat.i48.f64(double %x)
  %z = zext i48 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @fptoui_sat_i48(ptr %out, ptr %in) {
  %px = getelementptr i8, ptr %in, i64 0
  %x = load double, ptr %px, align 1
  %r = call i48 @llvm.fptoui.sat.i48.f64(double %x)
  %z = zext i48 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @udiv_of_const_i48(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i48
  %h = lshr i48 %a, 1
  %n = or i48 %h, 1
  %r = udiv i48 -46912496118443, %n
  %z = zext i48 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @urem_of_const_i48(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i48
  %h = lshr i48 %a, 1
  %n = or i48 %h, 1
  %r = urem i48 -46912496118443, %n
  %z = zext i48 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @sdiv_of_const_i48(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i48
  %h = lshr i48 %a, 1
  %n = or i48 %h, 1
  %r = sdiv i48 -46912496118443, %n
  %z = zext i48 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @srem_of_const_i48(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i48
  %h = lshr i48 %a, 1
  %n = or i48 %h, 1
  %r = srem i48 -46912496118443, %n
  %z = zext i48 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @lshr_of_const_i48(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i48
  %s = and i48 %a, 1
  %r = lshr i48 -46912496118443, %s
  %z = zext i48 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @icmp_ult_const_i48(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i48
  %c = icmp ult i48 -46912496118443, %a
  %r = zext i1 %c to i8
  store i8 %r, ptr %out
  ret void
}

define void @icmp_slt_const_i48(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i48
  %c = icmp slt i48 -46912496118443, %a
  %r = zext i1 %c to i8
  store i8 %r, ptr %out
  ret void
}

define void @icmp_eq_const_i48(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i48
  %c = icmp eq i48 -46912496118443, %a
  %r = zext i1 %c to i8
  store i8 %r, ptr %out
  ret void
}

define void @umul_overflow_const_i48(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i48
  %s = call { i48, i1 } @llvm.umul.with.overflow.i48(i48 -46912496118443, i48 %a)
  %v = extractvalue { i48, i1 } %s, 1
  %e = zext i1 %v to i8
  store i8 %e, ptr %out
  ret void
}

define void @usub_overflow_const_i48(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i48
  %s = call { i48, i1 } @llvm.usub.with.overflow.i48(i48 -46912496118443, i48 %a)
  %v = extractvalue { i48, i1 } %s, 1
  %e = zext i1 %v to i8
  store i8 %e, ptr %out
  ret void
}

define void @sitofp_i63_float(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i63
  %pb = getelementptr i8, ptr %in, i64 8
  %bw = load i64, ptr %pb, align 1
  %b = trunc i64 %bw to i63
  %c = add i63 %a, %b
  %r = sitofp i63 %c to float
  store float %r, ptr %out, align 1
  ret void
}

define void @sitofp_i63_double(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i63
  %pb = getelementptr i8, ptr %in, i64 8
  %bw = load i64, ptr %pb, align 1
  %b = trunc i64 %bw to i63
  %c = add i63 %a, %b
  %r = sitofp i63 %c to double
  store double %r, ptr %out, align 1
  ret void
}

define void @uitofp_i63_float(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i63
  %pb = getelementptr i8, ptr %in, i64 8
  %bw = load i64, ptr %pb, align 1
  %b = trunc i64 %bw to i63
  %c = add i63 %a, %b
  %r = uitofp i63 %c to float
  store float %r, ptr %out, align 1
  ret void
}

define void @uitofp_i63_double(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i63
  %pb = getelementptr i8, ptr %in, i64 8
  %bw = load i64, ptr %pb, align 1
  %b = trunc i64 %bw to i63
  %c = add i63 %a, %b
  %r = uitofp i63 %c to double
  store double %r, ptr %out, align 1
  ret void
}

define void @fptosi_sat_i63(ptr %out, ptr %in) {
  %px = getelementptr i8, ptr %in, i64 0
  %x = load double, ptr %px, align 1
  %r = call i63 @llvm.fptosi.sat.i63.f64(double %x)
  %z = zext i63 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @fptoui_sat_i63(ptr %out, ptr %in) {
  %px = getelementptr i8, ptr %in, i64 0
  %x = load double, ptr %px, align 1
  %r = call i63 @llvm.fptoui.sat.i63.f64(double %x)
  %z = zext i63 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @udiv_of_const_i63(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i63
  %h = lshr i63 %a, 1
  %n = or i63 %h, 1
  %r = udiv i63 -1537228672809129302, %n
  %z = zext i63 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @urem_of_const_i63(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i63
  %h = lshr i63 %a, 1
  %n = or i63 %h, 1
  %r = urem i63 -1537228672809129302, %n
  %z = zext i63 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @sdiv_of_const_i63(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i63
  %h = lshr i63 %a, 1
  %n = or i63 %h, 1
  %r = sdiv i63 -1537228672809129302, %n
  %z = zext i63 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @srem_of_const_i63(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i63
  %h = lshr i63 %a, 1
  %n = or i63 %h, 1
  %r = srem i63 -1537228672809129302, %n
  %z = zext i63 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @lshr_of_const_i63(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i63
  %s = and i63 %a, 1
  %r = lshr i63 -1537228672809129302, %s
  %z = zext i63 %r to i64
  store i64 %z, ptr %out, align 1
  ret void
}

define void @icmp_ult_const_i63(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i63
  %c = icmp ult i63 -1537228672809129302, %a
  %r = zext i1 %c to i8
  store i8 %r, ptr %out
  ret void
}

define void @icmp_slt_const_i63(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i63
  %c = icmp slt i63 -1537228672809129302, %a
  %r = zext i1 %c to i8
  store i8 %r, ptr %out
  ret void
}

define void @icmp_eq_const_i63(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i63
  %c = icmp eq i63 -1537228672809129302, %a
  %r = zext i1 %c to i8
  store i8 %r, ptr %out
  ret void
}

define void @umul_overflow_const_i63(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i63
  %s = call { i63, i1 } @llvm.umul.with.overflow.i63(i63 -1537228672809129302, i63 %a)
  %v = extractvalue { i63, i1 } %s, 1
  %e = zext i1 %v to i8
  store i8 %e, ptr %out
  ret void
}

define void @usub_overflow_const_i63(ptr %out, ptr %in) {
  %pa = getelementptr i8, ptr %in, i64 0
  %aw = load i64, ptr %pa, align 1
  %a = trunc i64 %aw to i63
  %s = call { i63, i1 } @llvm.usub.with.overflow.i63(i63 -1537228672809129302, i63 %a)
  %v = extractvalue { i63, i1 } %s, 1
  %e = zext i1 %v to i8
  store i8 %e, ptr %out
  ret void
}

@table = constant [96 x ptr] [ptr @sitofp_i3_float, ptr @sitofp_i3_double, ptr @uitofp_i3_float, ptr @uitofp_i3_double, ptr @fptosi_sat_i3, ptr @fptoui_sat_i3, ptr @udiv_of_const_i3, ptr @urem_of_const_i3, ptr @sdiv_of_const_i3, ptr @srem_of_const_i3, ptr @lshr_of_const_i3, ptr @icmp_ult_const_i3, ptr @icmp_slt_const_i3, ptr @icmp_eq_const_i3, ptr @umul_overflow_const_i3, ptr @usub_overflow_const_i3, ptr @sitofp_i9_float, ptr @sitofp_i9_double, ptr @uitofp_i9_float, ptr @uitofp_i9_double, ptr @fptosi_sat_i9, ptr @fptoui_sat_i9, ptr @udiv_of_const_i9, ptr @urem_of_const_i9, ptr @sdiv_of_const_i9, ptr @srem_of_const_i9, ptr @lshr_of_const_i9, ptr @icmp_ult_const_i9, ptr @icmp_slt_const_i9, ptr @icmp_eq_const_i9, ptr @umul_overflow_const_i9, ptr @usub_overflow_const_i9, ptr @sitofp_i24_float, ptr @sitofp_i24_double, ptr @uitofp_i24_float, ptr @uitofp_i24_double, ptr @fptosi_sat_i24, ptr @fptoui_sat_i24, ptr @udiv_of_const_i24, ptr @urem_of_const_i24, ptr @sdiv_of_const_i24, ptr @srem_of_const_i24, ptr @lshr_of_const_i24, ptr @icmp_ult_const_i24, ptr @icmp_slt_const_i24, ptr @icmp_eq_const_i24, ptr @umul_overflow_const_i24, ptr @usub_overflow_const_i24, ptr @sitofp_i33_float, ptr @sitofp_i33_double, ptr @uitofp_i33_float, ptr @uitofp_i33_double, ptr @fptosi_sat_i33, ptr @fptoui_sat_i33, ptr @udiv_of_const_i33, ptr @urem_of_const_i33, ptr @sdiv_of_const_i33, ptr @srem_of_const_i33, ptr @lshr_of_const_i33, ptr @icmp_ult_const_i33, ptr @icmp_slt_const_i33, ptr @icmp_eq_const_i33, ptr @umul_overflow_const_i33, ptr @usub_overflow_const_i33, ptr @sitofp_i48_float, ptr @sitofp_i48_double, ptr @uitofp_i48_float, ptr @uitofp_i48_double, ptr @fptosi_sat_i48, ptr @fptoui_sat_i48, ptr @udiv_of_const_i48, ptr @urem_of_const_i48, ptr @sdiv_of_const_i48, ptr @srem_of_const_i48, ptr @lshr_of_const_i48, ptr @icmp_ult_const_i48, ptr @icmp_slt_const_i48, ptr @icmp_eq_const_i48, ptr @umul_overflow_const_i48, ptr @usub_overflow_const_i48, ptr @sitofp_i63_float, ptr @sitofp_i63_double, ptr @uitofp_i63_float, ptr @uitofp_i63_double, ptr @fptosi_sat_i63, ptr @fptoui_sat_i63, ptr @udiv_of_const_i63, ptr @urem_of_const_i63, ptr @sdiv_of_const_i63, ptr @srem_of_const_i63, ptr @lshr_of_const_i63, ptr @icmp_ult_const_i63, ptr @icmp_slt_const_i63, ptr @icmp_eq_const_i63, ptr @umul_overflow_const_i63, ptr @usub_overflow_const_i63]
@count = constant i32 96
