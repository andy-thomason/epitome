; Vector memory: LDS, buffers, flat, global, scratch, images, exports. Written by gen_gfx950.py.
define void @DS_ADD_U32.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000000000000000000000000000 }" "asm"="ds_add_u32 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_ADD_U32.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100000000000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_add_u32 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_SUB_U32.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000000000100000000000000000 }" "asm"="ds_sub_u32 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_SUB_U32.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100000000010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_sub_u32 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_RSUB_U32.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000000001000000000000000000 }" "asm"="ds_rsub_u32 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_RSUB_U32.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100000000100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_rsub_u32 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_INC_U32.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000000001100000000000000000 }" "asm"="ds_inc_u32 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_INC_U32.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100000000110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_inc_u32 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_DEC_U32.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000000010000000000000000000 }" "asm"="ds_dec_u32 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_DEC_U32.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100000001000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_dec_u32 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MIN_I32.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000000010100000000000000000 }" "asm"="ds_min_i32 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_MIN_I32.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100000001010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_min_i32 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MAX_I32.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000000011000000000000000000 }" "asm"="ds_max_i32 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_MAX_I32.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100000001100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_max_i32 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MIN_U32.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000000011100000000000000000 }" "asm"="ds_min_u32 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_MIN_U32.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100000001110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_min_u32 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MAX_U32.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000000100000000000000000000 }" "asm"="ds_max_u32 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_MAX_U32.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100000010000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_max_u32 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_AND_B32.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000000100100000000000000000 }" "asm"="ds_and_b32 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_AND_B32.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100000010010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_and_b32 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_OR_B32.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000000101000000000000000000 }" "asm"="ds_or_b32 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_OR_B32.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100000010100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_or_b32 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_XOR_B32.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000000101100000000000000000 }" "asm"="ds_xor_b32 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_XOR_B32.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100000010110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_xor_b32 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MSKOR_B32.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i32 "enum"="e0" %data1) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) if((data1<256)|(data1>511)) 00000000 data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 11011000000110000000000000000000 }" "asm"="ds_mskor_b32 {addr}, {data0}, {data1}" "asmonly" {
  ret void
}
define void @DS_MSKOR_B32.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i32 "enum"="e0" %data1, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) if((data1<256)|(data1>511)) 00000000 data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 1101100000011000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_mskor_b32 {addr}, {data0}, {data1} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_WRITE_B32.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000000110100000000000000000 }" "asm"="ds_write_b32 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_WRITE_B32.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100000011010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_write_b32 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_WRITE2_B32.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i32 "enum"="e0" %data1) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) if((data1<256)|(data1>511)) 00000000 data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 11011000000111000000000000000000 }" "asm"="ds_write2_b32 {addr}, {data0}, {data1}" "asmonly" {
  ret void
}
define void @DS_WRITE2ST64_B32.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i32 "enum"="e0" %data1) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) if((data1<256)|(data1>511)) 00000000 data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 11011000000111100000000000000000 }" "asm"="ds_write2st64_b32 {addr}, {data0}, {data1}" "asmonly" {
  ret void
}
define void @DS_CMPST_B32.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i32 "enum"="e0" %data1) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) if((data1<256)|(data1>511)) 00000000 data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 11011000001000000000000000000000 }" "asm"="ds_cmpst_b32 {addr}, {data0}, {data1}" "asmonly" {
  ret void
}
define void @DS_CMPST_B32.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i32 "enum"="e0" %data1, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) if((data1<256)|(data1>511)) 00000000 data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 1101100000100000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_cmpst_b32 {addr}, {data0}, {data1} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_CMPST_F32.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i32 "enum"="e0" %data1) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) if((data1<256)|(data1>511)) 00000000 data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 11011000001000100000000000000000 }" "asm"="ds_cmpst_f32 {addr}, {data0}, {data1}" "asmonly" {
  ret void
}
define void @DS_CMPST_F32.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i32 "enum"="e0" %data1, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) if((data1<256)|(data1>511)) 00000000 data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 1101100000100010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_cmpst_f32 {addr}, {data0}, {data1} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MIN_F32.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000001001000000000000000000 }" "asm"="ds_min_f32 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_MIN_F32.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100000100100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_min_f32 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MAX_F32.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000001001100000000000000000 }" "asm"="ds_max_f32 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_MAX_F32.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100000100110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_max_f32 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_NOP.DS() "enc"="0000000000000000000000000000000011011000001010000000000000000000" "asm"="ds_nop" "asmonly" {
  ret void
}
define void @DS_ADD_F32.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000001010100000000000000000 }" "asm"="ds_add_f32 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_ADD_F32.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100000101010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_add_f32 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_PK_ADD_F16.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000001011100000000000000000 }" "asm"="ds_pk_add_f16 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_PK_ADD_F16.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100000101110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_pk_add_f16 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_PK_ADD_BF16.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000001100000000000000000000 }" "asm"="ds_pk_add_bf16 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_PK_ADD_BF16.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100000110000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_pk_add_bf16 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_WRITE_ADDTID_B32.DS(i32 "enum"="e0" %data0) "enc"="{ if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 0000000011011000001110100000000000000000 }" "asm"="ds_write_addtid_b32 {data0}" "asmonly" {
  ret void
}
define void @DS_WRITE_ADDTID_B32.DS.offset(i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 000000001101100000111010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_write_addtid_b32 {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_WRITE_B8.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000001111000000000000000000 }" "asm"="ds_write_b8 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_WRITE_B8.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100000111100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_write_b8 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_WRITE_B16.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000001111100000000000000000 }" "asm"="ds_write_b16 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_WRITE_B16.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100000111110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_write_b16 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_ADD_RTN_U32.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000010000000000000000000000 }" "asm"="ds_add_rtn_u32 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_ADD_RTN_U32.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100001000000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_add_rtn_u32 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_SUB_RTN_U32.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000010000100000000000000000 }" "asm"="ds_sub_rtn_u32 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_SUB_RTN_U32.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100001000010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_sub_rtn_u32 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_RSUB_RTN_U32.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000010001000000000000000000 }" "asm"="ds_rsub_rtn_u32 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_RSUB_RTN_U32.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100001000100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_rsub_rtn_u32 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_INC_RTN_U32.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000010001100000000000000000 }" "asm"="ds_inc_rtn_u32 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_INC_RTN_U32.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100001000110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_inc_rtn_u32 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_DEC_RTN_U32.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000010010000000000000000000 }" "asm"="ds_dec_rtn_u32 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_DEC_RTN_U32.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100001001000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_dec_rtn_u32 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MIN_RTN_I32.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000010010100000000000000000 }" "asm"="ds_min_rtn_i32 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_MIN_RTN_I32.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100001001010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_min_rtn_i32 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MAX_RTN_I32.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000010011000000000000000000 }" "asm"="ds_max_rtn_i32 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_MAX_RTN_I32.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100001001100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_max_rtn_i32 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MIN_RTN_U32.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000010011100000000000000000 }" "asm"="ds_min_rtn_u32 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_MIN_RTN_U32.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100001001110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_min_rtn_u32 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MAX_RTN_U32.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000010100000000000000000000 }" "asm"="ds_max_rtn_u32 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_MAX_RTN_U32.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100001010000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_max_rtn_u32 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_AND_RTN_B32.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000010100100000000000000000 }" "asm"="ds_and_rtn_b32 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_AND_RTN_B32.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100001010010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_and_rtn_b32 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_OR_RTN_B32.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000010101000000000000000000 }" "asm"="ds_or_rtn_b32 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_OR_RTN_B32.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100001010100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_or_rtn_b32 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_XOR_RTN_B32.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000010101100000000000000000 }" "asm"="ds_xor_rtn_b32 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_XOR_RTN_B32.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100001010110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_xor_rtn_b32 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MSKOR_RTN_B32.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i32 "enum"="e0" %data1) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) if((data1<256)|(data1>511)) vdst_56:8=vdst data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 11011000010110000000000000000000 }" "asm"="ds_mskor_rtn_b32 {vdst}, {addr}, {data0}, {data1}" "asmonly" {
  ret void
}
define void @DS_MSKOR_RTN_B32.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i32 "enum"="e0" %data1, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) if((data1<256)|(data1>511)) vdst_56:8=vdst data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 1101100001011000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_mskor_rtn_b32 {vdst}, {addr}, {data0}, {data1} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_WRXCHG_RTN_B32.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000010110100000000000000000 }" "asm"="ds_wrxchg_rtn_b32 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_WRXCHG_RTN_B32.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100001011010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_wrxchg_rtn_b32 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_WRXCHG2_RTN_B32.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i32 "enum"="e0" %data1) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) if((data1<256)|(data1>511)) vdst_56:8=vdst data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 11011000010111000000000000000000 }" "asm"="ds_wrxchg2_rtn_b32 {vdst}, {addr}, {data0}, {data1}" "asmonly" {
  ret void
}
define void @DS_WRXCHG2ST64_RTN_B32.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i32 "enum"="e0" %data1) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) if((data1<256)|(data1>511)) vdst_56:8=vdst data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 11011000010111100000000000000000 }" "asm"="ds_wrxchg2st64_rtn_b32 {vdst}, {addr}, {data0}, {data1}" "asmonly" {
  ret void
}
define void @DS_CMPST_RTN_B32.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i32 "enum"="e0" %data1) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) if((data1<256)|(data1>511)) vdst_56:8=vdst data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 11011000011000000000000000000000 }" "asm"="ds_cmpst_rtn_b32 {vdst}, {addr}, {data0}, {data1}" "asmonly" {
  ret void
}
define void @DS_CMPST_RTN_B32.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i32 "enum"="e0" %data1, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) if((data1<256)|(data1>511)) vdst_56:8=vdst data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 1101100001100000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_cmpst_rtn_b32 {vdst}, {addr}, {data0}, {data1} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_CMPST_RTN_F32.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i32 "enum"="e0" %data1) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) if((data1<256)|(data1>511)) vdst_56:8=vdst data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 11011000011000100000000000000000 }" "asm"="ds_cmpst_rtn_f32 {vdst}, {addr}, {data0}, {data1}" "asmonly" {
  ret void
}
define void @DS_CMPST_RTN_F32.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i32 "enum"="e0" %data1, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) if((data1<256)|(data1>511)) vdst_56:8=vdst data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 1101100001100010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_cmpst_rtn_f32 {vdst}, {addr}, {data0}, {data1} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MIN_RTN_F32.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000011001000000000000000000 }" "asm"="ds_min_rtn_f32 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_MIN_RTN_F32.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100001100100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_min_rtn_f32 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MAX_RTN_F32.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000011001100000000000000000 }" "asm"="ds_max_rtn_f32 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_MAX_RTN_F32.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100001100110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_max_rtn_f32 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_WRAP_RTN_B32.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i32 "enum"="e0" %data1) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) if((data1<256)|(data1>511)) vdst_56:8=vdst data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 11011000011010000000000000000000 }" "asm"="ds_wrap_rtn_b32 {vdst}, {addr}, {data0}, {data1}" "asmonly" {
  ret void
}
define void @DS_WRAP_RTN_B32.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i32 "enum"="e0" %data1, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) if((data1<256)|(data1>511)) vdst_56:8=vdst data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 1101100001101000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_wrap_rtn_b32 {vdst}, {addr}, {data0}, {data1} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_ADD_RTN_F32.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000011010100000000000000000 }" "asm"="ds_add_rtn_f32 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_ADD_RTN_F32.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100001101010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_add_rtn_f32 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_READ_B32.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 11011000011011000000000000000000 }" "asm"="ds_read_b32 {vdst}, {addr}" "asmonly" {
  ret void
}
define void @DS_READ_B32.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 1101100001101100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_read_b32 {vdst}, {addr} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_READ2_B32.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 11011000011011100000000000000000 }" "asm"="ds_read2_b32 {vdst}, {addr}" "asmonly" {
  ret void
}
define void @DS_READ2ST64_B32.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 11011000011100000000000000000000 }" "asm"="ds_read2st64_b32 {vdst}, {addr}" "asmonly" {
  ret void
}
define void @DS_READ_I8.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 11011000011100100000000000000000 }" "asm"="ds_read_i8 {vdst}, {addr}" "asmonly" {
  ret void
}
define void @DS_READ_I8.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 1101100001110010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_read_i8 {vdst}, {addr} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_READ_U8.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 11011000011101000000000000000000 }" "asm"="ds_read_u8 {vdst}, {addr}" "asmonly" {
  ret void
}
define void @DS_READ_U8.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 1101100001110100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_read_u8 {vdst}, {addr} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_READ_I16.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 11011000011101100000000000000000 }" "asm"="ds_read_i16 {vdst}, {addr}" "asmonly" {
  ret void
}
define void @DS_READ_I16.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 1101100001110110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_read_i16 {vdst}, {addr} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_READ_U16.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 11011000011110000000000000000000 }" "asm"="ds_read_u16 {vdst}, {addr}" "asmonly" {
  ret void
}
define void @DS_READ_U16.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 1101100001111000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_read_u16 {vdst}, {addr} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_SWIZZLE_B32.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 11011000011110100000000000000000 }" "asm"="ds_swizzle_b32 {vdst}, {addr}" "asmonly" {
  ret void
}
define void @DS_PERMUTE_B32.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000011111000000000000000000 }" "asm"="ds_permute_b32 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_PERMUTE_B32.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100001111100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_permute_b32 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_BPERMUTE_B32.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000011111100000000000000000 }" "asm"="ds_bpermute_b32 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_BPERMUTE_B32.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100001111110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_bpermute_b32 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_ADD_U64.DS(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000100000000000000000000000 }" "asm"="ds_add_u64 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_ADD_U64.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100010000000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_add_u64 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_SUB_U64.DS(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000100000100000000000000000 }" "asm"="ds_sub_u64 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_SUB_U64.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100010000010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_sub_u64 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_RSUB_U64.DS(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000100001000000000000000000 }" "asm"="ds_rsub_u64 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_RSUB_U64.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100010000100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_rsub_u64 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_INC_U64.DS(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000100001100000000000000000 }" "asm"="ds_inc_u64 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_INC_U64.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100010000110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_inc_u64 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_DEC_U64.DS(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000100010000000000000000000 }" "asm"="ds_dec_u64 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_DEC_U64.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100010001000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_dec_u64 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MIN_I64.DS(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000100010100000000000000000 }" "asm"="ds_min_i64 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_MIN_I64.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100010001010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_min_i64 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MAX_I64.DS(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000100011000000000000000000 }" "asm"="ds_max_i64 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_MAX_I64.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100010001100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_max_i64 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MIN_U64.DS(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000100011100000000000000000 }" "asm"="ds_min_u64 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_MIN_U64.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100010001110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_min_u64 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MAX_U64.DS(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000100100000000000000000000 }" "asm"="ds_max_u64 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_MAX_U64.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100010010000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_max_u64 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_AND_B64.DS(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000100100100000000000000000 }" "asm"="ds_and_b64 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_AND_B64.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100010010010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_and_b64 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_OR_B64.DS(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000100101000000000000000000 }" "asm"="ds_or_b64 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_OR_B64.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100010010100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_or_b64 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_XOR_B64.DS(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000100101100000000000000000 }" "asm"="ds_xor_b64 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_XOR_B64.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100010010110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_xor_b64 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MSKOR_B64.DS(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i32 "enum"="e1" %data1) "enc"="{ if((addr<256)|(addr>511)) 00000000 data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 11011000100110000000000000000000 }" "asm"="ds_mskor_b64 {addr}, {data0}, {data1}" "asmonly" {
  ret void
}
define void @DS_MSKOR_B64.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i32 "enum"="e1" %data1, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 00000000 data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 1101100010011000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_mskor_b64 {addr}, {data0}, {data1} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_WRITE_B64.DS(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000100110100000000000000000 }" "asm"="ds_write_b64 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_WRITE_B64.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100010011010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_write_b64 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_WRITE2_B64.DS(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i32 "enum"="e1" %data1) "enc"="{ if((addr<256)|(addr>511)) 00000000 data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 11011000100111000000000000000000 }" "asm"="ds_write2_b64 {addr}, {data0}, {data1}" "asmonly" {
  ret void
}
define void @DS_WRITE2ST64_B64.DS(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i32 "enum"="e1" %data1) "enc"="{ if((addr<256)|(addr>511)) 00000000 data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 11011000100111100000000000000000 }" "asm"="ds_write2st64_b64 {addr}, {data0}, {data1}" "asmonly" {
  ret void
}
define void @DS_CMPST_B64.DS(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i32 "enum"="e1" %data1) "enc"="{ if((addr<256)|(addr>511)) 00000000 data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 11011000101000000000000000000000 }" "asm"="ds_cmpst_b64 {addr}, {data0}, {data1}" "asmonly" {
  ret void
}
define void @DS_CMPST_B64.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i32 "enum"="e1" %data1, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 00000000 data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 1101100010100000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_cmpst_b64 {addr}, {data0}, {data1} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_CMPST_F64.DS(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i32 "enum"="e1" %data1) "enc"="{ if((addr<256)|(addr>511)) 00000000 data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 11011000101000100000000000000000 }" "asm"="ds_cmpst_f64 {addr}, {data0}, {data1}" "asmonly" {
  ret void
}
define void @DS_CMPST_F64.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i32 "enum"="e1" %data1, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 00000000 data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 1101100010100010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_cmpst_f64 {addr}, {data0}, {data1} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MIN_F64.DS(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000101001000000000000000000 }" "asm"="ds_min_f64 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_MIN_F64.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100010100100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_min_f64 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MAX_F64.DS(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000101001100000000000000000 }" "asm"="ds_max_f64 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_MAX_F64.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100010100110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_max_f64 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_WRITE_B8_D16_HI.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000101010000000000000000000 }" "asm"="ds_write_b8_d16_hi {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_WRITE_B8_D16_HI.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100010101000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_write_b8_d16_hi {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_WRITE_B16_D16_HI.DS(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000101010100000000000000000 }" "asm"="ds_write_b16_d16_hi {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_WRITE_B16_D16_HI.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100010101010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_write_b16_d16_hi {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_READ_U8_D16.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 11011000101011000000000000000000 }" "asm"="ds_read_u8_d16 {vdst}, {addr}" "asmonly" {
  ret void
}
define void @DS_READ_U8_D16.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 1101100010101100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_read_u8_d16 {vdst}, {addr} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_READ_U8_D16_HI.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 11011000101011100000000000000000 }" "asm"="ds_read_u8_d16_hi {vdst}, {addr}" "asmonly" {
  ret void
}
define void @DS_READ_U8_D16_HI.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 1101100010101110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_read_u8_d16_hi {vdst}, {addr} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_READ_I8_D16.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 11011000101100000000000000000000 }" "asm"="ds_read_i8_d16 {vdst}, {addr}" "asmonly" {
  ret void
}
define void @DS_READ_I8_D16.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 1101100010110000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_read_i8_d16 {vdst}, {addr} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_READ_I8_D16_HI.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 11011000101100100000000000000000 }" "asm"="ds_read_i8_d16_hi {vdst}, {addr}" "asmonly" {
  ret void
}
define void @DS_READ_I8_D16_HI.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 1101100010110010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_read_i8_d16_hi {vdst}, {addr} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_READ_U16_D16.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 11011000101101000000000000000000 }" "asm"="ds_read_u16_d16 {vdst}, {addr}" "asmonly" {
  ret void
}
define void @DS_READ_U16_D16.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 1101100010110100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_read_u16_d16 {vdst}, {addr} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_READ_U16_D16_HI.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 11011000101101100000000000000000 }" "asm"="ds_read_u16_d16_hi {vdst}, {addr}" "asmonly" {
  ret void
}
define void @DS_READ_U16_D16_HI.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 1101100010110110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_read_u16_d16_hi {vdst}, {addr} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_ADD_F64.DS(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011000101110000000000000000000 }" "asm"="ds_add_f64 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_ADD_F64.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100010111000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_add_f64 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_ADD_RTN_U64.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000110000000000000000000000 }" "asm"="ds_add_rtn_u64 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_ADD_RTN_U64.DS.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100011000000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_add_rtn_u64 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_SUB_RTN_U64.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000110000100000000000000000 }" "asm"="ds_sub_rtn_u64 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_SUB_RTN_U64.DS.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100011000010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_sub_rtn_u64 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_RSUB_RTN_U64.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000110001000000000000000000 }" "asm"="ds_rsub_rtn_u64 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_RSUB_RTN_U64.DS.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100011000100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_rsub_rtn_u64 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_INC_RTN_U64.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000110001100000000000000000 }" "asm"="ds_inc_rtn_u64 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_INC_RTN_U64.DS.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100011000110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_inc_rtn_u64 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_DEC_RTN_U64.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000110010000000000000000000 }" "asm"="ds_dec_rtn_u64 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_DEC_RTN_U64.DS.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100011001000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_dec_rtn_u64 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MIN_RTN_I64.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000110010100000000000000000 }" "asm"="ds_min_rtn_i64 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_MIN_RTN_I64.DS.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100011001010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_min_rtn_i64 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MAX_RTN_I64.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000110011000000000000000000 }" "asm"="ds_max_rtn_i64 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_MAX_RTN_I64.DS.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100011001100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_max_rtn_i64 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MIN_RTN_U64.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000110011100000000000000000 }" "asm"="ds_min_rtn_u64 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_MIN_RTN_U64.DS.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100011001110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_min_rtn_u64 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MAX_RTN_U64.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000110100000000000000000000 }" "asm"="ds_max_rtn_u64 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_MAX_RTN_U64.DS.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100011010000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_max_rtn_u64 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_AND_RTN_B64.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000110100100000000000000000 }" "asm"="ds_and_rtn_b64 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_AND_RTN_B64.DS.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100011010010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_and_rtn_b64 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_OR_RTN_B64.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000110101000000000000000000 }" "asm"="ds_or_rtn_b64 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_OR_RTN_B64.DS.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100011010100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_or_rtn_b64 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_XOR_RTN_B64.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000110101100000000000000000 }" "asm"="ds_xor_rtn_b64 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_XOR_RTN_B64.DS.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100011010110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_xor_rtn_b64 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MSKOR_RTN_B64.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i32 "enum"="e1" %data1) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 11011000110110000000000000000000 }" "asm"="ds_mskor_rtn_b64 {vdst}, {addr}, {data0}, {data1}" "asmonly" {
  ret void
}
define void @DS_MSKOR_RTN_B64.DS.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i32 "enum"="e1" %data1, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 1101100011011000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_mskor_rtn_b64 {vdst}, {addr}, {data0}, {data1} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_WRXCHG_RTN_B64.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000110110100000000000000000 }" "asm"="ds_wrxchg_rtn_b64 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_WRXCHG_RTN_B64.DS.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100011011010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_wrxchg_rtn_b64 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_WRXCHG2_RTN_B64.DS(i32 "enum"="e2" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i32 "enum"="e1" %data1) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 11011000110111000000000000000000 }" "asm"="ds_wrxchg2_rtn_b64 {vdst}, {addr}, {data0}, {data1}" "asmonly" {
  ret void
}
define void @DS_WRXCHG2ST64_RTN_B64.DS(i32 "enum"="e2" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i32 "enum"="e1" %data1) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 11011000110111100000000000000000 }" "asm"="ds_wrxchg2st64_rtn_b64 {vdst}, {addr}, {data0}, {data1}" "asmonly" {
  ret void
}
define void @DS_CMPST_RTN_B64.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i32 "enum"="e1" %data1) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 11011000111000000000000000000000 }" "asm"="ds_cmpst_rtn_b64 {vdst}, {addr}, {data0}, {data1}" "asmonly" {
  ret void
}
define void @DS_CMPST_RTN_B64.DS.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i32 "enum"="e1" %data1, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 1101100011100000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_cmpst_rtn_b64 {vdst}, {addr}, {data0}, {data1} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_CMPST_RTN_F64.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i32 "enum"="e1" %data1) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 11011000111000100000000000000000 }" "asm"="ds_cmpst_rtn_f64 {vdst}, {addr}, {data0}, {data1}" "asmonly" {
  ret void
}
define void @DS_CMPST_RTN_F64.DS.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i32 "enum"="e1" %data1, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst data1_48:8=data1 data0_40:8=data0 addr_32:8=addr 1101100011100010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_cmpst_rtn_f64 {vdst}, {addr}, {data0}, {data1} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MIN_RTN_F64.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000111001000000000000000000 }" "asm"="ds_min_rtn_f64 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_MIN_RTN_F64.DS.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100011100100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_min_rtn_f64 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_MAX_RTN_F64.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000111001100000000000000000 }" "asm"="ds_max_rtn_f64 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_MAX_RTN_F64.DS.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100011100110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_max_rtn_f64 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_READ_B64.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 11011000111011000000000000000000 }" "asm"="ds_read_b64 {vdst}, {addr}" "asmonly" {
  ret void
}
define void @DS_READ_B64.DS.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 1101100011101100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_read_b64 {vdst}, {addr} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_READ2_B64.DS(i32 "enum"="e2" %vdst, i32 "enum"="e0" %addr) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 11011000111011100000000000000000 }" "asm"="ds_read2_b64 {vdst}, {addr}" "asmonly" {
  ret void
}
define void @DS_READ2ST64_B64.DS(i32 "enum"="e2" %vdst, i32 "enum"="e0" %addr) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 11011000111100000000000000000000 }" "asm"="ds_read2st64_b64 {vdst}, {addr}" "asmonly" {
  ret void
}
define void @DS_ADD_RTN_F64.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000111110000000000000000000 }" "asm"="ds_add_rtn_f64 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_ADD_RTN_F64.DS.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100011111000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_add_rtn_f64 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_CONDXCHG32_RTN_B64.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011000111111000000000000000000 }" "asm"="ds_condxchg32_rtn_b64 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_CONDXCHG32_RTN_B64.DS.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e1" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100011111100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_condxchg32_rtn_b64 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_READ_ADDTID_B32.DS(i32 "enum"="e0" %vdst) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 00000000000000000000000011011001011011000000000000000000 }" "asm"="ds_read_addtid_b32 {vdst}" "asmonly" {
  ret void
}
define void @DS_READ_ADDTID_B32.DS.offset(i32 "enum"="e0" %vdst, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0000000000000000000000001101100101101100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_read_addtid_b32 {vdst} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_PK_ADD_RTN_F16.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011001011011100000000000000000 }" "asm"="ds_pk_add_rtn_f16 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_PK_ADD_RTN_F16.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100101101110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_pk_add_rtn_f16 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_PK_ADD_RTN_BF16.DS(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 11011001011100000000000000000000 }" "asm"="ds_pk_add_rtn_bf16 {vdst}, {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_PK_ADD_RTN_BF16.DS.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e0" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if((data0<256)|(data0>511)) vdst_56:8=vdst 00000000 data0_40:8=data0 addr_32:8=addr 1101100101110000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_pk_add_rtn_bf16 {vdst}, {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_CONSUME.DS(i32 "enum"="e0" %vdst) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 00000000000000000000000011011001011110100000000000000000 }" "asm"="ds_consume {vdst}" "asmonly" {
  ret void
}
define void @DS_CONSUME.DS.offset(i32 "enum"="e0" %vdst, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0000000000000000000000001101100101111010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_consume {vdst} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_APPEND.DS(i32 "enum"="e0" %vdst) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 00000000000000000000000011011001011111000000000000000000 }" "asm"="ds_append {vdst}" "asmonly" {
  ret void
}
define void @DS_APPEND.DS.offset(i32 "enum"="e0" %vdst, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0000000000000000000000001101100101111100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_append {vdst} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_WRITE_B96.DS(i32 "enum"="e0" %addr, i32 "enum"="e3" %data0) "enc"="{ if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011001101111000000000000000000 }" "asm"="ds_write_b96 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_WRITE_B96.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e3" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100110111100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_write_b96 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_WRITE_B128.DS(i32 "enum"="e0" %addr, i32 "enum"="e2" %data0) "enc"="{ if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 11011001101111100000000000000000 }" "asm"="ds_write_b128 {addr}, {data0}" "asmonly" {
  ret void
}
define void @DS_WRITE_B128.DS.offset(i32 "enum"="e0" %addr, i32 "enum"="e2" %data0, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 0000000000000000 data0_40:8=data0 addr_32:8=addr 1101100110111110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_write_b128 {addr}, {data0} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_READ_B64_TR_B4.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 11011001110000000000000000000000 }" "asm"="ds_read_b64_tr_b4 {vdst}, {addr}" "asmonly" {
  ret void
}
define void @DS_READ_B64_TR_B4.DS.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 1101100111000000 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_read_b64_tr_b4 {vdst}, {addr} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_READ_B96_TR_B6.DS(i32 "enum"="e3" %vdst, i32 "enum"="e0" %addr) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 11011001110000100000000000000000 }" "asm"="ds_read_b96_tr_b6 {vdst}, {addr}" "asmonly" {
  ret void
}
define void @DS_READ_B96_TR_B6.DS.offset(i32 "enum"="e3" %vdst, i32 "enum"="e0" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 1101100111000010 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_read_b96_tr_b6 {vdst}, {addr} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_READ_B64_TR_B8.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 11011001110001000000000000000000 }" "asm"="ds_read_b64_tr_b8 {vdst}, {addr}" "asmonly" {
  ret void
}
define void @DS_READ_B64_TR_B8.DS.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 1101100111000100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_read_b64_tr_b8 {vdst}, {addr} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_READ_B64_TR_B16.DS(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 11011001110001100000000000000000 }" "asm"="ds_read_b64_tr_b16 {vdst}, {addr}" "asmonly" {
  ret void
}
define void @DS_READ_B64_TR_B16.DS.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 1101100111000110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_read_b64_tr_b16 {vdst}, {addr} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_READ_B96.DS(i32 "enum"="e3" %vdst, i32 "enum"="e0" %addr) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 11011001111111000000000000000000 }" "asm"="ds_read_b96 {vdst}, {addr}" "asmonly" {
  ret void
}
define void @DS_READ_B96.DS.offset(i32 "enum"="e3" %vdst, i32 "enum"="e0" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 1101100111111100 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_read_b96 {vdst}, {addr} offset:{offset}" "asmonly" {
  ret void
}
define void @DS_READ_B128.DS(i32 "enum"="e2" %vdst, i32 "enum"="e0" %addr) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 11011001111111100000000000000000 }" "asm"="ds_read_b128 {vdst}, {addr}" "asmonly" {
  ret void
}
define void @DS_READ_B128.DS.offset(i32 "enum"="e2" %vdst, i32 "enum"="e0" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 0000000000000000 addr_32:8=addr 1101100111111110 offset1_8:8=(offset>>8)&255 offset0_0:8=offset&255 }" "asm"="ds_read_b128 {vdst}, {addr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_UBYTE.FLAT_GLBL.off(i32 "enum"="e0" %vdst, i32 "enum"="e1" %addr) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 11011100010000001000000000000000 }" "asm"="global_load_ubyte {vdst}, {addr}, off" "asmonly" "sem"="GLOBAL_LOAD_UBYTE.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_UBYTE.FLAT_GLBL.off.offset(i32 "enum"="e0" %vdst, i32 "enum"="e1" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 1101110001000000100 offset_0:s13=offset }" "asm"="global_load_ubyte {vdst}, {addr}, off offset:{offset}" "asmonly" "sem"="GLOBAL_LOAD_UBYTE.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_UBYTE.FLAT_GLBL.saddr(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100010000001000000000000000 }" "asm"="global_load_ubyte {vdst}, {addr}, {saddr}" "asmonly" "sem"="GLOBAL_LOAD_UBYTE.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_UBYTE.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110001000000100 offset_0:s13=offset }" "asm"="global_load_ubyte {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" "sem"="GLOBAL_LOAD_UBYTE.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_SBYTE.FLAT_GLBL.off(i32 "enum"="e0" %vdst, i32 "enum"="e1" %addr) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 11011100010001001000000000000000 }" "asm"="global_load_sbyte {vdst}, {addr}, off" "asmonly" "sem"="GLOBAL_LOAD_SBYTE.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_SBYTE.FLAT_GLBL.off.offset(i32 "enum"="e0" %vdst, i32 "enum"="e1" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 1101110001000100100 offset_0:s13=offset }" "asm"="global_load_sbyte {vdst}, {addr}, off offset:{offset}" "asmonly" "sem"="GLOBAL_LOAD_SBYTE.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_SBYTE.FLAT_GLBL.saddr(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100010001001000000000000000 }" "asm"="global_load_sbyte {vdst}, {addr}, {saddr}" "asmonly" "sem"="GLOBAL_LOAD_SBYTE.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_SBYTE.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110001000100100 offset_0:s13=offset }" "asm"="global_load_sbyte {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" "sem"="GLOBAL_LOAD_SBYTE.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_USHORT.FLAT_GLBL.off(i32 "enum"="e0" %vdst, i32 "enum"="e1" %addr) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 11011100010010001000000000000000 }" "asm"="global_load_ushort {vdst}, {addr}, off" "asmonly" "sem"="GLOBAL_LOAD_USHORT.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_USHORT.FLAT_GLBL.off.offset(i32 "enum"="e0" %vdst, i32 "enum"="e1" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 1101110001001000100 offset_0:s13=offset }" "asm"="global_load_ushort {vdst}, {addr}, off offset:{offset}" "asmonly" "sem"="GLOBAL_LOAD_USHORT.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_USHORT.FLAT_GLBL.saddr(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100010010001000000000000000 }" "asm"="global_load_ushort {vdst}, {addr}, {saddr}" "asmonly" "sem"="GLOBAL_LOAD_USHORT.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_USHORT.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110001001000100 offset_0:s13=offset }" "asm"="global_load_ushort {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" "sem"="GLOBAL_LOAD_USHORT.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_SSHORT.FLAT_GLBL.off(i32 "enum"="e0" %vdst, i32 "enum"="e1" %addr) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 11011100010011001000000000000000 }" "asm"="global_load_sshort {vdst}, {addr}, off" "asmonly" "sem"="GLOBAL_LOAD_SSHORT.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_SSHORT.FLAT_GLBL.off.offset(i32 "enum"="e0" %vdst, i32 "enum"="e1" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 1101110001001100100 offset_0:s13=offset }" "asm"="global_load_sshort {vdst}, {addr}, off offset:{offset}" "asmonly" "sem"="GLOBAL_LOAD_SSHORT.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_SSHORT.FLAT_GLBL.saddr(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100010011001000000000000000 }" "asm"="global_load_sshort {vdst}, {addr}, {saddr}" "asmonly" "sem"="GLOBAL_LOAD_SSHORT.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_SSHORT.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110001001100100 offset_0:s13=offset }" "asm"="global_load_sshort {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" "sem"="GLOBAL_LOAD_SSHORT.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_DWORD.FLAT_GLBL.off(i32 "enum"="e0" %vdst, i32 "enum"="e1" %addr) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 11011100010100001000000000000000 }" "asm"="global_load_dword {vdst}, {addr}, off" "asmonly" "sem"="GLOBAL_LOAD_DWORD.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_DWORD.FLAT_GLBL.off.offset(i32 "enum"="e0" %vdst, i32 "enum"="e1" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 1101110001010000100 offset_0:s13=offset }" "asm"="global_load_dword {vdst}, {addr}, off offset:{offset}" "asmonly" "sem"="GLOBAL_LOAD_DWORD.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_DWORD.FLAT_GLBL.saddr(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100010100001000000000000000 }" "asm"="global_load_dword {vdst}, {addr}, {saddr}" "asmonly" "sem"="GLOBAL_LOAD_DWORD.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_DWORD.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110001010000100 offset_0:s13=offset }" "asm"="global_load_dword {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" "sem"="GLOBAL_LOAD_DWORD.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_DWORDX2.FLAT_GLBL.off(i32 "enum"="e1" %vdst, i32 "enum"="e1" %addr) "enc"="vdst_56:8=vdst 0111111100000000 addr_32:8=addr 11011100010101001000000000000000" "asm"="global_load_dwordx2 {vdst}, {addr}, off" "asmonly" "sem"="GLOBAL_LOAD_DWORDX2.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_DWORDX2.FLAT_GLBL.off.offset(i32 "enum"="e1" %vdst, i32 "enum"="e1" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 1101110001010100100 offset_0:s13=offset }" "asm"="global_load_dwordx2 {vdst}, {addr}, off offset:{offset}" "asmonly" "sem"="GLOBAL_LOAD_DWORDX2.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_DWORDX2.FLAT_GLBL.saddr(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100010101001000000000000000 }" "asm"="global_load_dwordx2 {vdst}, {addr}, {saddr}" "asmonly" "sem"="GLOBAL_LOAD_DWORDX2.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_DWORDX2.FLAT_GLBL.saddr.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110001010100100 offset_0:s13=offset }" "asm"="global_load_dwordx2 {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" "sem"="GLOBAL_LOAD_DWORDX2.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_DWORDX3.FLAT_GLBL.off(i32 "enum"="e3" %vdst, i32 "enum"="e1" %addr) "enc"="vdst_56:8=vdst 0111111100000000 addr_32:8=addr 11011100010110001000000000000000" "asm"="global_load_dwordx3 {vdst}, {addr}, off" "asmonly" "sem"="GLOBAL_LOAD_DWORDX3.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_DWORDX3.FLAT_GLBL.off.offset(i32 "enum"="e3" %vdst, i32 "enum"="e1" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 1101110001011000100 offset_0:s13=offset }" "asm"="global_load_dwordx3 {vdst}, {addr}, off offset:{offset}" "asmonly" "sem"="GLOBAL_LOAD_DWORDX3.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_DWORDX3.FLAT_GLBL.saddr(i32 "enum"="e3" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100010110001000000000000000 }" "asm"="global_load_dwordx3 {vdst}, {addr}, {saddr}" "asmonly" "sem"="GLOBAL_LOAD_DWORDX3.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_DWORDX3.FLAT_GLBL.saddr.offset(i32 "enum"="e3" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110001011000100 offset_0:s13=offset }" "asm"="global_load_dwordx3 {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" "sem"="GLOBAL_LOAD_DWORDX3.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_DWORDX4.FLAT_GLBL.off(i32 "enum"="e2" %vdst, i32 "enum"="e1" %addr) "enc"="vdst_56:8=vdst 0111111100000000 addr_32:8=addr 11011100010111001000000000000000" "asm"="global_load_dwordx4 {vdst}, {addr}, off" "asmonly" "sem"="GLOBAL_LOAD_DWORDX4.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_DWORDX4.FLAT_GLBL.off.offset(i32 "enum"="e2" %vdst, i32 "enum"="e1" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 1101110001011100100 offset_0:s13=offset }" "asm"="global_load_dwordx4 {vdst}, {addr}, off offset:{offset}" "asmonly" "sem"="GLOBAL_LOAD_DWORDX4.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_DWORDX4.FLAT_GLBL.saddr(i32 "enum"="e2" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100010111001000000000000000 }" "asm"="global_load_dwordx4 {vdst}, {addr}, {saddr}" "asmonly" "sem"="GLOBAL_LOAD_DWORDX4.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_DWORDX4.FLAT_GLBL.saddr.offset(i32 "enum"="e2" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110001011100100 offset_0:s13=offset }" "asm"="global_load_dwordx4 {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" "sem"="GLOBAL_LOAD_DWORDX4.sem" "in"="gaddr" "out"="vdst" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_BYTE.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e0" %data) "enc"="{ if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 11011100011000001000000000000000 }" "asm"="global_store_byte {addr}, {data}, off" "asmonly" "sem"="GLOBAL_STORE_BYTE.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_BYTE.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e0" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 1101110001100000100 offset_0:s13=offset }" "asm"="global_store_byte {addr}, {data}, off offset:{offset}" "asmonly" "sem"="GLOBAL_STORE_BYTE.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_BYTE.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011100011000001000000000000000 }" "asm"="global_store_byte {addr}, {data}, {saddr}" "asmonly" "sem"="GLOBAL_STORE_BYTE.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_BYTE.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110001100000100 offset_0:s13=offset }" "asm"="global_store_byte {addr}, {data}, {saddr} offset:{offset}" "asmonly" "sem"="GLOBAL_STORE_BYTE.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_BYTE_D16_HI.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e0" %data) "enc"="{ if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 11011100011001001000000000000000 }" "asm"="global_store_byte_d16_hi {addr}, {data}, off" "asmonly" "sem"="GLOBAL_STORE_BYTE_D16_HI.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_BYTE_D16_HI.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e0" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 1101110001100100100 offset_0:s13=offset }" "asm"="global_store_byte_d16_hi {addr}, {data}, off offset:{offset}" "asmonly" "sem"="GLOBAL_STORE_BYTE_D16_HI.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_BYTE_D16_HI.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011100011001001000000000000000 }" "asm"="global_store_byte_d16_hi {addr}, {data}, {saddr}" "asmonly" "sem"="GLOBAL_STORE_BYTE_D16_HI.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_BYTE_D16_HI.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110001100100100 offset_0:s13=offset }" "asm"="global_store_byte_d16_hi {addr}, {data}, {saddr} offset:{offset}" "asmonly" "sem"="GLOBAL_STORE_BYTE_D16_HI.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_SHORT.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e0" %data) "enc"="{ if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 11011100011010001000000000000000 }" "asm"="global_store_short {addr}, {data}, off" "asmonly" "sem"="GLOBAL_STORE_SHORT.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_SHORT.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e0" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 1101110001101000100 offset_0:s13=offset }" "asm"="global_store_short {addr}, {data}, off offset:{offset}" "asmonly" "sem"="GLOBAL_STORE_SHORT.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_SHORT.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011100011010001000000000000000 }" "asm"="global_store_short {addr}, {data}, {saddr}" "asmonly" "sem"="GLOBAL_STORE_SHORT.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_SHORT.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110001101000100 offset_0:s13=offset }" "asm"="global_store_short {addr}, {data}, {saddr} offset:{offset}" "asmonly" "sem"="GLOBAL_STORE_SHORT.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_SHORT_D16_HI.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e0" %data) "enc"="{ if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 11011100011011001000000000000000 }" "asm"="global_store_short_d16_hi {addr}, {data}, off" "asmonly" "sem"="GLOBAL_STORE_SHORT_D16_HI.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_SHORT_D16_HI.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e0" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 1101110001101100100 offset_0:s13=offset }" "asm"="global_store_short_d16_hi {addr}, {data}, off offset:{offset}" "asmonly" "sem"="GLOBAL_STORE_SHORT_D16_HI.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_SHORT_D16_HI.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011100011011001000000000000000 }" "asm"="global_store_short_d16_hi {addr}, {data}, {saddr}" "asmonly" "sem"="GLOBAL_STORE_SHORT_D16_HI.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_SHORT_D16_HI.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110001101100100 offset_0:s13=offset }" "asm"="global_store_short_d16_hi {addr}, {data}, {saddr} offset:{offset}" "asmonly" "sem"="GLOBAL_STORE_SHORT_D16_HI.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_DWORD.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e0" %data) "enc"="{ if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 11011100011100001000000000000000 }" "asm"="global_store_dword {addr}, {data}, off" "asmonly" "sem"="GLOBAL_STORE_DWORD.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_DWORD.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e0" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 1101110001110000100 offset_0:s13=offset }" "asm"="global_store_dword {addr}, {data}, off offset:{offset}" "asmonly" "sem"="GLOBAL_STORE_DWORD.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_DWORD.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011100011100001000000000000000 }" "asm"="global_store_dword {addr}, {data}, {saddr}" "asmonly" "sem"="GLOBAL_STORE_DWORD.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_DWORD.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110001110000100 offset_0:s13=offset }" "asm"="global_store_dword {addr}, {data}, {saddr} offset:{offset}" "asmonly" "sem"="GLOBAL_STORE_DWORD.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_DWORDX2.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e1" %data) "enc"="0000000001111111 data_40:8=data addr_32:8=addr 11011100011101001000000000000000" "asm"="global_store_dwordx2 {addr}, {data}, off" "asmonly" "sem"="GLOBAL_STORE_DWORDX2.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_DWORDX2.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e1" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) 0000000001111111 data_40:8=data addr_32:8=addr 1101110001110100100 offset_0:s13=offset }" "asm"="global_store_dwordx2 {addr}, {data}, off offset:{offset}" "asmonly" "sem"="GLOBAL_STORE_DWORDX2.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_DWORDX2.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011100011101001000000000000000 }" "asm"="global_store_dwordx2 {addr}, {data}, {saddr}" "asmonly" "sem"="GLOBAL_STORE_DWORDX2.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_DWORDX2.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110001110100100 offset_0:s13=offset }" "asm"="global_store_dwordx2 {addr}, {data}, {saddr} offset:{offset}" "asmonly" "sem"="GLOBAL_STORE_DWORDX2.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_DWORDX3.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e3" %data) "enc"="0000000001111111 data_40:8=data addr_32:8=addr 11011100011110001000000000000000" "asm"="global_store_dwordx3 {addr}, {data}, off" "asmonly" "sem"="GLOBAL_STORE_DWORDX3.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_DWORDX3.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e3" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) 0000000001111111 data_40:8=data addr_32:8=addr 1101110001111000100 offset_0:s13=offset }" "asm"="global_store_dwordx3 {addr}, {data}, off offset:{offset}" "asmonly" "sem"="GLOBAL_STORE_DWORDX3.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_DWORDX3.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e3" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011100011110001000000000000000 }" "asm"="global_store_dwordx3 {addr}, {data}, {saddr}" "asmonly" "sem"="GLOBAL_STORE_DWORDX3.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_DWORDX3.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e3" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110001111000100 offset_0:s13=offset }" "asm"="global_store_dwordx3 {addr}, {data}, {saddr} offset:{offset}" "asmonly" "sem"="GLOBAL_STORE_DWORDX3.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_DWORDX4.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e2" %data) "enc"="0000000001111111 data_40:8=data addr_32:8=addr 11011100011111001000000000000000" "asm"="global_store_dwordx4 {addr}, {data}, off" "asmonly" "sem"="GLOBAL_STORE_DWORDX4.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_DWORDX4.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e2" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) 0000000001111111 data_40:8=data addr_32:8=addr 1101110001111100100 offset_0:s13=offset }" "asm"="global_store_dwordx4 {addr}, {data}, off offset:{offset}" "asmonly" "sem"="GLOBAL_STORE_DWORDX4.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_DWORDX4.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e2" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011100011111001000000000000000 }" "asm"="global_store_dwordx4 {addr}, {data}, {saddr}" "asmonly" "sem"="GLOBAL_STORE_DWORDX4.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_STORE_DWORDX4.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e2" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110001111100100 offset_0:s13=offset }" "asm"="global_store_dwordx4 {addr}, {data}, {saddr} offset:{offset}" "asmonly" "sem"="GLOBAL_STORE_DWORDX4.sem" "in"="gaddr data" "out"="" "lanes"="1" {
  ret void
}
define void @GLOBAL_LOAD_UBYTE_D16.FLAT_GLBL.off(i32 "enum"="e0" %vdst, i32 "enum"="e1" %addr) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 11011100100000001000000000000000 }" "asm"="global_load_ubyte_d16 {vdst}, {addr}, off" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_UBYTE_D16.FLAT_GLBL.off.offset(i32 "enum"="e0" %vdst, i32 "enum"="e1" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 1101110010000000100 offset_0:s13=offset }" "asm"="global_load_ubyte_d16 {vdst}, {addr}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_UBYTE_D16.FLAT_GLBL.saddr(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100100000001000000000000000 }" "asm"="global_load_ubyte_d16 {vdst}, {addr}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_UBYTE_D16.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110010000000100 offset_0:s13=offset }" "asm"="global_load_ubyte_d16 {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_UBYTE_D16_HI.FLAT_GLBL.off(i32 "enum"="e0" %vdst, i32 "enum"="e1" %addr) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 11011100100001001000000000000000 }" "asm"="global_load_ubyte_d16_hi {vdst}, {addr}, off" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_UBYTE_D16_HI.FLAT_GLBL.off.offset(i32 "enum"="e0" %vdst, i32 "enum"="e1" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 1101110010000100100 offset_0:s13=offset }" "asm"="global_load_ubyte_d16_hi {vdst}, {addr}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_UBYTE_D16_HI.FLAT_GLBL.saddr(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100100001001000000000000000 }" "asm"="global_load_ubyte_d16_hi {vdst}, {addr}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_UBYTE_D16_HI.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110010000100100 offset_0:s13=offset }" "asm"="global_load_ubyte_d16_hi {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_SBYTE_D16.FLAT_GLBL.off(i32 "enum"="e0" %vdst, i32 "enum"="e1" %addr) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 11011100100010001000000000000000 }" "asm"="global_load_sbyte_d16 {vdst}, {addr}, off" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_SBYTE_D16.FLAT_GLBL.off.offset(i32 "enum"="e0" %vdst, i32 "enum"="e1" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 1101110010001000100 offset_0:s13=offset }" "asm"="global_load_sbyte_d16 {vdst}, {addr}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_SBYTE_D16.FLAT_GLBL.saddr(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100100010001000000000000000 }" "asm"="global_load_sbyte_d16 {vdst}, {addr}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_SBYTE_D16.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110010001000100 offset_0:s13=offset }" "asm"="global_load_sbyte_d16 {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_SBYTE_D16_HI.FLAT_GLBL.off(i32 "enum"="e0" %vdst, i32 "enum"="e1" %addr) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 11011100100011001000000000000000 }" "asm"="global_load_sbyte_d16_hi {vdst}, {addr}, off" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_SBYTE_D16_HI.FLAT_GLBL.off.offset(i32 "enum"="e0" %vdst, i32 "enum"="e1" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 1101110010001100100 offset_0:s13=offset }" "asm"="global_load_sbyte_d16_hi {vdst}, {addr}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_SBYTE_D16_HI.FLAT_GLBL.saddr(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100100011001000000000000000 }" "asm"="global_load_sbyte_d16_hi {vdst}, {addr}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_SBYTE_D16_HI.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110010001100100 offset_0:s13=offset }" "asm"="global_load_sbyte_d16_hi {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_SHORT_D16.FLAT_GLBL.off(i32 "enum"="e0" %vdst, i32 "enum"="e1" %addr) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 11011100100100001000000000000000 }" "asm"="global_load_short_d16 {vdst}, {addr}, off" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_SHORT_D16.FLAT_GLBL.off.offset(i32 "enum"="e0" %vdst, i32 "enum"="e1" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 1101110010010000100 offset_0:s13=offset }" "asm"="global_load_short_d16 {vdst}, {addr}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_SHORT_D16.FLAT_GLBL.saddr(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100100100001000000000000000 }" "asm"="global_load_short_d16 {vdst}, {addr}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_SHORT_D16.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110010010000100 offset_0:s13=offset }" "asm"="global_load_short_d16 {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_SHORT_D16_HI.FLAT_GLBL.off(i32 "enum"="e0" %vdst, i32 "enum"="e1" %addr) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 11011100100101001000000000000000 }" "asm"="global_load_short_d16_hi {vdst}, {addr}, off" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_SHORT_D16_HI.FLAT_GLBL.off.offset(i32 "enum"="e0" %vdst, i32 "enum"="e1" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0111111100000000 addr_32:8=addr 1101110010010100100 offset_0:s13=offset }" "asm"="global_load_short_d16_hi {vdst}, {addr}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_SHORT_D16_HI.FLAT_GLBL.saddr(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100100101001000000000000000 }" "asm"="global_load_short_d16_hi {vdst}, {addr}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_SHORT_D16_HI.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110010010100100 offset_0:s13=offset }" "asm"="global_load_short_d16_hi {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_UBYTE.FLAT_GLBL.off(i32 "enum"="e1" %addr) "enc"="000000000111111100000000 addr_32:8=addr 11011100100110001000000000000000" "asm"="global_load_lds_ubyte {addr}, off" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_UBYTE.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) 000000000111111100000000 addr_32:8=addr 1101110010011000100 offset_0:s13=offset }" "asm"="global_load_lds_ubyte {addr}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_UBYTE.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100100110001000000000000000 }" "asm"="global_load_lds_ubyte {addr}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_UBYTE.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110010011000100 offset_0:s13=offset }" "asm"="global_load_lds_ubyte {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_SBYTE.FLAT_GLBL.off(i32 "enum"="e1" %addr) "enc"="000000000111111100000000 addr_32:8=addr 11011100100111001000000000000000" "asm"="global_load_lds_sbyte {addr}, off" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_SBYTE.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) 000000000111111100000000 addr_32:8=addr 1101110010011100100 offset_0:s13=offset }" "asm"="global_load_lds_sbyte {addr}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_SBYTE.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100100111001000000000000000 }" "asm"="global_load_lds_sbyte {addr}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_SBYTE.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110010011100100 offset_0:s13=offset }" "asm"="global_load_lds_sbyte {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_USHORT.FLAT_GLBL.off(i32 "enum"="e1" %addr) "enc"="000000000111111100000000 addr_32:8=addr 11011100101000001000000000000000" "asm"="global_load_lds_ushort {addr}, off" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_USHORT.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) 000000000111111100000000 addr_32:8=addr 1101110010100000100 offset_0:s13=offset }" "asm"="global_load_lds_ushort {addr}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_USHORT.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100101000001000000000000000 }" "asm"="global_load_lds_ushort {addr}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_USHORT.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110010100000100 offset_0:s13=offset }" "asm"="global_load_lds_ushort {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_SSHORT.FLAT_GLBL.off(i32 "enum"="e1" %addr) "enc"="000000000111111100000000 addr_32:8=addr 11011100101001001000000000000000" "asm"="global_load_lds_sshort {addr}, off" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_SSHORT.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) 000000000111111100000000 addr_32:8=addr 1101110010100100100 offset_0:s13=offset }" "asm"="global_load_lds_sshort {addr}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_SSHORT.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100101001001000000000000000 }" "asm"="global_load_lds_sshort {addr}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_SSHORT.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110010100100100 offset_0:s13=offset }" "asm"="global_load_lds_sshort {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_DWORD.FLAT_GLBL.off(i32 "enum"="e1" %addr) "enc"="000000000111111100000000 addr_32:8=addr 11011100101010001000000000000000" "asm"="global_load_lds_dword {addr}, off" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_DWORD.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) 000000000111111100000000 addr_32:8=addr 1101110010101000100 offset_0:s13=offset }" "asm"="global_load_lds_dword {addr}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_DWORD.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100101010001000000000000000 }" "asm"="global_load_lds_dword {addr}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_DWORD.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110010101000100 offset_0:s13=offset }" "asm"="global_load_lds_dword {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SWAP.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e0" %data) "enc"="{ if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 11011101000000001000000000000000 }" "asm"="global_atomic_swap {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SWAP.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e0" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 1101110100000000100 offset_0:s13=offset }" "asm"="global_atomic_swap {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SWAP.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101000000001000000000000000 }" "asm"="global_atomic_swap {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SWAP.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110100000000100 offset_0:s13=offset }" "asm"="global_atomic_swap {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_CMPSWAP.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e1" %data) "enc"="0000000001111111 data_40:8=data addr_32:8=addr 11011101000001001000000000000000" "asm"="global_atomic_cmpswap {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_CMPSWAP.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e1" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) 0000000001111111 data_40:8=data addr_32:8=addr 1101110100000100100 offset_0:s13=offset }" "asm"="global_atomic_cmpswap {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_CMPSWAP.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101000001001000000000000000 }" "asm"="global_atomic_cmpswap {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_CMPSWAP.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110100000100100 offset_0:s13=offset }" "asm"="global_atomic_cmpswap {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_ADD.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e0" %data) "enc"="{ if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 11011101000010001000000000000000 }" "asm"="global_atomic_add {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_ADD.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e0" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 1101110100001000100 offset_0:s13=offset }" "asm"="global_atomic_add {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_ADD.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101000010001000000000000000 }" "asm"="global_atomic_add {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_ADD.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110100001000100 offset_0:s13=offset }" "asm"="global_atomic_add {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SUB.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e0" %data) "enc"="{ if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 11011101000011001000000000000000 }" "asm"="global_atomic_sub {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SUB.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e0" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 1101110100001100100 offset_0:s13=offset }" "asm"="global_atomic_sub {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SUB.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101000011001000000000000000 }" "asm"="global_atomic_sub {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SUB.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110100001100100 offset_0:s13=offset }" "asm"="global_atomic_sub {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SMIN.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e0" %data) "enc"="{ if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 11011101000100001000000000000000 }" "asm"="global_atomic_smin {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SMIN.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e0" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 1101110100010000100 offset_0:s13=offset }" "asm"="global_atomic_smin {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SMIN.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101000100001000000000000000 }" "asm"="global_atomic_smin {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SMIN.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110100010000100 offset_0:s13=offset }" "asm"="global_atomic_smin {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_UMIN.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e0" %data) "enc"="{ if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 11011101000101001000000000000000 }" "asm"="global_atomic_umin {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_UMIN.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e0" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 1101110100010100100 offset_0:s13=offset }" "asm"="global_atomic_umin {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_UMIN.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101000101001000000000000000 }" "asm"="global_atomic_umin {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_UMIN.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110100010100100 offset_0:s13=offset }" "asm"="global_atomic_umin {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SMAX.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e0" %data) "enc"="{ if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 11011101000110001000000000000000 }" "asm"="global_atomic_smax {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SMAX.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e0" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 1101110100011000100 offset_0:s13=offset }" "asm"="global_atomic_smax {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SMAX.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101000110001000000000000000 }" "asm"="global_atomic_smax {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SMAX.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110100011000100 offset_0:s13=offset }" "asm"="global_atomic_smax {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_UMAX.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e0" %data) "enc"="{ if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 11011101000111001000000000000000 }" "asm"="global_atomic_umax {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_UMAX.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e0" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 1101110100011100100 offset_0:s13=offset }" "asm"="global_atomic_umax {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_UMAX.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101000111001000000000000000 }" "asm"="global_atomic_umax {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_UMAX.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110100011100100 offset_0:s13=offset }" "asm"="global_atomic_umax {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_AND.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e0" %data) "enc"="{ if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 11011101001000001000000000000000 }" "asm"="global_atomic_and {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_AND.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e0" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 1101110100100000100 offset_0:s13=offset }" "asm"="global_atomic_and {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_AND.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101001000001000000000000000 }" "asm"="global_atomic_and {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_AND.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110100100000100 offset_0:s13=offset }" "asm"="global_atomic_and {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_OR.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e0" %data) "enc"="{ if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 11011101001001001000000000000000 }" "asm"="global_atomic_or {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_OR.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e0" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 1101110100100100100 offset_0:s13=offset }" "asm"="global_atomic_or {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_OR.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101001001001000000000000000 }" "asm"="global_atomic_or {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_OR.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110100100100100 offset_0:s13=offset }" "asm"="global_atomic_or {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_XOR.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e0" %data) "enc"="{ if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 11011101001010001000000000000000 }" "asm"="global_atomic_xor {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_XOR.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e0" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 1101110100101000100 offset_0:s13=offset }" "asm"="global_atomic_xor {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_XOR.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101001010001000000000000000 }" "asm"="global_atomic_xor {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_XOR.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110100101000100 offset_0:s13=offset }" "asm"="global_atomic_xor {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_INC.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e0" %data) "enc"="{ if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 11011101001011001000000000000000 }" "asm"="global_atomic_inc {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_INC.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e0" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 1101110100101100100 offset_0:s13=offset }" "asm"="global_atomic_inc {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_INC.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101001011001000000000000000 }" "asm"="global_atomic_inc {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_INC.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110100101100100 offset_0:s13=offset }" "asm"="global_atomic_inc {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_DEC.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e0" %data) "enc"="{ if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 11011101001100001000000000000000 }" "asm"="global_atomic_dec {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_DEC.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e0" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 1101110100110000100 offset_0:s13=offset }" "asm"="global_atomic_dec {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_DEC.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101001100001000000000000000 }" "asm"="global_atomic_dec {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_DEC.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110100110000100 offset_0:s13=offset }" "asm"="global_atomic_dec {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_ADD_F32.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e0" %data) "enc"="{ if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 11011101001101001000000000000000 }" "asm"="global_atomic_add_f32 {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_ADD_F32.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e0" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 1101110100110100100 offset_0:s13=offset }" "asm"="global_atomic_add_f32 {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_ADD_F32.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101001101001000000000000000 }" "asm"="global_atomic_add_f32 {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_ADD_F32.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110100110100100 offset_0:s13=offset }" "asm"="global_atomic_add_f32 {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_PK_ADD_F16.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e0" %data) "enc"="{ if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 11011101001110001000000000000000 }" "asm"="global_atomic_pk_add_f16 {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_PK_ADD_F16.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e0" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 1101110100111000100 offset_0:s13=offset }" "asm"="global_atomic_pk_add_f16 {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_PK_ADD_F16.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101001110001000000000000000 }" "asm"="global_atomic_pk_add_f16 {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_PK_ADD_F16.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110100111000100 offset_0:s13=offset }" "asm"="global_atomic_pk_add_f16 {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_ADD_F64.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e1" %data) "enc"="0000000001111111 data_40:8=data addr_32:8=addr 11011101001111001000000000000000" "asm"="global_atomic_add_f64 {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_ADD_F64.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e1" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) 0000000001111111 data_40:8=data addr_32:8=addr 1101110100111100100 offset_0:s13=offset }" "asm"="global_atomic_add_f64 {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_ADD_F64.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101001111001000000000000000 }" "asm"="global_atomic_add_f64 {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_ADD_F64.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110100111100100 offset_0:s13=offset }" "asm"="global_atomic_add_f64 {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_MIN_F64.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e1" %data) "enc"="0000000001111111 data_40:8=data addr_32:8=addr 11011101010000001000000000000000" "asm"="global_atomic_min_f64 {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_MIN_F64.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e1" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) 0000000001111111 data_40:8=data addr_32:8=addr 1101110101000000100 offset_0:s13=offset }" "asm"="global_atomic_min_f64 {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_MIN_F64.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101010000001000000000000000 }" "asm"="global_atomic_min_f64 {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_MIN_F64.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110101000000100 offset_0:s13=offset }" "asm"="global_atomic_min_f64 {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_MAX_F64.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e1" %data) "enc"="0000000001111111 data_40:8=data addr_32:8=addr 11011101010001001000000000000000" "asm"="global_atomic_max_f64 {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_MAX_F64.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e1" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) 0000000001111111 data_40:8=data addr_32:8=addr 1101110101000100100 offset_0:s13=offset }" "asm"="global_atomic_max_f64 {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_MAX_F64.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101010001001000000000000000 }" "asm"="global_atomic_max_f64 {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_MAX_F64.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110101000100100 offset_0:s13=offset }" "asm"="global_atomic_max_f64 {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_PK_ADD_BF16.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e0" %data) "enc"="{ if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 11011101010010001000000000000000 }" "asm"="global_atomic_pk_add_bf16 {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_PK_ADD_BF16.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e0" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 0000000001111111 data_40:8=data addr_32:8=addr 1101110101001000100 offset_0:s13=offset }" "asm"="global_atomic_pk_add_bf16 {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_PK_ADD_BF16.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101010010001000000000000000 }" "asm"="global_atomic_pk_add_bf16 {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_PK_ADD_BF16.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110101001000100 offset_0:s13=offset }" "asm"="global_atomic_pk_add_bf16 {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SWAP_X2.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e1" %data) "enc"="0000000001111111 data_40:8=data addr_32:8=addr 11011101100000001000000000000000" "asm"="global_atomic_swap_x2 {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SWAP_X2.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e1" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) 0000000001111111 data_40:8=data addr_32:8=addr 1101110110000000100 offset_0:s13=offset }" "asm"="global_atomic_swap_x2 {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SWAP_X2.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101100000001000000000000000 }" "asm"="global_atomic_swap_x2 {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SWAP_X2.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110110000000100 offset_0:s13=offset }" "asm"="global_atomic_swap_x2 {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_CMPSWAP_X2.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e2" %data) "enc"="0000000001111111 data_40:8=data addr_32:8=addr 11011101100001001000000000000000" "asm"="global_atomic_cmpswap_x2 {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_CMPSWAP_X2.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e2" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) 0000000001111111 data_40:8=data addr_32:8=addr 1101110110000100100 offset_0:s13=offset }" "asm"="global_atomic_cmpswap_x2 {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_CMPSWAP_X2.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e2" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101100001001000000000000000 }" "asm"="global_atomic_cmpswap_x2 {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_CMPSWAP_X2.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e2" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110110000100100 offset_0:s13=offset }" "asm"="global_atomic_cmpswap_x2 {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_ADD_X2.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e1" %data) "enc"="0000000001111111 data_40:8=data addr_32:8=addr 11011101100010001000000000000000" "asm"="global_atomic_add_x2 {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_ADD_X2.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e1" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) 0000000001111111 data_40:8=data addr_32:8=addr 1101110110001000100 offset_0:s13=offset }" "asm"="global_atomic_add_x2 {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_ADD_X2.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101100010001000000000000000 }" "asm"="global_atomic_add_x2 {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_ADD_X2.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110110001000100 offset_0:s13=offset }" "asm"="global_atomic_add_x2 {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SUB_X2.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e1" %data) "enc"="0000000001111111 data_40:8=data addr_32:8=addr 11011101100011001000000000000000" "asm"="global_atomic_sub_x2 {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SUB_X2.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e1" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) 0000000001111111 data_40:8=data addr_32:8=addr 1101110110001100100 offset_0:s13=offset }" "asm"="global_atomic_sub_x2 {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SUB_X2.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101100011001000000000000000 }" "asm"="global_atomic_sub_x2 {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SUB_X2.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110110001100100 offset_0:s13=offset }" "asm"="global_atomic_sub_x2 {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SMIN_X2.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e1" %data) "enc"="0000000001111111 data_40:8=data addr_32:8=addr 11011101100100001000000000000000" "asm"="global_atomic_smin_x2 {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SMIN_X2.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e1" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) 0000000001111111 data_40:8=data addr_32:8=addr 1101110110010000100 offset_0:s13=offset }" "asm"="global_atomic_smin_x2 {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SMIN_X2.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101100100001000000000000000 }" "asm"="global_atomic_smin_x2 {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SMIN_X2.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110110010000100 offset_0:s13=offset }" "asm"="global_atomic_smin_x2 {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_UMIN_X2.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e1" %data) "enc"="0000000001111111 data_40:8=data addr_32:8=addr 11011101100101001000000000000000" "asm"="global_atomic_umin_x2 {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_UMIN_X2.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e1" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) 0000000001111111 data_40:8=data addr_32:8=addr 1101110110010100100 offset_0:s13=offset }" "asm"="global_atomic_umin_x2 {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_UMIN_X2.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101100101001000000000000000 }" "asm"="global_atomic_umin_x2 {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_UMIN_X2.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110110010100100 offset_0:s13=offset }" "asm"="global_atomic_umin_x2 {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SMAX_X2.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e1" %data) "enc"="0000000001111111 data_40:8=data addr_32:8=addr 11011101100110001000000000000000" "asm"="global_atomic_smax_x2 {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SMAX_X2.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e1" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) 0000000001111111 data_40:8=data addr_32:8=addr 1101110110011000100 offset_0:s13=offset }" "asm"="global_atomic_smax_x2 {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SMAX_X2.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101100110001000000000000000 }" "asm"="global_atomic_smax_x2 {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_SMAX_X2.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110110011000100 offset_0:s13=offset }" "asm"="global_atomic_smax_x2 {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_UMAX_X2.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e1" %data) "enc"="0000000001111111 data_40:8=data addr_32:8=addr 11011101100111001000000000000000" "asm"="global_atomic_umax_x2 {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_UMAX_X2.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e1" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) 0000000001111111 data_40:8=data addr_32:8=addr 1101110110011100100 offset_0:s13=offset }" "asm"="global_atomic_umax_x2 {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_UMAX_X2.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101100111001000000000000000 }" "asm"="global_atomic_umax_x2 {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_UMAX_X2.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110110011100100 offset_0:s13=offset }" "asm"="global_atomic_umax_x2 {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_AND_X2.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e1" %data) "enc"="0000000001111111 data_40:8=data addr_32:8=addr 11011101101000001000000000000000" "asm"="global_atomic_and_x2 {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_AND_X2.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e1" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) 0000000001111111 data_40:8=data addr_32:8=addr 1101110110100000100 offset_0:s13=offset }" "asm"="global_atomic_and_x2 {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_AND_X2.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101101000001000000000000000 }" "asm"="global_atomic_and_x2 {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_AND_X2.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110110100000100 offset_0:s13=offset }" "asm"="global_atomic_and_x2 {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_OR_X2.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e1" %data) "enc"="0000000001111111 data_40:8=data addr_32:8=addr 11011101101001001000000000000000" "asm"="global_atomic_or_x2 {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_OR_X2.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e1" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) 0000000001111111 data_40:8=data addr_32:8=addr 1101110110100100100 offset_0:s13=offset }" "asm"="global_atomic_or_x2 {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_OR_X2.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101101001001000000000000000 }" "asm"="global_atomic_or_x2 {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_OR_X2.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110110100100100 offset_0:s13=offset }" "asm"="global_atomic_or_x2 {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_XOR_X2.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e1" %data) "enc"="0000000001111111 data_40:8=data addr_32:8=addr 11011101101010001000000000000000" "asm"="global_atomic_xor_x2 {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_XOR_X2.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e1" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) 0000000001111111 data_40:8=data addr_32:8=addr 1101110110101000100 offset_0:s13=offset }" "asm"="global_atomic_xor_x2 {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_XOR_X2.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101101010001000000000000000 }" "asm"="global_atomic_xor_x2 {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_XOR_X2.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110110101000100 offset_0:s13=offset }" "asm"="global_atomic_xor_x2 {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_INC_X2.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e1" %data) "enc"="0000000001111111 data_40:8=data addr_32:8=addr 11011101101011001000000000000000" "asm"="global_atomic_inc_x2 {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_INC_X2.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e1" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) 0000000001111111 data_40:8=data addr_32:8=addr 1101110110101100100 offset_0:s13=offset }" "asm"="global_atomic_inc_x2 {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_INC_X2.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101101011001000000000000000 }" "asm"="global_atomic_inc_x2 {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_INC_X2.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110110101100100 offset_0:s13=offset }" "asm"="global_atomic_inc_x2 {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_DEC_X2.FLAT_GLBL.off(i32 "enum"="e1" %addr, i32 "enum"="e1" %data) "enc"="0000000001111111 data_40:8=data addr_32:8=addr 11011101101100001000000000000000" "asm"="global_atomic_dec_x2 {addr}, {data}, off" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_DEC_X2.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i32 "enum"="e1" %data, i64 "imm" %offset) "enc"="{ if(offset!=0) 0000000001111111 data_40:8=data addr_32:8=addr 1101110110110000100 offset_0:s13=offset }" "asm"="global_atomic_dec_x2 {addr}, {data}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_DEC_X2.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011101101100001000000000000000 }" "asm"="global_atomic_dec_x2 {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_ATOMIC_DEC_X2.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if(saddr!=126) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110110110000100 offset_0:s13=offset }" "asm"="global_atomic_dec_x2 {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_DWORDX4.FLAT_GLBL.off(i32 "enum"="e1" %addr) "enc"="000000000111111100000000 addr_32:8=addr 11011101111101001000000000000000" "asm"="global_load_lds_dwordx4 {addr}, off" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_DWORDX4.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) 000000000111111100000000 addr_32:8=addr 1101110111110100100 offset_0:s13=offset }" "asm"="global_load_lds_dwordx4 {addr}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_DWORDX4.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr 00000000 addr_32:8=addr 11011101111101001000000000000000 }" "asm"="global_load_lds_dwordx4 {addr}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_DWORDX4.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110111110100100 offset_0:s13=offset }" "asm"="global_load_lds_dwordx4 {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_DWORDX3.FLAT_GLBL.off(i32 "enum"="e1" %addr) "enc"="000000000111111100000000 addr_32:8=addr 11011101111110001000000000000000" "asm"="global_load_lds_dwordx3 {addr}, off" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_DWORDX3.FLAT_GLBL.off.offset(i32 "enum"="e1" %addr, i64 "imm" %offset) "enc"="{ if(offset!=0) 000000000111111100000000 addr_32:8=addr 1101110111111000100 offset_0:s13=offset }" "asm"="global_load_lds_dwordx3 {addr}, off offset:{offset}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_DWORDX3.FLAT_GLBL.saddr(i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr) "enc"="{ if(saddr!=127) if((addr<256)|(addr>511)) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr 00000000 addr_32:8=addr 11011101111110001000000000000000 }" "asm"="global_load_lds_dwordx3 {addr}, {saddr}" "asmonly" {
  ret void
}
define void @GLOBAL_LOAD_LDS_DWORDX3.FLAT_GLBL.saddr.offset(i32 "enum"="e0" %addr, i32 "enum"="e4" %saddr, i64 "imm" %offset) "enc"="{ if(saddr!=127) if(offset!=0) if((addr<256)|(addr>511)) if((saddr<128)|(saddr>208)) if((saddr<235)|(saddr>248)) if((saddr<251)|(saddr>253)) 000000000 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110111111000100 offset_0:s13=offset }" "asm"="global_load_lds_dwordx3 {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_UBYTE.FLAT_SCRATCH(i32 "enum"="e0" %vdst, i32 "enum"="e5" %saddr) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 000000000000000011011100010000000100000000000000 }" "asm"="scratch_load_ubyte {vdst}, off, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_UBYTE.FLAT_SCRATCH.offset(i32 "enum"="e0" %vdst, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000000000001101110001000000010 offset_0:s13=offset }" "asm"="scratch_load_ubyte {vdst}, off, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_UBYTE.FLAT_SCRATCH.sve(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100010000000110000000000000 }" "asm"="scratch_load_ubyte {vdst}, {addr}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_UBYTE.FLAT_SCRATCH.sve.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110001000000011 offset_0:s13=offset }" "asm"="scratch_load_ubyte {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_SBYTE.FLAT_SCRATCH(i32 "enum"="e0" %vdst, i32 "enum"="e5" %saddr) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 000000000000000011011100010001000100000000000000 }" "asm"="scratch_load_sbyte {vdst}, off, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_SBYTE.FLAT_SCRATCH.offset(i32 "enum"="e0" %vdst, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000000000001101110001000100010 offset_0:s13=offset }" "asm"="scratch_load_sbyte {vdst}, off, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_SBYTE.FLAT_SCRATCH.sve(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100010001000110000000000000 }" "asm"="scratch_load_sbyte {vdst}, {addr}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_SBYTE.FLAT_SCRATCH.sve.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110001000100011 offset_0:s13=offset }" "asm"="scratch_load_sbyte {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_USHORT.FLAT_SCRATCH(i32 "enum"="e0" %vdst, i32 "enum"="e5" %saddr) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 000000000000000011011100010010000100000000000000 }" "asm"="scratch_load_ushort {vdst}, off, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_USHORT.FLAT_SCRATCH.offset(i32 "enum"="e0" %vdst, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000000000001101110001001000010 offset_0:s13=offset }" "asm"="scratch_load_ushort {vdst}, off, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_USHORT.FLAT_SCRATCH.sve(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100010010000110000000000000 }" "asm"="scratch_load_ushort {vdst}, {addr}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_USHORT.FLAT_SCRATCH.sve.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110001001000011 offset_0:s13=offset }" "asm"="scratch_load_ushort {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_SSHORT.FLAT_SCRATCH(i32 "enum"="e0" %vdst, i32 "enum"="e5" %saddr) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 000000000000000011011100010011000100000000000000 }" "asm"="scratch_load_sshort {vdst}, off, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_SSHORT.FLAT_SCRATCH.offset(i32 "enum"="e0" %vdst, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000000000001101110001001100010 offset_0:s13=offset }" "asm"="scratch_load_sshort {vdst}, off, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_SSHORT.FLAT_SCRATCH.sve(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100010011000110000000000000 }" "asm"="scratch_load_sshort {vdst}, {addr}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_SSHORT.FLAT_SCRATCH.sve.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110001001100011 offset_0:s13=offset }" "asm"="scratch_load_sshort {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_DWORD.FLAT_SCRATCH(i32 "enum"="e0" %vdst, i32 "enum"="e5" %saddr) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 000000000000000011011100010100000100000000000000 }" "asm"="scratch_load_dword {vdst}, off, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_DWORD.FLAT_SCRATCH.offset(i32 "enum"="e0" %vdst, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000000000001101110001010000010 offset_0:s13=offset }" "asm"="scratch_load_dword {vdst}, off, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_DWORD.FLAT_SCRATCH.sve(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100010100000110000000000000 }" "asm"="scratch_load_dword {vdst}, {addr}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_DWORD.FLAT_SCRATCH.sve.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110001010000011 offset_0:s13=offset }" "asm"="scratch_load_dword {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_DWORDX2.FLAT_SCRATCH.sve(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100010101000110000000000000 }" "asm"="scratch_load_dwordx2 {vdst}, {addr}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_DWORDX2.FLAT_SCRATCH.sve.offset(i32 "enum"="e1" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110001010100011 offset_0:s13=offset }" "asm"="scratch_load_dwordx2 {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_DWORDX3.FLAT_SCRATCH.sve(i32 "enum"="e3" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100010110000110000000000000 }" "asm"="scratch_load_dwordx3 {vdst}, {addr}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_DWORDX3.FLAT_SCRATCH.sve.offset(i32 "enum"="e3" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110001011000011 offset_0:s13=offset }" "asm"="scratch_load_dwordx3 {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_DWORDX4.FLAT_SCRATCH.sve(i32 "enum"="e2" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr) "enc"="{ if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100010111000110000000000000 }" "asm"="scratch_load_dwordx4 {vdst}, {addr}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_DWORDX4.FLAT_SCRATCH.sve.offset(i32 "enum"="e2" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110001011100011 offset_0:s13=offset }" "asm"="scratch_load_dwordx4 {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_BYTE.FLAT_SCRATCH(i32 "enum"="e0" %data, i32 "enum"="e5" %saddr) "enc"="{ if((data<256)|(data>511)) 000000000 saddr_48:7=saddr data_40:8=data 0000000011011100011000000100000000000000 }" "asm"="scratch_store_byte off, {data}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_BYTE.FLAT_SCRATCH.offset(i32 "enum"="e0" %data, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 000000000 saddr_48:7=saddr data_40:8=data 000000001101110001100000010 offset_0:s13=offset }" "asm"="scratch_store_byte off, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_BYTE.FLAT_SCRATCH.sve(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e5" %saddr) "enc"="{ if((addr<256)|(addr>511)) if((data<256)|(data>511)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011100011000000110000000000000 }" "asm"="scratch_store_byte {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_BYTE.FLAT_SCRATCH.sve.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110001100000011 offset_0:s13=offset }" "asm"="scratch_store_byte {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_BYTE_D16_HI.FLAT_SCRATCH(i32 "enum"="e0" %data, i32 "enum"="e5" %saddr) "enc"="{ if((data<256)|(data>511)) 000000000 saddr_48:7=saddr data_40:8=data 0000000011011100011001000100000000000000 }" "asm"="scratch_store_byte_d16_hi off, {data}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_BYTE_D16_HI.FLAT_SCRATCH.offset(i32 "enum"="e0" %data, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 000000000 saddr_48:7=saddr data_40:8=data 000000001101110001100100010 offset_0:s13=offset }" "asm"="scratch_store_byte_d16_hi off, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_BYTE_D16_HI.FLAT_SCRATCH.sve(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e5" %saddr) "enc"="{ if((addr<256)|(addr>511)) if((data<256)|(data>511)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011100011001000110000000000000 }" "asm"="scratch_store_byte_d16_hi {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_BYTE_D16_HI.FLAT_SCRATCH.sve.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110001100100011 offset_0:s13=offset }" "asm"="scratch_store_byte_d16_hi {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_SHORT.FLAT_SCRATCH(i32 "enum"="e0" %data, i32 "enum"="e5" %saddr) "enc"="{ if((data<256)|(data>511)) 000000000 saddr_48:7=saddr data_40:8=data 0000000011011100011010000100000000000000 }" "asm"="scratch_store_short off, {data}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_SHORT.FLAT_SCRATCH.offset(i32 "enum"="e0" %data, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 000000000 saddr_48:7=saddr data_40:8=data 000000001101110001101000010 offset_0:s13=offset }" "asm"="scratch_store_short off, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_SHORT.FLAT_SCRATCH.sve(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e5" %saddr) "enc"="{ if((addr<256)|(addr>511)) if((data<256)|(data>511)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011100011010000110000000000000 }" "asm"="scratch_store_short {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_SHORT.FLAT_SCRATCH.sve.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110001101000011 offset_0:s13=offset }" "asm"="scratch_store_short {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_SHORT_D16_HI.FLAT_SCRATCH(i32 "enum"="e0" %data, i32 "enum"="e5" %saddr) "enc"="{ if((data<256)|(data>511)) 000000000 saddr_48:7=saddr data_40:8=data 0000000011011100011011000100000000000000 }" "asm"="scratch_store_short_d16_hi off, {data}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_SHORT_D16_HI.FLAT_SCRATCH.offset(i32 "enum"="e0" %data, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 000000000 saddr_48:7=saddr data_40:8=data 000000001101110001101100010 offset_0:s13=offset }" "asm"="scratch_store_short_d16_hi off, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_SHORT_D16_HI.FLAT_SCRATCH.sve(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e5" %saddr) "enc"="{ if((addr<256)|(addr>511)) if((data<256)|(data>511)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011100011011000110000000000000 }" "asm"="scratch_store_short_d16_hi {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_SHORT_D16_HI.FLAT_SCRATCH.sve.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110001101100011 offset_0:s13=offset }" "asm"="scratch_store_short_d16_hi {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_DWORD.FLAT_SCRATCH(i32 "enum"="e0" %data, i32 "enum"="e5" %saddr) "enc"="{ if((data<256)|(data>511)) 000000000 saddr_48:7=saddr data_40:8=data 0000000011011100011100000100000000000000 }" "asm"="scratch_store_dword off, {data}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_DWORD.FLAT_SCRATCH.offset(i32 "enum"="e0" %data, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((data<256)|(data>511)) 000000000 saddr_48:7=saddr data_40:8=data 000000001101110001110000010 offset_0:s13=offset }" "asm"="scratch_store_dword off, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_DWORD.FLAT_SCRATCH.sve(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e5" %saddr) "enc"="{ if((addr<256)|(addr>511)) if((data<256)|(data>511)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011100011100000110000000000000 }" "asm"="scratch_store_dword {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_DWORD.FLAT_SCRATCH.sve.offset(i32 "enum"="e0" %addr, i32 "enum"="e0" %data, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) if((data<256)|(data>511)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110001110000011 offset_0:s13=offset }" "asm"="scratch_store_dword {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_DWORDX2.FLAT_SCRATCH(i32 "enum"="e1" %data, i32 "enum"="e5" %saddr) "enc"="000000000 saddr_48:7=saddr data_40:8=data 0000000011011100011101000100000000000000" "asm"="scratch_store_dwordx2 off, {data}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_DWORDX2.FLAT_SCRATCH.offset(i32 "enum"="e1" %data, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) 000000000 saddr_48:7=saddr data_40:8=data 000000001101110001110100010 offset_0:s13=offset }" "asm"="scratch_store_dwordx2 off, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_DWORDX2.FLAT_SCRATCH.sve(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e5" %saddr) "enc"="{ if((addr<256)|(addr>511)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011100011101000110000000000000 }" "asm"="scratch_store_dwordx2 {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_DWORDX2.FLAT_SCRATCH.sve.offset(i32 "enum"="e0" %addr, i32 "enum"="e1" %data, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110001110100011 offset_0:s13=offset }" "asm"="scratch_store_dwordx2 {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_DWORDX3.FLAT_SCRATCH(i32 "enum"="e3" %data, i32 "enum"="e5" %saddr) "enc"="000000000 saddr_48:7=saddr data_40:8=data 0000000011011100011110000100000000000000" "asm"="scratch_store_dwordx3 off, {data}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_DWORDX3.FLAT_SCRATCH.offset(i32 "enum"="e3" %data, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) 000000000 saddr_48:7=saddr data_40:8=data 000000001101110001111000010 offset_0:s13=offset }" "asm"="scratch_store_dwordx3 off, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_DWORDX3.FLAT_SCRATCH.sve(i32 "enum"="e0" %addr, i32 "enum"="e3" %data, i32 "enum"="e5" %saddr) "enc"="{ if((addr<256)|(addr>511)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011100011110000110000000000000 }" "asm"="scratch_store_dwordx3 {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_DWORDX3.FLAT_SCRATCH.sve.offset(i32 "enum"="e0" %addr, i32 "enum"="e3" %data, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110001111000011 offset_0:s13=offset }" "asm"="scratch_store_dwordx3 {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_DWORDX4.FLAT_SCRATCH(i32 "enum"="e2" %data, i32 "enum"="e5" %saddr) "enc"="000000000 saddr_48:7=saddr data_40:8=data 0000000011011100011111000100000000000000" "asm"="scratch_store_dwordx4 off, {data}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_DWORDX4.FLAT_SCRATCH.offset(i32 "enum"="e2" %data, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) 000000000 saddr_48:7=saddr data_40:8=data 000000001101110001111100010 offset_0:s13=offset }" "asm"="scratch_store_dwordx4 off, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_DWORDX4.FLAT_SCRATCH.sve(i32 "enum"="e0" %addr, i32 "enum"="e2" %data, i32 "enum"="e5" %saddr) "enc"="{ if((addr<256)|(addr>511)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 11011100011111000110000000000000 }" "asm"="scratch_store_dwordx4 {addr}, {data}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_STORE_DWORDX4.FLAT_SCRATCH.sve.offset(i32 "enum"="e0" %addr, i32 "enum"="e2" %data, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 000000000 saddr_48:7=saddr data_40:8=data addr_32:8=addr 1101110001111100011 offset_0:s13=offset }" "asm"="scratch_store_dwordx4 {addr}, {data}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_UBYTE_D16.FLAT_SCRATCH(i32 "enum"="e0" %vdst, i32 "enum"="e5" %saddr) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 000000000000000011011100100000000100000000000000 }" "asm"="scratch_load_ubyte_d16 {vdst}, off, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_UBYTE_D16.FLAT_SCRATCH.offset(i32 "enum"="e0" %vdst, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000000000001101110010000000010 offset_0:s13=offset }" "asm"="scratch_load_ubyte_d16 {vdst}, off, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_UBYTE_D16.FLAT_SCRATCH.sve(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100100000000110000000000000 }" "asm"="scratch_load_ubyte_d16 {vdst}, {addr}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_UBYTE_D16.FLAT_SCRATCH.sve.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110010000000011 offset_0:s13=offset }" "asm"="scratch_load_ubyte_d16 {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_UBYTE_D16_HI.FLAT_SCRATCH(i32 "enum"="e0" %vdst, i32 "enum"="e5" %saddr) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 000000000000000011011100100001000100000000000000 }" "asm"="scratch_load_ubyte_d16_hi {vdst}, off, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_UBYTE_D16_HI.FLAT_SCRATCH.offset(i32 "enum"="e0" %vdst, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000000000001101110010000100010 offset_0:s13=offset }" "asm"="scratch_load_ubyte_d16_hi {vdst}, off, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_UBYTE_D16_HI.FLAT_SCRATCH.sve(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100100001000110000000000000 }" "asm"="scratch_load_ubyte_d16_hi {vdst}, {addr}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_UBYTE_D16_HI.FLAT_SCRATCH.sve.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110010000100011 offset_0:s13=offset }" "asm"="scratch_load_ubyte_d16_hi {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_SBYTE_D16.FLAT_SCRATCH(i32 "enum"="e0" %vdst, i32 "enum"="e5" %saddr) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 000000000000000011011100100010000100000000000000 }" "asm"="scratch_load_sbyte_d16 {vdst}, off, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_SBYTE_D16.FLAT_SCRATCH.offset(i32 "enum"="e0" %vdst, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000000000001101110010001000010 offset_0:s13=offset }" "asm"="scratch_load_sbyte_d16 {vdst}, off, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_SBYTE_D16.FLAT_SCRATCH.sve(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100100010000110000000000000 }" "asm"="scratch_load_sbyte_d16 {vdst}, {addr}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_SBYTE_D16.FLAT_SCRATCH.sve.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110010001000011 offset_0:s13=offset }" "asm"="scratch_load_sbyte_d16 {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_SBYTE_D16_HI.FLAT_SCRATCH(i32 "enum"="e0" %vdst, i32 "enum"="e5" %saddr) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 000000000000000011011100100011000100000000000000 }" "asm"="scratch_load_sbyte_d16_hi {vdst}, off, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_SBYTE_D16_HI.FLAT_SCRATCH.offset(i32 "enum"="e0" %vdst, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000000000001101110010001100010 offset_0:s13=offset }" "asm"="scratch_load_sbyte_d16_hi {vdst}, off, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_SBYTE_D16_HI.FLAT_SCRATCH.sve(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100100011000110000000000000 }" "asm"="scratch_load_sbyte_d16_hi {vdst}, {addr}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_SBYTE_D16_HI.FLAT_SCRATCH.sve.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110010001100011 offset_0:s13=offset }" "asm"="scratch_load_sbyte_d16_hi {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_SHORT_D16.FLAT_SCRATCH(i32 "enum"="e0" %vdst, i32 "enum"="e5" %saddr) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 000000000000000011011100100100000100000000000000 }" "asm"="scratch_load_short_d16 {vdst}, off, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_SHORT_D16.FLAT_SCRATCH.offset(i32 "enum"="e0" %vdst, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000000000001101110010010000010 offset_0:s13=offset }" "asm"="scratch_load_short_d16 {vdst}, off, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_SHORT_D16.FLAT_SCRATCH.sve(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100100100000110000000000000 }" "asm"="scratch_load_short_d16 {vdst}, {addr}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_SHORT_D16.FLAT_SCRATCH.sve.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110010010000011 offset_0:s13=offset }" "asm"="scratch_load_short_d16 {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_SHORT_D16_HI.FLAT_SCRATCH(i32 "enum"="e0" %vdst, i32 "enum"="e5" %saddr) "enc"="{ if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 000000000000000011011100100101000100000000000000 }" "asm"="scratch_load_short_d16_hi {vdst}, off, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_SHORT_D16_HI.FLAT_SCRATCH.offset(i32 "enum"="e0" %vdst, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000000000001101110010010100010 offset_0:s13=offset }" "asm"="scratch_load_short_d16_hi {vdst}, off, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_SHORT_D16_HI.FLAT_SCRATCH.sve(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr) "enc"="{ if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100100101000110000000000000 }" "asm"="scratch_load_short_d16_hi {vdst}, {addr}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_SHORT_D16_HI.FLAT_SCRATCH.sve.offset(i32 "enum"="e0" %vdst, i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdst<256)|(vdst>511)) if((addr<256)|(addr>511)) vdst_56:8=vdst 0 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110010010100011 offset_0:s13=offset }" "asm"="scratch_load_short_d16_hi {vdst}, {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_LDS_UBYTE.FLAT_SCRATCH.sve(i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr) "enc"="{ if((addr<256)|(addr>511)) 000000000 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100100110000110000000000000 }" "asm"="scratch_load_lds_ubyte {addr}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_LDS_UBYTE.FLAT_SCRATCH.sve.offset(i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 000000000 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110010011000011 offset_0:s13=offset }" "asm"="scratch_load_lds_ubyte {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_LDS_SBYTE.FLAT_SCRATCH.sve(i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr) "enc"="{ if((addr<256)|(addr>511)) 000000000 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100100111000110000000000000 }" "asm"="scratch_load_lds_sbyte {addr}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_LDS_SBYTE.FLAT_SCRATCH.sve.offset(i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 000000000 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110010011100011 offset_0:s13=offset }" "asm"="scratch_load_lds_sbyte {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_LDS_USHORT.FLAT_SCRATCH.sve(i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr) "enc"="{ if((addr<256)|(addr>511)) 000000000 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100101000000110000000000000 }" "asm"="scratch_load_lds_ushort {addr}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_LDS_USHORT.FLAT_SCRATCH.sve.offset(i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 000000000 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110010100000011 offset_0:s13=offset }" "asm"="scratch_load_lds_ushort {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_LDS_SSHORT.FLAT_SCRATCH.sve(i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr) "enc"="{ if((addr<256)|(addr>511)) 000000000 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100101001000110000000000000 }" "asm"="scratch_load_lds_sshort {addr}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_LDS_SSHORT.FLAT_SCRATCH.sve.offset(i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 000000000 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110010100100011 offset_0:s13=offset }" "asm"="scratch_load_lds_sshort {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_LDS_DWORD.FLAT_SCRATCH.sve(i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr) "enc"="{ if((addr<256)|(addr>511)) 000000000 saddr_48:7=saddr 00000000 addr_32:8=addr 11011100101010000110000000000000 }" "asm"="scratch_load_lds_dword {addr}, {saddr}" "asmonly" {
  ret void
}
define void @SCRATCH_LOAD_LDS_DWORD.FLAT_SCRATCH.sve.offset(i32 "enum"="e0" %addr, i32 "enum"="e5" %saddr, i64 "imm" %offset) "enc"="{ if(offset!=0) if((addr<256)|(addr>511)) 000000000 saddr_48:7=saddr 00000000 addr_32:8=addr 1101110010101000011 offset_0:s13=offset }" "asm"="scratch_load_lds_dword {addr}, {saddr} offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_X.MTBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000000000000000000000000 }" "asm"="tbuffer_load_format_x {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID]" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_X.MTBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000000000000 offset_0:12=offset }" "asm"="tbuffer_load_format_x {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_X.MTBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000000001000000000000 }" "asm"="tbuffer_load_format_x {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_X.MTBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000000001 offset_0:12=offset }" "asm"="tbuffer_load_format_x {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_X.MTBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000000010000000000000 }" "asm"="tbuffer_load_format_x {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_X.MTBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000000010 offset_0:12=offset }" "asm"="tbuffer_load_format_x {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_X.MTBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000000011000000000000 }" "asm"="tbuffer_load_format_x {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_X.MTBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000000011 offset_0:12=offset }" "asm"="tbuffer_load_format_x {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_XY.MTBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000000001000000000000000 }" "asm"="tbuffer_load_format_xy {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID]" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_XY.MTBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000000001000 offset_0:12=offset }" "asm"="tbuffer_load_format_xy {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_XY.MTBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000001001000000000000 }" "asm"="tbuffer_load_format_xy {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_XY.MTBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000001001 offset_0:12=offset }" "asm"="tbuffer_load_format_xy {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_XY.MTBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000001010000000000000 }" "asm"="tbuffer_load_format_xy {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_XY.MTBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000001010 offset_0:12=offset }" "asm"="tbuffer_load_format_xy {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_XY.MTBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000001011000000000000 }" "asm"="tbuffer_load_format_xy {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_XY.MTBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000001011 offset_0:12=offset }" "asm"="tbuffer_load_format_xy {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_XYZ.MTBUF(i32 "enum"="e3" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000000010000000000000000 }" "asm"="tbuffer_load_format_xyz {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID]" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_XYZ.MTBUF.offset(i32 "enum"="e3" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000000010000 offset_0:12=offset }" "asm"="tbuffer_load_format_xyz {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_XYZ.MTBUF.offen(i32 "enum"="e3" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000010001000000000000 }" "asm"="tbuffer_load_format_xyz {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_XYZ.MTBUF.offen.offset(i32 "enum"="e3" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000010001 offset_0:12=offset }" "asm"="tbuffer_load_format_xyz {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_XYZ.MTBUF.idxen(i32 "enum"="e3" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000010010000000000000 }" "asm"="tbuffer_load_format_xyz {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_XYZ.MTBUF.idxen.offset(i32 "enum"="e3" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000010010 offset_0:12=offset }" "asm"="tbuffer_load_format_xyz {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_XYZ.MTBUF.idxen.offen(i32 "enum"="e3" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000010011000000000000 }" "asm"="tbuffer_load_format_xyz {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_XYZ.MTBUF.idxen.offen.offset(i32 "enum"="e3" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000010011 offset_0:12=offset }" "asm"="tbuffer_load_format_xyz {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_XYZW.MTBUF(i32 "enum"="e2" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000000011000000000000000 }" "asm"="tbuffer_load_format_xyzw {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID]" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_XYZW.MTBUF.offset(i32 "enum"="e2" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000000011000 offset_0:12=offset }" "asm"="tbuffer_load_format_xyzw {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_XYZW.MTBUF.offen(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000011001000000000000 }" "asm"="tbuffer_load_format_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_XYZW.MTBUF.offen.offset(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000011001 offset_0:12=offset }" "asm"="tbuffer_load_format_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_XYZW.MTBUF.idxen(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000011010000000000000 }" "asm"="tbuffer_load_format_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_XYZW.MTBUF.idxen.offset(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000011010 offset_0:12=offset }" "asm"="tbuffer_load_format_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_XYZW.MTBUF.idxen.offen(i32 "enum"="e2" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000011011000000000000 }" "asm"="tbuffer_load_format_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_XYZW.MTBUF.idxen.offen.offset(i32 "enum"="e2" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000011011 offset_0:12=offset }" "asm"="tbuffer_load_format_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_X.MTBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000000100000000000000000 }" "asm"="tbuffer_store_format_x {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID]" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_X.MTBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000000100000 offset_0:12=offset }" "asm"="tbuffer_store_format_x {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_X.MTBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000100001000000000000 }" "asm"="tbuffer_store_format_x {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_X.MTBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000100001 offset_0:12=offset }" "asm"="tbuffer_store_format_x {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_X.MTBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000100010000000000000 }" "asm"="tbuffer_store_format_x {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_X.MTBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000100010 offset_0:12=offset }" "asm"="tbuffer_store_format_x {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_X.MTBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000100011000000000000 }" "asm"="tbuffer_store_format_x {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_X.MTBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000100011 offset_0:12=offset }" "asm"="tbuffer_store_format_x {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_XY.MTBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000000101000000000000000 }" "asm"="tbuffer_store_format_xy {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID]" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_XY.MTBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000000101000 offset_0:12=offset }" "asm"="tbuffer_store_format_xy {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_XY.MTBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000101001000000000000 }" "asm"="tbuffer_store_format_xy {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_XY.MTBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000101001 offset_0:12=offset }" "asm"="tbuffer_store_format_xy {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_XY.MTBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000101010000000000000 }" "asm"="tbuffer_store_format_xy {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_XY.MTBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000101010 offset_0:12=offset }" "asm"="tbuffer_store_format_xy {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_XY.MTBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000101011000000000000 }" "asm"="tbuffer_store_format_xy {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_XY.MTBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000101011 offset_0:12=offset }" "asm"="tbuffer_store_format_xy {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_XYZ.MTBUF(i32 "enum"="e3" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000000110000000000000000 }" "asm"="tbuffer_store_format_xyz {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID]" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_XYZ.MTBUF.offset(i32 "enum"="e3" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000000110000 offset_0:12=offset }" "asm"="tbuffer_store_format_xyz {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_XYZ.MTBUF.offen(i32 "enum"="e3" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000110001000000000000 }" "asm"="tbuffer_store_format_xyz {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_XYZ.MTBUF.offen.offset(i32 "enum"="e3" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000110001 offset_0:12=offset }" "asm"="tbuffer_store_format_xyz {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_XYZ.MTBUF.idxen(i32 "enum"="e3" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000110010000000000000 }" "asm"="tbuffer_store_format_xyz {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_XYZ.MTBUF.idxen.offset(i32 "enum"="e3" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000110010 offset_0:12=offset }" "asm"="tbuffer_store_format_xyz {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_XYZ.MTBUF.idxen.offen(i32 "enum"="e3" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000110011000000000000 }" "asm"="tbuffer_store_format_xyz {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_XYZ.MTBUF.idxen.offen.offset(i32 "enum"="e3" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000110011 offset_0:12=offset }" "asm"="tbuffer_store_format_xyz {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_XYZW.MTBUF(i32 "enum"="e2" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000000111000000000000000 }" "asm"="tbuffer_store_format_xyzw {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID]" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_XYZW.MTBUF.offset(i32 "enum"="e2" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000000111000 offset_0:12=offset }" "asm"="tbuffer_store_format_xyzw {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_XYZW.MTBUF.offen(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000111001000000000000 }" "asm"="tbuffer_store_format_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_XYZW.MTBUF.offen.offset(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000111001 offset_0:12=offset }" "asm"="tbuffer_store_format_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_XYZW.MTBUF.idxen(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000111010000000000000 }" "asm"="tbuffer_store_format_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_XYZW.MTBUF.idxen.offset(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000111010 offset_0:12=offset }" "asm"="tbuffer_store_format_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_XYZW.MTBUF.idxen.offen(i32 "enum"="e2" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000111011000000000000 }" "asm"="tbuffer_store_format_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_XYZW.MTBUF.idxen.offen.offset(i32 "enum"="e2" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000000111011 offset_0:12=offset }" "asm"="tbuffer_store_format_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_X.MTBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000001000000000000000000 }" "asm"="tbuffer_load_format_d16_x {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID]" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_X.MTBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000001000000 offset_0:12=offset }" "asm"="tbuffer_load_format_d16_x {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_X.MTBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001000001000000000000 }" "asm"="tbuffer_load_format_d16_x {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_X.MTBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001000001 offset_0:12=offset }" "asm"="tbuffer_load_format_d16_x {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_X.MTBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001000010000000000000 }" "asm"="tbuffer_load_format_d16_x {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_X.MTBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001000010 offset_0:12=offset }" "asm"="tbuffer_load_format_d16_x {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_X.MTBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001000011000000000000 }" "asm"="tbuffer_load_format_d16_x {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_X.MTBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001000011 offset_0:12=offset }" "asm"="tbuffer_load_format_d16_x {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_XY.MTBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000001001000000000000000 }" "asm"="tbuffer_load_format_d16_xy {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID]" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_XY.MTBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000001001000 offset_0:12=offset }" "asm"="tbuffer_load_format_d16_xy {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_XY.MTBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001001001000000000000 }" "asm"="tbuffer_load_format_d16_xy {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_XY.MTBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001001001 offset_0:12=offset }" "asm"="tbuffer_load_format_d16_xy {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_XY.MTBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001001010000000000000 }" "asm"="tbuffer_load_format_d16_xy {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_XY.MTBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001001010 offset_0:12=offset }" "asm"="tbuffer_load_format_d16_xy {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_XY.MTBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001001011000000000000 }" "asm"="tbuffer_load_format_d16_xy {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_XY.MTBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001001011 offset_0:12=offset }" "asm"="tbuffer_load_format_d16_xy {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_XYZ.MTBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000001010000000000000000 }" "asm"="tbuffer_load_format_d16_xyz {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID]" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_XYZ.MTBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000001010000 offset_0:12=offset }" "asm"="tbuffer_load_format_d16_xyz {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_XYZ.MTBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001010001000000000000 }" "asm"="tbuffer_load_format_d16_xyz {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_XYZ.MTBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001010001 offset_0:12=offset }" "asm"="tbuffer_load_format_d16_xyz {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_XYZ.MTBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001010010000000000000 }" "asm"="tbuffer_load_format_d16_xyz {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_XYZ.MTBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001010010 offset_0:12=offset }" "asm"="tbuffer_load_format_d16_xyz {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_XYZ.MTBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001010011000000000000 }" "asm"="tbuffer_load_format_d16_xyz {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_XYZ.MTBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001010011 offset_0:12=offset }" "asm"="tbuffer_load_format_d16_xyz {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_XYZW.MTBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000001011000000000000000 }" "asm"="tbuffer_load_format_d16_xyzw {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID]" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_XYZW.MTBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000001011000 offset_0:12=offset }" "asm"="tbuffer_load_format_d16_xyzw {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_XYZW.MTBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001011001000000000000 }" "asm"="tbuffer_load_format_d16_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_XYZW.MTBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001011001 offset_0:12=offset }" "asm"="tbuffer_load_format_d16_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_XYZW.MTBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001011010000000000000 }" "asm"="tbuffer_load_format_d16_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_XYZW.MTBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001011010 offset_0:12=offset }" "asm"="tbuffer_load_format_d16_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_XYZW.MTBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001011011000000000000 }" "asm"="tbuffer_load_format_d16_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen" "asmonly" {
  ret void
}
define void @TBUFFER_LOAD_FORMAT_D16_XYZW.MTBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001011011 offset_0:12=offset }" "asm"="tbuffer_load_format_d16_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_X.MTBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000001100000000000000000 }" "asm"="tbuffer_store_format_d16_x {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID]" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_X.MTBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000001100000 offset_0:12=offset }" "asm"="tbuffer_store_format_d16_x {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_X.MTBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001100001000000000000 }" "asm"="tbuffer_store_format_d16_x {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_X.MTBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001100001 offset_0:12=offset }" "asm"="tbuffer_store_format_d16_x {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_X.MTBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001100010000000000000 }" "asm"="tbuffer_store_format_d16_x {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_X.MTBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001100010 offset_0:12=offset }" "asm"="tbuffer_store_format_d16_x {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_X.MTBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001100011000000000000 }" "asm"="tbuffer_store_format_d16_x {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_X.MTBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001100011 offset_0:12=offset }" "asm"="tbuffer_store_format_d16_x {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_XY.MTBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000001101000000000000000 }" "asm"="tbuffer_store_format_d16_xy {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID]" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_XY.MTBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000001101000 offset_0:12=offset }" "asm"="tbuffer_store_format_d16_xy {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_XY.MTBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001101001000000000000 }" "asm"="tbuffer_store_format_d16_xy {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_XY.MTBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001101001 offset_0:12=offset }" "asm"="tbuffer_store_format_d16_xy {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_XY.MTBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001101010000000000000 }" "asm"="tbuffer_store_format_d16_xy {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_XY.MTBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001101010 offset_0:12=offset }" "asm"="tbuffer_store_format_d16_xy {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_XY.MTBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001101011000000000000 }" "asm"="tbuffer_store_format_d16_xy {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_XY.MTBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001101011 offset_0:12=offset }" "asm"="tbuffer_store_format_d16_xy {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_XYZ.MTBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000001110000000000000000 }" "asm"="tbuffer_store_format_d16_xyz {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID]" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_XYZ.MTBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000001110000 offset_0:12=offset }" "asm"="tbuffer_store_format_d16_xyz {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_XYZ.MTBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001110001000000000000 }" "asm"="tbuffer_store_format_d16_xyz {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_XYZ.MTBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001110001 offset_0:12=offset }" "asm"="tbuffer_store_format_d16_xyz {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_XYZ.MTBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001110010000000000000 }" "asm"="tbuffer_store_format_d16_xyz {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_XYZ.MTBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001110010 offset_0:12=offset }" "asm"="tbuffer_store_format_d16_xyz {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_XYZ.MTBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001110011000000000000 }" "asm"="tbuffer_store_format_d16_xyz {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_XYZ.MTBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001110011 offset_0:12=offset }" "asm"="tbuffer_store_format_d16_xyz {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_XYZW.MTBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000001111000000000000000 }" "asm"="tbuffer_store_format_d16_xyzw {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID]" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_XYZW.MTBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011101000000001111000 offset_0:12=offset }" "asm"="tbuffer_store_format_d16_xyzw {vdata}, off, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_XYZW.MTBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001111001000000000000 }" "asm"="tbuffer_store_format_d16_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_XYZW.MTBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001111001 offset_0:12=offset }" "asm"="tbuffer_store_format_d16_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] offen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_XYZW.MTBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001111010000000000000 }" "asm"="tbuffer_store_format_d16_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_XYZW.MTBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001111010 offset_0:12=offset }" "asm"="tbuffer_store_format_d16_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offset:{offset}" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_XYZW.MTBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001111011000000000000 }" "asm"="tbuffer_store_format_d16_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen" "asmonly" {
  ret void
}
define void @TBUFFER_STORE_FORMAT_D16_XYZW.MTBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11101000000001111011 offset_0:12=offset }" "asm"="tbuffer_store_format_d16_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} format:[BUF_DATA_FORMAT_INVALID] idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_X.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000000000000000000000000000 }" "asm"="buffer_load_format_x {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_X.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000000000000000 offset_0:12=offset }" "asm"="buffer_load_format_x {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_X.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000000000001000000000000 }" "asm"="buffer_load_format_x {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_X.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000000000001 offset_0:12=offset }" "asm"="buffer_load_format_x {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_X.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000000000010000000000000 }" "asm"="buffer_load_format_x {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_X.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000000000010 offset_0:12=offset }" "asm"="buffer_load_format_x {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_X.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000000000011000000000000 }" "asm"="buffer_load_format_x {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_X.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000000000011 offset_0:12=offset }" "asm"="buffer_load_format_x {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_XY.MUBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000000001000000000000000000 }" "asm"="buffer_load_format_xy {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_XY.MUBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000000001000000 offset_0:12=offset }" "asm"="buffer_load_format_xy {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_XY.MUBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000001000001000000000000 }" "asm"="buffer_load_format_xy {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_XY.MUBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000001000001 offset_0:12=offset }" "asm"="buffer_load_format_xy {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_XY.MUBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000001000010000000000000 }" "asm"="buffer_load_format_xy {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_XY.MUBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000001000010 offset_0:12=offset }" "asm"="buffer_load_format_xy {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_XY.MUBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000001000011000000000000 }" "asm"="buffer_load_format_xy {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_XY.MUBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000001000011 offset_0:12=offset }" "asm"="buffer_load_format_xy {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_XYZ.MUBUF(i32 "enum"="e3" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000000010000000000000000000 }" "asm"="buffer_load_format_xyz {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_XYZ.MUBUF.offset(i32 "enum"="e3" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000000010000000 offset_0:12=offset }" "asm"="buffer_load_format_xyz {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_XYZ.MUBUF.offen(i32 "enum"="e3" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000010000001000000000000 }" "asm"="buffer_load_format_xyz {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_XYZ.MUBUF.offen.offset(i32 "enum"="e3" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000010000001 offset_0:12=offset }" "asm"="buffer_load_format_xyz {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_XYZ.MUBUF.idxen(i32 "enum"="e3" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000010000010000000000000 }" "asm"="buffer_load_format_xyz {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_XYZ.MUBUF.idxen.offset(i32 "enum"="e3" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000010000010 offset_0:12=offset }" "asm"="buffer_load_format_xyz {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_XYZ.MUBUF.idxen.offen(i32 "enum"="e3" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000010000011000000000000 }" "asm"="buffer_load_format_xyz {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_XYZ.MUBUF.idxen.offen.offset(i32 "enum"="e3" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000010000011 offset_0:12=offset }" "asm"="buffer_load_format_xyz {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_XYZW.MUBUF(i32 "enum"="e2" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000000011000000000000000000 }" "asm"="buffer_load_format_xyzw {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_XYZW.MUBUF.offset(i32 "enum"="e2" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000000011000000 offset_0:12=offset }" "asm"="buffer_load_format_xyzw {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_XYZW.MUBUF.offen(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000011000001000000000000 }" "asm"="buffer_load_format_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_XYZW.MUBUF.offen.offset(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000011000001 offset_0:12=offset }" "asm"="buffer_load_format_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_XYZW.MUBUF.idxen(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000011000010000000000000 }" "asm"="buffer_load_format_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_XYZW.MUBUF.idxen.offset(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000011000010 offset_0:12=offset }" "asm"="buffer_load_format_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_XYZW.MUBUF.idxen.offen(i32 "enum"="e2" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000011000011000000000000 }" "asm"="buffer_load_format_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_XYZW.MUBUF.idxen.offen.offset(i32 "enum"="e2" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000011000011 offset_0:12=offset }" "asm"="buffer_load_format_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_X.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000000100000000000000000000 }" "asm"="buffer_store_format_x {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_X.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000000100000000 offset_0:12=offset }" "asm"="buffer_store_format_x {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_X.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000100000001000000000000 }" "asm"="buffer_store_format_x {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_X.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000100000001 offset_0:12=offset }" "asm"="buffer_store_format_x {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_X.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000100000010000000000000 }" "asm"="buffer_store_format_x {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_X.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000100000010 offset_0:12=offset }" "asm"="buffer_store_format_x {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_X.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000100000011000000000000 }" "asm"="buffer_store_format_x {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_X.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000100000011 offset_0:12=offset }" "asm"="buffer_store_format_x {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_XY.MUBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000000101000000000000000000 }" "asm"="buffer_store_format_xy {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_XY.MUBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000000101000000 offset_0:12=offset }" "asm"="buffer_store_format_xy {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_XY.MUBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000101000001000000000000 }" "asm"="buffer_store_format_xy {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_XY.MUBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000101000001 offset_0:12=offset }" "asm"="buffer_store_format_xy {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_XY.MUBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000101000010000000000000 }" "asm"="buffer_store_format_xy {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_XY.MUBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000101000010 offset_0:12=offset }" "asm"="buffer_store_format_xy {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_XY.MUBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000101000011000000000000 }" "asm"="buffer_store_format_xy {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_XY.MUBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000101000011 offset_0:12=offset }" "asm"="buffer_store_format_xy {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_XYZ.MUBUF(i32 "enum"="e3" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000000110000000000000000000 }" "asm"="buffer_store_format_xyz {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_XYZ.MUBUF.offset(i32 "enum"="e3" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000000110000000 offset_0:12=offset }" "asm"="buffer_store_format_xyz {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_XYZ.MUBUF.offen(i32 "enum"="e3" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000110000001000000000000 }" "asm"="buffer_store_format_xyz {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_XYZ.MUBUF.offen.offset(i32 "enum"="e3" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000110000001 offset_0:12=offset }" "asm"="buffer_store_format_xyz {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_XYZ.MUBUF.idxen(i32 "enum"="e3" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000110000010000000000000 }" "asm"="buffer_store_format_xyz {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_XYZ.MUBUF.idxen.offset(i32 "enum"="e3" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000110000010 offset_0:12=offset }" "asm"="buffer_store_format_xyz {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_XYZ.MUBUF.idxen.offen(i32 "enum"="e3" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000110000011000000000000 }" "asm"="buffer_store_format_xyz {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_XYZ.MUBUF.idxen.offen.offset(i32 "enum"="e3" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000110000011 offset_0:12=offset }" "asm"="buffer_store_format_xyz {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_XYZW.MUBUF(i32 "enum"="e2" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000000111000000000000000000 }" "asm"="buffer_store_format_xyzw {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_XYZW.MUBUF.offset(i32 "enum"="e2" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000000111000000 offset_0:12=offset }" "asm"="buffer_store_format_xyzw {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_XYZW.MUBUF.offen(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000111000001000000000000 }" "asm"="buffer_store_format_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_XYZW.MUBUF.offen.offset(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000111000001 offset_0:12=offset }" "asm"="buffer_store_format_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_XYZW.MUBUF.idxen(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000111000010000000000000 }" "asm"="buffer_store_format_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_XYZW.MUBUF.idxen.offset(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000111000010 offset_0:12=offset }" "asm"="buffer_store_format_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_XYZW.MUBUF.idxen.offen(i32 "enum"="e2" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000111000011000000000000 }" "asm"="buffer_store_format_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_XYZW.MUBUF.idxen.offen.offset(i32 "enum"="e2" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000000111000011 offset_0:12=offset }" "asm"="buffer_store_format_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_X.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000001000000000000000000000 }" "asm"="buffer_load_format_d16_x {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_X.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000001000000000 offset_0:12=offset }" "asm"="buffer_load_format_d16_x {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_X.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001000000001000000000000 }" "asm"="buffer_load_format_d16_x {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_X.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001000000001 offset_0:12=offset }" "asm"="buffer_load_format_d16_x {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_X.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001000000010000000000000 }" "asm"="buffer_load_format_d16_x {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_X.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001000000010 offset_0:12=offset }" "asm"="buffer_load_format_d16_x {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_X.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001000000011000000000000 }" "asm"="buffer_load_format_d16_x {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_X.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001000000011 offset_0:12=offset }" "asm"="buffer_load_format_d16_x {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_XY.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000001001000000000000000000 }" "asm"="buffer_load_format_d16_xy {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_XY.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000001001000000 offset_0:12=offset }" "asm"="buffer_load_format_d16_xy {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_XY.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001001000001000000000000 }" "asm"="buffer_load_format_d16_xy {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_XY.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001001000001 offset_0:12=offset }" "asm"="buffer_load_format_d16_xy {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_XY.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001001000010000000000000 }" "asm"="buffer_load_format_d16_xy {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_XY.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001001000010 offset_0:12=offset }" "asm"="buffer_load_format_d16_xy {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_XY.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001001000011000000000000 }" "asm"="buffer_load_format_d16_xy {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_XY.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001001000011 offset_0:12=offset }" "asm"="buffer_load_format_d16_xy {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_XYZ.MUBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000001010000000000000000000 }" "asm"="buffer_load_format_d16_xyz {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_XYZ.MUBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000001010000000 offset_0:12=offset }" "asm"="buffer_load_format_d16_xyz {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_XYZ.MUBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001010000001000000000000 }" "asm"="buffer_load_format_d16_xyz {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_XYZ.MUBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001010000001 offset_0:12=offset }" "asm"="buffer_load_format_d16_xyz {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_XYZ.MUBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001010000010000000000000 }" "asm"="buffer_load_format_d16_xyz {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_XYZ.MUBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001010000010 offset_0:12=offset }" "asm"="buffer_load_format_d16_xyz {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_XYZ.MUBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001010000011000000000000 }" "asm"="buffer_load_format_d16_xyz {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_XYZ.MUBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001010000011 offset_0:12=offset }" "asm"="buffer_load_format_d16_xyz {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_XYZW.MUBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000001011000000000000000000 }" "asm"="buffer_load_format_d16_xyzw {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_XYZW.MUBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000001011000000 offset_0:12=offset }" "asm"="buffer_load_format_d16_xyzw {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_XYZW.MUBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001011000001000000000000 }" "asm"="buffer_load_format_d16_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_XYZW.MUBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001011000001 offset_0:12=offset }" "asm"="buffer_load_format_d16_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_XYZW.MUBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001011000010000000000000 }" "asm"="buffer_load_format_d16_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_XYZW.MUBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001011000010 offset_0:12=offset }" "asm"="buffer_load_format_d16_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_XYZW.MUBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001011000011000000000000 }" "asm"="buffer_load_format_d16_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_XYZW.MUBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001011000011 offset_0:12=offset }" "asm"="buffer_load_format_d16_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_X.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000001100000000000000000000 }" "asm"="buffer_store_format_d16_x {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_X.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000001100000000 offset_0:12=offset }" "asm"="buffer_store_format_d16_x {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_X.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001100000001000000000000 }" "asm"="buffer_store_format_d16_x {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_X.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001100000001 offset_0:12=offset }" "asm"="buffer_store_format_d16_x {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_X.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001100000010000000000000 }" "asm"="buffer_store_format_d16_x {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_X.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001100000010 offset_0:12=offset }" "asm"="buffer_store_format_d16_x {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_X.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001100000011000000000000 }" "asm"="buffer_store_format_d16_x {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_X.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001100000011 offset_0:12=offset }" "asm"="buffer_store_format_d16_x {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_XY.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000001101000000000000000000 }" "asm"="buffer_store_format_d16_xy {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_XY.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000001101000000 offset_0:12=offset }" "asm"="buffer_store_format_d16_xy {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_XY.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001101000001000000000000 }" "asm"="buffer_store_format_d16_xy {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_XY.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001101000001 offset_0:12=offset }" "asm"="buffer_store_format_d16_xy {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_XY.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001101000010000000000000 }" "asm"="buffer_store_format_d16_xy {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_XY.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001101000010 offset_0:12=offset }" "asm"="buffer_store_format_d16_xy {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_XY.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001101000011000000000000 }" "asm"="buffer_store_format_d16_xy {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_XY.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001101000011 offset_0:12=offset }" "asm"="buffer_store_format_d16_xy {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_XYZ.MUBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000001110000000000000000000 }" "asm"="buffer_store_format_d16_xyz {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_XYZ.MUBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000001110000000 offset_0:12=offset }" "asm"="buffer_store_format_d16_xyz {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_XYZ.MUBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001110000001000000000000 }" "asm"="buffer_store_format_d16_xyz {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_XYZ.MUBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001110000001 offset_0:12=offset }" "asm"="buffer_store_format_d16_xyz {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_XYZ.MUBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001110000010000000000000 }" "asm"="buffer_store_format_d16_xyz {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_XYZ.MUBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001110000010 offset_0:12=offset }" "asm"="buffer_store_format_d16_xyz {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_XYZ.MUBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001110000011000000000000 }" "asm"="buffer_store_format_d16_xyz {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_XYZ.MUBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001110000011 offset_0:12=offset }" "asm"="buffer_store_format_d16_xyz {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_XYZW.MUBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000001111000000000000000000 }" "asm"="buffer_store_format_d16_xyzw {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_XYZW.MUBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000001111000000 offset_0:12=offset }" "asm"="buffer_store_format_d16_xyzw {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_XYZW.MUBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001111000001000000000000 }" "asm"="buffer_store_format_d16_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_XYZW.MUBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001111000001 offset_0:12=offset }" "asm"="buffer_store_format_d16_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_XYZW.MUBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001111000010000000000000 }" "asm"="buffer_store_format_d16_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_XYZW.MUBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001111000010 offset_0:12=offset }" "asm"="buffer_store_format_d16_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_XYZW.MUBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001111000011000000000000 }" "asm"="buffer_store_format_d16_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_XYZW.MUBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000001111000011 offset_0:12=offset }" "asm"="buffer_store_format_d16_xyzw {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_UBYTE.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000010000000000000000000000 }" "asm"="buffer_load_ubyte {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_UBYTE.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000010000000000 offset_0:12=offset }" "asm"="buffer_load_ubyte {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_UBYTE.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010000000001000000000000 }" "asm"="buffer_load_ubyte {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_UBYTE.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010000000001 offset_0:12=offset }" "asm"="buffer_load_ubyte {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_UBYTE.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010000000010000000000000 }" "asm"="buffer_load_ubyte {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_UBYTE.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010000000010 offset_0:12=offset }" "asm"="buffer_load_ubyte {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_UBYTE.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010000000011000000000000 }" "asm"="buffer_load_ubyte {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_UBYTE.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010000000011 offset_0:12=offset }" "asm"="buffer_load_ubyte {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SBYTE.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000010001000000000000000000 }" "asm"="buffer_load_sbyte {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SBYTE.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000010001000000 offset_0:12=offset }" "asm"="buffer_load_sbyte {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SBYTE.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010001000001000000000000 }" "asm"="buffer_load_sbyte {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SBYTE.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010001000001 offset_0:12=offset }" "asm"="buffer_load_sbyte {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SBYTE.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010001000010000000000000 }" "asm"="buffer_load_sbyte {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SBYTE.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010001000010 offset_0:12=offset }" "asm"="buffer_load_sbyte {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SBYTE.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010001000011000000000000 }" "asm"="buffer_load_sbyte {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SBYTE.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010001000011 offset_0:12=offset }" "asm"="buffer_load_sbyte {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_USHORT.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000010010000000000000000000 }" "asm"="buffer_load_ushort {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_USHORT.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000010010000000 offset_0:12=offset }" "asm"="buffer_load_ushort {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_USHORT.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010010000001000000000000 }" "asm"="buffer_load_ushort {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_USHORT.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010010000001 offset_0:12=offset }" "asm"="buffer_load_ushort {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_USHORT.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010010000010000000000000 }" "asm"="buffer_load_ushort {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_USHORT.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010010000010 offset_0:12=offset }" "asm"="buffer_load_ushort {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_USHORT.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010010000011000000000000 }" "asm"="buffer_load_ushort {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_USHORT.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010010000011 offset_0:12=offset }" "asm"="buffer_load_ushort {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SSHORT.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000010011000000000000000000 }" "asm"="buffer_load_sshort {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SSHORT.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000010011000000 offset_0:12=offset }" "asm"="buffer_load_sshort {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SSHORT.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010011000001000000000000 }" "asm"="buffer_load_sshort {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SSHORT.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010011000001 offset_0:12=offset }" "asm"="buffer_load_sshort {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SSHORT.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010011000010000000000000 }" "asm"="buffer_load_sshort {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SSHORT.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010011000010 offset_0:12=offset }" "asm"="buffer_load_sshort {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SSHORT.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010011000011000000000000 }" "asm"="buffer_load_sshort {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SSHORT.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010011000011 offset_0:12=offset }" "asm"="buffer_load_sshort {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORD.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000010100000000000000000000 }" "asm"="buffer_load_dword {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORD.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000010100000000 offset_0:12=offset }" "asm"="buffer_load_dword {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORD.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010100000001000000000000 }" "asm"="buffer_load_dword {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORD.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010100000001 offset_0:12=offset }" "asm"="buffer_load_dword {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORD.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010100000010000000000000 }" "asm"="buffer_load_dword {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORD.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010100000010 offset_0:12=offset }" "asm"="buffer_load_dword {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORD.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010100000011000000000000 }" "asm"="buffer_load_dword {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORD.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010100000011 offset_0:12=offset }" "asm"="buffer_load_dword {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORDX2.MUBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000010101000000000000000000 }" "asm"="buffer_load_dwordx2 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORDX2.MUBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000010101000000 offset_0:12=offset }" "asm"="buffer_load_dwordx2 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORDX2.MUBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010101000001000000000000 }" "asm"="buffer_load_dwordx2 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORDX2.MUBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010101000001 offset_0:12=offset }" "asm"="buffer_load_dwordx2 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORDX2.MUBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010101000010000000000000 }" "asm"="buffer_load_dwordx2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORDX2.MUBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010101000010 offset_0:12=offset }" "asm"="buffer_load_dwordx2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORDX2.MUBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010101000011000000000000 }" "asm"="buffer_load_dwordx2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORDX2.MUBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010101000011 offset_0:12=offset }" "asm"="buffer_load_dwordx2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORDX3.MUBUF(i32 "enum"="e3" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000010110000000000000000000 }" "asm"="buffer_load_dwordx3 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORDX3.MUBUF.offset(i32 "enum"="e3" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000010110000000 offset_0:12=offset }" "asm"="buffer_load_dwordx3 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORDX3.MUBUF.offen(i32 "enum"="e3" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010110000001000000000000 }" "asm"="buffer_load_dwordx3 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORDX3.MUBUF.offen.offset(i32 "enum"="e3" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010110000001 offset_0:12=offset }" "asm"="buffer_load_dwordx3 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORDX3.MUBUF.idxen(i32 "enum"="e3" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010110000010000000000000 }" "asm"="buffer_load_dwordx3 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORDX3.MUBUF.idxen.offset(i32 "enum"="e3" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010110000010 offset_0:12=offset }" "asm"="buffer_load_dwordx3 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORDX3.MUBUF.idxen.offen(i32 "enum"="e3" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010110000011000000000000 }" "asm"="buffer_load_dwordx3 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORDX3.MUBUF.idxen.offen.offset(i32 "enum"="e3" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010110000011 offset_0:12=offset }" "asm"="buffer_load_dwordx3 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORDX4.MUBUF(i32 "enum"="e2" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000010111000000000000000000 }" "asm"="buffer_load_dwordx4 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORDX4.MUBUF.offset(i32 "enum"="e2" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000010111000000 offset_0:12=offset }" "asm"="buffer_load_dwordx4 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORDX4.MUBUF.offen(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010111000001000000000000 }" "asm"="buffer_load_dwordx4 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORDX4.MUBUF.offen.offset(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010111000001 offset_0:12=offset }" "asm"="buffer_load_dwordx4 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORDX4.MUBUF.idxen(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010111000010000000000000 }" "asm"="buffer_load_dwordx4 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORDX4.MUBUF.idxen.offset(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010111000010 offset_0:12=offset }" "asm"="buffer_load_dwordx4 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORDX4.MUBUF.idxen.offen(i32 "enum"="e2" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010111000011000000000000 }" "asm"="buffer_load_dwordx4 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_DWORDX4.MUBUF.idxen.offen.offset(i32 "enum"="e2" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000010111000011 offset_0:12=offset }" "asm"="buffer_load_dwordx4 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_BYTE.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000011000000000000000000000 }" "asm"="buffer_store_byte {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_BYTE.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000011000000000 offset_0:12=offset }" "asm"="buffer_store_byte {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_BYTE.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011000000001000000000000 }" "asm"="buffer_store_byte {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_BYTE.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011000000001 offset_0:12=offset }" "asm"="buffer_store_byte {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_BYTE.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011000000010000000000000 }" "asm"="buffer_store_byte {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_BYTE.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011000000010 offset_0:12=offset }" "asm"="buffer_store_byte {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_BYTE.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011000000011000000000000 }" "asm"="buffer_store_byte {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_BYTE.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011000000011 offset_0:12=offset }" "asm"="buffer_store_byte {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_BYTE_D16_HI.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000011001000000000000000000 }" "asm"="buffer_store_byte_d16_hi {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_BYTE_D16_HI.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000011001000000 offset_0:12=offset }" "asm"="buffer_store_byte_d16_hi {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_BYTE_D16_HI.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011001000001000000000000 }" "asm"="buffer_store_byte_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_BYTE_D16_HI.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011001000001 offset_0:12=offset }" "asm"="buffer_store_byte_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_BYTE_D16_HI.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011001000010000000000000 }" "asm"="buffer_store_byte_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_BYTE_D16_HI.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011001000010 offset_0:12=offset }" "asm"="buffer_store_byte_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_BYTE_D16_HI.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011001000011000000000000 }" "asm"="buffer_store_byte_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_BYTE_D16_HI.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011001000011 offset_0:12=offset }" "asm"="buffer_store_byte_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_SHORT.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000011010000000000000000000 }" "asm"="buffer_store_short {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_SHORT.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000011010000000 offset_0:12=offset }" "asm"="buffer_store_short {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_SHORT.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011010000001000000000000 }" "asm"="buffer_store_short {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_SHORT.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011010000001 offset_0:12=offset }" "asm"="buffer_store_short {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_SHORT.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011010000010000000000000 }" "asm"="buffer_store_short {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_SHORT.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011010000010 offset_0:12=offset }" "asm"="buffer_store_short {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_SHORT.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011010000011000000000000 }" "asm"="buffer_store_short {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_SHORT.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011010000011 offset_0:12=offset }" "asm"="buffer_store_short {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_SHORT_D16_HI.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000011011000000000000000000 }" "asm"="buffer_store_short_d16_hi {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_SHORT_D16_HI.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000011011000000 offset_0:12=offset }" "asm"="buffer_store_short_d16_hi {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_SHORT_D16_HI.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011011000001000000000000 }" "asm"="buffer_store_short_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_SHORT_D16_HI.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011011000001 offset_0:12=offset }" "asm"="buffer_store_short_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_SHORT_D16_HI.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011011000010000000000000 }" "asm"="buffer_store_short_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_SHORT_D16_HI.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011011000010 offset_0:12=offset }" "asm"="buffer_store_short_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_SHORT_D16_HI.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011011000011000000000000 }" "asm"="buffer_store_short_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_SHORT_D16_HI.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011011000011 offset_0:12=offset }" "asm"="buffer_store_short_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORD.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000011100000000000000000000 }" "asm"="buffer_store_dword {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORD.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000011100000000 offset_0:12=offset }" "asm"="buffer_store_dword {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORD.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011100000001000000000000 }" "asm"="buffer_store_dword {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORD.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011100000001 offset_0:12=offset }" "asm"="buffer_store_dword {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORD.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011100000010000000000000 }" "asm"="buffer_store_dword {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORD.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011100000010 offset_0:12=offset }" "asm"="buffer_store_dword {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORD.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011100000011000000000000 }" "asm"="buffer_store_dword {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORD.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011100000011 offset_0:12=offset }" "asm"="buffer_store_dword {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORDX2.MUBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000011101000000000000000000 }" "asm"="buffer_store_dwordx2 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORDX2.MUBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000011101000000 offset_0:12=offset }" "asm"="buffer_store_dwordx2 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORDX2.MUBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011101000001000000000000 }" "asm"="buffer_store_dwordx2 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORDX2.MUBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011101000001 offset_0:12=offset }" "asm"="buffer_store_dwordx2 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORDX2.MUBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011101000010000000000000 }" "asm"="buffer_store_dwordx2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORDX2.MUBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011101000010 offset_0:12=offset }" "asm"="buffer_store_dwordx2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORDX2.MUBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011101000011000000000000 }" "asm"="buffer_store_dwordx2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORDX2.MUBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011101000011 offset_0:12=offset }" "asm"="buffer_store_dwordx2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORDX3.MUBUF(i32 "enum"="e3" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000011110000000000000000000 }" "asm"="buffer_store_dwordx3 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORDX3.MUBUF.offset(i32 "enum"="e3" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000011110000000 offset_0:12=offset }" "asm"="buffer_store_dwordx3 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORDX3.MUBUF.offen(i32 "enum"="e3" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011110000001000000000000 }" "asm"="buffer_store_dwordx3 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORDX3.MUBUF.offen.offset(i32 "enum"="e3" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011110000001 offset_0:12=offset }" "asm"="buffer_store_dwordx3 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORDX3.MUBUF.idxen(i32 "enum"="e3" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011110000010000000000000 }" "asm"="buffer_store_dwordx3 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORDX3.MUBUF.idxen.offset(i32 "enum"="e3" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011110000010 offset_0:12=offset }" "asm"="buffer_store_dwordx3 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORDX3.MUBUF.idxen.offen(i32 "enum"="e3" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011110000011000000000000 }" "asm"="buffer_store_dwordx3 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORDX3.MUBUF.idxen.offen.offset(i32 "enum"="e3" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011110000011 offset_0:12=offset }" "asm"="buffer_store_dwordx3 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORDX4.MUBUF(i32 "enum"="e2" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000011111000000000000000000 }" "asm"="buffer_store_dwordx4 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORDX4.MUBUF.offset(i32 "enum"="e2" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000011111000000 offset_0:12=offset }" "asm"="buffer_store_dwordx4 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORDX4.MUBUF.offen(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011111000001000000000000 }" "asm"="buffer_store_dwordx4 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORDX4.MUBUF.offen.offset(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011111000001 offset_0:12=offset }" "asm"="buffer_store_dwordx4 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORDX4.MUBUF.idxen(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011111000010000000000000 }" "asm"="buffer_store_dwordx4 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORDX4.MUBUF.idxen.offset(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011111000010 offset_0:12=offset }" "asm"="buffer_store_dwordx4 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORDX4.MUBUF.idxen.offen(i32 "enum"="e2" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011111000011000000000000 }" "asm"="buffer_store_dwordx4 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_DWORDX4.MUBUF.idxen.offen.offset(i32 "enum"="e2" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000011111000011 offset_0:12=offset }" "asm"="buffer_store_dwordx4 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_UBYTE_D16.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000100000000000000000000000 }" "asm"="buffer_load_ubyte_d16 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_UBYTE_D16.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000100000000000 offset_0:12=offset }" "asm"="buffer_load_ubyte_d16 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_UBYTE_D16.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100000000001000000000000 }" "asm"="buffer_load_ubyte_d16 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_UBYTE_D16.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100000000001 offset_0:12=offset }" "asm"="buffer_load_ubyte_d16 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_UBYTE_D16.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100000000010000000000000 }" "asm"="buffer_load_ubyte_d16 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_UBYTE_D16.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100000000010 offset_0:12=offset }" "asm"="buffer_load_ubyte_d16 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_UBYTE_D16.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100000000011000000000000 }" "asm"="buffer_load_ubyte_d16 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_UBYTE_D16.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100000000011 offset_0:12=offset }" "asm"="buffer_load_ubyte_d16 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_UBYTE_D16_HI.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000100001000000000000000000 }" "asm"="buffer_load_ubyte_d16_hi {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_UBYTE_D16_HI.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000100001000000 offset_0:12=offset }" "asm"="buffer_load_ubyte_d16_hi {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_UBYTE_D16_HI.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100001000001000000000000 }" "asm"="buffer_load_ubyte_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_UBYTE_D16_HI.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100001000001 offset_0:12=offset }" "asm"="buffer_load_ubyte_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_UBYTE_D16_HI.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100001000010000000000000 }" "asm"="buffer_load_ubyte_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_UBYTE_D16_HI.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100001000010 offset_0:12=offset }" "asm"="buffer_load_ubyte_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_UBYTE_D16_HI.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100001000011000000000000 }" "asm"="buffer_load_ubyte_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_UBYTE_D16_HI.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100001000011 offset_0:12=offset }" "asm"="buffer_load_ubyte_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SBYTE_D16.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000100010000000000000000000 }" "asm"="buffer_load_sbyte_d16 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SBYTE_D16.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000100010000000 offset_0:12=offset }" "asm"="buffer_load_sbyte_d16 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SBYTE_D16.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100010000001000000000000 }" "asm"="buffer_load_sbyte_d16 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SBYTE_D16.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100010000001 offset_0:12=offset }" "asm"="buffer_load_sbyte_d16 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SBYTE_D16.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100010000010000000000000 }" "asm"="buffer_load_sbyte_d16 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SBYTE_D16.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100010000010 offset_0:12=offset }" "asm"="buffer_load_sbyte_d16 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SBYTE_D16.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100010000011000000000000 }" "asm"="buffer_load_sbyte_d16 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SBYTE_D16.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100010000011 offset_0:12=offset }" "asm"="buffer_load_sbyte_d16 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SBYTE_D16_HI.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000100011000000000000000000 }" "asm"="buffer_load_sbyte_d16_hi {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SBYTE_D16_HI.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000100011000000 offset_0:12=offset }" "asm"="buffer_load_sbyte_d16_hi {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SBYTE_D16_HI.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100011000001000000000000 }" "asm"="buffer_load_sbyte_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SBYTE_D16_HI.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100011000001 offset_0:12=offset }" "asm"="buffer_load_sbyte_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SBYTE_D16_HI.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100011000010000000000000 }" "asm"="buffer_load_sbyte_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SBYTE_D16_HI.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100011000010 offset_0:12=offset }" "asm"="buffer_load_sbyte_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SBYTE_D16_HI.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100011000011000000000000 }" "asm"="buffer_load_sbyte_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SBYTE_D16_HI.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100011000011 offset_0:12=offset }" "asm"="buffer_load_sbyte_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SHORT_D16.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000100100000000000000000000 }" "asm"="buffer_load_short_d16 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SHORT_D16.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000100100000000 offset_0:12=offset }" "asm"="buffer_load_short_d16 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SHORT_D16.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100100000001000000000000 }" "asm"="buffer_load_short_d16 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SHORT_D16.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100100000001 offset_0:12=offset }" "asm"="buffer_load_short_d16 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SHORT_D16.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100100000010000000000000 }" "asm"="buffer_load_short_d16 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SHORT_D16.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100100000010 offset_0:12=offset }" "asm"="buffer_load_short_d16 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SHORT_D16.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100100000011000000000000 }" "asm"="buffer_load_short_d16 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SHORT_D16.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100100000011 offset_0:12=offset }" "asm"="buffer_load_short_d16 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SHORT_D16_HI.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000100101000000000000000000 }" "asm"="buffer_load_short_d16_hi {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SHORT_D16_HI.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000100101000000 offset_0:12=offset }" "asm"="buffer_load_short_d16_hi {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SHORT_D16_HI.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100101000001000000000000 }" "asm"="buffer_load_short_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SHORT_D16_HI.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100101000001 offset_0:12=offset }" "asm"="buffer_load_short_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SHORT_D16_HI.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100101000010000000000000 }" "asm"="buffer_load_short_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SHORT_D16_HI.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100101000010 offset_0:12=offset }" "asm"="buffer_load_short_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SHORT_D16_HI.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100101000011000000000000 }" "asm"="buffer_load_short_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_SHORT_D16_HI.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100101000011 offset_0:12=offset }" "asm"="buffer_load_short_d16_hi {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_HI_X.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000100110000000000000000000 }" "asm"="buffer_load_format_d16_hi_x {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_HI_X.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000100110000000 offset_0:12=offset }" "asm"="buffer_load_format_d16_hi_x {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_HI_X.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100110000001000000000000 }" "asm"="buffer_load_format_d16_hi_x {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_HI_X.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100110000001 offset_0:12=offset }" "asm"="buffer_load_format_d16_hi_x {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_HI_X.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100110000010000000000000 }" "asm"="buffer_load_format_d16_hi_x {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_HI_X.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100110000010 offset_0:12=offset }" "asm"="buffer_load_format_d16_hi_x {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_HI_X.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100110000011000000000000 }" "asm"="buffer_load_format_d16_hi_x {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_LOAD_FORMAT_D16_HI_X.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100110000011 offset_0:12=offset }" "asm"="buffer_load_format_d16_hi_x {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_HI_X.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000100111000000000000000000 }" "asm"="buffer_store_format_d16_hi_x {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_HI_X.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100000100111000000 offset_0:12=offset }" "asm"="buffer_store_format_d16_hi_x {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_HI_X.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100111000001000000000000 }" "asm"="buffer_store_format_d16_hi_x {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_HI_X.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100111000001 offset_0:12=offset }" "asm"="buffer_store_format_d16_hi_x {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_HI_X.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100111000010000000000000 }" "asm"="buffer_store_format_d16_hi_x {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_HI_X.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100111000010 offset_0:12=offset }" "asm"="buffer_store_format_d16_hi_x {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_HI_X.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100111000011000000000000 }" "asm"="buffer_store_format_d16_hi_x {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_STORE_FORMAT_D16_HI_X.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100000100111000011 offset_0:12=offset }" "asm"="buffer_store_format_d16_hi_x {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_WBL2.MUBUF() "enc"="0000000000000000000000000000000011100000101000000000000000000000" "asm"="buffer_wbl2" "asmonly" {
  ret void
}
define void @BUFFER_INV.MUBUF() "enc"="0000000000000000000000000000000011100000101001000000000000000000" "asm"="buffer_inv" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SWAP.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001000000000000000000000000 }" "asm"="buffer_atomic_swap {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SWAP.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001000000000000 offset_0:12=offset }" "asm"="buffer_atomic_swap {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SWAP.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000000000001000000000000 }" "asm"="buffer_atomic_swap {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SWAP.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000000000001 offset_0:12=offset }" "asm"="buffer_atomic_swap {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SWAP.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000000000010000000000000 }" "asm"="buffer_atomic_swap {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SWAP.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000000000010 offset_0:12=offset }" "asm"="buffer_atomic_swap {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SWAP.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000000000011000000000000 }" "asm"="buffer_atomic_swap {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SWAP.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000000000011 offset_0:12=offset }" "asm"="buffer_atomic_swap {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_CMPSWAP.MUBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001000001000000000000000000 }" "asm"="buffer_atomic_cmpswap {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_CMPSWAP.MUBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001000001000000 offset_0:12=offset }" "asm"="buffer_atomic_cmpswap {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_CMPSWAP.MUBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000001000001000000000000 }" "asm"="buffer_atomic_cmpswap {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_CMPSWAP.MUBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000001000001 offset_0:12=offset }" "asm"="buffer_atomic_cmpswap {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_CMPSWAP.MUBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000001000010000000000000 }" "asm"="buffer_atomic_cmpswap {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_CMPSWAP.MUBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000001000010 offset_0:12=offset }" "asm"="buffer_atomic_cmpswap {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_CMPSWAP.MUBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000001000011000000000000 }" "asm"="buffer_atomic_cmpswap {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_CMPSWAP.MUBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000001000011 offset_0:12=offset }" "asm"="buffer_atomic_cmpswap {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001000010000000000000000000 }" "asm"="buffer_atomic_add {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001000010000000 offset_0:12=offset }" "asm"="buffer_atomic_add {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000010000001000000000000 }" "asm"="buffer_atomic_add {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000010000001 offset_0:12=offset }" "asm"="buffer_atomic_add {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000010000010000000000000 }" "asm"="buffer_atomic_add {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000010000010 offset_0:12=offset }" "asm"="buffer_atomic_add {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000010000011000000000000 }" "asm"="buffer_atomic_add {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000010000011 offset_0:12=offset }" "asm"="buffer_atomic_add {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SUB.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001000011000000000000000000 }" "asm"="buffer_atomic_sub {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SUB.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001000011000000 offset_0:12=offset }" "asm"="buffer_atomic_sub {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SUB.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000011000001000000000000 }" "asm"="buffer_atomic_sub {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SUB.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000011000001 offset_0:12=offset }" "asm"="buffer_atomic_sub {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SUB.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000011000010000000000000 }" "asm"="buffer_atomic_sub {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SUB.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000011000010 offset_0:12=offset }" "asm"="buffer_atomic_sub {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SUB.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000011000011000000000000 }" "asm"="buffer_atomic_sub {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SUB.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000011000011 offset_0:12=offset }" "asm"="buffer_atomic_sub {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMIN.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001000100000000000000000000 }" "asm"="buffer_atomic_smin {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMIN.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001000100000000 offset_0:12=offset }" "asm"="buffer_atomic_smin {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMIN.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000100000001000000000000 }" "asm"="buffer_atomic_smin {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMIN.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000100000001 offset_0:12=offset }" "asm"="buffer_atomic_smin {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMIN.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000100000010000000000000 }" "asm"="buffer_atomic_smin {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMIN.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000100000010 offset_0:12=offset }" "asm"="buffer_atomic_smin {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMIN.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000100000011000000000000 }" "asm"="buffer_atomic_smin {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMIN.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000100000011 offset_0:12=offset }" "asm"="buffer_atomic_smin {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMIN.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001000101000000000000000000 }" "asm"="buffer_atomic_umin {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMIN.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001000101000000 offset_0:12=offset }" "asm"="buffer_atomic_umin {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMIN.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000101000001000000000000 }" "asm"="buffer_atomic_umin {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMIN.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000101000001 offset_0:12=offset }" "asm"="buffer_atomic_umin {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMIN.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000101000010000000000000 }" "asm"="buffer_atomic_umin {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMIN.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000101000010 offset_0:12=offset }" "asm"="buffer_atomic_umin {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMIN.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000101000011000000000000 }" "asm"="buffer_atomic_umin {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMIN.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000101000011 offset_0:12=offset }" "asm"="buffer_atomic_umin {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMAX.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001000110000000000000000000 }" "asm"="buffer_atomic_smax {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMAX.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001000110000000 offset_0:12=offset }" "asm"="buffer_atomic_smax {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMAX.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000110000001000000000000 }" "asm"="buffer_atomic_smax {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMAX.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000110000001 offset_0:12=offset }" "asm"="buffer_atomic_smax {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMAX.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000110000010000000000000 }" "asm"="buffer_atomic_smax {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMAX.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000110000010 offset_0:12=offset }" "asm"="buffer_atomic_smax {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMAX.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000110000011000000000000 }" "asm"="buffer_atomic_smax {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMAX.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000110000011 offset_0:12=offset }" "asm"="buffer_atomic_smax {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMAX.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001000111000000000000000000 }" "asm"="buffer_atomic_umax {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMAX.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001000111000000 offset_0:12=offset }" "asm"="buffer_atomic_umax {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMAX.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000111000001000000000000 }" "asm"="buffer_atomic_umax {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMAX.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000111000001 offset_0:12=offset }" "asm"="buffer_atomic_umax {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMAX.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000111000010000000000000 }" "asm"="buffer_atomic_umax {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMAX.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000111000010 offset_0:12=offset }" "asm"="buffer_atomic_umax {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMAX.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000111000011000000000000 }" "asm"="buffer_atomic_umax {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMAX.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001000111000011 offset_0:12=offset }" "asm"="buffer_atomic_umax {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_AND.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001001000000000000000000000 }" "asm"="buffer_atomic_and {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_AND.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001001000000000 offset_0:12=offset }" "asm"="buffer_atomic_and {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_AND.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001000000001000000000000 }" "asm"="buffer_atomic_and {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_AND.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001000000001 offset_0:12=offset }" "asm"="buffer_atomic_and {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_AND.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001000000010000000000000 }" "asm"="buffer_atomic_and {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_AND.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001000000010 offset_0:12=offset }" "asm"="buffer_atomic_and {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_AND.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001000000011000000000000 }" "asm"="buffer_atomic_and {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_AND.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001000000011 offset_0:12=offset }" "asm"="buffer_atomic_and {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_OR.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001001001000000000000000000 }" "asm"="buffer_atomic_or {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_OR.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001001001000000 offset_0:12=offset }" "asm"="buffer_atomic_or {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_OR.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001001000001000000000000 }" "asm"="buffer_atomic_or {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_OR.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001001000001 offset_0:12=offset }" "asm"="buffer_atomic_or {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_OR.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001001000010000000000000 }" "asm"="buffer_atomic_or {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_OR.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001001000010 offset_0:12=offset }" "asm"="buffer_atomic_or {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_OR.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001001000011000000000000 }" "asm"="buffer_atomic_or {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_OR.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001001000011 offset_0:12=offset }" "asm"="buffer_atomic_or {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_XOR.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001001010000000000000000000 }" "asm"="buffer_atomic_xor {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_XOR.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001001010000000 offset_0:12=offset }" "asm"="buffer_atomic_xor {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_XOR.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001010000001000000000000 }" "asm"="buffer_atomic_xor {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_XOR.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001010000001 offset_0:12=offset }" "asm"="buffer_atomic_xor {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_XOR.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001010000010000000000000 }" "asm"="buffer_atomic_xor {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_XOR.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001010000010 offset_0:12=offset }" "asm"="buffer_atomic_xor {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_XOR.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001010000011000000000000 }" "asm"="buffer_atomic_xor {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_XOR.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001010000011 offset_0:12=offset }" "asm"="buffer_atomic_xor {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_INC.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001001011000000000000000000 }" "asm"="buffer_atomic_inc {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_INC.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001001011000000 offset_0:12=offset }" "asm"="buffer_atomic_inc {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_INC.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001011000001000000000000 }" "asm"="buffer_atomic_inc {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_INC.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001011000001 offset_0:12=offset }" "asm"="buffer_atomic_inc {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_INC.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001011000010000000000000 }" "asm"="buffer_atomic_inc {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_INC.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001011000010 offset_0:12=offset }" "asm"="buffer_atomic_inc {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_INC.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001011000011000000000000 }" "asm"="buffer_atomic_inc {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_INC.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001011000011 offset_0:12=offset }" "asm"="buffer_atomic_inc {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_DEC.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001001100000000000000000000 }" "asm"="buffer_atomic_dec {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_DEC.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001001100000000 offset_0:12=offset }" "asm"="buffer_atomic_dec {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_DEC.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001100000001000000000000 }" "asm"="buffer_atomic_dec {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_DEC.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001100000001 offset_0:12=offset }" "asm"="buffer_atomic_dec {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_DEC.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001100000010000000000000 }" "asm"="buffer_atomic_dec {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_DEC.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001100000010 offset_0:12=offset }" "asm"="buffer_atomic_dec {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_DEC.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001100000011000000000000 }" "asm"="buffer_atomic_dec {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_DEC.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001100000011 offset_0:12=offset }" "asm"="buffer_atomic_dec {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD_F32.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001001101000000000000000000 }" "asm"="buffer_atomic_add_f32 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD_F32.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001001101000000 offset_0:12=offset }" "asm"="buffer_atomic_add_f32 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD_F32.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001101000001000000000000 }" "asm"="buffer_atomic_add_f32 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD_F32.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001101000001 offset_0:12=offset }" "asm"="buffer_atomic_add_f32 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD_F32.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001101000010000000000000 }" "asm"="buffer_atomic_add_f32 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD_F32.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001101000010 offset_0:12=offset }" "asm"="buffer_atomic_add_f32 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD_F32.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001101000011000000000000 }" "asm"="buffer_atomic_add_f32 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD_F32.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001101000011 offset_0:12=offset }" "asm"="buffer_atomic_add_f32 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_PK_ADD_F16.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001001110000000000000000000 }" "asm"="buffer_atomic_pk_add_f16 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_PK_ADD_F16.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001001110000000 offset_0:12=offset }" "asm"="buffer_atomic_pk_add_f16 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_PK_ADD_F16.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001110000001000000000000 }" "asm"="buffer_atomic_pk_add_f16 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_PK_ADD_F16.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001110000001 offset_0:12=offset }" "asm"="buffer_atomic_pk_add_f16 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_PK_ADD_F16.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001110000010000000000000 }" "asm"="buffer_atomic_pk_add_f16 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_PK_ADD_F16.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001110000010 offset_0:12=offset }" "asm"="buffer_atomic_pk_add_f16 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_PK_ADD_F16.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001110000011000000000000 }" "asm"="buffer_atomic_pk_add_f16 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_PK_ADD_F16.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001110000011 offset_0:12=offset }" "asm"="buffer_atomic_pk_add_f16 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD_F64.MUBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001001111000000000000000000 }" "asm"="buffer_atomic_add_f64 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD_F64.MUBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001001111000000 offset_0:12=offset }" "asm"="buffer_atomic_add_f64 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD_F64.MUBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001111000001000000000000 }" "asm"="buffer_atomic_add_f64 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD_F64.MUBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001111000001 offset_0:12=offset }" "asm"="buffer_atomic_add_f64 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD_F64.MUBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001111000010000000000000 }" "asm"="buffer_atomic_add_f64 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD_F64.MUBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001111000010 offset_0:12=offset }" "asm"="buffer_atomic_add_f64 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD_F64.MUBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001111000011000000000000 }" "asm"="buffer_atomic_add_f64 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD_F64.MUBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001001111000011 offset_0:12=offset }" "asm"="buffer_atomic_add_f64 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_MIN_F64.MUBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001010000000000000000000000 }" "asm"="buffer_atomic_min_f64 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_MIN_F64.MUBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001010000000000 offset_0:12=offset }" "asm"="buffer_atomic_min_f64 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_MIN_F64.MUBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001010000000001000000000000 }" "asm"="buffer_atomic_min_f64 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_MIN_F64.MUBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001010000000001 offset_0:12=offset }" "asm"="buffer_atomic_min_f64 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_MIN_F64.MUBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001010000000010000000000000 }" "asm"="buffer_atomic_min_f64 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_MIN_F64.MUBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001010000000010 offset_0:12=offset }" "asm"="buffer_atomic_min_f64 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_MIN_F64.MUBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001010000000011000000000000 }" "asm"="buffer_atomic_min_f64 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_MIN_F64.MUBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001010000000011 offset_0:12=offset }" "asm"="buffer_atomic_min_f64 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_MAX_F64.MUBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001010001000000000000000000 }" "asm"="buffer_atomic_max_f64 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_MAX_F64.MUBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001010001000000 offset_0:12=offset }" "asm"="buffer_atomic_max_f64 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_MAX_F64.MUBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001010001000001000000000000 }" "asm"="buffer_atomic_max_f64 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_MAX_F64.MUBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001010001000001 offset_0:12=offset }" "asm"="buffer_atomic_max_f64 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_MAX_F64.MUBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001010001000010000000000000 }" "asm"="buffer_atomic_max_f64 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_MAX_F64.MUBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001010001000010 offset_0:12=offset }" "asm"="buffer_atomic_max_f64 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_MAX_F64.MUBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001010001000011000000000000 }" "asm"="buffer_atomic_max_f64 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_MAX_F64.MUBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001010001000011 offset_0:12=offset }" "asm"="buffer_atomic_max_f64 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_PK_ADD_BF16.MUBUF(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001010010000000000000000000 }" "asm"="buffer_atomic_pk_add_bf16 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_PK_ADD_BF16.MUBUF.offset(i32 "enum"="e0" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001010010000000 offset_0:12=offset }" "asm"="buffer_atomic_pk_add_bf16 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_PK_ADD_BF16.MUBUF.offen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001010010000001000000000000 }" "asm"="buffer_atomic_pk_add_bf16 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_PK_ADD_BF16.MUBUF.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001010010000001 offset_0:12=offset }" "asm"="buffer_atomic_pk_add_bf16 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_PK_ADD_BF16.MUBUF.idxen(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001010010000010000000000000 }" "asm"="buffer_atomic_pk_add_bf16 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_PK_ADD_BF16.MUBUF.idxen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001010010000010 offset_0:12=offset }" "asm"="buffer_atomic_pk_add_bf16 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_PK_ADD_BF16.MUBUF.idxen.offen(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001010010000011000000000000 }" "asm"="buffer_atomic_pk_add_bf16 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_PK_ADD_BF16.MUBUF.idxen.offen.offset(i32 "enum"="e0" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vdata<256)|(vdata>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001010010000011 offset_0:12=offset }" "asm"="buffer_atomic_pk_add_bf16 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SWAP_X2.MUBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001100000000000000000000000 }" "asm"="buffer_atomic_swap_x2 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SWAP_X2.MUBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001100000000000 offset_0:12=offset }" "asm"="buffer_atomic_swap_x2 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SWAP_X2.MUBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100000000001000000000000 }" "asm"="buffer_atomic_swap_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SWAP_X2.MUBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100000000001 offset_0:12=offset }" "asm"="buffer_atomic_swap_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SWAP_X2.MUBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100000000010000000000000 }" "asm"="buffer_atomic_swap_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SWAP_X2.MUBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100000000010 offset_0:12=offset }" "asm"="buffer_atomic_swap_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SWAP_X2.MUBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100000000011000000000000 }" "asm"="buffer_atomic_swap_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SWAP_X2.MUBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100000000011 offset_0:12=offset }" "asm"="buffer_atomic_swap_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_CMPSWAP_X2.MUBUF(i32 "enum"="e2" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001100001000000000000000000 }" "asm"="buffer_atomic_cmpswap_x2 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_CMPSWAP_X2.MUBUF.offset(i32 "enum"="e2" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001100001000000 offset_0:12=offset }" "asm"="buffer_atomic_cmpswap_x2 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_CMPSWAP_X2.MUBUF.offen(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100001000001000000000000 }" "asm"="buffer_atomic_cmpswap_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_CMPSWAP_X2.MUBUF.offen.offset(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100001000001 offset_0:12=offset }" "asm"="buffer_atomic_cmpswap_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_CMPSWAP_X2.MUBUF.idxen(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100001000010000000000000 }" "asm"="buffer_atomic_cmpswap_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_CMPSWAP_X2.MUBUF.idxen.offset(i32 "enum"="e2" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100001000010 offset_0:12=offset }" "asm"="buffer_atomic_cmpswap_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_CMPSWAP_X2.MUBUF.idxen.offen(i32 "enum"="e2" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100001000011000000000000 }" "asm"="buffer_atomic_cmpswap_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_CMPSWAP_X2.MUBUF.idxen.offen.offset(i32 "enum"="e2" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100001000011 offset_0:12=offset }" "asm"="buffer_atomic_cmpswap_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD_X2.MUBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001100010000000000000000000 }" "asm"="buffer_atomic_add_x2 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD_X2.MUBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001100010000000 offset_0:12=offset }" "asm"="buffer_atomic_add_x2 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD_X2.MUBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100010000001000000000000 }" "asm"="buffer_atomic_add_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD_X2.MUBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100010000001 offset_0:12=offset }" "asm"="buffer_atomic_add_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD_X2.MUBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100010000010000000000000 }" "asm"="buffer_atomic_add_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD_X2.MUBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100010000010 offset_0:12=offset }" "asm"="buffer_atomic_add_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD_X2.MUBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100010000011000000000000 }" "asm"="buffer_atomic_add_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_ADD_X2.MUBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100010000011 offset_0:12=offset }" "asm"="buffer_atomic_add_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SUB_X2.MUBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001100011000000000000000000 }" "asm"="buffer_atomic_sub_x2 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SUB_X2.MUBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001100011000000 offset_0:12=offset }" "asm"="buffer_atomic_sub_x2 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SUB_X2.MUBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100011000001000000000000 }" "asm"="buffer_atomic_sub_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SUB_X2.MUBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100011000001 offset_0:12=offset }" "asm"="buffer_atomic_sub_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SUB_X2.MUBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100011000010000000000000 }" "asm"="buffer_atomic_sub_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SUB_X2.MUBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100011000010 offset_0:12=offset }" "asm"="buffer_atomic_sub_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SUB_X2.MUBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100011000011000000000000 }" "asm"="buffer_atomic_sub_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SUB_X2.MUBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100011000011 offset_0:12=offset }" "asm"="buffer_atomic_sub_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMIN_X2.MUBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001100100000000000000000000 }" "asm"="buffer_atomic_smin_x2 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMIN_X2.MUBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001100100000000 offset_0:12=offset }" "asm"="buffer_atomic_smin_x2 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMIN_X2.MUBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100100000001000000000000 }" "asm"="buffer_atomic_smin_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMIN_X2.MUBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100100000001 offset_0:12=offset }" "asm"="buffer_atomic_smin_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMIN_X2.MUBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100100000010000000000000 }" "asm"="buffer_atomic_smin_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMIN_X2.MUBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100100000010 offset_0:12=offset }" "asm"="buffer_atomic_smin_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMIN_X2.MUBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100100000011000000000000 }" "asm"="buffer_atomic_smin_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMIN_X2.MUBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100100000011 offset_0:12=offset }" "asm"="buffer_atomic_smin_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMIN_X2.MUBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001100101000000000000000000 }" "asm"="buffer_atomic_umin_x2 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMIN_X2.MUBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001100101000000 offset_0:12=offset }" "asm"="buffer_atomic_umin_x2 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMIN_X2.MUBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100101000001000000000000 }" "asm"="buffer_atomic_umin_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMIN_X2.MUBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100101000001 offset_0:12=offset }" "asm"="buffer_atomic_umin_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMIN_X2.MUBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100101000010000000000000 }" "asm"="buffer_atomic_umin_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMIN_X2.MUBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100101000010 offset_0:12=offset }" "asm"="buffer_atomic_umin_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMIN_X2.MUBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100101000011000000000000 }" "asm"="buffer_atomic_umin_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMIN_X2.MUBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100101000011 offset_0:12=offset }" "asm"="buffer_atomic_umin_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMAX_X2.MUBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001100110000000000000000000 }" "asm"="buffer_atomic_smax_x2 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMAX_X2.MUBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001100110000000 offset_0:12=offset }" "asm"="buffer_atomic_smax_x2 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMAX_X2.MUBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100110000001000000000000 }" "asm"="buffer_atomic_smax_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMAX_X2.MUBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100110000001 offset_0:12=offset }" "asm"="buffer_atomic_smax_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMAX_X2.MUBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100110000010000000000000 }" "asm"="buffer_atomic_smax_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMAX_X2.MUBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100110000010 offset_0:12=offset }" "asm"="buffer_atomic_smax_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMAX_X2.MUBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100110000011000000000000 }" "asm"="buffer_atomic_smax_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_SMAX_X2.MUBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100110000011 offset_0:12=offset }" "asm"="buffer_atomic_smax_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMAX_X2.MUBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001100111000000000000000000 }" "asm"="buffer_atomic_umax_x2 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMAX_X2.MUBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001100111000000 offset_0:12=offset }" "asm"="buffer_atomic_umax_x2 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMAX_X2.MUBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100111000001000000000000 }" "asm"="buffer_atomic_umax_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMAX_X2.MUBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100111000001 offset_0:12=offset }" "asm"="buffer_atomic_umax_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMAX_X2.MUBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100111000010000000000000 }" "asm"="buffer_atomic_umax_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMAX_X2.MUBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100111000010 offset_0:12=offset }" "asm"="buffer_atomic_umax_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMAX_X2.MUBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100111000011000000000000 }" "asm"="buffer_atomic_umax_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_UMAX_X2.MUBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001100111000011 offset_0:12=offset }" "asm"="buffer_atomic_umax_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_AND_X2.MUBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001101000000000000000000000 }" "asm"="buffer_atomic_and_x2 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_AND_X2.MUBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001101000000000 offset_0:12=offset }" "asm"="buffer_atomic_and_x2 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_AND_X2.MUBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101000000001000000000000 }" "asm"="buffer_atomic_and_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_AND_X2.MUBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101000000001 offset_0:12=offset }" "asm"="buffer_atomic_and_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_AND_X2.MUBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101000000010000000000000 }" "asm"="buffer_atomic_and_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_AND_X2.MUBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101000000010 offset_0:12=offset }" "asm"="buffer_atomic_and_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_AND_X2.MUBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101000000011000000000000 }" "asm"="buffer_atomic_and_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_AND_X2.MUBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101000000011 offset_0:12=offset }" "asm"="buffer_atomic_and_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_OR_X2.MUBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001101001000000000000000000 }" "asm"="buffer_atomic_or_x2 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_OR_X2.MUBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001101001000000 offset_0:12=offset }" "asm"="buffer_atomic_or_x2 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_OR_X2.MUBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101001000001000000000000 }" "asm"="buffer_atomic_or_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_OR_X2.MUBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101001000001 offset_0:12=offset }" "asm"="buffer_atomic_or_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_OR_X2.MUBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101001000010000000000000 }" "asm"="buffer_atomic_or_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_OR_X2.MUBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101001000010 offset_0:12=offset }" "asm"="buffer_atomic_or_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_OR_X2.MUBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101001000011000000000000 }" "asm"="buffer_atomic_or_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_OR_X2.MUBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101001000011 offset_0:12=offset }" "asm"="buffer_atomic_or_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_XOR_X2.MUBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001101010000000000000000000 }" "asm"="buffer_atomic_xor_x2 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_XOR_X2.MUBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001101010000000 offset_0:12=offset }" "asm"="buffer_atomic_xor_x2 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_XOR_X2.MUBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101010000001000000000000 }" "asm"="buffer_atomic_xor_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_XOR_X2.MUBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101010000001 offset_0:12=offset }" "asm"="buffer_atomic_xor_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_XOR_X2.MUBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101010000010000000000000 }" "asm"="buffer_atomic_xor_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_XOR_X2.MUBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101010000010 offset_0:12=offset }" "asm"="buffer_atomic_xor_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_XOR_X2.MUBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101010000011000000000000 }" "asm"="buffer_atomic_xor_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_XOR_X2.MUBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101010000011 offset_0:12=offset }" "asm"="buffer_atomic_xor_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_INC_X2.MUBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001101011000000000000000000 }" "asm"="buffer_atomic_inc_x2 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_INC_X2.MUBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001101011000000 offset_0:12=offset }" "asm"="buffer_atomic_inc_x2 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_INC_X2.MUBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101011000001000000000000 }" "asm"="buffer_atomic_inc_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_INC_X2.MUBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101011000001 offset_0:12=offset }" "asm"="buffer_atomic_inc_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_INC_X2.MUBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101011000010000000000000 }" "asm"="buffer_atomic_inc_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_INC_X2.MUBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101011000010 offset_0:12=offset }" "asm"="buffer_atomic_inc_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_INC_X2.MUBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101011000011000000000000 }" "asm"="buffer_atomic_inc_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_INC_X2.MUBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101011000011 offset_0:12=offset }" "asm"="buffer_atomic_inc_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_DEC_X2.MUBUF(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001101100000000000000000000 }" "asm"="buffer_atomic_dec_x2 {vdata}, off, {srsrc}, {soffset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_DEC_X2.MUBUF.offset(i32 "enum"="e1" %vdata, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata 0000000011100001101100000000 offset_0:12=offset }" "asm"="buffer_atomic_dec_x2 {vdata}, off, {srsrc}, {soffset} offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_DEC_X2.MUBUF.offen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101100000001000000000000 }" "asm"="buffer_atomic_dec_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_DEC_X2.MUBUF.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101100000001 offset_0:12=offset }" "asm"="buffer_atomic_dec_x2 {vdata}, {vaddr}, {srsrc}, {soffset} offen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_DEC_X2.MUBUF.idxen(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101100000010000000000000 }" "asm"="buffer_atomic_dec_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_DEC_X2.MUBUF.idxen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e0" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((vaddr<256)|(vaddr>511)) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101100000010 offset_0:12=offset }" "asm"="buffer_atomic_dec_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offset:{offset}" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_DEC_X2.MUBUF.idxen.offen(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset) "enc"="{ if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101100000011000000000000 }" "asm"="buffer_atomic_dec_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen" "asmonly" {
  ret void
}
define void @BUFFER_ATOMIC_DEC_X2.MUBUF.idxen.offen.offset(i32 "enum"="e1" %vdata, i32 "enum"="e1" %vaddr, i32 "enum"="e6" %srsrc, i32 "enum"="e7" %soffset, i64 "imm" %offset) "enc"="{ if(offset!=0) if((soffset<256)|(soffset>511)) if((soffset<2048)|(soffset>2172)) if((soffset<2174)|(soffset>2256)) if((soffset<2283)|(soffset>2296)) if((soffset<2299)|(soffset>2301)) if((soffset<2304)|(soffset>2559)) soffset_56:8=soffset 000 srsrc_48:5=srsrc vdata_40:8=vdata vaddr_32:8=vaddr 11100001101100000011 offset_0:12=offset }" "asm"="buffer_atomic_dec_x2 {vdata}, {vaddr}, {srsrc}, {soffset} idxen offen offset:{offset}" "asmonly" {
  ret void
}
define { i32 } @GLOBAL_LOAD_UBYTE.sem(i64 %ADDR_u64) {
  %t1 = inttoptr i64 %ADDR_u64 to ptr 
  %t2 = load i8, ptr %t1 
  %t3 = zext i8 %t2 to i32 
  %t4 = or i32 0, %t3 
  %t5 = zext i24 0 to i32 
  %t6 = shl i32 %t5, 8 
  %t7 = or i32 %t4, %t6 
  %t8 = insertvalue { i32 } undef, i32 %t7, 0 
  ret { i32 } %t8
}

define { i32 } @GLOBAL_LOAD_SBYTE.sem(i64 %ADDR_u64) {
  %t1 = inttoptr i64 %ADDR_u64 to ptr 
  %t2 = load i8, ptr %t1 
  %t3 = sext i8 %t2 to i64 
  %t4 = trunc i64 %t3 to i32 
  %t5 = insertvalue { i32 } undef, i32 %t4, 0 
  ret { i32 } %t5
}

define { i32 } @GLOBAL_LOAD_USHORT.sem(i64 %ADDR_u64) {
  %t1 = inttoptr i64 %ADDR_u64 to ptr 
  %t2 = load i16, ptr %t1 
  %t3 = zext i16 %t2 to i32 
  %t4 = or i32 0, %t3 
  %t5 = zext i16 0 to i32 
  %t6 = shl i32 %t5, 16 
  %t7 = or i32 %t4, %t6 
  %t8 = insertvalue { i32 } undef, i32 %t7, 0 
  ret { i32 } %t8
}

define { i32 } @GLOBAL_LOAD_SSHORT.sem(i64 %ADDR_u64) {
  %t1 = inttoptr i64 %ADDR_u64 to ptr 
  %t2 = load i16, ptr %t1 
  %t3 = sext i16 %t2 to i64 
  %t4 = trunc i64 %t3 to i32 
  %t5 = insertvalue { i32 } undef, i32 %t4, 0 
  ret { i32 } %t5
}

define { i32 } @GLOBAL_LOAD_DWORD.sem(i64 %ADDR_u64) {
  %t1 = inttoptr i64 %ADDR_u64 to ptr 
  %t2 = load i32, ptr %t1 
  %t3 = and i32 0, 0 
  %t4 = or i32 %t3, %t2 
  %t5 = insertvalue { i32 } undef, i32 %t4, 0 
  ret { i32 } %t5
}

define { i64 } @GLOBAL_LOAD_DWORDX2.sem(i64 %ADDR_u64) {
  %t1 = inttoptr i64 %ADDR_u64 to ptr 
  %t2 = load i32, ptr %t1 
  %t3 = zext i32 %t2 to i64 
  %t4 = and i64 0, 18446744069414584320 
  %t5 = or i64 %t4, %t3 
  %t6 = zext i32 4 to i64 
  %t7 = add i64 %ADDR_u64, %t6 
  %t8 = inttoptr i64 %t7 to ptr 
  %t9 = load i32, ptr %t8 
  %t10 = zext i32 %t9 to i64 
  %t11 = and i64 %t5, 4294967295 
  %t12 = shl i64 %t10, 32 
  %t13 = or i64 %t11, %t12 
  %t14 = insertvalue { i64 } undef, i64 %t13, 0 
  ret { i64 } %t14
}

define { i96 } @GLOBAL_LOAD_DWORDX3.sem(i64 %ADDR_u64) {
  %t1 = inttoptr i64 %ADDR_u64 to ptr 
  %t2 = load i32, ptr %t1 
  %t3 = zext i32 %t2 to i96 
  %t4 = and i96 0, 79228162514264337589248983040 
  %t5 = or i96 %t4, %t3 
  %t6 = zext i32 4 to i64 
  %t7 = add i64 %ADDR_u64, %t6 
  %t8 = inttoptr i64 %t7 to ptr 
  %t9 = load i32, ptr %t8 
  %t10 = zext i32 %t9 to i96 
  %t11 = and i96 %t5, 79228162495817593524129366015 
  %t12 = shl i96 %t10, 32 
  %t13 = or i96 %t11, %t12 
  %t14 = zext i32 8 to i64 
  %t15 = add i64 %ADDR_u64, %t14 
  %t16 = inttoptr i64 %t15 to ptr 
  %t17 = load i32, ptr %t16 
  %t18 = zext i32 %t17 to i96 
  %t19 = and i96 %t13, 18446744073709551615 
  %t20 = shl i96 %t18, 64 
  %t21 = or i96 %t19, %t20 
  %t22 = insertvalue { i96 } undef, i96 %t21, 0 
  ret { i96 } %t22
}

define { i128 } @GLOBAL_LOAD_DWORDX4.sem(i64 %ADDR_u64) {
  %t1 = inttoptr i64 %ADDR_u64 to ptr 
  %t2 = load i32, ptr %t1 
  %t3 = zext i32 %t2 to i128 
  %t4 = and i128 0, 340282366920938463463374607427473244160 
  %t5 = or i128 %t4, %t3 
  %t6 = zext i32 4 to i64 
  %t7 = add i64 %ADDR_u64, %t6 
  %t8 = inttoptr i64 %t7 to ptr 
  %t9 = load i32, ptr %t8 
  %t10 = zext i32 %t9 to i128 
  %t11 = and i128 %t5, 340282366920938463444927863362353627135 
  %t12 = shl i128 %t10, 32 
  %t13 = or i128 %t11, %t12 
  %t14 = zext i32 8 to i64 
  %t15 = add i64 %ADDR_u64, %t14 
  %t16 = inttoptr i64 %t15 to ptr 
  %t17 = load i32, ptr %t16 
  %t18 = zext i32 %t17 to i128 
  %t19 = and i128 %t13, 340282366841710300967557013911933812735 
  %t20 = shl i128 %t18, 64 
  %t21 = or i128 %t19, %t20 
  %t22 = zext i32 12 to i64 
  %t23 = add i64 %ADDR_u64, %t22 
  %t24 = inttoptr i64 %t23 to ptr 
  %t25 = load i32, ptr %t24 
  %t26 = zext i32 %t25 to i128 
  %t27 = and i128 %t21, 79228162514264337593543950335 
  %t28 = shl i128 %t26, 96 
  %t29 = or i128 %t27, %t28 
  %t30 = insertvalue { i128 } undef, i128 %t29, 0 
  ret { i128 } %t30
}

define void @GLOBAL_STORE_BYTE.sem(i64 %ADDR_u64, i32 %VDATA_u32) {
  %t1 = trunc i32 %VDATA_u32 to i8 
  %t2 = inttoptr i64 %ADDR_u64 to ptr 
  store i8 %t1, ptr %t2
  ret void
}

define void @GLOBAL_STORE_BYTE_D16_HI.sem(i64 %ADDR_u64, i32 %VDATA_u32) {
  %t1 = trunc i32 %VDATA_u32 to i24 
  %t2 = lshr i24 %t1, 16 
  %t3 = trunc i24 %t2 to i8 
  %t4 = inttoptr i64 %ADDR_u64 to ptr 
  store i8 %t3, ptr %t4
  ret void
}

define void @GLOBAL_STORE_SHORT.sem(i64 %ADDR_u64, i32 %VDATA_u32) {
  %t1 = trunc i32 %VDATA_u32 to i16 
  %t2 = inttoptr i64 %ADDR_u64 to ptr 
  store i16 %t1, ptr %t2
  ret void
}

define void @GLOBAL_STORE_SHORT_D16_HI.sem(i64 %ADDR_u64, i32 %VDATA_u32) {
  %t1 = lshr i32 %VDATA_u32, 16 
  %t2 = trunc i32 %t1 to i16 
  %t3 = inttoptr i64 %ADDR_u64 to ptr 
  store i16 %t2, ptr %t3
  ret void
}

define void @GLOBAL_STORE_DWORD.sem(i64 %ADDR_u64, i32 %VDATA_u32) {
  %t1 = inttoptr i64 %ADDR_u64 to ptr 
  store i32 %VDATA_u32, ptr %t1
  ret void
}

define void @GLOBAL_STORE_DWORDX2.sem(i64 %ADDR_u64, i64 %VDATA_u64) {
  %t1 = trunc i64 %VDATA_u64 to i32 
  %t2 = inttoptr i64 %ADDR_u64 to ptr 
  store i32 %t1, ptr %t2
  %t3 = zext i32 4 to i64 
  %t4 = add i64 %ADDR_u64, %t3 
  %t5 = lshr i64 %VDATA_u64, 32 
  %t6 = trunc i64 %t5 to i32 
  %t7 = inttoptr i64 %t4 to ptr 
  store i32 %t6, ptr %t7
  ret void
}

define void @GLOBAL_STORE_DWORDX3.sem(i64 %ADDR_u64, i32 %VDATA_u32) {
  %t1 = zext i32 %VDATA_u32 to i96 
  %t2 = trunc i96 %t1 to i32 
  %t3 = inttoptr i64 %ADDR_u64 to ptr 
  store i32 %t2, ptr %t3
  %t4 = zext i32 4 to i64 
  %t5 = add i64 %ADDR_u64, %t4 
  %t6 = zext i32 %VDATA_u32 to i96 
  %t7 = lshr i96 %t6, 32 
  %t8 = trunc i96 %t7 to i32 
  %t9 = inttoptr i64 %t5 to ptr 
  store i32 %t8, ptr %t9
  %t10 = zext i32 8 to i64 
  %t11 = add i64 %ADDR_u64, %t10 
  %t12 = zext i32 %VDATA_u32 to i96 
  %t13 = lshr i96 %t12, 64 
  %t14 = trunc i96 %t13 to i32 
  %t15 = inttoptr i64 %t11 to ptr 
  store i32 %t14, ptr %t15
  ret void
}

define void @GLOBAL_STORE_DWORDX4.sem(i64 %ADDR_u64, i32 %VDATA_u32) {
  %t1 = zext i32 %VDATA_u32 to i128 
  %t2 = trunc i128 %t1 to i32 
  %t3 = inttoptr i64 %ADDR_u64 to ptr 
  store i32 %t2, ptr %t3
  %t4 = zext i32 4 to i64 
  %t5 = add i64 %ADDR_u64, %t4 
  %t6 = zext i32 %VDATA_u32 to i128 
  %t7 = lshr i128 %t6, 32 
  %t8 = trunc i128 %t7 to i32 
  %t9 = inttoptr i64 %t5 to ptr 
  store i32 %t8, ptr %t9
  %t10 = zext i32 8 to i64 
  %t11 = add i64 %ADDR_u64, %t10 
  %t12 = zext i32 %VDATA_u32 to i128 
  %t13 = lshr i128 %t12, 64 
  %t14 = trunc i128 %t13 to i32 
  %t15 = inttoptr i64 %t11 to ptr 
  store i32 %t14, ptr %t15
  %t16 = zext i32 12 to i64 
  %t17 = add i64 %ADDR_u64, %t16 
  %t18 = zext i32 %VDATA_u32 to i128 
  %t19 = lshr i128 %t18, 96 
  %t20 = trunc i128 %t19 to i32 
  %t21 = inttoptr i64 %t17 to ptr 
  store i32 %t20, ptr %t21
  ret void
}
