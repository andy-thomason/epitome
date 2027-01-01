; The callers of wide_args.ll's functions, linked with them compiled by
; another.
target triple = "x86_64-unknown-linux-gnu"

declare void @many(ptr, i32, <8 x float>, <8 x float>, <8 x float>, <8 x float>, <8 x float>, <8 x float>, <8 x float>, <8 x float>, <8 x float>, i32, <8 x float>, i64, [2 x i64], [2 x i64], <4 x float>, ptr byval([5 x i64]) align 32, <8 x float>)
declare i64 @halves(i64, i64, i64, i64, i64, [2 x i64], [2 x i64])

define void @call_many(ptr %out, ptr %in) {
  %pv0 = getelementptr i8, ptr %in, i64 0
  %v0 = load <8 x float>, ptr %pv0, align 1
  %pv1 = getelementptr i8, ptr %in, i64 20
  %v1 = load <8 x float>, ptr %pv1, align 1
  %pv2 = getelementptr i8, ptr %in, i64 40
  %v2 = load <8 x float>, ptr %pv2, align 1
  %pv3 = getelementptr i8, ptr %in, i64 60
  %v3 = load <8 x float>, ptr %pv3, align 1
  %pv4 = getelementptr i8, ptr %in, i64 80
  %v4 = load <8 x float>, ptr %pv4, align 1
  %pv5 = getelementptr i8, ptr %in, i64 100
  %v5 = load <8 x float>, ptr %pv5, align 1
  %pv6 = getelementptr i8, ptr %in, i64 120
  %v6 = load <8 x float>, ptr %pv6, align 1
  %pv7 = getelementptr i8, ptr %in, i64 140
  %v7 = load <8 x float>, ptr %pv7, align 1
  %pv8 = getelementptr i8, ptr %in, i64 160
  %v8 = load <8 x float>, ptr %pv8, align 1
  %pv9 = getelementptr i8, ptr %in, i64 180
  %v9 = load <8 x float>, ptr %pv9, align 1
  %pv10 = getelementptr i8, ptr %in, i64 200
  %v10 = load <8 x float>, ptr %pv10, align 1
  %w = load <4 x float>, ptr %in, align 1
  %a = load i32, ptr %in, align 1
  %b = load i32, ptr %pv1, align 1
  %c = load i64, ptr %pv2, align 1
  %d = load [2 x i64], ptr %pv3, align 1
  %e = load [2 x i64], ptr %pv4, align 1
  %y = alloca [5 x i64], align 32
  %yv = load [5 x i64], ptr %pv5, align 1
  store [5 x i64] %yv, ptr %y, align 32
  call void @many(ptr %out, i32 %a, <8 x float> %v0, <8 x float> %v1, <8 x float> %v2, <8 x float> %v3, <8 x float> %v4, <8 x float> %v5, <8 x float> %v6, <8 x float> %v7, <8 x float> %v8, i32 %b, <8 x float> %v9, i64 %c, [2 x i64] %d, [2 x i64] %e, <4 x float> %w, ptr byval([5 x i64]) align 32 %y, <8 x float> %v10)
  ret void
}

define void @call_halves(ptr %out, ptr %in) {
  %p1 = getelementptr i8, ptr %in, i64 16
  %f = load [2 x i64], ptr %in, align 1
  %g = load [2 x i64], ptr %p1, align 1
  %r = call i64 @halves(i64 1, i64 2, i64 3, i64 4, i64 5, [2 x i64] %f, [2 x i64] %g)
  store i64 %r, ptr %out, align 1
  ret void
}

@table = constant [2 x ptr] [ptr @call_many, ptr @call_halves]
@count = constant i32 2
