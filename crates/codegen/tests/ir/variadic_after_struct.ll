; Variadic functions whose last struct did not fit in the registers left, and
; so left none: the variable arguments are all on the stack (from clang).
; for AArch64 Linux
target datalayout = "e-m:e-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128"
target triple = "aarch64-unknown-linux-gnu"
%struct.__va_list = type { ptr, ptr, ptr, i32, i32 }
define dso_local double @floats(double noundef %0, double noundef %1, double noundef %2, double noundef %3, double noundef %4, double noundef %5, [3 x double] alignstack(8) %6, ...) {
  %8 = alloca %struct.__va_list, align 8
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %8)
  call void @llvm.va_start(ptr nonnull %8)
  %9 = getelementptr inbounds %struct.__va_list, ptr %8, i64 0, i32 4
  %10 = load i32, ptr %9, align 4
  %11 = icmp sgt i32 %10, -1
  br i1 %11, label %20, label %12
12:                                               ; preds = %7
  %13 = add nsw i32 %10, 16
  store i32 %13, ptr %9, align 4
  %14 = icmp slt i32 %10, -15
  br i1 %14, label %15, label %20
15:                                               ; preds = %12
  %16 = getelementptr inbounds %struct.__va_list, ptr %8, i64 0, i32 2
  %17 = load ptr, ptr %16, align 8
  %18 = sext i32 %10 to i64
  %19 = getelementptr inbounds i8, ptr %17, i64 %18
  br label %23
20:                                               ; preds = %12, %7
  %21 = load ptr, ptr %8, align 8
  %22 = getelementptr inbounds i8, ptr %21, i64 8
  store ptr %22, ptr %8, align 8
  br label %23
23:                                               ; preds = %20, %15
  %24 = phi ptr [ %19, %15 ], [ %21, %20 ]
  %25 = load double, ptr %24, align 8
  %26 = load i32, ptr %9, align 4
  %27 = icmp sgt i32 %26, -1
  br i1 %27, label %36, label %28
28:                                               ; preds = %23
  %29 = add nsw i32 %26, 16
  store i32 %29, ptr %9, align 4
  %30 = icmp slt i32 %26, -15
  br i1 %30, label %31, label %36
31:                                               ; preds = %28
  %32 = getelementptr inbounds %struct.__va_list, ptr %8, i64 0, i32 2
  %33 = load ptr, ptr %32, align 8
  %34 = sext i32 %26 to i64
  %35 = getelementptr inbounds i8, ptr %33, i64 %34
  br label %39
36:                                               ; preds = %28, %23
  %37 = load ptr, ptr %8, align 8
  %38 = getelementptr inbounds i8, ptr %37, i64 8
  store ptr %38, ptr %8, align 8
  br label %39
39:                                               ; preds = %36, %31
  %40 = phi ptr [ %35, %31 ], [ %37, %36 ]
  %41 = extractvalue [3 x double] %6, 2
  %42 = load double, ptr %40, align 8
  %43 = call double @llvm.fmuladd.f64(double %42, double 1.000000e+01, double %25)
  call void @llvm.va_end(ptr %8)
  %44 = fadd double %41, %43
  %45 = call double @llvm.fmuladd.f64(double %5, double 0.000000e+00, double %44)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %8)
  ret double %45
}
declare void @llvm.lifetime.start.p0(i64 immarg, ptr nocapture)
declare void @llvm.va_start(ptr)
declare double @llvm.fmuladd.f64(double, double, double)
declare void @llvm.va_end(ptr)
declare void @llvm.lifetime.end.p0(i64 immarg, ptr nocapture)
define dso_local i64 @ints(i64 noundef %0, i64 noundef %1, i64 noundef %2, i64 noundef %3, i64 noundef %4, i64 noundef %5, i64 noundef %6, [2 x i64] %7, ...) {
  %9 = alloca %struct.__va_list, align 8
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %9)
  call void @llvm.va_start(ptr nonnull %9)
  %10 = getelementptr inbounds %struct.__va_list, ptr %9, i64 0, i32 3
  %11 = load i32, ptr %10, align 8
  %12 = icmp sgt i32 %11, -1
  br i1 %12, label %21, label %13
13:                                               ; preds = %8
  %14 = add nsw i32 %11, 8
  store i32 %14, ptr %10, align 8
  %15 = icmp slt i32 %11, -7
  br i1 %15, label %16, label %21
16:                                               ; preds = %13
  %17 = getelementptr inbounds %struct.__va_list, ptr %9, i64 0, i32 1
  %18 = load ptr, ptr %17, align 8
  %19 = sext i32 %11 to i64
  %20 = getelementptr inbounds i8, ptr %18, i64 %19
  br label %24
21:                                               ; preds = %13, %8
  %22 = load ptr, ptr %9, align 8
  %23 = getelementptr inbounds i8, ptr %22, i64 8
  store ptr %23, ptr %9, align 8
  br label %24
24:                                               ; preds = %21, %16
  %25 = phi ptr [ %20, %16 ], [ %22, %21 ]
  %26 = load i64, ptr %25, align 8
  %27 = load i32, ptr %10, align 8
  %28 = icmp sgt i32 %27, -1
  br i1 %28, label %37, label %29
29:                                               ; preds = %24
  %30 = add nsw i32 %27, 8
  store i32 %30, ptr %10, align 8
  %31 = icmp slt i32 %27, -7
  br i1 %31, label %32, label %37
32:                                               ; preds = %29
  %33 = getelementptr inbounds %struct.__va_list, ptr %9, i64 0, i32 1
  %34 = load ptr, ptr %33, align 8
  %35 = sext i32 %27 to i64
  %36 = getelementptr inbounds i8, ptr %34, i64 %35
  br label %40
37:                                               ; preds = %29, %24
  %38 = load ptr, ptr %9, align 8
  %39 = getelementptr inbounds i8, ptr %38, i64 8
  store ptr %39, ptr %9, align 8
  br label %40
40:                                               ; preds = %37, %32
  %41 = phi ptr [ %36, %32 ], [ %38, %37 ]
  %42 = extractvalue [2 x i64] %7, 1
  %43 = load i32, ptr %41, align 8
  %44 = mul nsw i32 %43, 10
  %45 = sext i32 %44 to i64
  call void @llvm.va_end(ptr %9)
  %46 = add i64 %26, %42
  %47 = add i64 %46, %45
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %9)
  ret i64 %47
}
define dso_local double @both([2 x i64] %0, double noundef %1, [3 x double] alignstack(8) %2, [3 x double] alignstack(8) %3, [3 x double] alignstack(8) %4, ...) {
  %6 = alloca %struct.__va_list, align 8
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %6)
  call void @llvm.va_start(ptr nonnull %6)
  %7 = getelementptr inbounds %struct.__va_list, ptr %6, i64 0, i32 4
  %8 = load i32, ptr %7, align 4
  %9 = icmp sgt i32 %8, -1
  br i1 %9, label %18, label %10
10:                                               ; preds = %5
  %11 = add nsw i32 %8, 16
  store i32 %11, ptr %7, align 4
  %12 = icmp slt i32 %8, -15
  br i1 %12, label %13, label %18
13:                                               ; preds = %10
  %14 = getelementptr inbounds %struct.__va_list, ptr %6, i64 0, i32 2
  %15 = load ptr, ptr %14, align 8
  %16 = sext i32 %8 to i64
  %17 = getelementptr inbounds i8, ptr %15, i64 %16
  br label %21
18:                                               ; preds = %10, %5
  %19 = load ptr, ptr %6, align 8
  %20 = getelementptr inbounds i8, ptr %19, i64 8
  store ptr %20, ptr %6, align 8
  br label %21
21:                                               ; preds = %18, %13
  %22 = phi ptr [ %17, %13 ], [ %19, %18 ]
  %23 = load double, ptr %22, align 8
  %24 = getelementptr inbounds %struct.__va_list, ptr %6, i64 0, i32 3
  %25 = load i32, ptr %24, align 8
  %26 = icmp sgt i32 %25, -1
  br i1 %26, label %35, label %27
27:                                               ; preds = %21
  %28 = add nsw i32 %25, 8
  store i32 %28, ptr %24, align 8
  %29 = icmp slt i32 %25, -7
  br i1 %29, label %30, label %35
30:                                               ; preds = %27
  %31 = getelementptr inbounds %struct.__va_list, ptr %6, i64 0, i32 1
  %32 = load ptr, ptr %31, align 8
  %33 = sext i32 %25 to i64
  %34 = getelementptr inbounds i8, ptr %32, i64 %33
  br label %38
35:                                               ; preds = %27, %21
  %36 = load ptr, ptr %6, align 8
  %37 = getelementptr inbounds i8, ptr %36, i64 8
  store ptr %37, ptr %6, align 8
  br label %38
38:                                               ; preds = %35, %30
  %39 = phi ptr [ %34, %30 ], [ %36, %35 ]
  %40 = load i32, ptr %39, align 8
  %41 = load i32, ptr %7, align 4
  %42 = icmp sgt i32 %41, -1
  br i1 %42, label %51, label %43
43:                                               ; preds = %38
  %44 = add nsw i32 %41, 16
  store i32 %44, ptr %7, align 4
  %45 = icmp slt i32 %41, -15
  br i1 %45, label %46, label %51
46:                                               ; preds = %43
  %47 = getelementptr inbounds %struct.__va_list, ptr %6, i64 0, i32 2
  %48 = load ptr, ptr %47, align 8
  %49 = sext i32 %41 to i64
  %50 = getelementptr inbounds i8, ptr %48, i64 %49
  br label %54
51:                                               ; preds = %43, %38
  %52 = load ptr, ptr %6, align 8
  %53 = getelementptr inbounds i8, ptr %52, i64 8
  store ptr %53, ptr %6, align 8
  br label %54
54:                                               ; preds = %51, %46
  %55 = phi ptr [ %50, %46 ], [ %52, %51 ]
  %56 = mul nsw i32 %40, 10
  %57 = sitofp i32 %56 to double
  %58 = fadd double %23, %57
  %59 = extractvalue [3 x double] %4, 0
  %60 = load double, ptr %55, align 8
  %61 = call double @llvm.fmuladd.f64(double %60, double 1.000000e+02, double %58)
  call void @llvm.va_end(ptr %6)
  %62 = fadd double %59, %61
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %6)
  ret double %62
}
