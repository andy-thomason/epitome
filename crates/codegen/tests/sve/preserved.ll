; A function that takes or returns scalable values preserves z8-z23 and
; p4-p15 whole, though what it calls may not.
target triple = "aarch64-unknown-linux-gnu"

declare void @clobber()
declare i64 @plain(i64)

define <vscale x 4 x i32> @calls(<vscale x 4 x i32> %v, <vscale x 4 x i1> %p) #0 {
  call void @clobber()
  %r = add <vscale x 4 x i32> %v, %v
  ret <vscale x 4 x i32> %r
}

; With locals, whose slots are below the saved registers.
define <vscale x 4 x i32> @locals(<vscale x 4 x i32> %v, i64 %n) #0 {
  %a = alloca [20 x i64]
  store i64 %n, ptr %a
  call void @clobber()
  %x = load i64, ptr %a
  %y = call i64 @plain(i64 %x)
  %r = add <vscale x 4 x i32> %v, %v
  ret <vscale x 4 x i32> %r
}

; Not by a tail call, whose callee would not preserve them.
define i64 @tail(<vscale x 4 x i32> %v, i64 %n) #0 {
  call void @clobber()
  %r = tail call i64 @plain(i64 %n)
  ret i64 %r
}

; Only what it writes, without a call.
define <vscale x 4 x i32> @leaf(<vscale x 4 x i32> %v) #0 {
  call void asm sideeffect "movi v9.2d, #0\0Amovi v20.2d, #0\0Apfalse p5.b\0Apfalse p7.b", "~{z9},~{z20},~{p5},~{p7}"()
  ret <vscale x 4 x i32> %v
}

attributes #0 = { "target-features"="+sve" }
