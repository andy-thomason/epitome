; An odd number of integer lanes converted to narrower floating-point ones.
target triple = "arm64-apple-macosx14.0.0"

define void @f0(ptr %a, ptr %b, ptr %o) {
  %x = load <3 x i64>, ptr %a
  %r = sitofp <3 x i64> %x to <3 x float>
  store <3 x float> %r, ptr %o
  ret void
}

define void @f1(ptr %a, ptr %b, ptr %o) {
  %x = load <3 x i64>, ptr %a
  %r = uitofp <3 x i64> %x to <3 x float>
  store <3 x float> %r, ptr %o
  ret void
}
