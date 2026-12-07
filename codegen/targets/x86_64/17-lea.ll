; lea as integer arithmetic: a register plus another shifted by 1, 2 or 3,
; and optionally a constant (x*3+7 is `leal 7(%r8,%r8,2)`). It leaves the
; flags alone and overwrites neither source. Written by hand: 10-integer.ll
; has entries gen_sel.py no longer writes.

define i32 @LEA32S2(i32 "reg"="r32" %n, i32 "reg"="r32" %m.index) "enc"="rex(0, d, m.index, n) | 10001101 | rm(d, n, m.index, 2, 0, 0, 1)" "asm"="leal ({n:r64},{m.index:r64},2), {d}" "zext"="32" "nodecode" {
  %o = shl i32 %m.index, 1
  %r = add i32 %n, %o
  ret i32 %r
}

define i32 @LEA32S2i(i32 "reg"="r32" %n, i32 "reg"="r32" %m.index, i32 "imm" %imm) "enc"="rex(0, d, m.index, n) | 10001101 | rm(d, n, m.index, 2, imm, 0, 1)" "asm"="leal {imm}({n:r64},{m.index:r64},2), {d}" "zext"="32" "nodecode" {
  %o = shl i32 %m.index, 1
  %a = add i32 %n, %o
  %r = add i32 %a, %imm
  ret i32 %r
}

define i32 @LEA32S4(i32 "reg"="r32" %n, i32 "reg"="r32" %m.index) "enc"="rex(0, d, m.index, n) | 10001101 | rm(d, n, m.index, 4, 0, 0, 1)" "asm"="leal ({n:r64},{m.index:r64},4), {d}" "zext"="32" "nodecode" {
  %o = shl i32 %m.index, 2
  %r = add i32 %n, %o
  ret i32 %r
}

define i32 @LEA32S4i(i32 "reg"="r32" %n, i32 "reg"="r32" %m.index, i32 "imm" %imm) "enc"="rex(0, d, m.index, n) | 10001101 | rm(d, n, m.index, 4, imm, 0, 1)" "asm"="leal {imm}({n:r64},{m.index:r64},4), {d}" "zext"="32" "nodecode" {
  %o = shl i32 %m.index, 2
  %a = add i32 %n, %o
  %r = add i32 %a, %imm
  ret i32 %r
}

define i32 @LEA32S8(i32 "reg"="r32" %n, i32 "reg"="r32" %m.index) "enc"="rex(0, d, m.index, n) | 10001101 | rm(d, n, m.index, 8, 0, 0, 1)" "asm"="leal ({n:r64},{m.index:r64},8), {d}" "zext"="32" "nodecode" {
  %o = shl i32 %m.index, 3
  %r = add i32 %n, %o
  ret i32 %r
}

define i32 @LEA32S8i(i32 "reg"="r32" %n, i32 "reg"="r32" %m.index, i32 "imm" %imm) "enc"="rex(0, d, m.index, n) | 10001101 | rm(d, n, m.index, 8, imm, 0, 1)" "asm"="leal {imm}({n:r64},{m.index:r64},8), {d}" "zext"="32" "nodecode" {
  %o = shl i32 %m.index, 3
  %a = add i32 %n, %o
  %r = add i32 %a, %imm
  ret i32 %r
}

define i64 @LEA64S2(i64 "reg"="r64" %n, i64 "reg"="r64" %m.index) "enc"="rex(1, d, m.index, n) | 10001101 | rm(d, n, m.index, 2, 0, 0, 1)" "asm"="leaq ({n},{m.index},2), {d}" "nodecode" {
  %o = shl i64 %m.index, 1
  %r = add i64 %n, %o
  ret i64 %r
}

define i64 @LEA64S2i(i64 "reg"="r64" %n, i64 "reg"="r64" %m.index, i64 "imm" %imm) "enc"="rex(1, d, m.index, n) | 10001101 | rm(d, n, m.index, 2, imm, 0, 1)" "asm"="leaq {imm}({n},{m.index},2), {d}" "nodecode" {
  %o = shl i64 %m.index, 1
  %a = add i64 %n, %o
  %r = add i64 %a, %imm
  ret i64 %r
}

define i64 @LEA64S4(i64 "reg"="r64" %n, i64 "reg"="r64" %m.index) "enc"="rex(1, d, m.index, n) | 10001101 | rm(d, n, m.index, 4, 0, 0, 1)" "asm"="leaq ({n},{m.index},4), {d}" "nodecode" {
  %o = shl i64 %m.index, 2
  %r = add i64 %n, %o
  ret i64 %r
}

define i64 @LEA64S4i(i64 "reg"="r64" %n, i64 "reg"="r64" %m.index, i64 "imm" %imm) "enc"="rex(1, d, m.index, n) | 10001101 | rm(d, n, m.index, 4, imm, 0, 1)" "asm"="leaq {imm}({n},{m.index},4), {d}" "nodecode" {
  %o = shl i64 %m.index, 2
  %a = add i64 %n, %o
  %r = add i64 %a, %imm
  ret i64 %r
}

define i64 @LEA64S8(i64 "reg"="r64" %n, i64 "reg"="r64" %m.index) "enc"="rex(1, d, m.index, n) | 10001101 | rm(d, n, m.index, 8, 0, 0, 1)" "asm"="leaq ({n},{m.index},8), {d}" "nodecode" {
  %o = shl i64 %m.index, 3
  %r = add i64 %n, %o
  ret i64 %r
}

define i64 @LEA64S8i(i64 "reg"="r64" %n, i64 "reg"="r64" %m.index, i64 "imm" %imm) "enc"="rex(1, d, m.index, n) | 10001101 | rm(d, n, m.index, 8, imm, 0, 1)" "asm"="leaq {imm}({n},{m.index},8), {d}" "nodecode" {
  %o = shl i64 %m.index, 3
  %a = add i64 %n, %o
  %r = add i64 %a, %imm
  ret i64 %r
}
