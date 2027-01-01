; A boolean put into the mask of a comparison done in parts, or lane by
; lane.
target triple = "arm64-apple-macosx14.0.0"

define void @f0(ptr %a, ptr %b, ptr %o) {
  %x = load <2 x i16>, ptr %a
  %y = load <2 x i16>, ptr %b
  %c = icmp slt <2 x i16> %x, %y
  %q = load i8, ptr %a
  %t = trunc i8 %q to i1
  %m = insertelement <2 x i1> %c, i1 %t, i64 1
  %r = select <2 x i1> %m, <2 x i16> %x, <2 x i16> %y
  store <2 x i16> %r, ptr %o
  ret void
}

define void @f1(ptr %a, ptr %b, ptr %o) {
  %x = load <2 x i8>, ptr %a
  %y = load <2 x i8>, ptr %b
  %c = icmp slt <2 x i8> %x, %y
  %q = load i8, ptr %a
  %t = trunc i8 %q to i1
  %m = insertelement <2 x i1> %c, i1 %t, i64 1
  %r = select <2 x i1> %m, <2 x i8> %x, <2 x i8> %y
  store <2 x i8> %r, ptr %o
  ret void
}

define void @f2(ptr %a, ptr %b, ptr %o) {
  %x = load <4 x i8>, ptr %a
  %y = load <4 x i8>, ptr %b
  %c = icmp slt <4 x i8> %x, %y
  %q = load i8, ptr %a
  %t = trunc i8 %q to i1
  %m = insertelement <4 x i1> %c, i1 %t, i64 3
  %r = select <4 x i1> %m, <4 x i8> %x, <4 x i8> %y
  store <4 x i8> %r, ptr %o
  ret void
}

define void @f3(ptr %a, ptr %b, ptr %o) {
  %x = load <3 x double>, ptr %a
  %y = load <3 x double>, ptr %b
  %c = fcmp olt <3 x double> %x, %y
  %q = load i8, ptr %a
  %t = trunc i8 %q to i1
  %m = insertelement <3 x i1> %c, i1 %t, i64 2
  %r = select <3 x i1> %m, <3 x double> %x, <3 x double> %y
  store <3 x double> %r, ptr %o
  ret void
}

define void @f4(ptr %a, ptr %b, ptr %o) {
  %x = load <4 x double>, ptr %a
  %y = load <4 x double>, ptr %b
  %c = fcmp olt <4 x double> %x, %y
  %q = load i8, ptr %a
  %t = trunc i8 %q to i1
  %m = insertelement <4 x i1> %c, i1 %t, i64 3
  %r = select <4 x i1> %m, <4 x double> %x, <4 x double> %y
  store <4 x double> %r, ptr %o
  ret void
}

define void @f5(ptr %a, ptr %b, ptr %o) {
  %x = load <3 x i32>, ptr %a
  %y = load <3 x i32>, ptr %b
  %c = icmp slt <3 x i32> %x, %y
  %q = load i8, ptr %a
  %t = trunc i8 %q to i1
  %m = insertelement <3 x i1> %c, i1 %t, i64 2
  %r = select <3 x i1> %m, <3 x i32> %x, <3 x i32> %y
  store <3 x i32> %r, ptr %o
  ret void
}

define void @f6(ptr %a, ptr %b, ptr %o) {
  %x = load <8 x i32>, ptr %a
  %y = load <8 x i32>, ptr %b
  %c = icmp slt <8 x i32> %x, %y
  %q = load i8, ptr %a
  %t = trunc i8 %q to i1
  %m = insertelement <8 x i1> %c, i1 %t, i64 7
  %r = select <8 x i1> %m, <8 x i32> %x, <8 x i32> %y
  store <8 x i32> %r, ptr %o
  ret void
}

define void @f7(ptr %a, ptr %b, ptr %o) {
  %x = load <2 x double>, ptr %a
  %y = load <2 x double>, ptr %b
  %c = fcmp olt <2 x double> %x, %y
  %q = load i8, ptr %a
  %t = trunc i8 %q to i1
  %m = insertelement <2 x i1> %c, i1 %t, i64 1
  %r = select <2 x i1> %m, <2 x double> %x, <2 x double> %y
  store <2 x double> %r, ptr %o
  ret void
}
