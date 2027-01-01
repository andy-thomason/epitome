; ModuleID = 'hello.2e184f440bfca6bf-cgu.0'
source_filename = "hello.2e184f440bfca6bf-cgu.0"
target datalayout = "e-m:e-p:64:64-p1:64:64-p2:32:32-p3:32:32-p4:64:64-p5:32:32-p6:32:32-p7:160:256:256:32-p8:128:128:128:48-p9:192:256:256:32-i64:64-v16:16-v24:32-v32:32-v48:64-v96:128-v192:256-v256:256-v512:512-v1024:1024-v2048:2048-n32:64-S32-A5-G1-ni:7:8:9"
target triple = "amdgcn-amd-amdhsa"


@_RNvCs3Xmt19UCZVb_5hello7MESSAGE = internal unnamed_addr addrspace(1) constant [14 x i8] c"Hello, world!\0A", align 1

; __rustc::rust_begin_unwind
; Function Attrs: nofree norecurse noreturn nosync nounwind memory(none)
define void @_RNvCsiLYPX1W3POU_7___rustc17rust_begin_unwind(ptr noalias nofree noundef readonly align 8 captures(none) dereferenceable(24) %_1) unnamed_addr #0 {
start:
  br label %bb1

bb1:                                              ; preds = %bb1, %start
  br label %bb1
}

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(argmem: write)
define amdgpu_kernel void @hello(ptr nofree noundef writeonly captures(none) %out) unnamed_addr #1 {
start:
  %_3 = tail call i32 @llvm.amdgcn.workitem.id.x()
  %_4 = icmp samesign ult i32 %_3, 14
  br i1 %_4, label %bb1, label %bb3

bb1:                                              ; preds = %start
  %0 = addrspacecast ptr %out to ptr addrspace(1)
  %i = zext nneg i32 %_3 to i64
  %_7 = getelementptr inbounds nuw i8, ptr addrspace(1) %0, i64 %i
  %1 = getelementptr inbounds nuw i8, ptr addrspace(1) @_RNvCs3Xmt19UCZVb_5hello7MESSAGE, i64 %i
  %_6 = load i8, ptr addrspace(1) %1, align 1
  store i8 %_6, ptr addrspace(1) %_7, align 1
  br label %bb3

bb3:                                              ; preds = %start, %bb1
  ret void
}

; Function Attrs: mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare noundef range(i32 0, 1024) i32 @llvm.amdgcn.workitem.id.x() #2

attributes #0 = { nofree norecurse noreturn nosync nounwind memory(none) "target-cpu"="gfx950" }
attributes #1 = { mustprogress nofree norecurse nosync nounwind willreturn memory(argmem: write) "target-cpu"="gfx950" }
attributes #2 = { mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none) }


