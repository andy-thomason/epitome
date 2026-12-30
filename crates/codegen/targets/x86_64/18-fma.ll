; Scalar fused multiply-add: vfmadd213s{s,d} makes d = n*d + m, with the
; first multiplicand overwritten, as a chain of them (Horner's rule) wants.
; An fmuladd that adds to a value carried around a loop is split before
; selection (prepare.rs). Written by hand: gen_sel.py is out of date.

define double @VFMADD213SD(double "reg"="d" "tied" %a, double "reg"="d" %b, double "reg"="d" %c) "enc"="vex(d, 0, c, 2, 1, b, 0, 1) | 10101001 | 11 reg:3=d&7 rm:3=c&7" "asm"="vfmadd213sd {c}, {b}, {d}" "dclass"="d" "feature"="fma" "nodecode" {
  %r = call double @llvm.fmuladd.f64(double %a, double %b, double %c)
  ret double %r
}


define float @VFMADD213SS(float "reg"="s" "tied" %a, float "reg"="s" %b, float "reg"="s" %c) "enc"="vex(d, 0, c, 2, 0, b, 0, 1) | 10101001 | 11 reg:3=d&7 rm:3=c&7" "asm"="vfmadd213ss {c}, {b}, {d}" "dclass"="s" "feature"="fma" "nodecode" {
  %r = call float @llvm.fmuladd.f32(float %a, float %b, float %c)
  ret float %r
}

