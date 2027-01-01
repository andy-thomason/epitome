; C's structs of up to four floats or doubles, however nested, which come
; back in d0-d3: ours returned to C, and C's to ours.
; for AArch64
target triple = "arm64-apple-macosx14.0.0"
%point = type { double, double }
%rect = type { %point, %point }
%row = type { [4 x double] }
%three = type { [2 x float], float }
declare %rect @c_rect(double)
declare %row @c_row(double)
declare %three @c_three(float)

define %rect @our_rect(ptr %p) {
  %v = load %rect, ptr %p
  ret %rect %v
}
define %row @our_row(ptr %p) {
  %v = load %row, ptr %p
  ret %row %v
}
define %three @our_three(ptr %p) {
  %v = load %three, ptr %p
  ret %three %v
}
define void @from_c(ptr %r, ptr %w, ptr %t) {
  %a = call %rect @c_rect(double 1.5)
  store %rect %a, ptr %r
  %b = call %row @c_row(double 2.5)
  store %row %b, ptr %w
  %c = call %three @c_three(float 3.5)
  store %three %c, ptr %t
  ret void
}
