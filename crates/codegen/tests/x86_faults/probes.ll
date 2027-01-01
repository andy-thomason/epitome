; Frames of more than a page, in functions that ask for each page of them to
; be touched ("probe-stack": clang's -fstack-clash-protection, and rustc's
; always), so that none reaches past the guard page below a stack. Each
; writes only the far end of its frame.
target triple = "x86_64-unknown-linux-gnu"

declare void @use(ptr)

define void @three_pages() #0 {
  %a = alloca [12000 x i8], align 16
  store i8 1, ptr %a
  call void @use(ptr %a)
  ret void
}

define void @many_pages(i64 %n) #0 {
  %a = alloca [300000 x i8], align 16
  store i8 1, ptr %a
  call void @use(ptr %a)
  ret void
}

define void @aligned() #0 {
  %a = alloca [70000 x i8], align 64
  store i8 1, ptr %a
  call void @use(ptr %a)
  ret void
}

define void @dynamic(i64 %n) #0 {
  %a = alloca i8, i64 %n, align 16
  store i8 1, ptr %a
  call void @use(ptr %a)
  ret void
}

define void @small() #0 {
  %a = alloca [100 x i8], align 16
  store i8 1, ptr %a
  call void @use(ptr %a)
  ret void
}

define void @not_asked() {
  %a = alloca [12000 x i8], align 16
  store i8 1, ptr %a
  call void @use(ptr %a)
  ret void
}

attributes #0 = { "probe-stack"="inline-asm" "stack-probe-size"="4096" }
