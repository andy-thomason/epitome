; Results of structs and arrays within others, which come back as their
; scalars do, one after another (each was once what its registers held).
target triple = "arm64-apple-macosx14.0.0"
%point = type { double, double }

define { [4 x double] } @row(ptr %p) noinline {
  %v = load { [4 x double] }, ptr %p
  ret { [4 x double] } %v
}
define { %point, %point } @rect(double %x, double %y) noinline {
  %a = insertvalue { %point, %point } poison, double %x, 0, 0
  %b = insertvalue { %point, %point } %a, double %y, 0, 1
  %c = insertvalue { %point, %point } %b, double %y, 1, 0
  %d = insertvalue { %point, %point } %c, double %x, 1, 1
  ret { %point, %point } %d
}
define { [2 x float], float } @three(ptr %p) noinline {
  %v = load { [2 x float], float }, ptr %p
  ret { [2 x float], float } %v
}
define { { i64, double }, [1 x i32] } @mixed(ptr %p) noinline {
  %v = load { { i64, double }, [1 x i32] }, ptr %p
  ret { { i64, double }, [1 x i32] } %v
}
define { { i128 } } @wide(ptr %p) noinline {
  %v = load { { i128 } }, ptr %p
  ret { { i128 } } %v
}
define { {}, i64 } @empty(i64 %x, i64 %y) noinline {
  %v = insertvalue { {}, i64 } poison, i64 %y, 1
  ret { {}, i64 } %v
}
define [1 x { i64 }] @one(i64 %x, i64 %y) noinline {
  %v = insertvalue [1 x { i64 }] poison, i64 %y, 0, 0
  ret [1 x { i64 }] %v
}
define { %point, %point } @again(double %x, double %y) noinline {
  %v = tail call { %point, %point } @rect(double %x, double %y)
  ret { %point, %point } %v
}
define void @f(ptr %in, ptr %out) {
  %a = call { [4 x double] } @row(ptr %in)
  store { [4 x double] } %a, ptr %out
  %o1 = getelementptr i8, ptr %out, i64 32
  %b = call { %point, %point } @again(double 3.5, double -2.0)
  store { %point, %point } %b, ptr %o1
  %i2 = getelementptr i8, ptr %in, i64 32
  %o2 = getelementptr i8, ptr %out, i64 64
  %c = call { [2 x float], float } @three(ptr %i2)
  store { [2 x float], float } %c, ptr %o2
  %i3 = getelementptr i8, ptr %in, i64 48
  %o3 = getelementptr i8, ptr %out, i64 80
  %d = call { { i64, double }, [1 x i32] } @mixed(ptr %i3)
  store { { i64, double }, [1 x i32] } %d, ptr %o3
  %i4 = getelementptr i8, ptr %in, i64 80
  %o4 = getelementptr i8, ptr %out, i64 112
  %e = call { { i128 } } @wide(ptr %i4)
  %e1 = extractvalue { { i128 } } %e, 0, 0
  %g = call { {}, i64 } @empty(i64 11, i64 22)
  %g1 = extractvalue { {}, i64 } %g, 1
  store i64 %g1, ptr %o4
  %h = call [1 x { i64 }] @one(i64 33, i64 44)
  %h1 = extractvalue [1 x { i64 }] %h, 0, 0
  %o6 = getelementptr i8, ptr %out, i64 120
  store i64 %h1, ptr %o6
  %o5 = getelementptr i8, ptr %out, i64 128
  store i128 %e1, ptr %o5
  ret void
}
