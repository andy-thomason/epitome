; The x86-64 description: what frames are made with (frame.rs), by role;
; none of it is selected for IR.
;
; The callee-saved registers are pushed and popped (roles push.r64 and
; pop.r64): one byte each, two with REX, where a store or load at an
; offset from rsp takes five or more.

define void @PUSH64r(i64 "reg"="r64" %r) "enc"="rex(0, 0, 0, r) | 01010 o:3=r&7" "asm"="pushq {r}" "role"="push.r64" "nomatch" "nodecode" {
  ret void
}

define i64 @POP64r() "enc"="rex(0, 0, 0, d) | 01011 o:3=d&7" "asm"="popq {d}" "role"="pop.r64" "nomatch" "nodecode" {
  ret i64 0
}

; The rest of the frame made and unmade by subtracting from and adding to
; rsp (roles frame.subi and frame.addi), with an 8-bit immediate where it
; fits: four bytes, where leaq takes eight. (They clobber the flags, which
; are dead where frames are made and unmade.)
define i64 @FRAMESUB64ri(i64 "reg"="r64" "tied" %n, i64 "imm" %imm) "enc"="{ rex(1, 0, 0, d) | 10000011 | rr(5, d) | ib:s8=imm ; rex(1, 0, 0, d) | 10000001 | rr(5, d) | iv:s32=imm }" "asm"="subq ${imm}, {d}" "clobbers"="flags" "role"="frame.subi" "nomatch" "nodecode" {
  %r = sub i64 %n, %imm
  ret i64 %r
}

define i64 @FRAMEADD64ri(i64 "reg"="r64" "tied" %n, i64 "imm" %imm) "enc"="{ rex(1, 0, 0, d) | 10000011 | rr(0, d) | ib:s8=imm ; rex(1, 0, 0, d) | 10000001 | rr(0, d) | iv:s32=imm }" "asm"="addq ${imm}, {d}" "clobbers"="flags" "role"="frame.addi" "nomatch" "nodecode" {
  %r = add i64 %n, %imm
  ret i64 %r
}

; rsp rounded down, for a frame aligned to more than 16 bytes (role
; frame.andi).
define i64 @FRAMEAND64ri(i64 "reg"="r64" "tied" %n, i64 "imm" %imm) "enc"="{ rex(1, 0, 0, d) | 10000011 | rr(4, d) | ib:s8=imm ; rex(1, 0, 0, d) | 10000001 | rr(4, d) | iv:s32=imm }" "asm"="andq ${imm}, {d}" "clobbers"="flags" "role"="frame.andi" "nomatch" "nodecode" {
  %r = and i64 %n, %imm
  ret i64 %r
}

; The pages of a big frame touched as it is made ("probe-stack"): a store
; (role frame.touch), and, in a loop, rsp compared with where it ends and a
; branch back (frame.cmp, frame.jcc).
define void @FRAMETOUCH(ptr "reg"="r64" %n, i64 "imm" %off) "enc"="rex(1, 0, 4, n) | 11000111 | rm(0, n, 4, 1, off, 0, 1) | i:s32=0" "asm"="movq $0, {off}({n})" "role"="frame.touch" "nomatch" "nodecode" {
  %a = getelementptr i8, ptr %n, i64 %off
  store i64 0, ptr %a
  ret void
}

define %flags @FRAMECMP64rr(i64 "reg"="r64" %n, i64 "reg"="r64" %m) "enc"="rex(1, m, 0, n) | 00111001 | rr(m, n)" "asm"="cmpq {m}, {n}" "sets"="zcso" "role"="frame.cmp" "nomatch" "nodecode" {
  %f0 = insertvalue %flags poison, i64 %n, 0
  %f = insertvalue %flags %f0, i64 %m, 1
  ret %flags %f
}

define void @FRAMEJCC(i1 "cond" %c, ptr "label" %dest) "enc"="{ 0111 cc:4=c | rel:s8=dest-end ; 00001111 | 1000 cc:4=c | rel:s32=dest-end }" "asm"="j{c} {dest}" "inverse"="FRAMEJCC" "role"="frame.jcc" "nomatch" "nodecode" {
  br i1 %c, label %taken, label %next
  taken:
  indirectbr ptr %dest, []
  next:
  ret void
}
