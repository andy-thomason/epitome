; Scalar ALU, scalar memory and program control. Written by gen_gfx950.py.
define void @S_LOAD_DWORD.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase, i32 "enum"="e9" %cpol) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 00000000000000000000000000000000110000000000000 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_load_dword {sdata}, {sbase}, s0{cpol}" "asmonly" {
  ret void
}
define void @S_LOAD_DWORDX2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase, i32 "enum"="e9" %cpol) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 00000000000000000000000000000000110000000000010 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_load_dwordx2 {sdata}, {sbase}, s0{cpol}" "asmonly" {
  ret void
}
define void @S_LOAD_DWORDX4.SMEM(i32 "enum"="e10" %sdata, i32 "enum"="e8" %sbase, i32 "enum"="e9" %cpol) "enc"="00000000000000000000000000000000110000000000100 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase" "asm"="s_load_dwordx4 {sdata}, {sbase}, s0{cpol}" "asmonly" {
  ret void
}
define void @S_LOAD_DWORDX8.SMEM(i32 "enum"="e11" %sdata, i32 "enum"="e8" %sbase, i32 "enum"="e9" %cpol) "enc"="00000000000000000000000000000000110000000000110 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase" "asm"="s_load_dwordx8 {sdata}, {sbase}, s0{cpol}" "asmonly" {
  ret void
}
define void @S_LOAD_DWORDX16.SMEM(i32 "enum"="e12" %sdata, i32 "enum"="e8" %sbase, i32 "enum"="e9" %cpol) "enc"="00000000000000000000000000000000110000000001000 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase" "asm"="s_load_dwordx16 {sdata}, {sbase}, s0{cpol}" "asmonly" {
  ret void
}
define void @S_SCRATCH_LOAD_DWORD.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase, i32 "enum"="e9" %cpol) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 00000000000000000000000000000000110000000001010 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_scratch_load_dword {sdata}, {sbase}, s0{cpol}" "asmonly" {
  ret void
}
define void @S_SCRATCH_LOAD_DWORDX2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase, i32 "enum"="e9" %cpol) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 00000000000000000000000000000000110000000001100 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_scratch_load_dwordx2 {sdata}, {sbase}, s0{cpol}" "asmonly" {
  ret void
}
define void @S_SCRATCH_LOAD_DWORDX4.SMEM(i32 "enum"="e10" %sdata, i32 "enum"="e8" %sbase, i32 "enum"="e9" %cpol) "enc"="00000000000000000000000000000000110000000001110 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase" "asm"="s_scratch_load_dwordx4 {sdata}, {sbase}, s0{cpol}" "asmonly" {
  ret void
}
define void @S_STORE_DWORD.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase, i32 "enum"="e9" %cpol) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 00000000000000000000000000000000110000000100000 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_store_dword {sdata}, {sbase}, s0{cpol}" "asmonly" {
  ret void
}
define void @S_STORE_DWORDX2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase, i32 "enum"="e9" %cpol) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 00000000000000000000000000000000110000000100010 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_store_dwordx2 {sdata}, {sbase}, s0{cpol}" "asmonly" {
  ret void
}
define void @S_STORE_DWORDX4.SMEM(i32 "enum"="e10" %sdata, i32 "enum"="e8" %sbase, i32 "enum"="e9" %cpol) "enc"="00000000000000000000000000000000110000000100100 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase" "asm"="s_store_dwordx4 {sdata}, {sbase}, s0{cpol}" "asmonly" {
  ret void
}
define void @S_SCRATCH_STORE_DWORD.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase, i32 "enum"="e9" %cpol) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 00000000000000000000000000000000110000000101010 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_scratch_store_dword {sdata}, {sbase}, s0{cpol}" "asmonly" {
  ret void
}
define void @S_SCRATCH_STORE_DWORDX2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase, i32 "enum"="e9" %cpol) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 00000000000000000000000000000000110000000101100 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_scratch_store_dwordx2 {sdata}, {sbase}, s0{cpol}" "asmonly" {
  ret void
}
define void @S_SCRATCH_STORE_DWORDX4.SMEM(i32 "enum"="e10" %sdata, i32 "enum"="e8" %sbase, i32 "enum"="e9" %cpol) "enc"="00000000000000000000000000000000110000000101110 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase" "asm"="s_scratch_store_dwordx4 {sdata}, {sbase}, s0{cpol}" "asmonly" {
  ret void
}
define void @S_DCACHE_INV.SMEM() "enc"="0000000000000000000000000000000011000000100000000000000000000000" "asm"="s_dcache_inv" "asmonly" "sem"="S_DCACHE_INV.sem" "in"="" "out"="" {
  ret void
}
define void @S_DCACHE_WB.SMEM() "enc"="0000000000000000000000000000000011000000100001000000000000000000" "asm"="s_dcache_wb" "asmonly" "sem"="S_DCACHE_WB.sem" "in"="" "out"="" {
  ret void
}
define void @S_DCACHE_INV_VOL.SMEM() "enc"="0000000000000000000000000000000011000000100010000000000000000000" "asm"="s_dcache_inv_vol" "asmonly" {
  ret void
}
define void @S_DCACHE_WB_VOL.SMEM() "enc"="0000000000000000000000000000000011000000100011000000000000000000" "asm"="s_dcache_wb_vol" "asmonly" {
  ret void
}
define void @S_MEMTIME.SMEM(i32 "enum"="e4" %sdata) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000010010000000 sdata_6:7=sdata 000000 }" "asm"="s_memtime {sdata}" "asmonly" {
  ret void
}
define void @S_MEMREALTIME.SMEM(i32 "enum"="e4" %sdata) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000010010100000 sdata_6:7=sdata 000000 }" "asm"="s_memrealtime {sdata}" "asmonly" {
  ret void
}
define void @S_ATC_PROBE.SMEM(i32 "enum"="e13" %sdata, i32 "enum"="e8" %sbase) "enc"="000000000000000000000000000000001100000010011000000 sdata_6:7=sdata sbase_0:6=sbase" "asm"="s_atc_probe {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_DCACHE_DISCARD.SMEM(i32 "enum"="e8" %sbase) "enc"="0000000000000000000000000000000011000000101000000000000000 sbase_0:6=sbase" "asm"="s_dcache_discard {sbase}, s0" "asmonly" {
  ret void
}
define void @S_DCACHE_DISCARD_X2.SMEM(i32 "enum"="e8" %sbase) "enc"="0000000000000000000000000000000011000000101001000000000000 sbase_0:6=sbase" "asm"="s_dcache_discard_x2 {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_SWAP.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100001000000000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_swap {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_SWAP.SMEM.glc(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100001000000001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_swap {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_CMPSWAP.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001000000100000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_cmpswap {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_CMPSWAP.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001000000101000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_cmpswap {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_ADD.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100001000001000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_add {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_ADD.SMEM.glc(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100001000001001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_add {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_SUB.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100001000001100000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_sub {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_SUB.SMEM.glc(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100001000001101000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_sub {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_SMIN.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100001000010000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_smin {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_SMIN.SMEM.glc(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100001000010001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_smin {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_UMIN.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100001000010100000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_umin {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_UMIN.SMEM.glc(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100001000010101000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_umin {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_SMAX.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100001000011000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_smax {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_SMAX.SMEM.glc(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100001000011001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_smax {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_UMAX.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100001000011100000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_umax {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_UMAX.SMEM.glc(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100001000011101000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_umax {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_AND.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100001000100000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_and {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_AND.SMEM.glc(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100001000100001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_and {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_OR.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100001000100100000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_or {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_OR.SMEM.glc(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100001000100101000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_or {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_XOR.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100001000101000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_xor {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_XOR.SMEM.glc(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100001000101001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_xor {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_INC.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100001000101100000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_inc {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_INC.SMEM.glc(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100001000101101000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_inc {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_DEC.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100001000110000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_dec {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_DEC.SMEM.glc(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100001000110001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_dec {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_SWAP_X2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001010000000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_swap_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_SWAP_X2.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001010000001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_swap_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_CMPSWAP_X2.SMEM(i32 "enum"="e10" %sdata, i32 "enum"="e8" %sbase) "enc"="000000000000000000000000000000001100001010000100000 sdata_6:7=sdata sbase_0:6=sbase" "asm"="s_atomic_cmpswap_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_CMPSWAP_X2.SMEM.glc(i32 "enum"="e10" %sdata, i32 "enum"="e8" %sbase) "enc"="000000000000000000000000000000001100001010000101000 sdata_6:7=sdata sbase_0:6=sbase" "asm"="s_atomic_cmpswap_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_ADD_X2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001010001000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_add_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_ADD_X2.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001010001001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_add_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_SUB_X2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001010001100000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_sub_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_SUB_X2.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001010001101000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_sub_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_SMIN_X2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001010010000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_smin_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_SMIN_X2.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001010010001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_smin_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_UMIN_X2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001010010100000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_umin_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_UMIN_X2.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001010010101000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_umin_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_SMAX_X2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001010011000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_smax_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_SMAX_X2.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001010011001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_smax_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_UMAX_X2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001010011100000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_umax_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_UMAX_X2.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001010011101000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_umax_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_AND_X2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001010100000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_and_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_AND_X2.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001010100001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_and_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_OR_X2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001010100100000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_or_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_OR_X2.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001010100101000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_or_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_XOR_X2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001010101000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_xor_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_XOR_X2.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001010101001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_xor_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_INC_X2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001010101100000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_inc_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_INC_X2.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001010101101000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_inc_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_ATOMIC_DEC_X2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001010110000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_dec_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_ATOMIC_DEC_X2.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100001010110001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_atomic_dec_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_MOV_B32.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) 101111101 sdst_16:7=sdst 00000000 ssrc0_0:8=ssrc0 }" "asm"="s_mov_b32 {sdst}, {ssrc0}" "asmonly" "sem"="S_MOV_B32.sem" "in"="ssrc0" "out"="sdst" {
  ret void
}
define void @S_MOV_B32.SOP1.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 101111101 sdst_16:7=sdst 0000000011111111 }" "asm"="s_mov_b32 {sdst}, {lit:h32}" "asmonly" "sem"="S_MOV_B32.sem" "in"="lit" "out"="sdst" {
  ret void
}
define void @S_MOV_B64.SOP1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101111101 sdst_16:7=sdst 00000001 ssrc0_0:8=ssrc0 }" "asm"="s_mov_b64 {sdst}, {ssrc0}" "asmonly" "sem"="S_MOV_B64.sem" "in"="ssrc0" "out"="sdst" {
  ret void
}
define void @S_MOV_B64.SOP1.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 101111101 sdst_16:7=sdst 0000000111111111 }" "asm"="s_mov_b64 {sdst}, {lit:h32}" "asmonly" "sem"="S_MOV_B64.sem" "in"="lit" "out"="sdst" {
  ret void
}
define void @S_CMOV_B32.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) 101111101 sdst_16:7=sdst 00000010 ssrc0_0:8=ssrc0 }" "asm"="s_cmov_b32 {sdst}, {ssrc0}" "asmonly" "sem"="S_CMOV_B32.sem" "in"="scc ssrc0 sdst" "out"="sdst" {
  ret void
}
define void @S_CMOV_B32.SOP1.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 101111101 sdst_16:7=sdst 0000001011111111 }" "asm"="s_cmov_b32 {sdst}, {lit:h32}" "asmonly" "sem"="S_CMOV_B32.sem" "in"="scc lit sdst" "out"="sdst" {
  ret void
}
define void @S_CMOV_B64.SOP1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101111101 sdst_16:7=sdst 00000011 ssrc0_0:8=ssrc0 }" "asm"="s_cmov_b64 {sdst}, {ssrc0}" "asmonly" "sem"="S_CMOV_B64.sem" "in"="scc ssrc0 sdst" "out"="sdst" {
  ret void
}
define void @S_CMOV_B64.SOP1.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 101111101 sdst_16:7=sdst 0000001111111111 }" "asm"="s_cmov_b64 {sdst}, {lit:h32}" "asmonly" "sem"="S_CMOV_B64.sem" "in"="scc lit sdst" "out"="sdst" {
  ret void
}
define void @S_NOT_B32.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) 101111101 sdst_16:7=sdst 00000100 ssrc0_0:8=ssrc0 }" "asm"="s_not_b32 {sdst}, {ssrc0}" "asmonly" "sem"="S_NOT_B32.sem" "in"="ssrc0" "out"="sdst scc" {
  ret void
}
define void @S_NOT_B32.SOP1.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 101111101 sdst_16:7=sdst 0000010011111111 }" "asm"="s_not_b32 {sdst}, {lit:h32}" "asmonly" "sem"="S_NOT_B32.sem" "in"="lit" "out"="sdst scc" {
  ret void
}
define void @S_NOT_B64.SOP1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101111101 sdst_16:7=sdst 00000101 ssrc0_0:8=ssrc0 }" "asm"="s_not_b64 {sdst}, {ssrc0}" "asmonly" "sem"="S_NOT_B64.sem" "in"="ssrc0" "out"="sdst scc" {
  ret void
}
define void @S_NOT_B64.SOP1.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 101111101 sdst_16:7=sdst 0000010111111111 }" "asm"="s_not_b64 {sdst}, {lit:h32}" "asmonly" "sem"="S_NOT_B64.sem" "in"="lit" "out"="sdst scc" {
  ret void
}
define void @S_WQM_B32.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) 101111101 sdst_16:7=sdst 00000110 ssrc0_0:8=ssrc0 }" "asm"="s_wqm_b32 {sdst}, {ssrc0}" "asmonly" "sem"="S_WQM_B32.sem" "in"="ssrc0" "out"="sdst scc" {
  ret void
}
define void @S_WQM_B32.SOP1.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 101111101 sdst_16:7=sdst 0000011011111111 }" "asm"="s_wqm_b32 {sdst}, {lit:h32}" "asmonly" "sem"="S_WQM_B32.sem" "in"="lit" "out"="sdst scc" {
  ret void
}
define void @S_WQM_B64.SOP1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101111101 sdst_16:7=sdst 00000111 ssrc0_0:8=ssrc0 }" "asm"="s_wqm_b64 {sdst}, {ssrc0}" "asmonly" "sem"="S_WQM_B64.sem" "in"="ssrc0" "out"="sdst scc" {
  ret void
}
define void @S_WQM_B64.SOP1.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 101111101 sdst_16:7=sdst 0000011111111111 }" "asm"="s_wqm_b64 {sdst}, {lit:h32}" "asmonly" "sem"="S_WQM_B64.sem" "in"="lit" "out"="sdst scc" {
  ret void
}
define void @S_BREV_B32.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) 101111101 sdst_16:7=sdst 00001000 ssrc0_0:8=ssrc0 }" "asm"="s_brev_b32 {sdst}, {ssrc0}" "asmonly" {
  ret void
}
define void @S_BREV_B32.SOP1.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 101111101 sdst_16:7=sdst 0000100011111111 }" "asm"="s_brev_b32 {sdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @S_BREV_B64.SOP1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101111101 sdst_16:7=sdst 00001001 ssrc0_0:8=ssrc0 }" "asm"="s_brev_b64 {sdst}, {ssrc0}" "asmonly" {
  ret void
}
define void @S_BREV_B64.SOP1.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 101111101 sdst_16:7=sdst 0000100111111111 }" "asm"="s_brev_b64 {sdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @S_BCNT0_I32_B32.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) 101111101 sdst_16:7=sdst 00001010 ssrc0_0:8=ssrc0 }" "asm"="s_bcnt0_i32_b32 {sdst}, {ssrc0}" "asmonly" "sem"="S_BCNT0_I32_B32.sem" "in"="ssrc0" "out"="sdst scc" {
  ret void
}
define void @S_BCNT0_I32_B32.SOP1.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 101111101 sdst_16:7=sdst 0000101011111111 }" "asm"="s_bcnt0_i32_b32 {sdst}, {lit:h32}" "asmonly" "sem"="S_BCNT0_I32_B32.sem" "in"="lit" "out"="sdst scc" {
  ret void
}
define void @S_BCNT0_I32_B64.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) 101111101 sdst_16:7=sdst 00001011 ssrc0_0:8=ssrc0 }" "asm"="s_bcnt0_i32_b64 {sdst}, {ssrc0}" "asmonly" {
  ret void
}
define void @S_BCNT0_I32_B64.SOP1.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 101111101 sdst_16:7=sdst 0000101111111111 }" "asm"="s_bcnt0_i32_b64 {sdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @S_BCNT1_I32_B32.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) 101111101 sdst_16:7=sdst 00001100 ssrc0_0:8=ssrc0 }" "asm"="s_bcnt1_i32_b32 {sdst}, {ssrc0}" "asmonly" "sem"="S_BCNT1_I32_B32.sem" "in"="ssrc0" "out"="sdst scc" {
  ret void
}
define void @S_BCNT1_I32_B32.SOP1.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 101111101 sdst_16:7=sdst 0000110011111111 }" "asm"="s_bcnt1_i32_b32 {sdst}, {lit:h32}" "asmonly" "sem"="S_BCNT1_I32_B32.sem" "in"="lit" "out"="sdst scc" {
  ret void
}
define void @S_BCNT1_I32_B64.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) 101111101 sdst_16:7=sdst 00001101 ssrc0_0:8=ssrc0 }" "asm"="s_bcnt1_i32_b64 {sdst}, {ssrc0}" "asmonly" {
  ret void
}
define void @S_BCNT1_I32_B64.SOP1.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 101111101 sdst_16:7=sdst 0000110111111111 }" "asm"="s_bcnt1_i32_b64 {sdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @S_FF0_I32_B32.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) 101111101 sdst_16:7=sdst 00001110 ssrc0_0:8=ssrc0 }" "asm"="s_ff0_i32_b32 {sdst}, {ssrc0}" "asmonly" "sem"="S_FF0_I32_B32.sem" "in"="ssrc0" "out"="sdst" {
  ret void
}
define void @S_FF0_I32_B32.SOP1.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 101111101 sdst_16:7=sdst 0000111011111111 }" "asm"="s_ff0_i32_b32 {sdst}, {lit:h32}" "asmonly" "sem"="S_FF0_I32_B32.sem" "in"="lit" "out"="sdst" {
  ret void
}
define void @S_FF0_I32_B64.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) 101111101 sdst_16:7=sdst 00001111 ssrc0_0:8=ssrc0 }" "asm"="s_ff0_i32_b64 {sdst}, {ssrc0}" "asmonly" "sem"="S_FF0_I32_B64.sem" "in"="ssrc0" "out"="sdst" {
  ret void
}
define void @S_FF0_I32_B64.SOP1.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 101111101 sdst_16:7=sdst 0000111111111111 }" "asm"="s_ff0_i32_b64 {sdst}, {lit:h32}" "asmonly" "sem"="S_FF0_I32_B64.sem" "in"="lit" "out"="sdst" {
  ret void
}
define void @S_FF1_I32_B32.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) 101111101 sdst_16:7=sdst 00010000 ssrc0_0:8=ssrc0 }" "asm"="s_ff1_i32_b32 {sdst}, {ssrc0}" "asmonly" "sem"="S_FF1_I32_B32.sem" "in"="ssrc0" "out"="sdst" {
  ret void
}
define void @S_FF1_I32_B32.SOP1.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 101111101 sdst_16:7=sdst 0001000011111111 }" "asm"="s_ff1_i32_b32 {sdst}, {lit:h32}" "asmonly" "sem"="S_FF1_I32_B32.sem" "in"="lit" "out"="sdst" {
  ret void
}
define void @S_FF1_I32_B64.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) 101111101 sdst_16:7=sdst 00010001 ssrc0_0:8=ssrc0 }" "asm"="s_ff1_i32_b64 {sdst}, {ssrc0}" "asmonly" "sem"="S_FF1_I32_B64.sem" "in"="ssrc0" "out"="sdst" {
  ret void
}
define void @S_FF1_I32_B64.SOP1.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 101111101 sdst_16:7=sdst 0001000111111111 }" "asm"="s_ff1_i32_b64 {sdst}, {lit:h32}" "asmonly" "sem"="S_FF1_I32_B64.sem" "in"="lit" "out"="sdst" {
  ret void
}
define void @S_FLBIT_I32_B32.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) 101111101 sdst_16:7=sdst 00010010 ssrc0_0:8=ssrc0 }" "asm"="s_flbit_i32_b32 {sdst}, {ssrc0}" "asmonly" "sem"="S_FLBIT_I32_B32.sem" "in"="ssrc0" "out"="sdst" {
  ret void
}
define void @S_FLBIT_I32_B32.SOP1.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 101111101 sdst_16:7=sdst 0001001011111111 }" "asm"="s_flbit_i32_b32 {sdst}, {lit:h32}" "asmonly" "sem"="S_FLBIT_I32_B32.sem" "in"="lit" "out"="sdst" {
  ret void
}
define void @S_FLBIT_I32_B64.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) 101111101 sdst_16:7=sdst 00010011 ssrc0_0:8=ssrc0 }" "asm"="s_flbit_i32_b64 {sdst}, {ssrc0}" "asmonly" "sem"="S_FLBIT_I32_B64.sem" "in"="ssrc0" "out"="sdst" {
  ret void
}
define void @S_FLBIT_I32_B64.SOP1.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 101111101 sdst_16:7=sdst 0001001111111111 }" "asm"="s_flbit_i32_b64 {sdst}, {lit:h32}" "asmonly" "sem"="S_FLBIT_I32_B64.sem" "in"="lit" "out"="sdst" {
  ret void
}
define void @S_FLBIT_I32.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) 101111101 sdst_16:7=sdst 00010100 ssrc0_0:8=ssrc0 }" "asm"="s_flbit_i32 {sdst}, {ssrc0}" "asmonly" "sem"="S_FLBIT_I32.sem" "in"="ssrc0" "out"="sdst" {
  ret void
}
define void @S_FLBIT_I32.SOP1.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 101111101 sdst_16:7=sdst 0001010011111111 }" "asm"="s_flbit_i32 {sdst}, {lit:h32}" "asmonly" "sem"="S_FLBIT_I32.sem" "in"="lit" "out"="sdst" {
  ret void
}
define void @S_FLBIT_I32_I64.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) 101111101 sdst_16:7=sdst 00010101 ssrc0_0:8=ssrc0 }" "asm"="s_flbit_i32_i64 {sdst}, {ssrc0}" "asmonly" "sem"="S_FLBIT_I32_I64.sem" "in"="ssrc0" "out"="sdst" {
  ret void
}
define void @S_FLBIT_I32_I64.SOP1.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 101111101 sdst_16:7=sdst 0001010111111111 }" "asm"="s_flbit_i32_i64 {sdst}, {lit:h32}" "asmonly" "sem"="S_FLBIT_I32_I64.sem" "in"="lit" "out"="sdst" {
  ret void
}
define void @S_SEXT_I32_I8.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) 101111101 sdst_16:7=sdst 00010110 ssrc0_0:8=ssrc0 }" "asm"="s_sext_i32_i8 {sdst}, {ssrc0}" "asmonly" "sem"="S_SEXT_I32_I8.sem" "in"="ssrc0" "out"="sdst" {
  ret void
}
define void @S_SEXT_I32_I8.SOP1.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 101111101 sdst_16:7=sdst 0001011011111111 }" "asm"="s_sext_i32_i8 {sdst}, {lit:h32}" "asmonly" "sem"="S_SEXT_I32_I8.sem" "in"="lit" "out"="sdst" {
  ret void
}
define void @S_SEXT_I32_I16.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) 101111101 sdst_16:7=sdst 00010111 ssrc0_0:8=ssrc0 }" "asm"="s_sext_i32_i16 {sdst}, {ssrc0}" "asmonly" "sem"="S_SEXT_I32_I16.sem" "in"="ssrc0" "out"="sdst" {
  ret void
}
define void @S_SEXT_I32_I16.SOP1.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 101111101 sdst_16:7=sdst 0001011111111111 }" "asm"="s_sext_i32_i16 {sdst}, {lit:h32}" "asmonly" "sem"="S_SEXT_I32_I16.sem" "in"="lit" "out"="sdst" {
  ret void
}
define void @S_BITSET0_B32.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) 101111101 sdst_16:7=sdst 00011000 ssrc0_0:8=ssrc0 }" "asm"="s_bitset0_b32 {sdst}, {ssrc0}" "asmonly" "sem"="S_BITSET0_B32.sem" "in"="ssrc0 sdst" "out"="sdst" {
  ret void
}
define void @S_BITSET0_B32.SOP1.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 101111101 sdst_16:7=sdst 0001100011111111 }" "asm"="s_bitset0_b32 {sdst}, {lit:h32}" "asmonly" "sem"="S_BITSET0_B32.sem" "in"="lit sdst" "out"="sdst" {
  ret void
}
define void @S_BITSET0_B64.SOP1(i32 "enum"="e4" %sdst, i32 "enum"="e7" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) 101111101 sdst_16:7=sdst 00011001 ssrc0_0:8=ssrc0 }" "asm"="s_bitset0_b64 {sdst}, {ssrc0}" "asmonly" "sem"="S_BITSET0_B64.sem" "in"="ssrc0 sdst" "out"="sdst" {
  ret void
}
define void @S_BITSET0_B64.SOP1.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 101111101 sdst_16:7=sdst 0001100111111111 }" "asm"="s_bitset0_b64 {sdst}, {lit:h32}" "asmonly" "sem"="S_BITSET0_B64.sem" "in"="lit sdst" "out"="sdst" {
  ret void
}
define void @S_BITSET1_B32.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) 101111101 sdst_16:7=sdst 00011010 ssrc0_0:8=ssrc0 }" "asm"="s_bitset1_b32 {sdst}, {ssrc0}" "asmonly" "sem"="S_BITSET1_B32.sem" "in"="ssrc0 sdst" "out"="sdst" {
  ret void
}
define void @S_BITSET1_B32.SOP1.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 101111101 sdst_16:7=sdst 0001101011111111 }" "asm"="s_bitset1_b32 {sdst}, {lit:h32}" "asmonly" "sem"="S_BITSET1_B32.sem" "in"="lit sdst" "out"="sdst" {
  ret void
}
define void @S_BITSET1_B64.SOP1(i32 "enum"="e4" %sdst, i32 "enum"="e7" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) 101111101 sdst_16:7=sdst 00011011 ssrc0_0:8=ssrc0 }" "asm"="s_bitset1_b64 {sdst}, {ssrc0}" "asmonly" "sem"="S_BITSET1_B64.sem" "in"="ssrc0 sdst" "out"="sdst" {
  ret void
}
define void @S_BITSET1_B64.SOP1.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 101111101 sdst_16:7=sdst 0001101111111111 }" "asm"="s_bitset1_b64 {sdst}, {lit:h32}" "asmonly" "sem"="S_BITSET1_B64.sem" "in"="lit sdst" "out"="sdst" {
  ret void
}
define void @S_GETPC_B64.SOP1(i32 "enum"="e4" %sdst) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101111101 sdst_16:7=sdst 0001110000000000 }" "asm"="s_getpc_b64 {sdst}" "asmonly" "sem"="S_GETPC_B64.sem" "in"="pc" "out"="sdst" {
  ret void
}
define void @S_SETPC_B64.SOP1(i32 "enum"="e4" %ssrc0) "enc"="{ if((ssrc0<128)|(ssrc0>208)) if((ssrc0<239)|(ssrc0>248)) if((ssrc0<251)|(ssrc0>253)) 101111101000000000011101 ssrc0_0:8=ssrc0 }" "asm"="s_setpc_b64 {ssrc0}" "asmonly" "sem"="S_SETPC_B64.sem" "in"="ssrc0" "out"="pc" {
  ret void
}
define void @S_SWAPPC_B64.SOP1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101111101 sdst_16:7=sdst 00011110 ssrc0_0:8=ssrc0 }" "asm"="s_swappc_b64 {sdst}, {ssrc0}" "asmonly" "sem"="S_SWAPPC_B64.sem" "in"="ssrc0 pc" "out"="sdst pc" {
  ret void
}
define void @S_RFE_B64.SOP1(i32 "enum"="e4" %ssrc0) "enc"="{ if((ssrc0<128)|(ssrc0>208)) if((ssrc0<239)|(ssrc0>248)) if((ssrc0<251)|(ssrc0>253)) 101111101000000000011111 ssrc0_0:8=ssrc0 }" "asm"="s_rfe_b64 {ssrc0}" "asmonly" {
  ret void
}
define void @S_AND_SAVEEXEC_B64.SOP1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101111101 sdst_16:7=sdst 00100000 ssrc0_0:8=ssrc0 }" "asm"="s_and_saveexec_b64 {sdst}, {ssrc0}" "asmonly" "sem"="S_AND_SAVEEXEC_B64.sem" "in"="exec ssrc0" "out"="sdst scc exec" {
  ret void
}
define void @S_AND_SAVEEXEC_B64.SOP1.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 101111101 sdst_16:7=sdst 0010000011111111 }" "asm"="s_and_saveexec_b64 {sdst}, {lit:h32}" "asmonly" "sem"="S_AND_SAVEEXEC_B64.sem" "in"="exec lit" "out"="sdst scc exec" {
  ret void
}
define void @S_OR_SAVEEXEC_B64.SOP1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101111101 sdst_16:7=sdst 00100001 ssrc0_0:8=ssrc0 }" "asm"="s_or_saveexec_b64 {sdst}, {ssrc0}" "asmonly" "sem"="S_OR_SAVEEXEC_B64.sem" "in"="exec ssrc0" "out"="sdst scc exec" {
  ret void
}
define void @S_OR_SAVEEXEC_B64.SOP1.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 101111101 sdst_16:7=sdst 0010000111111111 }" "asm"="s_or_saveexec_b64 {sdst}, {lit:h32}" "asmonly" "sem"="S_OR_SAVEEXEC_B64.sem" "in"="exec lit" "out"="sdst scc exec" {
  ret void
}
define void @S_XOR_SAVEEXEC_B64.SOP1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101111101 sdst_16:7=sdst 00100010 ssrc0_0:8=ssrc0 }" "asm"="s_xor_saveexec_b64 {sdst}, {ssrc0}" "asmonly" "sem"="S_XOR_SAVEEXEC_B64.sem" "in"="exec ssrc0" "out"="sdst scc exec" {
  ret void
}
define void @S_XOR_SAVEEXEC_B64.SOP1.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 101111101 sdst_16:7=sdst 0010001011111111 }" "asm"="s_xor_saveexec_b64 {sdst}, {lit:h32}" "asmonly" "sem"="S_XOR_SAVEEXEC_B64.sem" "in"="exec lit" "out"="sdst scc exec" {
  ret void
}
define void @S_ANDN2_SAVEEXEC_B64.SOP1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101111101 sdst_16:7=sdst 00100011 ssrc0_0:8=ssrc0 }" "asm"="s_andn2_saveexec_b64 {sdst}, {ssrc0}" "asmonly" "sem"="S_ANDN2_SAVEEXEC_B64.sem" "in"="exec ssrc0" "out"="sdst scc exec" {
  ret void
}
define void @S_ANDN2_SAVEEXEC_B64.SOP1.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 101111101 sdst_16:7=sdst 0010001111111111 }" "asm"="s_andn2_saveexec_b64 {sdst}, {lit:h32}" "asmonly" "sem"="S_ANDN2_SAVEEXEC_B64.sem" "in"="exec lit" "out"="sdst scc exec" {
  ret void
}
define void @S_ORN2_SAVEEXEC_B64.SOP1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101111101 sdst_16:7=sdst 00100100 ssrc0_0:8=ssrc0 }" "asm"="s_orn2_saveexec_b64 {sdst}, {ssrc0}" "asmonly" "sem"="S_ORN2_SAVEEXEC_B64.sem" "in"="exec ssrc0" "out"="sdst scc exec" {
  ret void
}
define void @S_ORN2_SAVEEXEC_B64.SOP1.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 101111101 sdst_16:7=sdst 0010010011111111 }" "asm"="s_orn2_saveexec_b64 {sdst}, {lit:h32}" "asmonly" "sem"="S_ORN2_SAVEEXEC_B64.sem" "in"="exec lit" "out"="sdst scc exec" {
  ret void
}
define void @S_NAND_SAVEEXEC_B64.SOP1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101111101 sdst_16:7=sdst 00100101 ssrc0_0:8=ssrc0 }" "asm"="s_nand_saveexec_b64 {sdst}, {ssrc0}" "asmonly" "sem"="S_NAND_SAVEEXEC_B64.sem" "in"="exec ssrc0" "out"="sdst scc exec" {
  ret void
}
define void @S_NAND_SAVEEXEC_B64.SOP1.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 101111101 sdst_16:7=sdst 0010010111111111 }" "asm"="s_nand_saveexec_b64 {sdst}, {lit:h32}" "asmonly" "sem"="S_NAND_SAVEEXEC_B64.sem" "in"="exec lit" "out"="sdst scc exec" {
  ret void
}
define void @S_NOR_SAVEEXEC_B64.SOP1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101111101 sdst_16:7=sdst 00100110 ssrc0_0:8=ssrc0 }" "asm"="s_nor_saveexec_b64 {sdst}, {ssrc0}" "asmonly" "sem"="S_NOR_SAVEEXEC_B64.sem" "in"="exec ssrc0" "out"="sdst scc exec" {
  ret void
}
define void @S_NOR_SAVEEXEC_B64.SOP1.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 101111101 sdst_16:7=sdst 0010011011111111 }" "asm"="s_nor_saveexec_b64 {sdst}, {lit:h32}" "asmonly" "sem"="S_NOR_SAVEEXEC_B64.sem" "in"="exec lit" "out"="sdst scc exec" {
  ret void
}
define void @S_XNOR_SAVEEXEC_B64.SOP1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101111101 sdst_16:7=sdst 00100111 ssrc0_0:8=ssrc0 }" "asm"="s_xnor_saveexec_b64 {sdst}, {ssrc0}" "asmonly" "sem"="S_XNOR_SAVEEXEC_B64.sem" "in"="exec ssrc0" "out"="sdst scc exec" {
  ret void
}
define void @S_XNOR_SAVEEXEC_B64.SOP1.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 101111101 sdst_16:7=sdst 0010011111111111 }" "asm"="s_xnor_saveexec_b64 {sdst}, {lit:h32}" "asmonly" "sem"="S_XNOR_SAVEEXEC_B64.sem" "in"="exec lit" "out"="sdst scc exec" {
  ret void
}
define void @S_QUADMASK_B32.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) 101111101 sdst_16:7=sdst 00101000 ssrc0_0:8=ssrc0 }" "asm"="s_quadmask_b32 {sdst}, {ssrc0}" "asmonly" "sem"="S_QUADMASK_B32.sem" "in"="ssrc0" "out"="sdst scc" {
  ret void
}
define void @S_QUADMASK_B32.SOP1.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 101111101 sdst_16:7=sdst 0010100011111111 }" "asm"="s_quadmask_b32 {sdst}, {lit:h32}" "asmonly" "sem"="S_QUADMASK_B32.sem" "in"="lit" "out"="sdst scc" {
  ret void
}
define void @S_QUADMASK_B64.SOP1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101111101 sdst_16:7=sdst 00101001 ssrc0_0:8=ssrc0 }" "asm"="s_quadmask_b64 {sdst}, {ssrc0}" "asmonly" "sem"="S_QUADMASK_B64.sem" "in"="ssrc0" "out"="sdst scc" {
  ret void
}
define void @S_QUADMASK_B64.SOP1.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 101111101 sdst_16:7=sdst 0010100111111111 }" "asm"="s_quadmask_b64 {sdst}, {lit:h32}" "asmonly" "sem"="S_QUADMASK_B64.sem" "in"="lit" "out"="sdst scc" {
  ret void
}
define void @S_MOVRELS_B32.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e14" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<128)|(ssrc0>208)) if((ssrc0<235)|(ssrc0>238)) if((ssrc0<240)|(ssrc0>248)) if((ssrc0<256)|(ssrc0>636)) if((ssrc0<638)|(ssrc0>720)) if((ssrc0<747)|(ssrc0>760)) if((ssrc0<763)|(ssrc0>765)) if((ssrc0<768)|(ssrc0>1023)) 101111101 sdst_16:7=sdst 00101010 ssrc0_0:8=ssrc0 }" "asm"="s_movrels_b32 {sdst}, {ssrc0}" "asmonly" {
  ret void
}
define void @S_MOVRELS_B64.SOP1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((ssrc0<128)|(ssrc0>208)) if((ssrc0<239)|(ssrc0>248)) if((ssrc0<251)|(ssrc0>253)) 101111101 sdst_16:7=sdst 00101011 ssrc0_0:8=ssrc0 }" "asm"="s_movrels_b64 {sdst}, {ssrc0}" "asmonly" {
  ret void
}
define void @S_MOVRELD_B32.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) 101111101 sdst_16:7=sdst 00101100 ssrc0_0:8=ssrc0 }" "asm"="s_movreld_b32 {sdst}, {ssrc0}" "asmonly" {
  ret void
}
define void @S_MOVRELD_B32.SOP1.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 101111101 sdst_16:7=sdst 0010110011111111 }" "asm"="s_movreld_b32 {sdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @S_MOVRELD_B64.SOP1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101111101 sdst_16:7=sdst 00101101 ssrc0_0:8=ssrc0 }" "asm"="s_movreld_b64 {sdst}, {ssrc0}" "asmonly" {
  ret void
}
define void @S_MOVRELD_B64.SOP1.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 101111101 sdst_16:7=sdst 0010110111111111 }" "asm"="s_movreld_b64 {sdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @S_CBRANCH_JOIN.SOP1(i32 "enum"="e14" %ssrc0) "enc"="{ if((ssrc0<128)|(ssrc0>208)) if((ssrc0<235)|(ssrc0>238)) if((ssrc0<240)|(ssrc0>248)) if((ssrc0<256)|(ssrc0>636)) if((ssrc0<638)|(ssrc0>720)) if((ssrc0<747)|(ssrc0>760)) if((ssrc0<763)|(ssrc0>765)) if((ssrc0<768)|(ssrc0>1023)) 101111101000000000101110 ssrc0_0:8=ssrc0 }" "asm"="s_cbranch_join {ssrc0}" "asmonly" {
  ret void
}
define void @S_ABS_I32.SOP1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) 101111101 sdst_16:7=sdst 00110000 ssrc0_0:8=ssrc0 }" "asm"="s_abs_i32 {sdst}, {ssrc0}" "asmonly" "sem"="S_ABS_I32.sem" "in"="ssrc0" "out"="sdst scc" {
  ret void
}
define void @S_ABS_I32.SOP1.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 101111101 sdst_16:7=sdst 0011000011111111 }" "asm"="s_abs_i32 {sdst}, {lit:h32}" "asmonly" "sem"="S_ABS_I32.sem" "in"="lit" "out"="sdst scc" {
  ret void
}
define void @S_SET_GPR_IDX_IDX.SOP1(i32 "enum"="e7" %ssrc0) "enc"="{ if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) 101111101000000000110010 ssrc0_0:8=ssrc0 }" "asm"="s_set_gpr_idx_idx {ssrc0}" "asmonly" "sem"="S_SET_GPR_IDX_IDX.sem" "in"="ssrc0 m0" "out"="m0" {
  ret void
}
define void @S_SET_GPR_IDX_IDX.SOP1.lit.lit_0(i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) literal_32:32=lit 10111110100000000011001011111111 }" "asm"="s_set_gpr_idx_idx {lit:h32}" "asmonly" "sem"="S_SET_GPR_IDX_IDX.sem" "in"="lit m0" "out"="m0" {
  ret void
}
define void @S_ANDN1_SAVEEXEC_B64.SOP1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101111101 sdst_16:7=sdst 00110011 ssrc0_0:8=ssrc0 }" "asm"="s_andn1_saveexec_b64 {sdst}, {ssrc0}" "asmonly" "sem"="S_ANDN1_SAVEEXEC_B64.sem" "in"="exec ssrc0" "out"="sdst scc exec" {
  ret void
}
define void @S_ANDN1_SAVEEXEC_B64.SOP1.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 101111101 sdst_16:7=sdst 0011001111111111 }" "asm"="s_andn1_saveexec_b64 {sdst}, {lit:h32}" "asmonly" "sem"="S_ANDN1_SAVEEXEC_B64.sem" "in"="exec lit" "out"="sdst scc exec" {
  ret void
}
define void @S_ORN1_SAVEEXEC_B64.SOP1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101111101 sdst_16:7=sdst 00110100 ssrc0_0:8=ssrc0 }" "asm"="s_orn1_saveexec_b64 {sdst}, {ssrc0}" "asmonly" "sem"="S_ORN1_SAVEEXEC_B64.sem" "in"="exec ssrc0" "out"="sdst scc exec" {
  ret void
}
define void @S_ORN1_SAVEEXEC_B64.SOP1.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 101111101 sdst_16:7=sdst 0011010011111111 }" "asm"="s_orn1_saveexec_b64 {sdst}, {lit:h32}" "asmonly" "sem"="S_ORN1_SAVEEXEC_B64.sem" "in"="exec lit" "out"="sdst scc exec" {
  ret void
}
define void @S_ANDN1_WREXEC_B64.SOP1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101111101 sdst_16:7=sdst 00110101 ssrc0_0:8=ssrc0 }" "asm"="s_andn1_wrexec_b64 {sdst}, {ssrc0}" "asmonly" "sem"="S_ANDN1_WREXEC_B64.sem" "in"="ssrc0 exec" "out"="sdst scc exec" {
  ret void
}
define void @S_ANDN1_WREXEC_B64.SOP1.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 101111101 sdst_16:7=sdst 0011010111111111 }" "asm"="s_andn1_wrexec_b64 {sdst}, {lit:h32}" "asmonly" "sem"="S_ANDN1_WREXEC_B64.sem" "in"="lit exec" "out"="sdst scc exec" {
  ret void
}
define void @S_ANDN2_WREXEC_B64.SOP1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101111101 sdst_16:7=sdst 00110110 ssrc0_0:8=ssrc0 }" "asm"="s_andn2_wrexec_b64 {sdst}, {ssrc0}" "asmonly" "sem"="S_ANDN2_WREXEC_B64.sem" "in"="ssrc0 exec" "out"="sdst scc exec" {
  ret void
}
define void @S_ANDN2_WREXEC_B64.SOP1.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 101111101 sdst_16:7=sdst 0011011011111111 }" "asm"="s_andn2_wrexec_b64 {sdst}, {lit:h32}" "asmonly" "sem"="S_ANDN2_WREXEC_B64.sem" "in"="lit exec" "out"="sdst scc exec" {
  ret void
}
define void @S_BITREPLICATE_B64_B32.SOP1(i32 "enum"="e4" %sdst, i32 "enum"="e7" %ssrc0) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) 101111101 sdst_16:7=sdst 00110111 ssrc0_0:8=ssrc0 }" "asm"="s_bitreplicate_b64_b32 {sdst}, {ssrc0}" "asmonly" "sem"="S_BITREPLICATE_B64_B32.sem" "in"="ssrc0 sdst" "out"="sdst" {
  ret void
}
define void @S_BITREPLICATE_B64_B32.SOP1.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 101111101 sdst_16:7=sdst 0011011111111111 }" "asm"="s_bitreplicate_b64_b32 {sdst}, {lit:h32}" "asmonly" "sem"="S_BITREPLICATE_B64_B32.sem" "in"="lit sdst" "out"="sdst" {
  ret void
}
define void @S_ADD_U32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100000000 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_add_u32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_ADD_U32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_ADD_U32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100000000 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_add_u32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_ADD_U32.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_ADD_U32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100000000 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_add_u32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_ADD_U32.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_ADD_U32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100000000 sdst_16:7=sdst 1111111111111111 }" "asm"="s_add_u32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_ADD_U32.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_SUB_U32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100000001 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_sub_u32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_SUB_U32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_SUB_U32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100000001 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_sub_u32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_SUB_U32.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_SUB_U32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100000001 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_sub_u32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_SUB_U32.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_SUB_U32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100000001 sdst_16:7=sdst 1111111111111111 }" "asm"="s_sub_u32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_SUB_U32.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_ADD_I32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100000010 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_add_i32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_ADD_I32.sem" "in"="ssrc0 ssrc1 ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_ADD_I32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100000010 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_add_i32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_ADD_I32.sem" "in"="lit ssrc1 lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_ADD_I32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100000010 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_add_i32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_ADD_I32.sem" "in"="ssrc0 lit ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_ADD_I32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100000010 sdst_16:7=sdst 1111111111111111 }" "asm"="s_add_i32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_ADD_I32.sem" "in"="lit lit lit lit" "out"="sdst scc" {
  ret void
}
define void @S_SUB_I32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100000011 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_sub_i32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_SUB_I32.sem" "in"="ssrc0 ssrc1 ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_SUB_I32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100000011 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_sub_i32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_SUB_I32.sem" "in"="lit ssrc1 lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_SUB_I32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100000011 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_sub_i32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_SUB_I32.sem" "in"="ssrc0 lit ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_SUB_I32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100000011 sdst_16:7=sdst 1111111111111111 }" "asm"="s_sub_i32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_SUB_I32.sem" "in"="lit lit lit lit" "out"="sdst scc" {
  ret void
}
define void @S_ADDC_U32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100000100 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_addc_u32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_ADDC_U32.sem" "in"="ssrc0 ssrc1 scc" "out"="sdst scc" {
  ret void
}
define void @S_ADDC_U32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100000100 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_addc_u32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_ADDC_U32.sem" "in"="lit ssrc1 scc" "out"="sdst scc" {
  ret void
}
define void @S_ADDC_U32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100000100 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_addc_u32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_ADDC_U32.sem" "in"="ssrc0 lit scc" "out"="sdst scc" {
  ret void
}
define void @S_ADDC_U32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100000100 sdst_16:7=sdst 1111111111111111 }" "asm"="s_addc_u32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_ADDC_U32.sem" "in"="lit lit scc" "out"="sdst scc" {
  ret void
}
define void @S_SUBB_U32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100000101 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_subb_u32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_SUBB_U32.sem" "in"="ssrc0 ssrc1 scc" "out"="sdst scc" {
  ret void
}
define void @S_SUBB_U32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100000101 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_subb_u32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_SUBB_U32.sem" "in"="lit ssrc1 scc" "out"="sdst scc" {
  ret void
}
define void @S_SUBB_U32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100000101 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_subb_u32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_SUBB_U32.sem" "in"="ssrc0 lit scc" "out"="sdst scc" {
  ret void
}
define void @S_SUBB_U32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100000101 sdst_16:7=sdst 1111111111111111 }" "asm"="s_subb_u32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_SUBB_U32.sem" "in"="lit lit scc" "out"="sdst scc" {
  ret void
}
define void @S_MIN_I32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100000110 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_min_i32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_MIN_I32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_MIN_I32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100000110 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_min_i32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_MIN_I32.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_MIN_I32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100000110 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_min_i32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_MIN_I32.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_MIN_I32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100000110 sdst_16:7=sdst 1111111111111111 }" "asm"="s_min_i32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_MIN_I32.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_MIN_U32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100000111 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_min_u32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_MIN_U32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_MIN_U32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100000111 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_min_u32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_MIN_U32.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_MIN_U32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100000111 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_min_u32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_MIN_U32.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_MIN_U32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100000111 sdst_16:7=sdst 1111111111111111 }" "asm"="s_min_u32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_MIN_U32.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_MAX_I32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100001000 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_max_i32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_MAX_I32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_MAX_I32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100001000 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_max_i32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_MAX_I32.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_MAX_I32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100001000 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_max_i32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_MAX_I32.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_MAX_I32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100001000 sdst_16:7=sdst 1111111111111111 }" "asm"="s_max_i32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_MAX_I32.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_MAX_U32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100001001 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_max_u32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_MAX_U32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_MAX_U32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100001001 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_max_u32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_MAX_U32.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_MAX_U32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100001001 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_max_u32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_MAX_U32.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_MAX_U32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100001001 sdst_16:7=sdst 1111111111111111 }" "asm"="s_max_u32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_MAX_U32.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_CSELECT_B32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100001010 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_cselect_b32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_CSELECT_B32.sem" "in"="scc ssrc0 ssrc1" "out"="sdst" {
  ret void
}
define void @S_CSELECT_B32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100001010 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_cselect_b32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_CSELECT_B32.sem" "in"="scc lit ssrc1" "out"="sdst" {
  ret void
}
define void @S_CSELECT_B32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100001010 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_cselect_b32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_CSELECT_B32.sem" "in"="scc ssrc0 lit" "out"="sdst" {
  ret void
}
define void @S_CSELECT_B32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100001010 sdst_16:7=sdst 1111111111111111 }" "asm"="s_cselect_b32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_CSELECT_B32.sem" "in"="scc lit lit" "out"="sdst" {
  ret void
}
define void @S_CSELECT_B64.SOP2.lit.lit_1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100001011 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_cselect_b64 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_CSELECT_B64.sem" "in"="scc ssrc0 lit" "out"="sdst" {
  ret void
}
define void @S_CSELECT_B64.SOP2.lit.lit_0_lit_1(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100001011 sdst_16:7=sdst 1111111111111111 }" "asm"="s_cselect_b64 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_CSELECT_B64.sem" "in"="scc lit lit" "out"="sdst" {
  ret void
}
define void @S_AND_B32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100001100 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_and_b32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_AND_B32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_AND_B32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100001100 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_and_b32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_AND_B32.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_AND_B32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100001100 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_and_b32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_AND_B32.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_AND_B32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100001100 sdst_16:7=sdst 1111111111111111 }" "asm"="s_and_b32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_AND_B32.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_AND_B64.SOP2.lit.lit_1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100001101 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_and_b64 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_AND_B64.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_AND_B64.SOP2.lit.lit_0_lit_1(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100001101 sdst_16:7=sdst 1111111111111111 }" "asm"="s_and_b64 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_AND_B64.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_OR_B32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100001110 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_or_b32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_OR_B32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_OR_B32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100001110 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_or_b32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_OR_B32.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_OR_B32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100001110 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_or_b32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_OR_B32.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_OR_B32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100001110 sdst_16:7=sdst 1111111111111111 }" "asm"="s_or_b32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_OR_B32.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_OR_B64.SOP2.lit.lit_1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100001111 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_or_b64 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_OR_B64.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_OR_B64.SOP2.lit.lit_0_lit_1(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100001111 sdst_16:7=sdst 1111111111111111 }" "asm"="s_or_b64 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_OR_B64.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_XOR_B32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100010000 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_xor_b32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_XOR_B32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_XOR_B32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100010000 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_xor_b32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_XOR_B32.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_XOR_B32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100010000 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_xor_b32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_XOR_B32.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_XOR_B32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100010000 sdst_16:7=sdst 1111111111111111 }" "asm"="s_xor_b32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_XOR_B32.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_XOR_B64.SOP2.lit.lit_1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100010001 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_xor_b64 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_XOR_B64.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_XOR_B64.SOP2.lit.lit_0_lit_1(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100010001 sdst_16:7=sdst 1111111111111111 }" "asm"="s_xor_b64 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_XOR_B64.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_ANDN2_B32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100010010 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_andn2_b32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_ANDN2_B32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_ANDN2_B32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100010010 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_andn2_b32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_ANDN2_B32.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_ANDN2_B32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100010010 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_andn2_b32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_ANDN2_B32.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_ANDN2_B32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100010010 sdst_16:7=sdst 1111111111111111 }" "asm"="s_andn2_b32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_ANDN2_B32.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_ANDN2_B64.SOP2.lit.lit_1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100010011 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_andn2_b64 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_ANDN2_B64.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_ANDN2_B64.SOP2.lit.lit_0_lit_1(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100010011 sdst_16:7=sdst 1111111111111111 }" "asm"="s_andn2_b64 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_ANDN2_B64.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_ORN2_B32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100010100 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_orn2_b32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_ORN2_B32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_ORN2_B32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100010100 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_orn2_b32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_ORN2_B32.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_ORN2_B32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100010100 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_orn2_b32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_ORN2_B32.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_ORN2_B32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100010100 sdst_16:7=sdst 1111111111111111 }" "asm"="s_orn2_b32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_ORN2_B32.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_ORN2_B64.SOP2.lit.lit_1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100010101 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_orn2_b64 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_ORN2_B64.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_ORN2_B64.SOP2.lit.lit_0_lit_1(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100010101 sdst_16:7=sdst 1111111111111111 }" "asm"="s_orn2_b64 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_ORN2_B64.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_NAND_B32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100010110 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_nand_b32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_NAND_B32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_NAND_B32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100010110 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_nand_b32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_NAND_B32.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_NAND_B32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100010110 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_nand_b32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_NAND_B32.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_NAND_B32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100010110 sdst_16:7=sdst 1111111111111111 }" "asm"="s_nand_b32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_NAND_B32.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_NAND_B64.SOP2.lit.lit_1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100010111 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_nand_b64 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_NAND_B64.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_NAND_B64.SOP2.lit.lit_0_lit_1(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100010111 sdst_16:7=sdst 1111111111111111 }" "asm"="s_nand_b64 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_NAND_B64.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_NOR_B32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100011000 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_nor_b32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_NOR_B32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_NOR_B32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100011000 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_nor_b32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_NOR_B32.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_NOR_B32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100011000 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_nor_b32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_NOR_B32.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_NOR_B32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100011000 sdst_16:7=sdst 1111111111111111 }" "asm"="s_nor_b32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_NOR_B32.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_NOR_B64.SOP2.lit.lit_1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100011001 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_nor_b64 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_NOR_B64.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_NOR_B64.SOP2.lit.lit_0_lit_1(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100011001 sdst_16:7=sdst 1111111111111111 }" "asm"="s_nor_b64 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_NOR_B64.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_XNOR_B32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100011010 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_xnor_b32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_XNOR_B32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_XNOR_B32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100011010 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_xnor_b32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_XNOR_B32.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_XNOR_B32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100011010 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_xnor_b32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_XNOR_B32.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_XNOR_B32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100011010 sdst_16:7=sdst 1111111111111111 }" "asm"="s_xnor_b32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_XNOR_B32.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_XNOR_B64.SOP2.lit.lit_1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100011011 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_xnor_b64 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_XNOR_B64.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_XNOR_B64.SOP2.lit.lit_0_lit_1(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100011011 sdst_16:7=sdst 1111111111111111 }" "asm"="s_xnor_b64 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_XNOR_B64.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_LSHL_B32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100011100 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_lshl_b32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_LSHL_B32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_LSHL_B32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100011100 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_lshl_b32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_LSHL_B32.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_LSHL_B32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100011100 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_lshl_b32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_LSHL_B32.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_LSHL_B32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100011100 sdst_16:7=sdst 1111111111111111 }" "asm"="s_lshl_b32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_LSHL_B32.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_LSHL_B64.SOP2(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100011101 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_lshl_b64 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_LSHL_B64.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_LSHL_B64.SOP2.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100011101 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_lshl_b64 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_LSHL_B64.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_LSHL_B64.SOP2.lit.lit_1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100011101 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_lshl_b64 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_LSHL_B64.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_LSHL_B64.SOP2.lit.lit_0_lit_1(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100011101 sdst_16:7=sdst 1111111111111111 }" "asm"="s_lshl_b64 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_LSHL_B64.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_LSHR_B32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100011110 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_lshr_b32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_LSHR_B32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_LSHR_B32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100011110 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_lshr_b32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_LSHR_B32.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_LSHR_B32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100011110 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_lshr_b32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_LSHR_B32.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_LSHR_B32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100011110 sdst_16:7=sdst 1111111111111111 }" "asm"="s_lshr_b32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_LSHR_B32.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_LSHR_B64.SOP2(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100011111 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_lshr_b64 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_LSHR_B64.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_LSHR_B64.SOP2.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100011111 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_lshr_b64 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_LSHR_B64.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_LSHR_B64.SOP2.lit.lit_1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100011111 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_lshr_b64 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_LSHR_B64.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_LSHR_B64.SOP2.lit.lit_0_lit_1(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100011111 sdst_16:7=sdst 1111111111111111 }" "asm"="s_lshr_b64 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_LSHR_B64.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_ASHR_I32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100100000 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_ashr_i32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_ASHR_I32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_ASHR_I32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100100000 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_ashr_i32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_ASHR_I32.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_ASHR_I32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100100000 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_ashr_i32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_ASHR_I32.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_ASHR_I32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100100000 sdst_16:7=sdst 1111111111111111 }" "asm"="s_ashr_i32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_ASHR_I32.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_ASHR_I64.SOP2(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100100001 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_ashr_i64 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_ASHR_I64.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_ASHR_I64.SOP2.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100100001 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_ashr_i64 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_ASHR_I64.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_ASHR_I64.SOP2.lit.lit_1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100100001 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_ashr_i64 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_ASHR_I64.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_ASHR_I64.SOP2.lit.lit_0_lit_1(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100100001 sdst_16:7=sdst 1111111111111111 }" "asm"="s_ashr_i64 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_ASHR_I64.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_BFM_B32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100100010 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_bfm_b32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_BFM_B32.sem" "in"="ssrc0 ssrc1" "out"="sdst" {
  ret void
}
define void @S_BFM_B32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100100010 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_bfm_b32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_BFM_B32.sem" "in"="lit ssrc1" "out"="sdst" {
  ret void
}
define void @S_BFM_B32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100100010 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_bfm_b32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_BFM_B32.sem" "in"="ssrc0 lit" "out"="sdst" {
  ret void
}
define void @S_BFM_B32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100100010 sdst_16:7=sdst 1111111111111111 }" "asm"="s_bfm_b32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_BFM_B32.sem" "in"="lit lit" "out"="sdst" {
  ret void
}
define void @S_BFM_B64.SOP2(i32 "enum"="e4" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100100011 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_bfm_b64 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_BFM_B64.sem" "in"="ssrc0 ssrc1" "out"="sdst" {
  ret void
}
define void @S_BFM_B64.SOP2.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100100011 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_bfm_b64 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_BFM_B64.sem" "in"="lit ssrc1" "out"="sdst" {
  ret void
}
define void @S_BFM_B64.SOP2.lit.lit_1(i32 "enum"="e4" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100100011 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_bfm_b64 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_BFM_B64.sem" "in"="ssrc0 lit" "out"="sdst" {
  ret void
}
define void @S_BFM_B64.SOP2.lit.lit_0_lit_1(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100100011 sdst_16:7=sdst 1111111111111111 }" "asm"="s_bfm_b64 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_BFM_B64.sem" "in"="lit lit" "out"="sdst" {
  ret void
}
define void @S_MUL_I32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100100100 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_mul_i32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_MUL_I32.sem" "in"="ssrc0 ssrc1" "out"="sdst" {
  ret void
}
define void @S_MUL_I32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100100100 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_mul_i32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_MUL_I32.sem" "in"="lit ssrc1" "out"="sdst" {
  ret void
}
define void @S_MUL_I32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100100100 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_mul_i32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_MUL_I32.sem" "in"="ssrc0 lit" "out"="sdst" {
  ret void
}
define void @S_MUL_I32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100100100 sdst_16:7=sdst 1111111111111111 }" "asm"="s_mul_i32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_MUL_I32.sem" "in"="lit lit" "out"="sdst" {
  ret void
}
define void @S_BFE_U32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100100101 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_bfe_u32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_BFE_U32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_BFE_U32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100100101 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_bfe_u32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_BFE_U32.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_BFE_U32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100100101 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_bfe_u32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_BFE_U32.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_BFE_U32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100100101 sdst_16:7=sdst 1111111111111111 }" "asm"="s_bfe_u32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_BFE_U32.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_BFE_I32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100100110 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_bfe_i32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_BFE_I32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_BFE_I32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100100110 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_bfe_i32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_BFE_I32.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_BFE_I32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100100110 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_bfe_i32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_BFE_I32.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_BFE_I32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100100110 sdst_16:7=sdst 1111111111111111 }" "asm"="s_bfe_i32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_BFE_I32.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_BFE_U64.SOP2(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100100111 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_bfe_u64 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_BFE_U64.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_BFE_U64.SOP2.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100100111 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_bfe_u64 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_BFE_U64.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_BFE_U64.SOP2.lit.lit_1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100100111 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_bfe_u64 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_BFE_U64.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_BFE_U64.SOP2.lit.lit_0_lit_1(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100100111 sdst_16:7=sdst 1111111111111111 }" "asm"="s_bfe_u64 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_BFE_U64.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_BFE_I64.SOP2(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100101000 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_bfe_i64 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_BFE_I64.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_BFE_I64.SOP2.lit.lit_0(i32 "enum"="e4" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100101000 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_bfe_i64 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_BFE_I64.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_BFE_I64.SOP2.lit.lit_1(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100101000 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_bfe_i64 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_BFE_I64.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_BFE_I64.SOP2.lit.lit_0_lit_1(i32 "enum"="e4" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) literal_32:32=lit 100101000 sdst_16:7=sdst 1111111111111111 }" "asm"="s_bfe_i64 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_BFE_I64.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_CBRANCH_G_FORK.SOP2(i32 "enum"="e4" %ssrc0, i32 "enum"="e4" %ssrc1) "enc"="1001010010000000 ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0" "asm"="s_cbranch_g_fork {ssrc0}, {ssrc1}" "asmonly" {
  ret void
}
define void @S_ABSDIFF_I32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100101010 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_absdiff_i32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_ABSDIFF_I32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_ABSDIFF_I32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100101010 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_absdiff_i32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_ABSDIFF_I32.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_ABSDIFF_I32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100101010 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_absdiff_i32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_ABSDIFF_I32.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_ABSDIFF_I32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100101010 sdst_16:7=sdst 1111111111111111 }" "asm"="s_absdiff_i32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_ABSDIFF_I32.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_RFE_RESTORE_B64.SOP2(i32 "enum"="e4" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 1001010110000000 ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_rfe_restore_b64 {ssrc0}, {ssrc1}" "asmonly" {
  ret void
}
define void @S_MUL_HI_U32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100101100 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_mul_hi_u32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_MUL_HI_U32.sem" "in"="ssrc0 ssrc1" "out"="sdst" {
  ret void
}
define void @S_MUL_HI_U32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100101100 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_mul_hi_u32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_MUL_HI_U32.sem" "in"="lit ssrc1" "out"="sdst" {
  ret void
}
define void @S_MUL_HI_U32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100101100 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_mul_hi_u32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_MUL_HI_U32.sem" "in"="ssrc0 lit" "out"="sdst" {
  ret void
}
define void @S_MUL_HI_U32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100101100 sdst_16:7=sdst 1111111111111111 }" "asm"="s_mul_hi_u32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_MUL_HI_U32.sem" "in"="lit lit" "out"="sdst" {
  ret void
}
define void @S_MUL_HI_I32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100101101 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_mul_hi_i32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_MUL_HI_I32.sem" "in"="ssrc0 ssrc1" "out"="sdst" {
  ret void
}
define void @S_MUL_HI_I32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100101101 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_mul_hi_i32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_MUL_HI_I32.sem" "in"="lit ssrc1" "out"="sdst" {
  ret void
}
define void @S_MUL_HI_I32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100101101 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_mul_hi_i32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_MUL_HI_I32.sem" "in"="ssrc0 lit" "out"="sdst" {
  ret void
}
define void @S_MUL_HI_I32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100101101 sdst_16:7=sdst 1111111111111111 }" "asm"="s_mul_hi_i32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_MUL_HI_I32.sem" "in"="lit lit" "out"="sdst" {
  ret void
}
define void @S_LSHL1_ADD_U32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100101110 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_lshl1_add_u32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_LSHL1_ADD_U32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_LSHL1_ADD_U32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100101110 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_lshl1_add_u32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_LSHL1_ADD_U32.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_LSHL1_ADD_U32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100101110 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_lshl1_add_u32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_LSHL1_ADD_U32.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_LSHL1_ADD_U32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100101110 sdst_16:7=sdst 1111111111111111 }" "asm"="s_lshl1_add_u32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_LSHL1_ADD_U32.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_LSHL2_ADD_U32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100101111 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_lshl2_add_u32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_LSHL2_ADD_U32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_LSHL2_ADD_U32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100101111 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_lshl2_add_u32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_LSHL2_ADD_U32.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_LSHL2_ADD_U32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100101111 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_lshl2_add_u32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_LSHL2_ADD_U32.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_LSHL2_ADD_U32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100101111 sdst_16:7=sdst 1111111111111111 }" "asm"="s_lshl2_add_u32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_LSHL2_ADD_U32.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_LSHL3_ADD_U32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100110000 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_lshl3_add_u32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_LSHL3_ADD_U32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_LSHL3_ADD_U32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100110000 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_lshl3_add_u32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_LSHL3_ADD_U32.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_LSHL3_ADD_U32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100110000 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_lshl3_add_u32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_LSHL3_ADD_U32.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_LSHL3_ADD_U32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100110000 sdst_16:7=sdst 1111111111111111 }" "asm"="s_lshl3_add_u32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_LSHL3_ADD_U32.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_LSHL4_ADD_U32.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100110001 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_lshl4_add_u32 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_LSHL4_ADD_U32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_LSHL4_ADD_U32.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100110001 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_lshl4_add_u32 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_LSHL4_ADD_U32.sem" "in"="lit ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_LSHL4_ADD_U32.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100110001 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_lshl4_add_u32 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_LSHL4_ADD_U32.sem" "in"="ssrc0 lit" "out"="sdst scc" {
  ret void
}
define void @S_LSHL4_ADD_U32.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100110001 sdst_16:7=sdst 1111111111111111 }" "asm"="s_lshl4_add_u32 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_LSHL4_ADD_U32.sem" "in"="lit lit" "out"="sdst scc" {
  ret void
}
define void @S_PACK_LL_B32_B16.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100110010 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_pack_ll_b32_b16 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_PACK_LL_B32_B16.sem" "in"="ssrc1 ssrc0" "out"="sdst" {
  ret void
}
define void @S_PACK_LL_B32_B16.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit<65536) if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100110010 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_pack_ll_b32_b16 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_PACK_LL_B32_B16.sem" "in"="ssrc1 lit" "out"="sdst" {
  ret void
}
define void @S_PACK_LL_B32_B16.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100110010 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_pack_ll_b32_b16 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_PACK_LL_B32_B16.sem" "in"="lit ssrc0" "out"="sdst" {
  ret void
}
define void @S_PACK_LL_B32_B16.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100110010 sdst_16:7=sdst 1111111111111111 }" "asm"="s_pack_ll_b32_b16 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_PACK_LL_B32_B16.sem" "in"="lit lit" "out"="sdst" {
  ret void
}
define void @S_PACK_LH_B32_B16.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100110011 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_pack_lh_b32_b16 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_PACK_LH_B32_B16.sem" "in"="ssrc1 ssrc0" "out"="sdst" {
  ret void
}
define void @S_PACK_LH_B32_B16.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit<65536) if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100110011 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_pack_lh_b32_b16 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_PACK_LH_B32_B16.sem" "in"="ssrc1 lit" "out"="sdst" {
  ret void
}
define void @S_PACK_LH_B32_B16.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100110011 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_pack_lh_b32_b16 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_PACK_LH_B32_B16.sem" "in"="lit ssrc0" "out"="sdst" {
  ret void
}
define void @S_PACK_LH_B32_B16.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100110011 sdst_16:7=sdst 1111111111111111 }" "asm"="s_pack_lh_b32_b16 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_PACK_LH_B32_B16.sem" "in"="lit lit" "out"="sdst" {
  ret void
}
define void @S_PACK_HH_B32_B16.SOP2(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 100110100 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_pack_hh_b32_b16 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_PACK_HH_B32_B16.sem" "in"="ssrc1 ssrc0" "out"="sdst" {
  ret void
}
define void @S_PACK_HH_B32_B16.SOP2.lit.lit_0(i32 "enum"="e14" %sdst, i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 100110100 sdst_16:7=sdst ssrc1_8:8=ssrc1 11111111 }" "asm"="s_pack_hh_b32_b16 {sdst}, {lit:h32}, {ssrc1}" "asmonly" "sem"="S_PACK_HH_B32_B16.sem" "in"="ssrc1 lit" "out"="sdst" {
  ret void
}
define void @S_PACK_HH_B32_B16.SOP2.lit.lit_1(i32 "enum"="e14" %sdst, i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 100110100 sdst_16:7=sdst 11111111 ssrc0_0:8=ssrc0 }" "asm"="s_pack_hh_b32_b16 {sdst}, {ssrc0}, {lit:h32}" "asmonly" "sem"="S_PACK_HH_B32_B16.sem" "in"="lit ssrc0" "out"="sdst" {
  ret void
}
define void @S_PACK_HH_B32_B16.SOP2.lit.lit_0_lit_1(i32 "enum"="e14" %sdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) literal_32:32=lit 100110100 sdst_16:7=sdst 1111111111111111 }" "asm"="s_pack_hh_b32_b16 {sdst}, {lit:h32}, {lit:h32}" "asmonly" "sem"="S_PACK_HH_B32_B16.sem" "in"="lit lit" "out"="sdst" {
  ret void
}
define void @S_CMP_EQ_I32.SOPC(i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 1011111100000000 ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_eq_i32 {ssrc0}, {ssrc1}" "asmonly" "sem"="S_CMP_EQ_I32.sem" "in"="ssrc0 ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_EQ_I32.SOPC.lit.lit_0(i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 1011111100000000 ssrc1_8:8=ssrc1 11111111 }" "asm"="s_cmp_eq_i32 {lit:h32}, {ssrc1}" "asmonly" "sem"="S_CMP_EQ_I32.sem" "in"="lit ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_EQ_I32.SOPC.lit.lit_1(i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 101111110000000011111111 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_eq_i32 {ssrc0}, {lit:h32}" "asmonly" "sem"="S_CMP_EQ_I32.sem" "in"="ssrc0 lit" "out"="scc" {
  ret void
}
define void @S_CMP_EQ_I32.SOPC.lit.lit_0_lit_1(i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) literal_32:32=lit 10111111000000001111111111111111 }" "asm"="s_cmp_eq_i32 {lit:h32}, {lit:h32}" "asmonly" "sem"="S_CMP_EQ_I32.sem" "in"="lit lit" "out"="scc" {
  ret void
}
define void @S_CMP_LG_I32.SOPC(i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 1011111100000001 ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_lg_i32 {ssrc0}, {ssrc1}" "asmonly" "sem"="S_CMP_LG_I32.sem" "in"="ssrc0 ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_LG_I32.SOPC.lit.lit_0(i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 1011111100000001 ssrc1_8:8=ssrc1 11111111 }" "asm"="s_cmp_lg_i32 {lit:h32}, {ssrc1}" "asmonly" "sem"="S_CMP_LG_I32.sem" "in"="lit ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_LG_I32.SOPC.lit.lit_1(i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 101111110000000111111111 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_lg_i32 {ssrc0}, {lit:h32}" "asmonly" "sem"="S_CMP_LG_I32.sem" "in"="ssrc0 lit" "out"="scc" {
  ret void
}
define void @S_CMP_LG_I32.SOPC.lit.lit_0_lit_1(i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) literal_32:32=lit 10111111000000011111111111111111 }" "asm"="s_cmp_lg_i32 {lit:h32}, {lit:h32}" "asmonly" "sem"="S_CMP_LG_I32.sem" "in"="lit lit" "out"="scc" {
  ret void
}
define void @S_CMP_GT_I32.SOPC(i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 1011111100000010 ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_gt_i32 {ssrc0}, {ssrc1}" "asmonly" "sem"="S_CMP_GT_I32.sem" "in"="ssrc0 ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_GT_I32.SOPC.lit.lit_0(i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 1011111100000010 ssrc1_8:8=ssrc1 11111111 }" "asm"="s_cmp_gt_i32 {lit:h32}, {ssrc1}" "asmonly" "sem"="S_CMP_GT_I32.sem" "in"="lit ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_GT_I32.SOPC.lit.lit_1(i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 101111110000001011111111 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_gt_i32 {ssrc0}, {lit:h32}" "asmonly" "sem"="S_CMP_GT_I32.sem" "in"="ssrc0 lit" "out"="scc" {
  ret void
}
define void @S_CMP_GT_I32.SOPC.lit.lit_0_lit_1(i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) literal_32:32=lit 10111111000000101111111111111111 }" "asm"="s_cmp_gt_i32 {lit:h32}, {lit:h32}" "asmonly" "sem"="S_CMP_GT_I32.sem" "in"="lit lit" "out"="scc" {
  ret void
}
define void @S_CMP_GE_I32.SOPC(i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 1011111100000011 ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_ge_i32 {ssrc0}, {ssrc1}" "asmonly" "sem"="S_CMP_GE_I32.sem" "in"="ssrc0 ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_GE_I32.SOPC.lit.lit_0(i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 1011111100000011 ssrc1_8:8=ssrc1 11111111 }" "asm"="s_cmp_ge_i32 {lit:h32}, {ssrc1}" "asmonly" "sem"="S_CMP_GE_I32.sem" "in"="lit ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_GE_I32.SOPC.lit.lit_1(i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 101111110000001111111111 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_ge_i32 {ssrc0}, {lit:h32}" "asmonly" "sem"="S_CMP_GE_I32.sem" "in"="ssrc0 lit" "out"="scc" {
  ret void
}
define void @S_CMP_GE_I32.SOPC.lit.lit_0_lit_1(i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) literal_32:32=lit 10111111000000111111111111111111 }" "asm"="s_cmp_ge_i32 {lit:h32}, {lit:h32}" "asmonly" "sem"="S_CMP_GE_I32.sem" "in"="lit lit" "out"="scc" {
  ret void
}
define void @S_CMP_LT_I32.SOPC(i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 1011111100000100 ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_lt_i32 {ssrc0}, {ssrc1}" "asmonly" "sem"="S_CMP_LT_I32.sem" "in"="ssrc0 ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_LT_I32.SOPC.lit.lit_0(i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 1011111100000100 ssrc1_8:8=ssrc1 11111111 }" "asm"="s_cmp_lt_i32 {lit:h32}, {ssrc1}" "asmonly" "sem"="S_CMP_LT_I32.sem" "in"="lit ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_LT_I32.SOPC.lit.lit_1(i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 101111110000010011111111 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_lt_i32 {ssrc0}, {lit:h32}" "asmonly" "sem"="S_CMP_LT_I32.sem" "in"="ssrc0 lit" "out"="scc" {
  ret void
}
define void @S_CMP_LT_I32.SOPC.lit.lit_0_lit_1(i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) literal_32:32=lit 10111111000001001111111111111111 }" "asm"="s_cmp_lt_i32 {lit:h32}, {lit:h32}" "asmonly" "sem"="S_CMP_LT_I32.sem" "in"="lit lit" "out"="scc" {
  ret void
}
define void @S_CMP_LE_I32.SOPC(i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 1011111100000101 ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_le_i32 {ssrc0}, {ssrc1}" "asmonly" "sem"="S_CMP_LE_I32.sem" "in"="ssrc0 ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_LE_I32.SOPC.lit.lit_0(i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 1011111100000101 ssrc1_8:8=ssrc1 11111111 }" "asm"="s_cmp_le_i32 {lit:h32}, {ssrc1}" "asmonly" "sem"="S_CMP_LE_I32.sem" "in"="lit ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_LE_I32.SOPC.lit.lit_1(i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 101111110000010111111111 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_le_i32 {ssrc0}, {lit:h32}" "asmonly" "sem"="S_CMP_LE_I32.sem" "in"="ssrc0 lit" "out"="scc" {
  ret void
}
define void @S_CMP_LE_I32.SOPC.lit.lit_0_lit_1(i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) literal_32:32=lit 10111111000001011111111111111111 }" "asm"="s_cmp_le_i32 {lit:h32}, {lit:h32}" "asmonly" "sem"="S_CMP_LE_I32.sem" "in"="lit lit" "out"="scc" {
  ret void
}
define void @S_CMP_EQ_U32.SOPC(i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 1011111100000110 ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_eq_u32 {ssrc0}, {ssrc1}" "asmonly" "sem"="S_CMP_EQ_U32.sem" "in"="ssrc0 ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_EQ_U32.SOPC.lit.lit_0(i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 1011111100000110 ssrc1_8:8=ssrc1 11111111 }" "asm"="s_cmp_eq_u32 {lit:h32}, {ssrc1}" "asmonly" "sem"="S_CMP_EQ_U32.sem" "in"="lit ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_EQ_U32.SOPC.lit.lit_1(i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 101111110000011011111111 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_eq_u32 {ssrc0}, {lit:h32}" "asmonly" "sem"="S_CMP_EQ_U32.sem" "in"="ssrc0 lit" "out"="scc" {
  ret void
}
define void @S_CMP_EQ_U32.SOPC.lit.lit_0_lit_1(i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) literal_32:32=lit 10111111000001101111111111111111 }" "asm"="s_cmp_eq_u32 {lit:h32}, {lit:h32}" "asmonly" "sem"="S_CMP_EQ_U32.sem" "in"="lit lit" "out"="scc" {
  ret void
}
define void @S_CMP_LG_U32.SOPC(i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 1011111100000111 ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_lg_u32 {ssrc0}, {ssrc1}" "asmonly" "sem"="S_CMP_LG_U32.sem" "in"="ssrc0 ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_LG_U32.SOPC.lit.lit_0(i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 1011111100000111 ssrc1_8:8=ssrc1 11111111 }" "asm"="s_cmp_lg_u32 {lit:h32}, {ssrc1}" "asmonly" "sem"="S_CMP_LG_U32.sem" "in"="lit ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_LG_U32.SOPC.lit.lit_1(i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 101111110000011111111111 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_lg_u32 {ssrc0}, {lit:h32}" "asmonly" "sem"="S_CMP_LG_U32.sem" "in"="ssrc0 lit" "out"="scc" {
  ret void
}
define void @S_CMP_LG_U32.SOPC.lit.lit_0_lit_1(i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) literal_32:32=lit 10111111000001111111111111111111 }" "asm"="s_cmp_lg_u32 {lit:h32}, {lit:h32}" "asmonly" "sem"="S_CMP_LG_U32.sem" "in"="lit lit" "out"="scc" {
  ret void
}
define void @S_CMP_GT_U32.SOPC(i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 1011111100001000 ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_gt_u32 {ssrc0}, {ssrc1}" "asmonly" "sem"="S_CMP_GT_U32.sem" "in"="ssrc0 ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_GT_U32.SOPC.lit.lit_0(i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 1011111100001000 ssrc1_8:8=ssrc1 11111111 }" "asm"="s_cmp_gt_u32 {lit:h32}, {ssrc1}" "asmonly" "sem"="S_CMP_GT_U32.sem" "in"="lit ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_GT_U32.SOPC.lit.lit_1(i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 101111110000100011111111 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_gt_u32 {ssrc0}, {lit:h32}" "asmonly" "sem"="S_CMP_GT_U32.sem" "in"="ssrc0 lit" "out"="scc" {
  ret void
}
define void @S_CMP_GT_U32.SOPC.lit.lit_0_lit_1(i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) literal_32:32=lit 10111111000010001111111111111111 }" "asm"="s_cmp_gt_u32 {lit:h32}, {lit:h32}" "asmonly" "sem"="S_CMP_GT_U32.sem" "in"="lit lit" "out"="scc" {
  ret void
}
define void @S_CMP_GE_U32.SOPC(i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 1011111100001001 ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_ge_u32 {ssrc0}, {ssrc1}" "asmonly" "sem"="S_CMP_GE_U32.sem" "in"="ssrc0 ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_GE_U32.SOPC.lit.lit_0(i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 1011111100001001 ssrc1_8:8=ssrc1 11111111 }" "asm"="s_cmp_ge_u32 {lit:h32}, {ssrc1}" "asmonly" "sem"="S_CMP_GE_U32.sem" "in"="lit ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_GE_U32.SOPC.lit.lit_1(i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 101111110000100111111111 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_ge_u32 {ssrc0}, {lit:h32}" "asmonly" "sem"="S_CMP_GE_U32.sem" "in"="ssrc0 lit" "out"="scc" {
  ret void
}
define void @S_CMP_GE_U32.SOPC.lit.lit_0_lit_1(i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) literal_32:32=lit 10111111000010011111111111111111 }" "asm"="s_cmp_ge_u32 {lit:h32}, {lit:h32}" "asmonly" "sem"="S_CMP_GE_U32.sem" "in"="lit lit" "out"="scc" {
  ret void
}
define void @S_CMP_LT_U32.SOPC(i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 1011111100001010 ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_lt_u32 {ssrc0}, {ssrc1}" "asmonly" "sem"="S_CMP_LT_U32.sem" "in"="ssrc0 ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_LT_U32.SOPC.lit.lit_0(i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 1011111100001010 ssrc1_8:8=ssrc1 11111111 }" "asm"="s_cmp_lt_u32 {lit:h32}, {ssrc1}" "asmonly" "sem"="S_CMP_LT_U32.sem" "in"="lit ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_LT_U32.SOPC.lit.lit_1(i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 101111110000101011111111 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_lt_u32 {ssrc0}, {lit:h32}" "asmonly" "sem"="S_CMP_LT_U32.sem" "in"="ssrc0 lit" "out"="scc" {
  ret void
}
define void @S_CMP_LT_U32.SOPC.lit.lit_0_lit_1(i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) literal_32:32=lit 10111111000010101111111111111111 }" "asm"="s_cmp_lt_u32 {lit:h32}, {lit:h32}" "asmonly" "sem"="S_CMP_LT_U32.sem" "in"="lit lit" "out"="scc" {
  ret void
}
define void @S_CMP_LE_U32.SOPC(i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 1011111100001011 ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_le_u32 {ssrc0}, {ssrc1}" "asmonly" "sem"="S_CMP_LE_U32.sem" "in"="ssrc0 ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_LE_U32.SOPC.lit.lit_0(i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 1011111100001011 ssrc1_8:8=ssrc1 11111111 }" "asm"="s_cmp_le_u32 {lit:h32}, {ssrc1}" "asmonly" "sem"="S_CMP_LE_U32.sem" "in"="lit ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_LE_U32.SOPC.lit.lit_1(i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 101111110000101111111111 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_le_u32 {ssrc0}, {lit:h32}" "asmonly" "sem"="S_CMP_LE_U32.sem" "in"="ssrc0 lit" "out"="scc" {
  ret void
}
define void @S_CMP_LE_U32.SOPC.lit.lit_0_lit_1(i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) literal_32:32=lit 10111111000010111111111111111111 }" "asm"="s_cmp_le_u32 {lit:h32}, {lit:h32}" "asmonly" "sem"="S_CMP_LE_U32.sem" "in"="lit lit" "out"="scc" {
  ret void
}
define void @S_BITCMP0_B32.SOPC(i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 1011111100001100 ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_bitcmp0_b32 {ssrc0}, {ssrc1}" "asmonly" "sem"="S_BITCMP0_B32.sem" "in"="ssrc0 ssrc1" "out"="scc" {
  ret void
}
define void @S_BITCMP0_B32.SOPC.lit.lit_0(i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 1011111100001100 ssrc1_8:8=ssrc1 11111111 }" "asm"="s_bitcmp0_b32 {lit:h32}, {ssrc1}" "asmonly" "sem"="S_BITCMP0_B32.sem" "in"="lit ssrc1" "out"="scc" {
  ret void
}
define void @S_BITCMP0_B32.SOPC.lit.lit_1(i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 101111110000110011111111 ssrc0_0:8=ssrc0 }" "asm"="s_bitcmp0_b32 {ssrc0}, {lit:h32}" "asmonly" "sem"="S_BITCMP0_B32.sem" "in"="ssrc0 lit" "out"="scc" {
  ret void
}
define void @S_BITCMP0_B32.SOPC.lit.lit_0_lit_1(i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) literal_32:32=lit 10111111000011001111111111111111 }" "asm"="s_bitcmp0_b32 {lit:h32}, {lit:h32}" "asmonly" "sem"="S_BITCMP0_B32.sem" "in"="lit lit" "out"="scc" {
  ret void
}
define void @S_BITCMP1_B32.SOPC(i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 1011111100001101 ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_bitcmp1_b32 {ssrc0}, {ssrc1}" "asmonly" "sem"="S_BITCMP1_B32.sem" "in"="ssrc0 ssrc1" "out"="scc" {
  ret void
}
define void @S_BITCMP1_B32.SOPC.lit.lit_0(i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 1011111100001101 ssrc1_8:8=ssrc1 11111111 }" "asm"="s_bitcmp1_b32 {lit:h32}, {ssrc1}" "asmonly" "sem"="S_BITCMP1_B32.sem" "in"="lit ssrc1" "out"="scc" {
  ret void
}
define void @S_BITCMP1_B32.SOPC.lit.lit_1(i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 101111110000110111111111 ssrc0_0:8=ssrc0 }" "asm"="s_bitcmp1_b32 {ssrc0}, {lit:h32}" "asmonly" "sem"="S_BITCMP1_B32.sem" "in"="ssrc0 lit" "out"="scc" {
  ret void
}
define void @S_BITCMP1_B32.SOPC.lit.lit_0_lit_1(i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) literal_32:32=lit 10111111000011011111111111111111 }" "asm"="s_bitcmp1_b32 {lit:h32}, {lit:h32}" "asmonly" "sem"="S_BITCMP1_B32.sem" "in"="lit lit" "out"="scc" {
  ret void
}
define void @S_BITCMP0_B64.SOPC(i32 "enum"="e4" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 1011111100001110 ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_bitcmp0_b64 {ssrc0}, {ssrc1}" "asmonly" "sem"="S_BITCMP0_B64.sem" "in"="ssrc0 ssrc1" "out"="scc" {
  ret void
}
define void @S_BITCMP0_B64.SOPC.lit.lit_0(i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 1011111100001110 ssrc1_8:8=ssrc1 11111111 }" "asm"="s_bitcmp0_b64 {lit:h32}, {ssrc1}" "asmonly" "sem"="S_BITCMP0_B64.sem" "in"="lit ssrc1" "out"="scc" {
  ret void
}
define void @S_BITCMP0_B64.SOPC.lit.lit_1(i32 "enum"="e4" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) literal_32:32=lit 101111110000111011111111 ssrc0_0:8=ssrc0 }" "asm"="s_bitcmp0_b64 {ssrc0}, {lit:h32}" "asmonly" "sem"="S_BITCMP0_B64.sem" "in"="ssrc0 lit" "out"="scc" {
  ret void
}
define void @S_BITCMP0_B64.SOPC.lit.lit_0_lit_1(i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) literal_32:32=lit 10111111000011101111111111111111 }" "asm"="s_bitcmp0_b64 {lit:h32}, {lit:h32}" "asmonly" "sem"="S_BITCMP0_B64.sem" "in"="lit lit" "out"="scc" {
  ret void
}
define void @S_BITCMP1_B64.SOPC(i32 "enum"="e4" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 1011111100001111 ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_bitcmp1_b64 {ssrc0}, {ssrc1}" "asmonly" "sem"="S_BITCMP1_B64.sem" "in"="ssrc0 ssrc1" "out"="scc" {
  ret void
}
define void @S_BITCMP1_B64.SOPC.lit.lit_0(i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 1011111100001111 ssrc1_8:8=ssrc1 11111111 }" "asm"="s_bitcmp1_b64 {lit:h32}, {ssrc1}" "asmonly" "sem"="S_BITCMP1_B64.sem" "in"="lit ssrc1" "out"="scc" {
  ret void
}
define void @S_BITCMP1_B64.SOPC.lit.lit_1(i32 "enum"="e4" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) literal_32:32=lit 101111110000111111111111 ssrc0_0:8=ssrc0 }" "asm"="s_bitcmp1_b64 {ssrc0}, {lit:h32}" "asmonly" "sem"="S_BITCMP1_B64.sem" "in"="ssrc0 lit" "out"="scc" {
  ret void
}
define void @S_BITCMP1_B64.SOPC.lit.lit_0_lit_1(i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) literal_32:32=lit 10111111000011111111111111111111 }" "asm"="s_bitcmp1_b64 {lit:h32}, {lit:h32}" "asmonly" "sem"="S_BITCMP1_B64.sem" "in"="lit lit" "out"="scc" {
  ret void
}
define void @S_SETVSKIP.SOPC(i32 "enum"="e7" %ssrc0, i32 "enum"="e7" %ssrc1) "enc"="{ if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) 1011111100010000 ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_setvskip {ssrc0}, {ssrc1}" "asmonly" "sem"="S_SETVSKIP.sem" "in"="ssrc0 ssrc1" "out"="" {
  ret void
}
define void @S_SETVSKIP.SOPC.lit.lit_0(i64 "imm" %lit, i32 "enum"="e7" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc1<256)|(ssrc1>511)) if((ssrc1<2048)|(ssrc1>2172)) if((ssrc1<2174)|(ssrc1>2256)) if((ssrc1<2283)|(ssrc1>2296)) if((ssrc1<2299)|(ssrc1>2301)) if((ssrc1<2304)|(ssrc1>2559)) literal_32:32=lit 1011111100010000 ssrc1_8:8=ssrc1 11111111 }" "asm"="s_setvskip {lit:h32}, {ssrc1}" "asmonly" "sem"="S_SETVSKIP.sem" "in"="lit ssrc1" "out"="" {
  ret void
}
define void @S_SETVSKIP.SOPC.lit.lit_1(i32 "enum"="e7" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) literal_32:32=lit 101111110001000011111111 ssrc0_0:8=ssrc0 }" "asm"="s_setvskip {ssrc0}, {lit:h32}" "asmonly" "sem"="S_SETVSKIP.sem" "in"="ssrc0 lit" "out"="" {
  ret void
}
define void @S_SETVSKIP.SOPC.lit.lit_0_lit_1(i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) literal_32:32=lit 10111111000100001111111111111111 }" "asm"="s_setvskip {lit:h32}, {lit:h32}" "asmonly" "sem"="S_SETVSKIP.sem" "in"="lit lit" "out"="" {
  ret void
}
define void @S_SET_GPR_IDX_ON.SOPC(i32 "enum"="e7" %ssrc0, i32 "enum"="e15" %ssrc1) "enc"="{ if((ssrc0<256)|(ssrc0>511)) if((ssrc0<2048)|(ssrc0>2172)) if((ssrc0<2174)|(ssrc0>2256)) if((ssrc0<2283)|(ssrc0>2296)) if((ssrc0<2299)|(ssrc0>2301)) if((ssrc0<2304)|(ssrc0>2559)) 1011111100010001 ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_set_gpr_idx_on {ssrc0}, {ssrc1}" "asmonly" {
  ret void
}
define void @S_SET_GPR_IDX_ON.SOPC.lit.lit_0(i64 "imm" %lit, i32 "enum"="e15" %ssrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) literal_32:32=lit 1011111100010001 ssrc1_8:8=ssrc1 11111111 }" "asm"="s_set_gpr_idx_on {lit:h32}, {ssrc1}" "asmonly" {
  ret void
}
define void @S_CMP_EQ_U64.SOPC(i32 "enum"="e4" %ssrc0, i32 "enum"="e4" %ssrc1) "enc"="1011111100010010 ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0" "asm"="s_cmp_eq_u64 {ssrc0}, {ssrc1}" "asmonly" "sem"="S_CMP_EQ_U64.sem" "in"="ssrc0 ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_EQ_U64.SOPC.lit.lit_0(i64 "imm" %lit, i32 "enum"="e4" %ssrc1) "enc"="{ if(lit>64) literal_32:32=lit 1011111100010010 ssrc1_8:8=ssrc1 11111111 }" "asm"="s_cmp_eq_u64 {lit:h32}, {ssrc1}" "asmonly" "sem"="S_CMP_EQ_U64.sem" "in"="lit ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_EQ_U64.SOPC.lit.lit_1(i32 "enum"="e4" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) literal_32:32=lit 101111110001001011111111 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_eq_u64 {ssrc0}, {lit:h32}" "asmonly" "sem"="S_CMP_EQ_U64.sem" "in"="ssrc0 lit" "out"="scc" {
  ret void
}
define void @S_CMP_EQ_U64.SOPC.lit.lit_0_lit_1(i64 "imm" %lit) "enc"="{ if(lit>64) literal_32:32=lit 10111111000100101111111111111111 }" "asm"="s_cmp_eq_u64 {lit:h32}, {lit:h32}" "asmonly" "sem"="S_CMP_EQ_U64.sem" "in"="lit lit" "out"="scc" {
  ret void
}
define void @S_CMP_LG_U64.SOPC(i32 "enum"="e4" %ssrc0, i32 "enum"="e4" %ssrc1) "enc"="1011111100010011 ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0" "asm"="s_cmp_lg_u64 {ssrc0}, {ssrc1}" "asmonly" "sem"="S_CMP_LG_U64.sem" "in"="ssrc0 ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_LG_U64.SOPC.lit.lit_0(i64 "imm" %lit, i32 "enum"="e4" %ssrc1) "enc"="{ if(lit>64) literal_32:32=lit 1011111100010011 ssrc1_8:8=ssrc1 11111111 }" "asm"="s_cmp_lg_u64 {lit:h32}, {ssrc1}" "asmonly" "sem"="S_CMP_LG_U64.sem" "in"="lit ssrc1" "out"="scc" {
  ret void
}
define void @S_CMP_LG_U64.SOPC.lit.lit_1(i32 "enum"="e4" %ssrc0, i64 "imm" %lit) "enc"="{ if(lit>64) literal_32:32=lit 101111110001001111111111 ssrc0_0:8=ssrc0 }" "asm"="s_cmp_lg_u64 {ssrc0}, {lit:h32}" "asmonly" "sem"="S_CMP_LG_U64.sem" "in"="ssrc0 lit" "out"="scc" {
  ret void
}
define void @S_CMP_LG_U64.SOPC.lit.lit_0_lit_1(i64 "imm" %lit) "enc"="{ if(lit>64) literal_32:32=lit 10111111000100111111111111111111 }" "asm"="s_cmp_lg_u64 {lit:h32}, {lit:h32}" "asmonly" "sem"="S_CMP_LG_U64.sem" "in"="lit lit" "out"="scc" {
  ret void
}
define void @S_MOVK_I32.SOPK(i32 "enum"="e14" %sdst, i64 "imm" %simm16) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) 101100000 sdst_16:7=sdst simm16_0:16=simm16 }" "asm"="s_movk_i32 {sdst}, {simm16:h32}" "asmonly" "sem"="S_MOVK_I32.sem" "in"="simm16" "out"="sdst" {
  ret void
}
define void @S_CMOVK_I32.SOPK(i32 "enum"="e14" %sdst, i64 "imm" %simm16) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) 101100001 sdst_16:7=sdst simm16_0:16=simm16 }" "asm"="s_cmovk_i32 {sdst}, {simm16:h32}" "asmonly" "sem"="S_CMOVK_I32.sem" "in"="scc simm16 sdst" "out"="sdst" {
  ret void
}
define void @S_CMPK_EQ_I32.SOPK(i32 "enum"="e14" %sdst, i64 "imm" %simm16) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) 101100010 sdst_16:7=sdst simm16_0:16=simm16 }" "asm"="s_cmpk_eq_i32 {sdst}, {simm16:h32}" "asmonly" "sem"="S_CMPK_EQ_I32.sem" "in"="sdst simm16" "out"="scc" {
  ret void
}
define void @S_CMPK_LG_I32.SOPK(i32 "enum"="e14" %sdst, i64 "imm" %simm16) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) 101100011 sdst_16:7=sdst simm16_0:16=simm16 }" "asm"="s_cmpk_lg_i32 {sdst}, {simm16:h32}" "asmonly" "sem"="S_CMPK_LG_I32.sem" "in"="sdst simm16" "out"="scc" {
  ret void
}
define void @S_CMPK_GT_I32.SOPK(i32 "enum"="e14" %sdst, i64 "imm" %simm16) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) 101100100 sdst_16:7=sdst simm16_0:16=simm16 }" "asm"="s_cmpk_gt_i32 {sdst}, {simm16:h32}" "asmonly" "sem"="S_CMPK_GT_I32.sem" "in"="sdst simm16" "out"="scc" {
  ret void
}
define void @S_CMPK_GE_I32.SOPK(i32 "enum"="e14" %sdst, i64 "imm" %simm16) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) 101100101 sdst_16:7=sdst simm16_0:16=simm16 }" "asm"="s_cmpk_ge_i32 {sdst}, {simm16:h32}" "asmonly" "sem"="S_CMPK_GE_I32.sem" "in"="sdst simm16" "out"="scc" {
  ret void
}
define void @S_CMPK_LT_I32.SOPK(i32 "enum"="e14" %sdst, i64 "imm" %simm16) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) 101100110 sdst_16:7=sdst simm16_0:16=simm16 }" "asm"="s_cmpk_lt_i32 {sdst}, {simm16:h32}" "asmonly" "sem"="S_CMPK_LT_I32.sem" "in"="sdst simm16" "out"="scc" {
  ret void
}
define void @S_CMPK_LE_I32.SOPK(i32 "enum"="e14" %sdst, i64 "imm" %simm16) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) 101100111 sdst_16:7=sdst simm16_0:16=simm16 }" "asm"="s_cmpk_le_i32 {sdst}, {simm16:h32}" "asmonly" "sem"="S_CMPK_LE_I32.sem" "in"="sdst simm16" "out"="scc" {
  ret void
}
define void @S_CMPK_EQ_U32.SOPK(i32 "enum"="e14" %sdst, i64 "imm" %simm16) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) 101101000 sdst_16:7=sdst simm16_0:16=simm16 }" "asm"="s_cmpk_eq_u32 {sdst}, {simm16:h32}" "asmonly" "sem"="S_CMPK_EQ_U32.sem" "in"="sdst simm16" "out"="scc" {
  ret void
}
define void @S_CMPK_LG_U32.SOPK(i32 "enum"="e14" %sdst, i64 "imm" %simm16) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) 101101001 sdst_16:7=sdst simm16_0:16=simm16 }" "asm"="s_cmpk_lg_u32 {sdst}, {simm16:h32}" "asmonly" "sem"="S_CMPK_LG_U32.sem" "in"="sdst simm16" "out"="scc" {
  ret void
}
define void @S_CMPK_GT_U32.SOPK(i32 "enum"="e14" %sdst, i64 "imm" %simm16) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) 101101010 sdst_16:7=sdst simm16_0:16=simm16 }" "asm"="s_cmpk_gt_u32 {sdst}, {simm16:h32}" "asmonly" "sem"="S_CMPK_GT_U32.sem" "in"="sdst simm16" "out"="scc" {
  ret void
}
define void @S_CMPK_GE_U32.SOPK(i32 "enum"="e14" %sdst, i64 "imm" %simm16) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) 101101011 sdst_16:7=sdst simm16_0:16=simm16 }" "asm"="s_cmpk_ge_u32 {sdst}, {simm16:h32}" "asmonly" "sem"="S_CMPK_GE_U32.sem" "in"="sdst simm16" "out"="scc" {
  ret void
}
define void @S_CMPK_LT_U32.SOPK(i32 "enum"="e14" %sdst, i64 "imm" %simm16) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) 101101100 sdst_16:7=sdst simm16_0:16=simm16 }" "asm"="s_cmpk_lt_u32 {sdst}, {simm16:h32}" "asmonly" "sem"="S_CMPK_LT_U32.sem" "in"="sdst simm16" "out"="scc" {
  ret void
}
define void @S_CMPK_LE_U32.SOPK(i32 "enum"="e14" %sdst, i64 "imm" %simm16) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) 101101101 sdst_16:7=sdst simm16_0:16=simm16 }" "asm"="s_cmpk_le_u32 {sdst}, {simm16:h32}" "asmonly" "sem"="S_CMPK_LE_U32.sem" "in"="sdst simm16" "out"="scc" {
  ret void
}
define void @S_ADDK_I32.SOPK(i32 "enum"="e14" %sdst, i64 "imm" %simm16) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) 101101110 sdst_16:7=sdst simm16_0:16=simm16 }" "asm"="s_addk_i32 {sdst}, {simm16:h32}" "asmonly" "sem"="S_ADDK_I32.sem" "in"="sdst simm16" "out"="sdst scc" {
  ret void
}
define void @S_MULK_I32.SOPK(i32 "enum"="e14" %sdst, i64 "imm" %simm16) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) 101101111 sdst_16:7=sdst simm16_0:16=simm16 }" "asm"="s_mulk_i32 {sdst}, {simm16:h32}" "asmonly" "sem"="S_MULK_I32.sem" "in"="sdst simm16" "out"="sdst" {
  ret void
}
define void @S_CBRANCH_I_FORK.SOPK(i32 "enum"="e4" %sdst, i64 "imm" %simm16) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101110000 sdst_16:7=sdst simm16_0:16=simm16 }" "asm"="s_cbranch_i_fork {sdst}, {simm16}" "asmonly" {
  ret void
}
define void @S_CBRANCH_I_FORK.SOPK.label(i32 "enum"="e4" %sdst, ptr "label" %dest) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101110000 sdst_16:7=sdst simm16_0:s16=(dest-end)/4 }" "asm"="s_cbranch_i_fork {sdst}, {dest}" "asmonly" "nodecode" {
  ret void
}
define void @S_GETREG_B32.SOPK.0(i32 "enum"="e14" %sdst, i32 "enum"="e16" %hwreg) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) 101110001 sdst_16:7=sdst 1111100000 simm1606_0:6=hwreg }" "asm"="s_getreg_b32 {sdst}, {hwreg}" "asmonly" {
  ret void
}
define void @S_SETREG_B32.SOPK.0(i32 "enum"="e14" %sdst, i32 "enum"="e16" %hwreg) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((sdst<256)|(sdst>636)) if((sdst<638)|(sdst>720)) if((sdst<747)|(sdst>760)) if((sdst<763)|(sdst>765)) if((sdst<768)|(sdst>1023)) 101110010 sdst_16:7=sdst 1111100000 simm1606_0:6=hwreg }" "asm"="s_setreg_b32 {hwreg}, {sdst}" "asmonly" {
  ret void
}
define void @S_SETREG_IMM32_B32.SOPK.lit.0.hi(i64 "imm" %lit, i32 "enum"="e16" %hwreg) "enc"="{ if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if(lit>64) literal_32:32=lit 10111010000000001111100000 simm1606_0:6=hwreg }" "asm"="s_setreg_imm32_b32 {hwreg}, {lit:h32}" "asmonly" {
  ret void
}
define void @S_SETREG_IMM32_B32.SOPK.lit.1.hi(i64 "imm" %lit, i32 "enum"="e17" %hwreg, i64 "imm" %hw_offset, i64 "imm" %hw_size) "enc"="{ if((hw_offset!=0)|(hw_size!=31)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if(lit>64) literal_32:32=lit 1011101000000000 simm16115_11:5=hw_size simm1665_6:5=hw_offset simm1606_0:6=hwreg }" "asm"="s_setreg_imm32_b32 {hwreg}, {hw_offset}, {=hw_size+1}), {lit:h32}" "asmonly" {
  ret void
}
define void @S_CALL_B64.SOPK(i32 "enum"="e4" %sdst, i64 "imm" %simm16) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101110101 sdst_16:7=sdst simm16_0:16=simm16 }" "asm"="s_call_b64 {sdst}, {simm16}" "asmonly" "sem"="S_CALL_B64.sem" "in"="pc simm16" "out"="sdst pc" {
  ret void
}
define void @S_CALL_B64.SOPK.label(i32 "enum"="e4" %sdst, ptr "label" %dest) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 101110101 sdst_16:7=sdst simm16_0:s16=(dest-end)/4 }" "asm"="s_call_b64 {sdst}, {dest}" "asmonly" "nodecode" {
  ret void
}
define void @S_NOP.SOPP.lo(i64 "imm" %simm16) "enc"="{ if(simm16<=64) 1011111110000000 simm16_0:16=simm16 }" "asm"="s_nop {simm16}" "asmonly" "sem"="S_NOP.sem" "in"="" "out"="" {
  ret void
}
define void @S_NOP.SOPP.hi(i64 "imm" %simm16) "enc"="{ if(simm16>64) 1011111110000000 simm16_0:16=simm16 }" "asm"="s_nop {simm16:h32}" "asmonly" "sem"="S_NOP.sem" "in"="" "out"="" {
  ret void
}
define void @S_ENDPGM.SOPP() "enc"="10111111100000010000000000000000" "asm"="s_endpgm" "asmonly" "sem"="S_ENDPGM.sem" "in"="" "out"="halt" {
  ret void
}
define void @S_BRANCH.SOPP(i64 "imm" %simm16) "enc"="1011111110000010 simm16_0:16=simm16" "asm"="s_branch {simm16}" "asmonly" "sem"="S_BRANCH.sem" "in"="pc simm16" "out"="pc" {
  ret void
}
define void @S_BRANCH.SOPP.label(ptr "label" %dest) "enc"="1011111110000010 simm16_0:s16=(dest-end)/4" "asm"="s_branch {dest}" "asmonly" "nodecode" {
  ret void
}
define void @S_WAKEUP.SOPP() "enc"="10111111100000110000000000000000" "asm"="s_wakeup" "asmonly" "sem"="S_WAKEUP.sem" "in"="" "out"="" {
  ret void
}
define void @S_CBRANCH_SCC0.SOPP(i64 "imm" %simm16) "enc"="1011111110000100 simm16_0:16=simm16" "asm"="s_cbranch_scc0 {simm16}" "asmonly" "sem"="S_CBRANCH_SCC0.sem" "in"="scc pc simm16" "out"="pc" {
  ret void
}
define void @S_CBRANCH_SCC0.SOPP.label(ptr "label" %dest) "enc"="1011111110000100 simm16_0:s16=(dest-end)/4" "asm"="s_cbranch_scc0 {dest}" "asmonly" "nodecode" {
  ret void
}
define void @S_CBRANCH_SCC1.SOPP(i64 "imm" %simm16) "enc"="1011111110000101 simm16_0:16=simm16" "asm"="s_cbranch_scc1 {simm16}" "asmonly" "sem"="S_CBRANCH_SCC1.sem" "in"="scc pc simm16" "out"="pc" {
  ret void
}
define void @S_CBRANCH_SCC1.SOPP.label(ptr "label" %dest) "enc"="1011111110000101 simm16_0:s16=(dest-end)/4" "asm"="s_cbranch_scc1 {dest}" "asmonly" "nodecode" {
  ret void
}
define void @S_CBRANCH_VCCZ.SOPP(i64 "imm" %simm16) "enc"="1011111110000110 simm16_0:16=simm16" "asm"="s_cbranch_vccz {simm16}" "asmonly" "sem"="S_CBRANCH_VCCZ.sem" "in"="vcc pc simm16" "out"="pc" {
  ret void
}
define void @S_CBRANCH_VCCZ.SOPP.label(ptr "label" %dest) "enc"="1011111110000110 simm16_0:s16=(dest-end)/4" "asm"="s_cbranch_vccz {dest}" "asmonly" "nodecode" {
  ret void
}
define void @S_CBRANCH_VCCNZ.SOPP(i64 "imm" %simm16) "enc"="1011111110000111 simm16_0:16=simm16" "asm"="s_cbranch_vccnz {simm16}" "asmonly" "sem"="S_CBRANCH_VCCNZ.sem" "in"="vcc pc simm16" "out"="pc" {
  ret void
}
define void @S_CBRANCH_VCCNZ.SOPP.label(ptr "label" %dest) "enc"="1011111110000111 simm16_0:s16=(dest-end)/4" "asm"="s_cbranch_vccnz {dest}" "asmonly" "nodecode" {
  ret void
}
define void @S_CBRANCH_EXECZ.SOPP(i64 "imm" %simm16) "enc"="1011111110001000 simm16_0:16=simm16" "asm"="s_cbranch_execz {simm16}" "asmonly" "sem"="S_CBRANCH_EXECZ.sem" "in"="exec pc simm16" "out"="pc" {
  ret void
}
define void @S_CBRANCH_EXECZ.SOPP.label(ptr "label" %dest) "enc"="1011111110001000 simm16_0:s16=(dest-end)/4" "asm"="s_cbranch_execz {dest}" "asmonly" "nodecode" {
  ret void
}
define void @S_CBRANCH_EXECNZ.SOPP(i64 "imm" %simm16) "enc"="1011111110001001 simm16_0:16=simm16" "asm"="s_cbranch_execnz {simm16}" "asmonly" "sem"="S_CBRANCH_EXECNZ.sem" "in"="exec pc simm16" "out"="pc" {
  ret void
}
define void @S_CBRANCH_EXECNZ.SOPP.label(ptr "label" %dest) "enc"="1011111110001001 simm16_0:s16=(dest-end)/4" "asm"="s_cbranch_execnz {dest}" "asmonly" "nodecode" {
  ret void
}
define void @S_BARRIER.SOPP() "enc"="10111111100010100000000000000000" "asm"="s_barrier" "asmonly" "sem"="S_BARRIER.sem" "in"="" "out"="" {
  ret void
}
define void @S_SETKILL.SOPP.lo(i64 "imm" %simm16) "enc"="{ if(simm16<=64) 1011111110001011 simm16_0:16=simm16 }" "asm"="s_setkill {simm16}" "asmonly" {
  ret void
}
define void @S_SETKILL.SOPP.hi(i64 "imm" %simm16) "enc"="{ if(simm16>64) 1011111110001011 simm16_0:16=simm16 }" "asm"="s_setkill {simm16:h32}" "asmonly" {
  ret void
}
define void @S_SETHALT.SOPP.lo(i64 "imm" %simm16) "enc"="{ if(simm16<=64) 1011111110001101 simm16_0:16=simm16 }" "asm"="s_sethalt {simm16}" "asmonly" {
  ret void
}
define void @S_SETHALT.SOPP.hi(i64 "imm" %simm16) "enc"="{ if(simm16>64) 1011111110001101 simm16_0:16=simm16 }" "asm"="s_sethalt {simm16:h32}" "asmonly" {
  ret void
}
define void @S_SLEEP.SOPP.lo(i64 "imm" %simm16) "enc"="{ if(simm16<=64) 1011111110001110 simm16_0:16=simm16 }" "asm"="s_sleep {simm16}" "asmonly" "sem"="S_SLEEP.sem" "in"="" "out"="" {
  ret void
}
define void @S_SLEEP.SOPP.hi(i64 "imm" %simm16) "enc"="{ if(simm16>64) 1011111110001110 simm16_0:16=simm16 }" "asm"="s_sleep {simm16:h32}" "asmonly" {
  ret void
}
define void @S_SETPRIO.SOPP.lo(i64 "imm" %simm16) "enc"="{ if(simm16<=64) 1011111110001111 simm16_0:16=simm16 }" "asm"="s_setprio {simm16}" "asmonly" "sem"="S_SETPRIO.sem" "in"="" "out"="" {
  ret void
}
define void @S_SETPRIO.SOPP.hi(i64 "imm" %simm16) "enc"="{ if(simm16>64) 1011111110001111 simm16_0:16=simm16 }" "asm"="s_setprio {simm16:h32}" "asmonly" {
  ret void
}
define void @S_SENDMSG.SOPP.0(i32 "enum"="e18" %msg) "enc"="101111111001000000000000 simm1608_0:8=msg" "asm"="s_sendmsg {msg}" "asmonly" "sem"="S_SENDMSG.sem" "in"="" "out"="" {
  ret void
}
define void @S_SENDMSGHALT.SOPP.0(i32 "enum"="e18" %msg) "enc"="101111111001000100000000 simm1608_0:8=msg" "asm"="s_sendmsghalt {msg}" "asmonly" {
  ret void
}
define void @S_SENDMSGHALT.SOPP.1(i64 "imm" %simm16) "enc"="{ if(simm16>=256) if((simm16&255)!=1) if((simm16&255)!=2) if((simm16&255)!=3) if((simm16&255)!=5) if((simm16&255)!=6) if((simm16&255)!=9) if((simm16&255)!=128) if((simm16&255)!=129) if((simm16&255)!=130) if((simm16&255)!=131) if((simm16&255)!=132) if((simm16&255)!=133) if((simm16&255)!=134) 1011111110010001 simm16_0:16=simm16 }" "asm"="s_sendmsghalt {simm16}" "asmonly" {
  ret void
}
define void @S_TRAP.SOPP.lo(i64 "imm" %simm16) "enc"="{ if(simm16<=64) 1011111110010010 simm16_0:16=simm16 }" "asm"="s_trap {simm16}" "asmonly" {
  ret void
}
define void @S_TRAP.SOPP.hi(i64 "imm" %simm16) "enc"="{ if(simm16>64) 1011111110010010 simm16_0:16=simm16 }" "asm"="s_trap {simm16:h32}" "asmonly" {
  ret void
}
define void @S_ICACHE_INV.SOPP() "enc"="10111111100100110000000000000000" "asm"="s_icache_inv" "asmonly" "sem"="S_ICACHE_INV.sem" "in"="" "out"="" {
  ret void
}
define void @S_INCPERFLEVEL.SOPP.lo(i64 "imm" %simm16) "enc"="{ if(simm16<=64) 1011111110010100 simm16_0:16=simm16 }" "asm"="s_incperflevel {simm16}" "asmonly" "sem"="S_INCPERFLEVEL.sem" "in"="" "out"="" {
  ret void
}
define void @S_INCPERFLEVEL.SOPP.hi(i64 "imm" %simm16) "enc"="{ if(simm16>64) 1011111110010100 simm16_0:16=simm16 }" "asm"="s_incperflevel {simm16:h32}" "asmonly" {
  ret void
}
define void @S_DECPERFLEVEL.SOPP.lo(i64 "imm" %simm16) "enc"="{ if(simm16<=64) 1011111110010101 simm16_0:16=simm16 }" "asm"="s_decperflevel {simm16}" "asmonly" "sem"="S_DECPERFLEVEL.sem" "in"="" "out"="" {
  ret void
}
define void @S_DECPERFLEVEL.SOPP.hi(i64 "imm" %simm16) "enc"="{ if(simm16>64) 1011111110010101 simm16_0:16=simm16 }" "asm"="s_decperflevel {simm16:h32}" "asmonly" {
  ret void
}
define void @S_TTRACEDATA.SOPP() "enc"="10111111100101100000000000000000" "asm"="s_ttracedata" "asmonly" "sem"="S_TTRACEDATA.sem" "in"="" "out"="" {
  ret void
}
define void @S_CBRANCH_CDBGSYS.SOPP(i64 "imm" %simm16) "enc"="1011111110010111 simm16_0:16=simm16" "asm"="s_cbranch_cdbgsys {simm16}" "asmonly" {
  ret void
}
define void @S_CBRANCH_CDBGSYS.SOPP.label(ptr "label" %dest) "enc"="1011111110010111 simm16_0:s16=(dest-end)/4" "asm"="s_cbranch_cdbgsys {dest}" "asmonly" "nodecode" {
  ret void
}
define void @S_CBRANCH_CDBGUSER.SOPP(i64 "imm" %simm16) "enc"="1011111110011000 simm16_0:16=simm16" "asm"="s_cbranch_cdbguser {simm16}" "asmonly" {
  ret void
}
define void @S_CBRANCH_CDBGUSER.SOPP.label(ptr "label" %dest) "enc"="1011111110011000 simm16_0:s16=(dest-end)/4" "asm"="s_cbranch_cdbguser {dest}" "asmonly" "nodecode" {
  ret void
}
define void @S_CBRANCH_CDBGSYS_OR_USER.SOPP(i64 "imm" %simm16) "enc"="1011111110011001 simm16_0:16=simm16" "asm"="s_cbranch_cdbgsys_or_user {simm16}" "asmonly" {
  ret void
}
define void @S_CBRANCH_CDBGSYS_OR_USER.SOPP.label(ptr "label" %dest) "enc"="1011111110011001 simm16_0:s16=(dest-end)/4" "asm"="s_cbranch_cdbgsys_or_user {dest}" "asmonly" "nodecode" {
  ret void
}
define void @S_CBRANCH_CDBGSYS_AND_USER.SOPP(i64 "imm" %simm16) "enc"="1011111110011010 simm16_0:16=simm16" "asm"="s_cbranch_cdbgsys_and_user {simm16}" "asmonly" {
  ret void
}
define void @S_CBRANCH_CDBGSYS_AND_USER.SOPP.label(ptr "label" %dest) "enc"="1011111110011010 simm16_0:s16=(dest-end)/4" "asm"="s_cbranch_cdbgsys_and_user {dest}" "asmonly" "nodecode" {
  ret void
}
define void @S_ENDPGM_SAVED.SOPP() "enc"="10111111100110110000000000000000" "asm"="s_endpgm_saved" "asmonly" {
  ret void
}
define void @S_SET_GPR_IDX_OFF.SOPP() "enc"="10111111100111000000000000000000" "asm"="s_set_gpr_idx_off" "asmonly" {
  ret void
}
define void @S_ENDPGM_ORDERED_PS_DONE.SOPP() "enc"="10111111100111100000000000000000" "asm"="s_endpgm_ordered_ps_done" "asmonly" {
  ret void
}




















































































































































define void @S_WAITCNT.SOPP(i64 "imm" %simm16) "enc"="1011111110001100 simm16_0:16=simm16" "asm"="s_waitcnt {simm16}" "asmonly" "sem"="S_WAITCNT.sem" "in"="" "out"="" {
  ret void
}
define void @S_LOAD_DWORD.SMEM.imm(i32 "enum"="e5" %sdata, i32 "enum"="e8" %sbase, i32 "enum"="e9" %cpol, i64 "imm" %offset) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 00000000000 offset_32:s21=offset 110000000000001 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_load_dword {sdata}, {sbase}, {offset}{cpol}" "asmonly" "sem"="S_LOAD_DWORD.sem" "in"="smem_addr" "out"="sdata" {
  ret void
}
define void @S_LOAD_DWORDX2.SMEM.imm(i32 "enum"="e4" %sdata, i32 "enum"="e8" %sbase, i32 "enum"="e9" %cpol, i64 "imm" %offset) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 00000000000 offset_32:s21=offset 110000000000011 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_load_dwordx2 {sdata}, {sbase}, {offset}{cpol}" "asmonly" "sem"="S_LOAD_DWORDX2.sem" "in"="smem_addr" "out"="sdata" {
  ret void
}
define void @S_LOAD_DWORDX4.SMEM.imm(i32 "enum"="e10" %sdata, i32 "enum"="e8" %sbase, i32 "enum"="e9" %cpol, i64 "imm" %offset) "enc"="00000000000 offset_32:s21=offset 110000000000101 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase" "asm"="s_load_dwordx4 {sdata}, {sbase}, {offset}{cpol}" "asmonly" "sem"="S_LOAD_DWORDX4.sem" "in"="smem_addr" "out"="sdata" {
  ret void
}
define void @S_LOAD_DWORDX8.SMEM.imm(i32 "enum"="e11" %sdata, i32 "enum"="e8" %sbase, i32 "enum"="e9" %cpol, i64 "imm" %offset) "enc"="00000000000 offset_32:s21=offset 110000000000111 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase" "asm"="s_load_dwordx8 {sdata}, {sbase}, {offset}{cpol}" "asmonly" "sem"="S_LOAD_DWORDX8.sem" "in"="smem_addr" "out"="sdata" {
  ret void
}
define void @S_LOAD_DWORDX16.SMEM.imm(i32 "enum"="e12" %sdata, i32 "enum"="e8" %sbase, i32 "enum"="e9" %cpol, i64 "imm" %offset) "enc"="00000000000 offset_32:s21=offset 110000000001001 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase" "asm"="s_load_dwordx16 {sdata}, {sbase}, {offset}{cpol}" "asmonly" "sem"="S_LOAD_DWORDX16.sem" "in"="smem_addr" "out"="sdata" {
  ret void
}
define void @S_BUFFER_LOAD_DWORD.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase, i32 "enum"="e9" %cpol) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 00000000000000000000000000000000110000000010000 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_load_dword {sdata}, {sbase}, s0{cpol}" "asmonly" {
  ret void
}
define void @S_BUFFER_LOAD_DWORDX2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase, i32 "enum"="e9" %cpol) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 00000000000000000000000000000000110000000010010 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_load_dwordx2 {sdata}, {sbase}, s0{cpol}" "asmonly" {
  ret void
}
define void @S_BUFFER_LOAD_DWORDX4.SMEM(i32 "enum"="e10" %sdata, i32 "enum"="e64" %sbase, i32 "enum"="e9" %cpol) "enc"="00000000000000000000000000000000110000000010100 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase" "asm"="s_buffer_load_dwordx4 {sdata}, {sbase}, s0{cpol}" "asmonly" {
  ret void
}
define void @S_BUFFER_LOAD_DWORDX8.SMEM(i32 "enum"="e11" %sdata, i32 "enum"="e64" %sbase, i32 "enum"="e9" %cpol) "enc"="00000000000000000000000000000000110000000010110 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase" "asm"="s_buffer_load_dwordx8 {sdata}, {sbase}, s0{cpol}" "asmonly" {
  ret void
}
define void @S_BUFFER_LOAD_DWORDX16.SMEM(i32 "enum"="e12" %sdata, i32 "enum"="e64" %sbase, i32 "enum"="e9" %cpol) "enc"="00000000000000000000000000000000110000000011000 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase" "asm"="s_buffer_load_dwordx16 {sdata}, {sbase}, s0{cpol}" "asmonly" {
  ret void
}
define void @S_BUFFER_STORE_DWORD.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase, i32 "enum"="e9" %cpol) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 00000000000000000000000000000000110000000110000 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_store_dword {sdata}, {sbase}, s0{cpol}" "asmonly" {
  ret void
}
define void @S_BUFFER_STORE_DWORDX2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase, i32 "enum"="e9" %cpol) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 00000000000000000000000000000000110000000110010 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_store_dwordx2 {sdata}, {sbase}, s0{cpol}" "asmonly" {
  ret void
}
define void @S_BUFFER_STORE_DWORDX4.SMEM(i32 "enum"="e10" %sdata, i32 "enum"="e64" %sbase, i32 "enum"="e9" %cpol) "enc"="00000000000000000000000000000000110000000110100 glc_16:1=cpol 000 sdata_6:7=sdata sbase_0:6=sbase" "asm"="s_buffer_store_dwordx4 {sdata}, {sbase}, s0{cpol}" "asmonly" {
  ret void
}
define void @S_ATC_PROBE_BUFFER.SMEM(i32 "enum"="e13" %sdata, i32 "enum"="e64" %sbase) "enc"="000000000000000000000000000000001100000010011100000 sdata_6:7=sdata sbase_0:6=sbase" "asm"="s_atc_probe_buffer {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_SWAP.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100000100000000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_swap {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_SWAP.SMEM.glc(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100000100000001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_swap {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_CMPSWAP.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000100000100000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_cmpswap {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_CMPSWAP.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000100000101000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_cmpswap {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_ADD.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100000100001000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_add {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_ADD.SMEM.glc(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100000100001001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_add {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_SUB.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100000100001100000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_sub {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_SUB.SMEM.glc(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100000100001101000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_sub {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_SMIN.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100000100010000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_smin {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_SMIN.SMEM.glc(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100000100010001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_smin {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_UMIN.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100000100010100000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_umin {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_UMIN.SMEM.glc(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100000100010101000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_umin {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_SMAX.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100000100011000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_smax {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_SMAX.SMEM.glc(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100000100011001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_smax {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_UMAX.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100000100011100000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_umax {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_UMAX.SMEM.glc(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100000100011101000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_umax {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_AND.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100000100100000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_and {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_AND.SMEM.glc(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100000100100001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_and {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_OR.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100000100100100000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_or {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_OR.SMEM.glc(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100000100100101000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_or {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_XOR.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100000100101000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_xor {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_XOR.SMEM.glc(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100000100101001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_xor {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_INC.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100000100101100000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_inc {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_INC.SMEM.glc(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100000100101101000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_inc {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_DEC.SMEM(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100000100110000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_dec {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_DEC.SMEM.glc(i32 "enum"="e5" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=124) if((sdata<126)|(sdata>127)) 000000000000000000000000000000001100000100110001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_dec {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_SWAP_X2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000110000000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_swap_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_SWAP_X2.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000110000001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_swap_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_CMPSWAP_X2.SMEM(i32 "enum"="e10" %sdata, i32 "enum"="e64" %sbase) "enc"="000000000000000000000000000000001100000110000100000 sdata_6:7=sdata sbase_0:6=sbase" "asm"="s_buffer_atomic_cmpswap_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_CMPSWAP_X2.SMEM.glc(i32 "enum"="e10" %sdata, i32 "enum"="e64" %sbase) "enc"="000000000000000000000000000000001100000110000101000 sdata_6:7=sdata sbase_0:6=sbase" "asm"="s_buffer_atomic_cmpswap_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_ADD_X2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000110001000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_add_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_ADD_X2.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000110001001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_add_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_SUB_X2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000110001100000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_sub_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_SUB_X2.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000110001101000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_sub_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_SMIN_X2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000110010000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_smin_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_SMIN_X2.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000110010001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_smin_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_UMIN_X2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000110010100000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_umin_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_UMIN_X2.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000110010101000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_umin_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_SMAX_X2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000110011000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_smax_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_SMAX_X2.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000110011001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_smax_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_UMAX_X2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000110011100000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_umax_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_UMAX_X2.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000110011101000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_umax_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_AND_X2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000110100000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_and_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_AND_X2.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000110100001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_and_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_OR_X2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000110100100000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_or_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_OR_X2.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000110100101000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_or_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_XOR_X2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000110101000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_xor_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_XOR_X2.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000110101001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_xor_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_INC_X2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000110101100000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_inc_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_INC_X2.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000110101101000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_inc_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_DEC_X2.SMEM(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000110110000000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_dec_x2 {sdata}, {sbase}, s0" "asmonly" {
  ret void
}
define void @S_BUFFER_ATOMIC_DEC_X2.SMEM.glc(i32 "enum"="e4" %sdata, i32 "enum"="e64" %sbase) "enc"="{ if(sdata!=126) if((sdata<128)|(sdata>208)) if((sdata<235)|(sdata>248)) if((sdata<251)|(sdata>253)) 000000000000000000000000000000001100000110110001000 sdata_6:7=sdata sbase_0:6=sbase }" "asm"="s_buffer_atomic_dec_x2 {sdata}, {sbase}, s0 glc" "asmonly" {
  ret void
}
define void @S_CSELECT_B64.SOP2(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i32 "enum"="e4" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 100001011 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_cselect_b64 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_CSELECT_B64.sem" "in"="scc ssrc0 ssrc1" "out"="sdst" {
  ret void
}
define void @S_AND_B64.SOP2(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i32 "enum"="e4" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 100001101 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_and_b64 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_AND_B64.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_OR_B64.SOP2(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i32 "enum"="e4" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 100001111 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_or_b64 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_OR_B64.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_XOR_B64.SOP2(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i32 "enum"="e4" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 100010001 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_xor_b64 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_XOR_B64.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_ANDN2_B64.SOP2(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i32 "enum"="e4" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 100010011 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_andn2_b64 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_ANDN2_B64.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_ORN2_B64.SOP2(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i32 "enum"="e4" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 100010101 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_orn2_b64 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_ORN2_B64.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_NAND_B64.SOP2(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i32 "enum"="e4" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 100010111 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_nand_b64 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_NAND_B64.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_NOR_B64.SOP2(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i32 "enum"="e4" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 100011001 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_nor_b64 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_NOR_B64.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define void @S_XNOR_B64.SOP2(i32 "enum"="e4" %sdst, i32 "enum"="e4" %ssrc0, i32 "enum"="e4" %ssrc1) "enc"="{ if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) 100011011 sdst_16:7=sdst ssrc1_8:8=ssrc1 ssrc0_0:8=ssrc0 }" "asm"="s_xnor_b64 {sdst}, {ssrc0}, {ssrc1}" "asmonly" "sem"="S_XNOR_B64.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" {
  ret void
}
define { i32 } @S_LOAD_DWORD.sem(i64 %ADDR_u64) {
  %t1 = inttoptr i64 %ADDR_u64 to ptr 
  %t2 = load i32, ptr %t1 
  %t3 = and i32 0, 0 
  %t4 = or i32 %t3, %t2 
  %t5 = insertvalue { i32 } undef, i32 %t4, 0 
  ret { i32 } %t5
}

define { i64 } @S_LOAD_DWORDX2.sem(i64 %ADDR_u64) {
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

define { i128 } @S_LOAD_DWORDX4.sem(i64 %ADDR_u64) {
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

define { i256 } @S_LOAD_DWORDX8.sem(i64 %ADDR_u64) {
  %t1 = inttoptr i64 %ADDR_u64 to ptr 
  %t2 = load i32, ptr %t1 
  %t3 = zext i32 %t2 to i256 
  %t4 = and i256 0, 115792089237316195423570985008687907853269984665640564039457584007908834672640 
  %t5 = or i256 %t4, %t3 
  %t6 = zext i32 4 to i64 
  %t7 = add i64 %ADDR_u64, %t6 
  %t8 = inttoptr i64 %t7 to ptr 
  %t9 = load i32, ptr %t8 
  %t10 = zext i32 %t9 to i256 
  %t11 = and i256 %t5, 115792089237316195423570985008687907853269984665640564039439137263843715055615 
  %t12 = shl i256 %t10, 32 
  %t13 = or i256 %t11, %t12 
  %t14 = zext i32 8 to i64 
  %t15 = add i64 %ADDR_u64, %t14 
  %t16 = inttoptr i64 %t15 to ptr 
  %t17 = load i32, ptr %t16 
  %t18 = zext i32 %t17 to i256 
  %t19 = and i256 %t13, 115792089237316195423570985008687907853269984665561335876961766414393295241215 
  %t20 = shl i256 %t18, 64 
  %t21 = or i256 %t19, %t20 
  %t22 = zext i32 12 to i64 
  %t23 = add i64 %ADDR_u64, %t22 
  %t24 = inttoptr i64 %t23 to ptr 
  %t25 = load i32, ptr %t24 
  %t26 = zext i32 %t25 to i256 
  %t27 = and i256 %t21, 115792089237316195423570985008687907852929702298798853738508473738074905378815 
  %t28 = shl i256 %t26, 96 
  %t29 = or i256 %t27, %t28 
  %t30 = zext i32 16 to i64 
  %t31 = add i64 %ADDR_u64, %t30 
  %t32 = inttoptr i64 %t31 to ptr 
  %t33 = load i32, ptr %t32 
  %t34 = zext i32 %t33 to i256 
  %t35 = and i256 %t29, 115792089237316195423570985007226406216279364114357817670204675595688965308415 
  %t36 = shl i256 %t34, 128 
  %t37 = or i256 %t35, %t36 
  %t38 = zext i32 20 to i64 
  %t39 = add i64 %ADDR_u64, %t38 
  %t40 = inttoptr i64 %t39 to ptr 
  %t41 = load i32, ptr %t40 
  %t42 = zext i32 %t41 to i256 
  %t43 = and i256 %t37, 115792089237316195417293883274762728726765098160636582456071511583105027670015 
  %t44 = shl i256 %t42, 160 
  %t45 = or i256 %t43, %t44 
  %t46 = zext i32 24 to i64 
  %t47 = add i64 %ADDR_u64, %t46 
  %t48 = inttoptr i64 %t47 to ptr 
  %t49 = load i32, ptr %t48 
  %t50 = zext i32 %t49 to i256 
  %t51 = and i256 %t45, 115792089210356248762697446949407573530086143415211086033019366971273553903615 
  %t52 = shl i256 %t50, 192 
  %t53 = or i256 %t51, %t52 
  %t54 = zext i32 28 to i64 
  %t55 = add i64 %ADDR_u64, %t54 
  %t56 = inttoptr i64 %t55 to ptr 
  %t57 = load i32, ptr %t56 
  %t58 = zext i32 %t57 to i256 
  %t59 = and i256 %t53, 26959946667150639794667015087019630673637144422540572481103610249215 
  %t60 = shl i256 %t58, 224 
  %t61 = or i256 %t59, %t60 
  %t62 = insertvalue { i256 } undef, i256 %t61, 0 
  ret { i256 } %t62
}

define { i512 } @S_LOAD_DWORDX16.sem(i64 %ADDR_u64) {
  %t1 = inttoptr i64 %ADDR_u64 to ptr 
  %t2 = load i32, ptr %t1 
  %t3 = zext i32 %t2 to i512 
  %t4 = and i512 0, 13407807929942597099574024998205846127479365820592393377723561443721764030073546976801874298166903427690031858186486050853753882811946569946433644711116800 
  %t5 = or i512 %t4, %t3 
  %t6 = zext i32 4 to i64 
  %t7 = add i64 %ADDR_u64, %t6 
  %t8 = inttoptr i64 %t7 to ptr 
  %t9 = load i32, ptr %t8 
  %t10 = zext i32 %t9 to i512 
  %t11 = and i512 %t5, 13407807929942597099574024998205846127479365820592393377723561443721764030073546976801874298166903427690031858186486050853753882811946551499689579591499775 
  %t12 = shl i512 %t10, 32 
  %t13 = or i512 %t11, %t12 
  %t14 = zext i32 8 to i64 
  %t15 = add i64 %ADDR_u64, %t14 
  %t16 = inttoptr i64 %t15 to ptr 
  %t17 = load i32, ptr %t16 
  %t18 = zext i32 %t17 to i512 
  %t19 = and i512 %t13, 13407807929942597099574024998205846127479365820592393377723561443721764030073546976801874298166903427690031858186486050853753803583784074128840129171685375 
  %t20 = shl i512 %t18, 64 
  %t21 = or i512 %t19, %t20 
  %t22 = zext i32 12 to i64 
  %t23 = add i64 %ADDR_u64, %t22 
  %t24 = inttoptr i64 %t23 to ptr 
  %t25 = load i32, ptr %t24 
  %t26 = zext i32 %t25 to i512 
  %t27 = and i512 %t21, 13407807929942597099574024998205846127479365820592393377723561443721764030073546976801874298166903427690031858186485710571387041101645620836163810781822975 
  %t28 = shl i512 %t26, 96 
  %t29 = or i512 %t27, %t28 
  %t30 = zext i32 16 to i64 
  %t31 = add i64 %ADDR_u64, %t30 
  %t32 = inttoptr i64 %t31 to ptr 
  %t33 = load i32, ptr %t32 
  %t34 = zext i32 %t33 to i512 
  %t35 = and i512 %t29, 13407807929942597099574024998205846127479365820592393377723561443721764030073546976801874298166903427690030396684849060233202600065577317038021424841752575 
  %t36 = shl i512 %t34, 128 
  %t37 = or i512 %t35, %t36 
  %t38 = zext i32 20 to i64 
  %t39 = add i64 %ADDR_u64, %t38 
  %t40 = inttoptr i64 %t39 to ptr 
  %t41 = load i32, ptr %t40 
  %t42 = zext i32 %t41 to i512 
  %t43 = and i512 %t37, 13407807929942597099574024998205846127479365820592393377723561443721764030073546976801874298166897150588297933007359545967248878830363183874008840904114175 
  %t44 = shl i512 %t42, 160 
  %t45 = or i512 %t43, %t44 
  %t46 = zext i32 24 to i64 
  %t47 = add i64 %ADDR_u64, %t46 
  %t48 = inttoptr i64 %t47 to ptr 
  %t49 = load i32, ptr %t48 
  %t50 = zext i32 %t49 to i512 
  %t51 = and i512 %t45, 13407807929942597099574024998205846127479365820592393377723561443721764030073546976801847338220242554151972577852162867012503453333940131729397009430347775 
  %t52 = shl i512 %t50, 192 
  %t53 = or i512 %t51, %t52 
  %t54 = zext i32 28 to i64 
  %t55 = add i64 %ADDR_u64, %t54 
  %t56 = inttoptr i64 %t55 to ptr 
  %t57 = load i32, ptr %t56 
  %t58 = zext i32 %t57 to i512 
  %t59 = and i512 %t53, 13407807929942597099574024998205846127479365820592393377723561443721764030073431184712663941918147007344817837293719800499761879392329652934906839486693375 
  %t60 = shl i512 %t58, 224 
  %t61 = or i512 %t59, %t60 
  %t62 = zext i32 32 to i64 
  %t63 = add i64 %ADDR_u64, %t62 
  %t64 = inttoptr i64 %t63 to ptr 
  %t65 = load i32, ptr %t64 
  %t66 = zext i32 %t65 to i512 
  %t67 = and i512 %t61, 13407807929942597099574024998205846127479365820592393377723561443721266706837252982248956232114180177834940089943541973120979059399092868033429028760190975 
  %t68 = shl i512 %t66, 256 
  %t69 = or i512 %t67, %t68 
  %t70 = zext i32 36 to i64 
  %t71 = add i64 %ADDR_u64, %t70 
  %t72 = inttoptr i64 %t71 to ptr 
  %t73 = load i32, ptr %t72 
  %t74 = zext i32 %t73 to i512 
  %t75 = and i512 %t69, 13407807929942597099574024998205846127479365820592393377721425456686340443227561741737860128300447544007775661567336356963372127063059088893423220294680575 
  %t76 = shl i512 %t74, 288 
  %t77 = or i512 %t75, %t76 
  %t78 = zext i32 40 to i64 
  %t79 = add i64 %ADDR_u64, %t78 
  %t80 = inttoptr i64 %t79 to ptr 
  %t81 = load i32, ptr %t80 
  %t82 = zext i32 %t81 to i512 
  %t83 = and i512 %t77, 13407807929942597099574024998205846127479365820583219383261737144711241656574733650744857590324833007717438155598885400957222163305447136284016108346802175 
  %t84 = shl i512 %t82, 320 
  %t85 = or i512 %t83, %t84 
  %t86 = zext i32 44 to i64 
  %t87 = add i64 %ADDR_u64, %t86 
  %t88 = inttoptr i64 %t87 to ptr 
  %t89 = load i32, ptr %t88 
  %t90 = zext i32 %t89 to i512 
  %t91 = and i512 %t85, 13407807929942597099574024998205846127439963814405172892975242689668063699849675585294595111455628258780736491772536531746693555789341728518067523761995775 
  %t92 = shl i512 %t90, 352 
  %t93 = or i512 %t91, %t92 
  %t94 = zext i32 48 to i64 
  %t95 = add i64 %ADDR_u64, %t94 
  %t96 = inttoptr i64 %t95 to ptr 
  %t97 = load i32, ptr %t96 
  %t98 = zext i32 %t97 to i512 
  %t99 = and i512 %t93, 13407807929942597099574024998036615799508464185457097538079451097625836045039770723935469653244603838537781875426734823592601036145848135308834297270501375 
  %t100 = shl i512 %t98, 384 
  %t101 = or i512 %t99, %t100 
  %t102 = zext i32 52 to i64 
  %t103 = add i64 %ADDR_u64, %t102 
  %t104 = inttoptr i64 %t103 to ptr 
  %t105 = load i32, ptr %t104 
  %t106 = zext i32 %t105 to i512 
  %t107 = and i512 %t101, 13407807929942597098847186274079469564940345654036079162226309469230517568630912769758105101643753386920336512003970923165558474126663742291305027103358975 
  %t108 = shl i512 %t106, 416 
  %t109 = or i512 %t107, %t108 
  %t110 = zext i32 56 to i64 
  %t111 = add i64 %ADDR_u64, %t110 
  %t112 = inttoptr i64 %t111 to ptr 
  %t113 = load i32, ptr %t112 
  %t114 = zext i32 %t113 to i512 
  %t115 = and i512 %t109, 13407807926820848549984871491119855788235523322731799769412231653549925130729665437162747966159995247952730937740422685293109781522764772200679965328408575 
  %t116 = shl i512 %t114, 448 
  %t117 = or i512 %t115, %t116 
  %t118 = zext i32 60 to i64 
  %t119 = add i64 %ADDR_u64, %t118 
  %t120 = inttoptr i64 %t119 to ptr 
  %t121 = load i32, ptr %t120 
  %t122 = zext i32 %t121 to i512 
  %t123 = and i512 %t117, 3121748550315992231381597229793166305748598142664971150859156959625371738819765620120306103063491971159826931121406622895447975679288285306290175 
  %t124 = shl i512 %t122, 480 
  %t125 = or i512 %t123, %t124 
  %t126 = insertvalue { i512 } undef, i512 %t125, 0 
  ret { i512 } %t126
}

define void @S_DCACHE_INV.sem() {
  ret void
}

define void @S_DCACHE_WB.sem() {
  ret void
}

define { i32 } @S_MOV_B32.sem(i32 %S0_u32) {
  %t1 = insertvalue { i32 } undef, i32 %S0_u32, 0 
  ret { i32 } %t1
}

define { i64 } @S_MOV_B64.sem(i64 %S0_u64) {
  %t1 = insertvalue { i64 } undef, i64 %S0_u64, 0 
  ret { i64 } %t1
}

define { i32 } @S_CMOV_B32.sem(i1 %scc, i32 %S0_u32, i32 %D0) {
  %t1 = select i1 %scc, i32 %S0_u32, i32 %D0 
  %t2 = insertvalue { i32 } undef, i32 %t1, 0 
  ret { i32 } %t2
}

define { i64 } @S_CMOV_B64.sem(i1 %scc, i64 %S0_u64, i64 %D0) {
  %t1 = select i1 %scc, i64 %S0_u64, i64 %D0 
  %t2 = insertvalue { i64 } undef, i64 %t1, 0 
  ret { i64 } %t2
}

define { i32, i1 } @S_NOT_B32.sem(i32 %S0_u32) {
  %t1 = xor i32 %S0_u32, -1 
  %t2 = icmp ne i32 %t1, 0 
  %t3 = insertvalue { i32, i1 } undef, i32 %t1, 0 
  %t4 = insertvalue { i32, i1 } %t3, i1 %t2, 1 
  ret { i32, i1 } %t4
}

define { i64, i1 } @S_NOT_B64.sem(i64 %S0_u64) {
  %t1 = xor i64 %S0_u64, -1 
  %t2 = icmp ne i64 %t1, 0 
  %t3 = insertvalue { i64, i1 } undef, i64 %t1, 0 
  %t4 = insertvalue { i64, i1 } %t3, i1 %t2, 1 
  ret { i64, i1 } %t4
}

define { i32, i1 } @S_WQM_B32.sem(i32 %S0_u32) {
  %v.tmp = alloca i32
  %v.i = alloca i32
  %v.D0 = alloca i32
  %v.SCC = alloca i1
  store i32 0, ptr %v.tmp
  %t1 = zext i6 0 to i32 
  %t2 = zext i6 31 to i32 
  store i32 %t1, ptr %v.i
  br label %for3
for3:
  %t6 = load i32, ptr %v.i 
  %t7 = icmp sle i32 %t6, %t2 
  br i1 %t7, label %body4, label %done5
body4:
  %t8 = load i32, ptr %v.i 
  %t9 = load i32, ptr %v.i 
  %t10 = zext i6 60 to i32 
  %t11 = and i32 %t9, %t10 
  %t12 = lshr i32 %S0_u32, %t11 
  %t13 = trunc i32 %t12 to i4 
  %t14 = zext i4 %t13 to i32 
  %t15 = icmp ne i32 %t14, 0 
  %t16 = load i32, ptr %v.tmp 
  %t17 = shl i32 1, %t8 
  %t18 = xor i32 %t17, -1 
  %t19 = and i32 %t16, %t18 
  %t20 = zext i1 %t15 to i32 
  %t21 = shl i32 %t20, %t8 
  %t22 = or i32 %t19, %t21 
  store i32 %t22, ptr %v.tmp
  %t23 = load i32, ptr %v.i 
  %t24 = add i32 %t23, 1 
  store i32 %t24, ptr %v.i
  br label %for3
done5:
  %t25 = load i32, ptr %v.tmp 
  store i32 %t25, ptr %v.D0
  %t26 = load i32, ptr %v.D0 
  %t27 = icmp ne i32 %t26, 0 
  store i1 %t27, ptr %v.SCC
  %t28 = load i32, ptr %v.D0 
  %t29 = load i1, ptr %v.SCC 
  %t30 = insertvalue { i32, i1 } undef, i32 %t28, 0 
  %t31 = insertvalue { i32, i1 } %t30, i1 %t29, 1 
  ret { i32, i1 } %t31
}

define { i64, i1 } @S_WQM_B64.sem(i64 %S0_u64) {
  %v.tmp = alloca i64
  %v.i = alloca i32
  %v.D0 = alloca i64
  %v.SCC = alloca i1
  store i64 0, ptr %v.tmp
  %t1 = zext i6 0 to i32 
  %t2 = zext i6 63 to i32 
  store i32 %t1, ptr %v.i
  br label %for3
for3:
  %t6 = load i32, ptr %v.i 
  %t7 = icmp sle i32 %t6, %t2 
  br i1 %t7, label %body4, label %done5
body4:
  %t8 = load i32, ptr %v.i 
  %t9 = load i32, ptr %v.i 
  %t10 = zext i6 60 to i32 
  %t11 = and i32 %t9, %t10 
  %t12 = sext i32 %t11 to i64 
  %t13 = lshr i64 %S0_u64, %t12 
  %t14 = trunc i64 %t13 to i4 
  %t15 = zext i4 %t14 to i64 
  %t16 = icmp ne i64 %t15, 0 
  %t17 = load i64, ptr %v.tmp 
  %t18 = sext i32 %t8 to i64 
  %t19 = shl i64 1, %t18 
  %t20 = xor i64 %t19, -1 
  %t21 = and i64 %t17, %t20 
  %t22 = zext i1 %t16 to i64 
  %t23 = shl i64 %t22, %t18 
  %t24 = or i64 %t21, %t23 
  store i64 %t24, ptr %v.tmp
  %t25 = load i32, ptr %v.i 
  %t26 = add i32 %t25, 1 
  store i32 %t26, ptr %v.i
  br label %for3
done5:
  %t27 = load i64, ptr %v.tmp 
  store i64 %t27, ptr %v.D0
  %t28 = load i64, ptr %v.D0 
  %t29 = icmp ne i64 %t28, 0 
  store i1 %t29, ptr %v.SCC
  %t30 = load i64, ptr %v.D0 
  %t31 = load i1, ptr %v.SCC 
  %t32 = insertvalue { i64, i1 } undef, i64 %t30, 0 
  %t33 = insertvalue { i64, i1 } %t32, i1 %t31, 1 
  ret { i64, i1 } %t33
}

define { i32, i1 } @S_BCNT0_I32_B32.sem(i32 %S0_u32) {
  %v.tmp = alloca i32
  %v.i = alloca i32
  %v.D0 = alloca i32
  %v.SCC = alloca i1
  store i32 0, ptr %v.tmp
  store i32 0, ptr %v.i
  br label %for1
for1:
  %t4 = load i32, ptr %v.i 
  %t5 = icmp sle i32 %t4, 31 
  br i1 %t5, label %body2, label %done3
body2:
  %t6 = load i32, ptr %v.i 
  %t7 = lshr i32 %S0_u32, %t6 
  %t8 = trunc i32 %t7 to i1 
  %t9 = icmp eq i1 %t8, 0 
  %t10 = select i1 %t9, i32 1, i32 0 
  %t11 = load i32, ptr %v.tmp 
  %t12 = add i32 %t11, %t10 
  store i32 %t12, ptr %v.tmp
  %t13 = load i32, ptr %v.i 
  %t14 = add i32 %t13, 1 
  store i32 %t14, ptr %v.i
  br label %for1
done3:
  %t15 = load i32, ptr %v.tmp 
  store i32 %t15, ptr %v.D0
  %t16 = load i32, ptr %v.D0 
  %t17 = icmp ne i32 %t16, 0 
  store i1 %t17, ptr %v.SCC
  %t18 = load i32, ptr %v.D0 
  %t19 = load i1, ptr %v.SCC 
  %t20 = insertvalue { i32, i1 } undef, i32 %t18, 0 
  %t21 = insertvalue { i32, i1 } %t20, i1 %t19, 1 
  ret { i32, i1 } %t21
}

define { i32, i1 } @S_BCNT1_I32_B32.sem(i32 %S0_u32) {
  %v.tmp = alloca i32
  %v.i = alloca i32
  %v.D0 = alloca i32
  %v.SCC = alloca i1
  store i32 0, ptr %v.tmp
  store i32 0, ptr %v.i
  br label %for1
for1:
  %t4 = load i32, ptr %v.i 
  %t5 = icmp sle i32 %t4, 31 
  br i1 %t5, label %body2, label %done3
body2:
  %t6 = load i32, ptr %v.i 
  %t7 = lshr i32 %S0_u32, %t6 
  %t8 = trunc i32 %t7 to i1 
  %t9 = icmp eq i1 %t8, 1 
  %t10 = select i1 %t9, i32 1, i32 0 
  %t11 = load i32, ptr %v.tmp 
  %t12 = add i32 %t11, %t10 
  store i32 %t12, ptr %v.tmp
  %t13 = load i32, ptr %v.i 
  %t14 = add i32 %t13, 1 
  store i32 %t14, ptr %v.i
  br label %for1
done3:
  %t15 = load i32, ptr %v.tmp 
  store i32 %t15, ptr %v.D0
  %t16 = load i32, ptr %v.D0 
  %t17 = icmp ne i32 %t16, 0 
  store i1 %t17, ptr %v.SCC
  %t18 = load i32, ptr %v.D0 
  %t19 = load i1, ptr %v.SCC 
  %t20 = insertvalue { i32, i1 } undef, i32 %t18, 0 
  %t21 = insertvalue { i32, i1 } %t20, i1 %t19, 1 
  ret { i32, i1 } %t21
}

define { i32 } @S_FF0_I32_B32.sem(i32 %S0_u32) {
  %v.tmp = alloca i32
  %v.i = alloca i32
  %v.D0 = alloca i32
  %t1 = sub i32 0, 1 
  store i32 %t1, ptr %v.tmp
  store i32 0, ptr %v.i
  br label %for2
for2:
  %t5 = load i32, ptr %v.i 
  %t6 = icmp sle i32 %t5, 31 
  br i1 %t6, label %body3, label %done4
body3:
  %t8 = load i32, ptr %v.i 
  %t9 = lshr i32 %S0_u32, %t8 
  %t10 = trunc i32 %t9 to i1 
  %t11 = icmp eq i1 %t10, 0 
  br i1 %t11, label %then12, label %else13
then12:
  %t14 = load i32, ptr %v.i 
  store i32 %t14, ptr %v.tmp
  br label %done4
after15:
  br label %endif7
else13:
  br label %endif7
endif7:
  %t16 = load i32, ptr %v.i 
  %t17 = add i32 %t16, 1 
  store i32 %t17, ptr %v.i
  br label %for2
done4:
  %t18 = load i32, ptr %v.tmp 
  store i32 %t18, ptr %v.D0
  %t19 = load i32, ptr %v.D0 
  %t20 = insertvalue { i32 } undef, i32 %t19, 0 
  ret { i32 } %t20
}

define { i32 } @S_FF0_I32_B64.sem(i64 %S0_u64) {
  %v.tmp = alloca i32
  %v.i = alloca i32
  %v.D0 = alloca i32
  %t1 = sub i32 0, 1 
  store i32 %t1, ptr %v.tmp
  store i32 0, ptr %v.i
  br label %for2
for2:
  %t5 = load i32, ptr %v.i 
  %t6 = icmp sle i32 %t5, 63 
  br i1 %t6, label %body3, label %done4
body3:
  %t8 = load i32, ptr %v.i 
  %t9 = sext i32 %t8 to i64 
  %t10 = lshr i64 %S0_u64, %t9 
  %t11 = trunc i64 %t10 to i1 
  %t12 = icmp eq i1 %t11, 0 
  br i1 %t12, label %then13, label %else14
then13:
  %t15 = load i32, ptr %v.i 
  store i32 %t15, ptr %v.tmp
  br label %done4
after16:
  br label %endif7
else14:
  br label %endif7
endif7:
  %t17 = load i32, ptr %v.i 
  %t18 = add i32 %t17, 1 
  store i32 %t18, ptr %v.i
  br label %for2
done4:
  %t19 = load i32, ptr %v.tmp 
  store i32 %t19, ptr %v.D0
  %t20 = load i32, ptr %v.D0 
  %t21 = insertvalue { i32 } undef, i32 %t20, 0 
  ret { i32 } %t21
}

define { i32 } @S_FF1_I32_B32.sem(i32 %S0_u32) {
  %v.tmp = alloca i32
  %v.i = alloca i32
  %v.D0 = alloca i32
  %t1 = sub i32 0, 1 
  store i32 %t1, ptr %v.tmp
  store i32 0, ptr %v.i
  br label %for2
for2:
  %t5 = load i32, ptr %v.i 
  %t6 = icmp sle i32 %t5, 31 
  br i1 %t6, label %body3, label %done4
body3:
  %t8 = load i32, ptr %v.i 
  %t9 = lshr i32 %S0_u32, %t8 
  %t10 = trunc i32 %t9 to i1 
  %t11 = icmp eq i1 %t10, 1 
  br i1 %t11, label %then12, label %else13
then12:
  %t14 = load i32, ptr %v.i 
  store i32 %t14, ptr %v.tmp
  br label %done4
after15:
  br label %endif7
else13:
  br label %endif7
endif7:
  %t16 = load i32, ptr %v.i 
  %t17 = add i32 %t16, 1 
  store i32 %t17, ptr %v.i
  br label %for2
done4:
  %t18 = load i32, ptr %v.tmp 
  store i32 %t18, ptr %v.D0
  %t19 = load i32, ptr %v.D0 
  %t20 = insertvalue { i32 } undef, i32 %t19, 0 
  ret { i32 } %t20
}

define { i32 } @S_FF1_I32_B64.sem(i64 %S0_u64) {
  %v.tmp = alloca i32
  %v.i = alloca i32
  %v.D0 = alloca i32
  %t1 = sub i32 0, 1 
  store i32 %t1, ptr %v.tmp
  store i32 0, ptr %v.i
  br label %for2
for2:
  %t5 = load i32, ptr %v.i 
  %t6 = icmp sle i32 %t5, 63 
  br i1 %t6, label %body3, label %done4
body3:
  %t8 = load i32, ptr %v.i 
  %t9 = sext i32 %t8 to i64 
  %t10 = lshr i64 %S0_u64, %t9 
  %t11 = trunc i64 %t10 to i1 
  %t12 = icmp eq i1 %t11, 1 
  br i1 %t12, label %then13, label %else14
then13:
  %t15 = load i32, ptr %v.i 
  store i32 %t15, ptr %v.tmp
  br label %done4
after16:
  br label %endif7
else14:
  br label %endif7
endif7:
  %t17 = load i32, ptr %v.i 
  %t18 = add i32 %t17, 1 
  store i32 %t18, ptr %v.i
  br label %for2
done4:
  %t19 = load i32, ptr %v.tmp 
  store i32 %t19, ptr %v.D0
  %t20 = load i32, ptr %v.D0 
  %t21 = insertvalue { i32 } undef, i32 %t20, 0 
  ret { i32 } %t21
}

define { i32 } @S_FLBIT_I32_B32.sem(i32 %S0_u32) {
  %v.tmp = alloca i32
  %v.i = alloca i32
  %v.D0 = alloca i32
  %t1 = sub i32 0, 1 
  store i32 %t1, ptr %v.tmp
  store i32 0, ptr %v.i
  br label %for2
for2:
  %t5 = load i32, ptr %v.i 
  %t6 = icmp sle i32 %t5, 31 
  br i1 %t6, label %body3, label %done4
body3:
  %t8 = load i32, ptr %v.i 
  %t9 = sub i32 31, %t8 
  %t10 = lshr i32 %S0_u32, %t9 
  %t11 = trunc i32 %t10 to i1 
  %t12 = icmp eq i1 %t11, 1 
  br i1 %t12, label %then13, label %else14
then13:
  %t15 = load i32, ptr %v.i 
  store i32 %t15, ptr %v.tmp
  br label %done4
after16:
  br label %endif7
else14:
  br label %endif7
endif7:
  %t17 = load i32, ptr %v.i 
  %t18 = add i32 %t17, 1 
  store i32 %t18, ptr %v.i
  br label %for2
done4:
  %t19 = load i32, ptr %v.tmp 
  store i32 %t19, ptr %v.D0
  %t20 = load i32, ptr %v.D0 
  %t21 = insertvalue { i32 } undef, i32 %t20, 0 
  ret { i32 } %t21
}

define { i32 } @S_FLBIT_I32_B64.sem(i64 %S0_u64) {
  %v.tmp = alloca i32
  %v.i = alloca i32
  %v.D0 = alloca i32
  %t1 = sub i32 0, 1 
  store i32 %t1, ptr %v.tmp
  store i32 0, ptr %v.i
  br label %for2
for2:
  %t5 = load i32, ptr %v.i 
  %t6 = icmp sle i32 %t5, 63 
  br i1 %t6, label %body3, label %done4
body3:
  %t8 = load i32, ptr %v.i 
  %t9 = sub i32 63, %t8 
  %t10 = sext i32 %t9 to i64 
  %t11 = lshr i64 %S0_u64, %t10 
  %t12 = trunc i64 %t11 to i1 
  %t13 = icmp eq i1 %t12, 1 
  br i1 %t13, label %then14, label %else15
then14:
  %t16 = load i32, ptr %v.i 
  store i32 %t16, ptr %v.tmp
  br label %done4
after17:
  br label %endif7
else15:
  br label %endif7
endif7:
  %t18 = load i32, ptr %v.i 
  %t19 = add i32 %t18, 1 
  store i32 %t19, ptr %v.i
  br label %for2
done4:
  %t20 = load i32, ptr %v.tmp 
  store i32 %t20, ptr %v.D0
  %t21 = load i32, ptr %v.D0 
  %t22 = insertvalue { i32 } undef, i32 %t21, 0 
  ret { i32 } %t22
}

define { i32 } @S_FLBIT_I32.sem(i32 %S0_u32) {
  %v.tmp = alloca i32
  %v.i = alloca i32
  %v.D0 = alloca i32
  %t1 = sub i32 0, 1 
  store i32 %t1, ptr %v.tmp
  store i32 1, ptr %v.i
  br label %for2
for2:
  %t5 = load i32, ptr %v.i 
  %t6 = icmp sle i32 %t5, 31 
  br i1 %t6, label %body3, label %done4
body3:
  %t8 = load i32, ptr %v.i 
  %t9 = sub i32 31, %t8 
  %t10 = lshr i32 %S0_u32, %t9 
  %t11 = trunc i32 %t10 to i1 
  %t12 = lshr i32 %S0_u32, 31 
  %t13 = trunc i32 %t12 to i1 
  %t14 = icmp ne i1 %t11, %t13 
  br i1 %t14, label %then15, label %else16
then15:
  %t17 = load i32, ptr %v.i 
  store i32 %t17, ptr %v.tmp
  br label %done4
after18:
  br label %endif7
else16:
  br label %endif7
endif7:
  %t19 = load i32, ptr %v.i 
  %t20 = add i32 %t19, 1 
  store i32 %t20, ptr %v.i
  br label %for2
done4:
  %t21 = load i32, ptr %v.tmp 
  store i32 %t21, ptr %v.D0
  %t22 = load i32, ptr %v.D0 
  %t23 = insertvalue { i32 } undef, i32 %t22, 0 
  ret { i32 } %t23
}

define { i32 } @S_FLBIT_I32_I64.sem(i64 %S0_u64) {
  %v.tmp = alloca i32
  %v.i = alloca i32
  %v.D0 = alloca i32
  %t1 = sub i32 0, 1 
  store i32 %t1, ptr %v.tmp
  store i32 1, ptr %v.i
  br label %for2
for2:
  %t5 = load i32, ptr %v.i 
  %t6 = icmp sle i32 %t5, 63 
  br i1 %t6, label %body3, label %done4
body3:
  %t8 = load i32, ptr %v.i 
  %t9 = sub i32 63, %t8 
  %t10 = sext i32 %t9 to i64 
  %t11 = lshr i64 %S0_u64, %t10 
  %t12 = trunc i64 %t11 to i1 
  %t13 = sext i32 63 to i64 
  %t14 = lshr i64 %S0_u64, %t13 
  %t15 = trunc i64 %t14 to i1 
  %t16 = icmp ne i1 %t12, %t15 
  br i1 %t16, label %then17, label %else18
then17:
  %t19 = load i32, ptr %v.i 
  store i32 %t19, ptr %v.tmp
  br label %done4
after20:
  br label %endif7
else18:
  br label %endif7
endif7:
  %t21 = load i32, ptr %v.i 
  %t22 = add i32 %t21, 1 
  store i32 %t22, ptr %v.i
  br label %for2
done4:
  %t23 = load i32, ptr %v.tmp 
  store i32 %t23, ptr %v.D0
  %t24 = load i32, ptr %v.D0 
  %t25 = insertvalue { i32 } undef, i32 %t24, 0 
  ret { i32 } %t25
}

define { i32 } @S_SEXT_I32_I8.sem(i32 %S0_i32) {
  %t1 = trunc i32 %S0_i32 to i8 
  %t2 = sext i8 %t1 to i64 
  %t3 = trunc i64 %t2 to i32 
  %t4 = insertvalue { i32 } undef, i32 %t3, 0 
  ret { i32 } %t4
}

define { i32 } @S_SEXT_I32_I16.sem(i32 %S0_i32) {
  %t1 = trunc i32 %S0_i32 to i16 
  %t2 = sext i16 %t1 to i64 
  %t3 = trunc i64 %t2 to i32 
  %t4 = insertvalue { i32 } undef, i32 %t3, 0 
  ret { i32 } %t4
}

define { i32 } @S_BITSET0_B32.sem(i32 %S0_u32, i32 %D0) {
  %t1 = trunc i32 %S0_u32 to i5 
  %t2 = zext i5 %t1 to i32 
  %t3 = shl i32 1, %t2 
  %t4 = xor i32 %t3, -1 
  %t5 = and i32 %D0, %t4 
  %t6 = zext i1 0 to i32 
  %t7 = shl i32 %t6, %t2 
  %t8 = or i32 %t5, %t7 
  %t9 = insertvalue { i32 } undef, i32 %t8, 0 
  ret { i32 } %t9
}

define { i64 } @S_BITSET0_B64.sem(i32 %S0_u32, i64 %D0) {
  %t1 = trunc i32 %S0_u32 to i6 
  %t2 = zext i6 %t1 to i64 
  %t3 = shl i64 1, %t2 
  %t4 = xor i64 %t3, -1 
  %t5 = and i64 %D0, %t4 
  %t6 = zext i1 0 to i64 
  %t7 = shl i64 %t6, %t2 
  %t8 = or i64 %t5, %t7 
  %t9 = insertvalue { i64 } undef, i64 %t8, 0 
  ret { i64 } %t9
}

define { i32 } @S_BITSET1_B32.sem(i32 %S0_u32, i32 %D0) {
  %t1 = trunc i32 %S0_u32 to i5 
  %t2 = zext i5 %t1 to i32 
  %t3 = shl i32 1, %t2 
  %t4 = xor i32 %t3, -1 
  %t5 = and i32 %D0, %t4 
  %t6 = zext i1 1 to i32 
  %t7 = shl i32 %t6, %t2 
  %t8 = or i32 %t5, %t7 
  %t9 = insertvalue { i32 } undef, i32 %t8, 0 
  ret { i32 } %t9
}

define { i64 } @S_BITSET1_B64.sem(i32 %S0_u32, i64 %D0) {
  %t1 = trunc i32 %S0_u32 to i6 
  %t2 = zext i6 %t1 to i64 
  %t3 = shl i64 1, %t2 
  %t4 = xor i64 %t3, -1 
  %t5 = and i64 %D0, %t4 
  %t6 = zext i1 1 to i64 
  %t7 = shl i64 %t6, %t2 
  %t8 = or i64 %t5, %t7 
  %t9 = insertvalue { i64 } undef, i64 %t8, 0 
  ret { i64 } %t9
}

define { i64 } @S_GETPC_B64.sem(i64 %pc) {
  %t1 = add i64 %pc, 4 
  %t2 = insertvalue { i64 } undef, i64 %t1, 0 
  ret { i64 } %t2
}

define { i64 } @S_SETPC_B64.sem(i64 %S0_i64) {
  %t1 = insertvalue { i64 } undef, i64 %S0_i64, 0 
  ret { i64 } %t1
}

define { i64, i64 } @S_SWAPPC_B64.sem(i64 %S0_i64, i64 %pc) {
  %t1 = add i64 %pc, 4 
  %t2 = insertvalue { i64, i64 } undef, i64 %t1, 0 
  %t3 = insertvalue { i64, i64 } %t2, i64 %S0_i64, 1 
  ret { i64, i64 } %t3
}

define { i64, i1, i64 } @S_AND_SAVEEXEC_B64.sem(i64 %exec, i64 %S0_u64) {
  %t1 = and i64 %S0_u64, %exec 
  %t2 = icmp ne i64 %t1, 0 
  %t3 = insertvalue { i64, i1, i64 } undef, i64 %exec, 0 
  %t4 = insertvalue { i64, i1, i64 } %t3, i1 %t2, 1 
  %t5 = insertvalue { i64, i1, i64 } %t4, i64 %t1, 2 
  ret { i64, i1, i64 } %t5
}

define { i64, i1, i64 } @S_OR_SAVEEXEC_B64.sem(i64 %exec, i64 %S0_u64) {
  %t1 = or i64 %S0_u64, %exec 
  %t2 = icmp ne i64 %t1, 0 
  %t3 = insertvalue { i64, i1, i64 } undef, i64 %exec, 0 
  %t4 = insertvalue { i64, i1, i64 } %t3, i1 %t2, 1 
  %t5 = insertvalue { i64, i1, i64 } %t4, i64 %t1, 2 
  ret { i64, i1, i64 } %t5
}

define { i64, i1, i64 } @S_XOR_SAVEEXEC_B64.sem(i64 %exec, i64 %S0_u64) {
  %t1 = xor i64 %S0_u64, %exec 
  %t2 = icmp ne i64 %t1, 0 
  %t3 = insertvalue { i64, i1, i64 } undef, i64 %exec, 0 
  %t4 = insertvalue { i64, i1, i64 } %t3, i1 %t2, 1 
  %t5 = insertvalue { i64, i1, i64 } %t4, i64 %t1, 2 
  ret { i64, i1, i64 } %t5
}

define { i64, i1, i64 } @S_ANDN2_SAVEEXEC_B64.sem(i64 %exec, i64 %S0_u64) {
  %t1 = xor i64 %exec, -1 
  %t2 = and i64 %S0_u64, %t1 
  %t3 = icmp ne i64 %t2, 0 
  %t4 = insertvalue { i64, i1, i64 } undef, i64 %exec, 0 
  %t5 = insertvalue { i64, i1, i64 } %t4, i1 %t3, 1 
  %t6 = insertvalue { i64, i1, i64 } %t5, i64 %t2, 2 
  ret { i64, i1, i64 } %t6
}

define { i64, i1, i64 } @S_ORN2_SAVEEXEC_B64.sem(i64 %exec, i64 %S0_u64) {
  %t1 = xor i64 %exec, -1 
  %t2 = or i64 %S0_u64, %t1 
  %t3 = icmp ne i64 %t2, 0 
  %t4 = insertvalue { i64, i1, i64 } undef, i64 %exec, 0 
  %t5 = insertvalue { i64, i1, i64 } %t4, i1 %t3, 1 
  %t6 = insertvalue { i64, i1, i64 } %t5, i64 %t2, 2 
  ret { i64, i1, i64 } %t6
}

define { i64, i1, i64 } @S_NAND_SAVEEXEC_B64.sem(i64 %exec, i64 %S0_u64) {
  %t1 = and i64 %S0_u64, %exec 
  %t2 = xor i64 %t1, -1 
  %t3 = icmp ne i64 %t2, 0 
  %t4 = insertvalue { i64, i1, i64 } undef, i64 %exec, 0 
  %t5 = insertvalue { i64, i1, i64 } %t4, i1 %t3, 1 
  %t6 = insertvalue { i64, i1, i64 } %t5, i64 %t2, 2 
  ret { i64, i1, i64 } %t6
}

define { i64, i1, i64 } @S_NOR_SAVEEXEC_B64.sem(i64 %exec, i64 %S0_u64) {
  %t1 = or i64 %S0_u64, %exec 
  %t2 = xor i64 %t1, -1 
  %t3 = icmp ne i64 %t2, 0 
  %t4 = insertvalue { i64, i1, i64 } undef, i64 %exec, 0 
  %t5 = insertvalue { i64, i1, i64 } %t4, i1 %t3, 1 
  %t6 = insertvalue { i64, i1, i64 } %t5, i64 %t2, 2 
  ret { i64, i1, i64 } %t6
}

define { i64, i1, i64 } @S_XNOR_SAVEEXEC_B64.sem(i64 %exec, i64 %S0_u64) {
  %t1 = xor i64 %S0_u64, %exec 
  %t2 = xor i64 %t1, -1 
  %t3 = icmp ne i64 %t2, 0 
  %t4 = insertvalue { i64, i1, i64 } undef, i64 %exec, 0 
  %t5 = insertvalue { i64, i1, i64 } %t4, i1 %t3, 1 
  %t6 = insertvalue { i64, i1, i64 } %t5, i64 %t2, 2 
  ret { i64, i1, i64 } %t6
}

define { i32, i1 } @S_QUADMASK_B32.sem(i32 %S0_u32) {
  %v.tmp = alloca i32
  %v.i = alloca i32
  %v.D0 = alloca i32
  %v.SCC = alloca i1
  store i32 0, ptr %v.tmp
  store i32 0, ptr %v.i
  br label %for1
for1:
  %t4 = load i32, ptr %v.i 
  %t5 = icmp sle i32 %t4, 7 
  br i1 %t5, label %body2, label %done3
body2:
  %t6 = load i32, ptr %v.i 
  %t7 = load i32, ptr %v.i 
  %t8 = mul i32 %t7, 4 
  %t9 = lshr i32 %S0_u32, %t8 
  %t10 = trunc i32 %t9 to i4 
  %t11 = zext i4 %t10 to i32 
  %t12 = icmp ne i32 %t11, 0 
  %t13 = load i32, ptr %v.tmp 
  %t14 = shl i32 1, %t6 
  %t15 = xor i32 %t14, -1 
  %t16 = and i32 %t13, %t15 
  %t17 = zext i1 %t12 to i32 
  %t18 = shl i32 %t17, %t6 
  %t19 = or i32 %t16, %t18 
  store i32 %t19, ptr %v.tmp
  %t20 = load i32, ptr %v.i 
  %t21 = add i32 %t20, 1 
  store i32 %t21, ptr %v.i
  br label %for1
done3:
  %t22 = load i32, ptr %v.tmp 
  store i32 %t22, ptr %v.D0
  %t23 = load i32, ptr %v.D0 
  %t24 = icmp ne i32 %t23, 0 
  store i1 %t24, ptr %v.SCC
  %t25 = load i32, ptr %v.D0 
  %t26 = load i1, ptr %v.SCC 
  %t27 = insertvalue { i32, i1 } undef, i32 %t25, 0 
  %t28 = insertvalue { i32, i1 } %t27, i1 %t26, 1 
  ret { i32, i1 } %t28
}

define { i64, i1 } @S_QUADMASK_B64.sem(i64 %S0_u64) {
  %v.tmp = alloca i64
  %v.i = alloca i32
  %v.D0 = alloca i64
  %v.SCC = alloca i1
  store i64 0, ptr %v.tmp
  store i32 0, ptr %v.i
  br label %for1
for1:
  %t4 = load i32, ptr %v.i 
  %t5 = icmp sle i32 %t4, 15 
  br i1 %t5, label %body2, label %done3
body2:
  %t6 = load i32, ptr %v.i 
  %t7 = load i32, ptr %v.i 
  %t8 = mul i32 %t7, 4 
  %t9 = sext i32 %t8 to i64 
  %t10 = lshr i64 %S0_u64, %t9 
  %t11 = trunc i64 %t10 to i4 
  %t12 = zext i4 %t11 to i64 
  %t13 = icmp ne i64 %t12, 0 
  %t14 = load i64, ptr %v.tmp 
  %t15 = sext i32 %t6 to i64 
  %t16 = shl i64 1, %t15 
  %t17 = xor i64 %t16, -1 
  %t18 = and i64 %t14, %t17 
  %t19 = zext i1 %t13 to i64 
  %t20 = shl i64 %t19, %t15 
  %t21 = or i64 %t18, %t20 
  store i64 %t21, ptr %v.tmp
  %t22 = load i32, ptr %v.i 
  %t23 = add i32 %t22, 1 
  store i32 %t23, ptr %v.i
  br label %for1
done3:
  %t24 = load i64, ptr %v.tmp 
  store i64 %t24, ptr %v.D0
  %t25 = load i64, ptr %v.D0 
  %t26 = icmp ne i64 %t25, 0 
  store i1 %t26, ptr %v.SCC
  %t27 = load i64, ptr %v.D0 
  %t28 = load i1, ptr %v.SCC 
  %t29 = insertvalue { i64, i1 } undef, i64 %t27, 0 
  %t30 = insertvalue { i64, i1 } %t29, i1 %t28, 1 
  ret { i64, i1 } %t30
}

define { i32, i1 } @S_ABS_I32.sem(i32 %S0_i32) {
  %t1 = icmp slt i32 %S0_i32, 0 
  %t2 = sub i32 0, %S0_i32 
  %t3 = select i1 %t1, i32 %t2, i32 %S0_i32 
  %t4 = icmp ne i32 %t3, 0 
  %t5 = insertvalue { i32, i1 } undef, i32 %t3, 0 
  %t6 = insertvalue { i32, i1 } %t5, i1 %t4, 1 
  ret { i32, i1 } %t6
}

define { i32 } @S_SET_GPR_IDX_IDX.sem(i32 %S0_u32, i32 %m0) {
  %t1 = trunc i32 %S0_u32 to i8 
  %t2 = zext i8 %t1 to i32 
  %t3 = and i32 %m0, 4294967040 
  %t4 = or i32 %t3, %t2 
  %t5 = insertvalue { i32 } undef, i32 %t4, 0 
  ret { i32 } %t5
}

define { i64, i1, i64 } @S_ANDN1_SAVEEXEC_B64.sem(i64 %exec, i64 %S0_u64) {
  %t1 = xor i64 %S0_u64, -1 
  %t2 = and i64 %t1, %exec 
  %t3 = icmp ne i64 %t2, 0 
  %t4 = insertvalue { i64, i1, i64 } undef, i64 %exec, 0 
  %t5 = insertvalue { i64, i1, i64 } %t4, i1 %t3, 1 
  %t6 = insertvalue { i64, i1, i64 } %t5, i64 %t2, 2 
  ret { i64, i1, i64 } %t6
}

define { i64, i1, i64 } @S_ORN1_SAVEEXEC_B64.sem(i64 %exec, i64 %S0_u64) {
  %t1 = xor i64 %S0_u64, -1 
  %t2 = or i64 %t1, %exec 
  %t3 = icmp ne i64 %t2, 0 
  %t4 = insertvalue { i64, i1, i64 } undef, i64 %exec, 0 
  %t5 = insertvalue { i64, i1, i64 } %t4, i1 %t3, 1 
  %t6 = insertvalue { i64, i1, i64 } %t5, i64 %t2, 2 
  ret { i64, i1, i64 } %t6
}

define { i64, i1, i64 } @S_ANDN1_WREXEC_B64.sem(i64 %S0_u64, i64 %exec) {
  %t1 = xor i64 %S0_u64, -1 
  %t2 = and i64 %t1, %exec 
  %t3 = icmp ne i64 %t2, 0 
  %t4 = insertvalue { i64, i1, i64 } undef, i64 %t2, 0 
  %t5 = insertvalue { i64, i1, i64 } %t4, i1 %t3, 1 
  %t6 = insertvalue { i64, i1, i64 } %t5, i64 %t2, 2 
  ret { i64, i1, i64 } %t6
}

define { i64, i1, i64 } @S_ANDN2_WREXEC_B64.sem(i64 %S0_u64, i64 %exec) {
  %t1 = xor i64 %exec, -1 
  %t2 = and i64 %S0_u64, %t1 
  %t3 = icmp ne i64 %t2, 0 
  %t4 = insertvalue { i64, i1, i64 } undef, i64 %t2, 0 
  %t5 = insertvalue { i64, i1, i64 } %t4, i1 %t3, 1 
  %t6 = insertvalue { i64, i1, i64 } %t5, i64 %t2, 2 
  ret { i64, i1, i64 } %t6
}

define { i64 } @S_BITREPLICATE_B64_B32.sem(i32 %S0_u32, i64 %D0) {
  %v.tmp = alloca i32
  %v.i = alloca i32
  %v.D0 = alloca i64
  store i64 %D0, ptr %v.D0
  store i32 %S0_u32, ptr %v.tmp
  store i32 0, ptr %v.i
  br label %for1
for1:
  %t4 = load i32, ptr %v.i 
  %t5 = icmp sle i32 %t4, 31 
  br i1 %t5, label %body2, label %done3
body2:
  %t6 = load i32, ptr %v.i 
  %t7 = mul i32 %t6, 2 
  %t8 = load i32, ptr %v.tmp 
  %t9 = load i32, ptr %v.i 
  %t10 = lshr i32 %t8, %t9 
  %t11 = trunc i32 %t10 to i1 
  %t12 = load i64, ptr %v.D0 
  %t13 = sext i32 %t7 to i64 
  %t14 = shl i64 1, %t13 
  %t15 = xor i64 %t14, -1 
  %t16 = and i64 %t12, %t15 
  %t17 = zext i1 %t11 to i64 
  %t18 = shl i64 %t17, %t13 
  %t19 = or i64 %t16, %t18 
  store i64 %t19, ptr %v.D0
  %t20 = load i32, ptr %v.i 
  %t21 = mul i32 %t20, 2 
  %t22 = add i32 %t21, 1 
  %t23 = load i32, ptr %v.tmp 
  %t24 = load i32, ptr %v.i 
  %t25 = lshr i32 %t23, %t24 
  %t26 = trunc i32 %t25 to i1 
  %t27 = load i64, ptr %v.D0 
  %t28 = sext i32 %t22 to i64 
  %t29 = shl i64 1, %t28 
  %t30 = xor i64 %t29, -1 
  %t31 = and i64 %t27, %t30 
  %t32 = zext i1 %t26 to i64 
  %t33 = shl i64 %t32, %t28 
  %t34 = or i64 %t31, %t33 
  store i64 %t34, ptr %v.D0
  %t35 = load i32, ptr %v.i 
  %t36 = add i32 %t35, 1 
  store i32 %t36, ptr %v.i
  br label %for1
done3:
  %t37 = load i64, ptr %v.D0 
  %t38 = insertvalue { i64 } undef, i64 %t37, 0 
  ret { i64 } %t38
}

define { i32, i1 } @S_ADD_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = zext i32 %S0_u32 to i64 
  %t2 = zext i32 %S1_u32 to i64 
  %t3 = add i64 %t1, %t2 
  %t4 = icmp uge i64 %t3, 4294967296 
  %t5 = select i1 %t4, i1 1, i1 0 
  %t6 = trunc i64 %t3 to i32 
  %t7 = insertvalue { i32, i1 } undef, i32 %t6, 0 
  %t8 = insertvalue { i32, i1 } %t7, i1 %t5, 1 
  ret { i32, i1 } %t8
}

define { i32, i1 } @S_SUB_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = sub i32 %S0_u32, %S1_u32 
  %t2 = icmp ugt i32 %S1_u32, %S0_u32 
  %t3 = select i1 %t2, i1 1, i1 0 
  %t4 = insertvalue { i32, i1 } undef, i32 %t1, 0 
  %t5 = insertvalue { i32, i1 } %t4, i1 %t3, 1 
  ret { i32, i1 } %t5
}

define { i32, i1 } @S_ADD_I32.sem(i32 %S0_i32, i32 %S1_i32, i32 %S0_u32, i32 %S1_u32) {
  %t1 = add i32 %S0_i32, %S1_i32 
  %t2 = lshr i32 %S0_u32, 31 
  %t3 = trunc i32 %t2 to i1 
  %t4 = lshr i32 %S1_u32, 31 
  %t5 = trunc i32 %t4 to i1 
  %t6 = icmp eq i1 %t3, %t5 
  %t7 = lshr i32 %S0_u32, 31 
  %t8 = trunc i32 %t7 to i1 
  %t9 = lshr i32 %t1, 31 
  %t10 = trunc i32 %t9 to i1 
  %t11 = icmp ne i1 %t8, %t10 
  %t12 = and i1 %t6, %t11 
  %t13 = insertvalue { i32, i1 } undef, i32 %t1, 0 
  %t14 = insertvalue { i32, i1 } %t13, i1 %t12, 1 
  ret { i32, i1 } %t14
}

define { i32, i1 } @S_SUB_I32.sem(i32 %S0_i32, i32 %S1_i32, i32 %S0_u32, i32 %S1_u32) {
  %t1 = sub i32 %S0_i32, %S1_i32 
  %t2 = lshr i32 %S0_u32, 31 
  %t3 = trunc i32 %t2 to i1 
  %t4 = lshr i32 %S1_u32, 31 
  %t5 = trunc i32 %t4 to i1 
  %t6 = icmp ne i1 %t3, %t5 
  %t7 = lshr i32 %S0_u32, 31 
  %t8 = trunc i32 %t7 to i1 
  %t9 = lshr i32 %t1, 31 
  %t10 = trunc i32 %t9 to i1 
  %t11 = icmp ne i1 %t8, %t10 
  %t12 = and i1 %t6, %t11 
  %t13 = insertvalue { i32, i1 } undef, i32 %t1, 0 
  %t14 = insertvalue { i32, i1 } %t13, i1 %t12, 1 
  ret { i32, i1 } %t14
}

define { i32, i1 } @S_ADDC_U32.sem(i32 %S0_u32, i32 %S1_u32, i1 %scc) {
  %t1 = zext i32 %S0_u32 to i64 
  %t2 = zext i32 %S1_u32 to i64 
  %t3 = add i64 %t1, %t2 
  %t4 = zext i1 %scc to i64 
  %t5 = add i64 %t3, %t4 
  %t6 = icmp uge i64 %t5, 4294967296 
  %t7 = select i1 %t6, i1 1, i1 0 
  %t8 = trunc i64 %t5 to i32 
  %t9 = insertvalue { i32, i1 } undef, i32 %t8, 0 
  %t10 = insertvalue { i32, i1 } %t9, i1 %t7, 1 
  ret { i32, i1 } %t10
}

define { i32, i1 } @S_SUBB_U32.sem(i32 %S0_u32, i32 %S1_u32, i1 %scc) {
  %t1 = sub i32 %S0_u32, %S1_u32 
  %t2 = zext i1 %scc to i32 
  %t3 = sub i32 %t1, %t2 
  %t4 = zext i32 %S1_u32 to i64 
  %t5 = zext i1 %scc to i64 
  %t6 = add i64 %t4, %t5 
  %t7 = zext i32 %S0_u32 to i64 
  %t8 = icmp ugt i64 %t6, %t7 
  %t9 = select i1 %t8, i1 1, i1 0 
  %t10 = insertvalue { i32, i1 } undef, i32 %t3, 0 
  %t11 = insertvalue { i32, i1 } %t10, i1 %t9, 1 
  ret { i32, i1 } %t11
}

define { i32, i1 } @S_MIN_I32.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = icmp slt i32 %S0_i32, %S1_i32 
  %t2 = select i1 %t1, i32 %S0_i32, i32 %S1_i32 
  %t3 = insertvalue { i32, i1 } undef, i32 %t2, 0 
  %t4 = insertvalue { i32, i1 } %t3, i1 %t1, 1 
  ret { i32, i1 } %t4
}

define { i32, i1 } @S_MIN_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = icmp ult i32 %S0_u32, %S1_u32 
  %t2 = select i1 %t1, i32 %S0_u32, i32 %S1_u32 
  %t3 = insertvalue { i32, i1 } undef, i32 %t2, 0 
  %t4 = insertvalue { i32, i1 } %t3, i1 %t1, 1 
  ret { i32, i1 } %t4
}

define { i32, i1 } @S_MAX_I32.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = icmp sge i32 %S0_i32, %S1_i32 
  %t2 = select i1 %t1, i32 %S0_i32, i32 %S1_i32 
  %t3 = insertvalue { i32, i1 } undef, i32 %t2, 0 
  %t4 = insertvalue { i32, i1 } %t3, i1 %t1, 1 
  ret { i32, i1 } %t4
}

define { i32, i1 } @S_MAX_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = icmp uge i32 %S0_u32, %S1_u32 
  %t2 = select i1 %t1, i32 %S0_u32, i32 %S1_u32 
  %t3 = insertvalue { i32, i1 } undef, i32 %t2, 0 
  %t4 = insertvalue { i32, i1 } %t3, i1 %t1, 1 
  ret { i32, i1 } %t4
}

define { i32 } @S_CSELECT_B32.sem(i1 %scc, i32 %S0_u32, i32 %S1_u32) {
  %t1 = select i1 %scc, i32 %S0_u32, i32 %S1_u32 
  %t2 = insertvalue { i32 } undef, i32 %t1, 0 
  ret { i32 } %t2
}

define { i64 } @S_CSELECT_B64.sem(i1 %scc, i64 %S0_u64, i64 %S1_u64) {
  %t1 = select i1 %scc, i64 %S0_u64, i64 %S1_u64 
  %t2 = insertvalue { i64 } undef, i64 %t1, 0 
  ret { i64 } %t2
}

define { i32, i1 } @S_AND_B32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = and i32 %S0_u32, %S1_u32 
  %t2 = icmp ne i32 %t1, 0 
  %t3 = insertvalue { i32, i1 } undef, i32 %t1, 0 
  %t4 = insertvalue { i32, i1 } %t3, i1 %t2, 1 
  ret { i32, i1 } %t4
}

define { i64, i1 } @S_AND_B64.sem(i64 %S0_u64, i64 %S1_u64) {
  %t1 = and i64 %S0_u64, %S1_u64 
  %t2 = icmp ne i64 %t1, 0 
  %t3 = insertvalue { i64, i1 } undef, i64 %t1, 0 
  %t4 = insertvalue { i64, i1 } %t3, i1 %t2, 1 
  ret { i64, i1 } %t4
}

define { i32, i1 } @S_OR_B32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = or i32 %S0_u32, %S1_u32 
  %t2 = icmp ne i32 %t1, 0 
  %t3 = insertvalue { i32, i1 } undef, i32 %t1, 0 
  %t4 = insertvalue { i32, i1 } %t3, i1 %t2, 1 
  ret { i32, i1 } %t4
}

define { i64, i1 } @S_OR_B64.sem(i64 %S0_u64, i64 %S1_u64) {
  %t1 = or i64 %S0_u64, %S1_u64 
  %t2 = icmp ne i64 %t1, 0 
  %t3 = insertvalue { i64, i1 } undef, i64 %t1, 0 
  %t4 = insertvalue { i64, i1 } %t3, i1 %t2, 1 
  ret { i64, i1 } %t4
}

define { i32, i1 } @S_XOR_B32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = xor i32 %S0_u32, %S1_u32 
  %t2 = icmp ne i32 %t1, 0 
  %t3 = insertvalue { i32, i1 } undef, i32 %t1, 0 
  %t4 = insertvalue { i32, i1 } %t3, i1 %t2, 1 
  ret { i32, i1 } %t4
}

define { i64, i1 } @S_XOR_B64.sem(i64 %S0_u64, i64 %S1_u64) {
  %t1 = xor i64 %S0_u64, %S1_u64 
  %t2 = icmp ne i64 %t1, 0 
  %t3 = insertvalue { i64, i1 } undef, i64 %t1, 0 
  %t4 = insertvalue { i64, i1 } %t3, i1 %t2, 1 
  ret { i64, i1 } %t4
}

define { i32, i1 } @S_ANDN2_B32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = xor i32 %S1_u32, -1 
  %t2 = and i32 %S0_u32, %t1 
  %t3 = icmp ne i32 %t2, 0 
  %t4 = insertvalue { i32, i1 } undef, i32 %t2, 0 
  %t5 = insertvalue { i32, i1 } %t4, i1 %t3, 1 
  ret { i32, i1 } %t5
}

define { i64, i1 } @S_ANDN2_B64.sem(i64 %S0_u64, i64 %S1_u64) {
  %t1 = xor i64 %S1_u64, -1 
  %t2 = and i64 %S0_u64, %t1 
  %t3 = icmp ne i64 %t2, 0 
  %t4 = insertvalue { i64, i1 } undef, i64 %t2, 0 
  %t5 = insertvalue { i64, i1 } %t4, i1 %t3, 1 
  ret { i64, i1 } %t5
}

define { i32, i1 } @S_ORN2_B32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = xor i32 %S1_u32, -1 
  %t2 = or i32 %S0_u32, %t1 
  %t3 = icmp ne i32 %t2, 0 
  %t4 = insertvalue { i32, i1 } undef, i32 %t2, 0 
  %t5 = insertvalue { i32, i1 } %t4, i1 %t3, 1 
  ret { i32, i1 } %t5
}

define { i64, i1 } @S_ORN2_B64.sem(i64 %S0_u64, i64 %S1_u64) {
  %t1 = xor i64 %S1_u64, -1 
  %t2 = or i64 %S0_u64, %t1 
  %t3 = icmp ne i64 %t2, 0 
  %t4 = insertvalue { i64, i1 } undef, i64 %t2, 0 
  %t5 = insertvalue { i64, i1 } %t4, i1 %t3, 1 
  ret { i64, i1 } %t5
}

define { i32, i1 } @S_NAND_B32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = and i32 %S0_u32, %S1_u32 
  %t2 = xor i32 %t1, -1 
  %t3 = icmp ne i32 %t2, 0 
  %t4 = insertvalue { i32, i1 } undef, i32 %t2, 0 
  %t5 = insertvalue { i32, i1 } %t4, i1 %t3, 1 
  ret { i32, i1 } %t5
}

define { i64, i1 } @S_NAND_B64.sem(i64 %S0_u64, i64 %S1_u64) {
  %t1 = and i64 %S0_u64, %S1_u64 
  %t2 = xor i64 %t1, -1 
  %t3 = icmp ne i64 %t2, 0 
  %t4 = insertvalue { i64, i1 } undef, i64 %t2, 0 
  %t5 = insertvalue { i64, i1 } %t4, i1 %t3, 1 
  ret { i64, i1 } %t5
}

define { i32, i1 } @S_NOR_B32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = or i32 %S0_u32, %S1_u32 
  %t2 = xor i32 %t1, -1 
  %t3 = icmp ne i32 %t2, 0 
  %t4 = insertvalue { i32, i1 } undef, i32 %t2, 0 
  %t5 = insertvalue { i32, i1 } %t4, i1 %t3, 1 
  ret { i32, i1 } %t5
}

define { i64, i1 } @S_NOR_B64.sem(i64 %S0_u64, i64 %S1_u64) {
  %t1 = or i64 %S0_u64, %S1_u64 
  %t2 = xor i64 %t1, -1 
  %t3 = icmp ne i64 %t2, 0 
  %t4 = insertvalue { i64, i1 } undef, i64 %t2, 0 
  %t5 = insertvalue { i64, i1 } %t4, i1 %t3, 1 
  ret { i64, i1 } %t5
}

define { i32, i1 } @S_XNOR_B32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = xor i32 %S0_u32, %S1_u32 
  %t2 = xor i32 %t1, -1 
  %t3 = icmp ne i32 %t2, 0 
  %t4 = insertvalue { i32, i1 } undef, i32 %t2, 0 
  %t5 = insertvalue { i32, i1 } %t4, i1 %t3, 1 
  ret { i32, i1 } %t5
}

define { i64, i1 } @S_XNOR_B64.sem(i64 %S0_u64, i64 %S1_u64) {
  %t1 = xor i64 %S0_u64, %S1_u64 
  %t2 = xor i64 %t1, -1 
  %t3 = icmp ne i64 %t2, 0 
  %t4 = insertvalue { i64, i1 } undef, i64 %t2, 0 
  %t5 = insertvalue { i64, i1 } %t4, i1 %t3, 1 
  ret { i64, i1 } %t5
}

define { i32, i1 } @S_LSHL_B32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = trunc i32 %S1_u32 to i5 
  %t2 = zext i5 %t1 to i32 
  %t3 = and i32 %t2, 31 
  %t4 = shl i32 %S0_u32, %t3 
  %t5 = icmp ne i32 %t4, 0 
  %t6 = insertvalue { i32, i1 } undef, i32 %t4, 0 
  %t7 = insertvalue { i32, i1 } %t6, i1 %t5, 1 
  ret { i32, i1 } %t7
}

define { i64, i1 } @S_LSHL_B64.sem(i64 %S0_u64, i32 %S1_u32) {
  %t1 = trunc i32 %S1_u32 to i6 
  %t2 = zext i6 %t1 to i32 
  %t3 = zext i32 %t2 to i64 
  %t4 = and i64 %t3, 63 
  %t5 = shl i64 %S0_u64, %t4 
  %t6 = icmp ne i64 %t5, 0 
  %t7 = insertvalue { i64, i1 } undef, i64 %t5, 0 
  %t8 = insertvalue { i64, i1 } %t7, i1 %t6, 1 
  ret { i64, i1 } %t8
}

define { i32, i1 } @S_LSHR_B32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = trunc i32 %S1_u32 to i5 
  %t2 = zext i5 %t1 to i32 
  %t3 = and i32 %t2, 31 
  %t4 = lshr i32 %S0_u32, %t3 
  %t5 = icmp ne i32 %t4, 0 
  %t6 = insertvalue { i32, i1 } undef, i32 %t4, 0 
  %t7 = insertvalue { i32, i1 } %t6, i1 %t5, 1 
  ret { i32, i1 } %t7
}

define { i64, i1 } @S_LSHR_B64.sem(i64 %S0_u64, i32 %S1_u32) {
  %t1 = trunc i32 %S1_u32 to i6 
  %t2 = zext i6 %t1 to i32 
  %t3 = zext i32 %t2 to i64 
  %t4 = and i64 %t3, 63 
  %t5 = lshr i64 %S0_u64, %t4 
  %t6 = icmp ne i64 %t5, 0 
  %t7 = insertvalue { i64, i1 } undef, i64 %t5, 0 
  %t8 = insertvalue { i64, i1 } %t7, i1 %t6, 1 
  ret { i64, i1 } %t8
}

define { i32, i1 } @S_ASHR_I32.sem(i32 %S0_i32, i32 %S1_u32) {
  %t1 = sext i32 %S0_i32 to i64 
  %t2 = trunc i32 %S1_u32 to i5 
  %t3 = zext i5 %t2 to i32 
  %t4 = zext i32 %t3 to i64 
  %t5 = and i64 %t4, 63 
  %t6 = ashr i64 %t1, %t5 
  %t7 = trunc i64 %t6 to i32 
  %t8 = icmp ne i32 %t7, 0 
  %t9 = insertvalue { i32, i1 } undef, i32 %t7, 0 
  %t10 = insertvalue { i32, i1 } %t9, i1 %t8, 1 
  ret { i32, i1 } %t10
}

define { i64, i1 } @S_ASHR_I64.sem(i64 %S0_i64, i32 %S1_u32) {
  %t1 = trunc i32 %S1_u32 to i6 
  %t2 = zext i6 %t1 to i32 
  %t3 = zext i32 %t2 to i64 
  %t4 = and i64 %t3, 63 
  %t5 = ashr i64 %S0_i64, %t4 
  %t6 = icmp ne i64 %t5, 0 
  %t7 = insertvalue { i64, i1 } undef, i64 %t5, 0 
  %t8 = insertvalue { i64, i1 } %t7, i1 %t6, 1 
  ret { i64, i1 } %t8
}

define { i32 } @S_BFM_B32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = trunc i32 %S0_u32 to i5 
  %t2 = zext i5 %t1 to i32 
  %t3 = and i32 %t2, 31 
  %t4 = shl i32 1, %t3 
  %t5 = sub i32 %t4, 1 
  %t6 = trunc i32 %S1_u32 to i5 
  %t7 = zext i5 %t6 to i32 
  %t8 = and i32 %t7, 31 
  %t9 = shl i32 %t5, %t8 
  %t10 = insertvalue { i32 } undef, i32 %t9, 0 
  ret { i32 } %t10
}

define { i64 } @S_BFM_B64.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = trunc i32 %S0_u32 to i6 
  %t2 = zext i6 %t1 to i32 
  %t3 = zext i32 %t2 to i64 
  %t4 = and i64 %t3, 63 
  %t5 = shl i64 1, %t4 
  %t6 = sub i64 %t5, 1 
  %t7 = trunc i32 %S1_u32 to i6 
  %t8 = zext i6 %t7 to i32 
  %t9 = zext i32 %t8 to i64 
  %t10 = and i64 %t9, 63 
  %t11 = shl i64 %t6, %t10 
  %t12 = insertvalue { i64 } undef, i64 %t11, 0 
  ret { i64 } %t12
}

define { i32 } @S_MUL_I32.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = mul i32 %S0_i32, %S1_i32 
  %t2 = insertvalue { i32 } undef, i32 %t1, 0 
  ret { i32 } %t2
}

define { i32, i1 } @S_BFE_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = trunc i32 %S1_u32 to i5 
  %t2 = zext i5 %t1 to i32 
  %t3 = and i32 %t2, 31 
  %t4 = lshr i32 %S0_u32, %t3 
  %t5 = lshr i32 %S1_u32, 16 
  %t6 = trunc i32 %t5 to i7 
  %t7 = zext i7 %t6 to i32 
  %t8 = and i32 %t7, 31 
  %t9 = shl i32 1, %t8 
  %t10 = sub i32 %t9, 1 
  %t11 = and i32 %t4, %t10 
  %t12 = icmp ne i32 %t11, 0 
  %t13 = insertvalue { i32, i1 } undef, i32 %t11, 0 
  %t14 = insertvalue { i32, i1 } %t13, i1 %t12, 1 
  ret { i32, i1 } %t14
}

define { i32, i1 } @S_BFE_I32.sem(i32 %S0_i32, i32 %S1_u32) {
  %t1 = trunc i32 %S1_u32 to i5 
  %t2 = zext i5 %t1 to i32 
  %t3 = and i32 %t2, 31 
  %t4 = ashr i32 %S0_i32, %t3 
  %t5 = lshr i32 %S1_u32, 16 
  %t6 = trunc i32 %t5 to i7 
  %t7 = zext i7 %t6 to i32 
  %t8 = and i32 %t7, 31 
  %t9 = shl i32 1, %t8 
  %t10 = sub i32 %t9, 1 
  %t11 = and i32 %t4, %t10 
  %t12 = lshr i32 %S1_u32, 16 
  %t13 = trunc i32 %t12 to i7 
  %t14 = zext i7 %t13 to i32 
  %t15 = sub i32 32, %t14 
  %t16 = shl i32 %t11, %t15 
  %t17 = ashr i32 %t16, %t15 
  %t18 = icmp eq i32 %t14, 0 
  %t19 = select i1 %t18, i32 0, i32 %t17 
  %t20 = icmp ne i32 %t19, 0 
  %t21 = insertvalue { i32, i1 } undef, i32 %t19, 0 
  %t22 = insertvalue { i32, i1 } %t21, i1 %t20, 1 
  ret { i32, i1 } %t22
}

define { i64, i1 } @S_BFE_U64.sem(i64 %S0_u64, i32 %S1_u32) {
  %t1 = trunc i32 %S1_u32 to i6 
  %t2 = zext i6 %t1 to i32 
  %t3 = zext i32 %t2 to i64 
  %t4 = and i64 %t3, 63 
  %t5 = lshr i64 %S0_u64, %t4 
  %t6 = lshr i32 %S1_u32, 16 
  %t7 = trunc i32 %t6 to i7 
  %t8 = zext i7 %t7 to i32 
  %t9 = zext i32 %t8 to i64 
  %t10 = and i64 %t9, 63 
  %t11 = shl i64 1, %t10 
  %t12 = sub i64 %t11, 1 
  %t13 = and i64 %t5, %t12 
  %t14 = icmp ne i64 %t13, 0 
  %t15 = insertvalue { i64, i1 } undef, i64 %t13, 0 
  %t16 = insertvalue { i64, i1 } %t15, i1 %t14, 1 
  ret { i64, i1 } %t16
}

define { i64, i1 } @S_BFE_I64.sem(i64 %S0_i64, i32 %S1_u32) {
  %t1 = trunc i32 %S1_u32 to i6 
  %t2 = zext i6 %t1 to i32 
  %t3 = zext i32 %t2 to i64 
  %t4 = and i64 %t3, 63 
  %t5 = ashr i64 %S0_i64, %t4 
  %t6 = lshr i32 %S1_u32, 16 
  %t7 = trunc i32 %t6 to i7 
  %t8 = zext i7 %t7 to i32 
  %t9 = zext i32 %t8 to i64 
  %t10 = and i64 %t9, 63 
  %t11 = shl i64 1, %t10 
  %t12 = sub i64 %t11, 1 
  %t13 = and i64 %t5, %t12 
  %t14 = lshr i32 %S1_u32, 16 
  %t15 = trunc i32 %t14 to i7 
  %t16 = zext i7 %t15 to i32 
  %t17 = zext i32 %t16 to i64 
  %t18 = sub i64 64, %t17 
  %t19 = shl i64 %t13, %t18 
  %t20 = ashr i64 %t19, %t18 
  %t21 = icmp eq i64 %t17, 0 
  %t22 = select i1 %t21, i64 0, i64 %t20 
  %t23 = icmp ne i64 %t22, 0 
  %t24 = insertvalue { i64, i1 } undef, i64 %t22, 0 
  %t25 = insertvalue { i64, i1 } %t24, i1 %t23, 1 
  ret { i64, i1 } %t25
}

define { i32, i1 } @S_ABSDIFF_I32.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = sub i32 %S0_i32, %S1_i32 
  %t2 = icmp slt i32 %t1, 0 
  %t3 = sub i32 0, %t1 
  %t4 = select i1 %t2, i32 %t3, i32 %t1 
  %t5 = icmp ne i32 %t4, 0 
  %t6 = insertvalue { i32, i1 } undef, i32 %t4, 0 
  %t7 = insertvalue { i32, i1 } %t6, i1 %t5, 1 
  ret { i32, i1 } %t7
}

define { i32 } @S_MUL_HI_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = zext i32 %S0_u32 to i64 
  %t2 = zext i32 %S1_u32 to i64 
  %t3 = mul i64 %t1, %t2 
  %t4 = zext i32 32 to i64 
  %t5 = and i64 %t4, 63 
  %t6 = lshr i64 %t3, %t5 
  %t7 = trunc i64 %t6 to i32 
  %t8 = insertvalue { i32 } undef, i32 %t7, 0 
  ret { i32 } %t8
}

define { i32 } @S_MUL_HI_I32.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = sext i32 %S0_i32 to i64 
  %t2 = sext i32 %S1_i32 to i64 
  %t3 = mul i64 %t1, %t2 
  %t4 = zext i32 32 to i64 
  %t5 = and i64 %t4, 63 
  %t6 = ashr i64 %t3, %t5 
  %t7 = trunc i64 %t6 to i32 
  %t8 = insertvalue { i32 } undef, i32 %t7, 0 
  ret { i32 } %t8
}

define { i32, i1 } @S_LSHL1_ADD_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = zext i32 %S0_u32 to i64 
  %t2 = zext i32 1 to i64 
  %t3 = and i64 %t2, 63 
  %t4 = shl i64 %t1, %t3 
  %t5 = zext i32 %S1_u32 to i64 
  %t6 = add i64 %t4, %t5 
  %t7 = icmp uge i64 %t6, 4294967296 
  %t8 = select i1 %t7, i1 1, i1 0 
  %t9 = trunc i64 %t6 to i32 
  %t10 = insertvalue { i32, i1 } undef, i32 %t9, 0 
  %t11 = insertvalue { i32, i1 } %t10, i1 %t8, 1 
  ret { i32, i1 } %t11
}

define { i32, i1 } @S_LSHL2_ADD_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = zext i32 %S0_u32 to i64 
  %t2 = zext i32 2 to i64 
  %t3 = and i64 %t2, 63 
  %t4 = shl i64 %t1, %t3 
  %t5 = zext i32 %S1_u32 to i64 
  %t6 = add i64 %t4, %t5 
  %t7 = icmp uge i64 %t6, 4294967296 
  %t8 = select i1 %t7, i1 1, i1 0 
  %t9 = trunc i64 %t6 to i32 
  %t10 = insertvalue { i32, i1 } undef, i32 %t9, 0 
  %t11 = insertvalue { i32, i1 } %t10, i1 %t8, 1 
  ret { i32, i1 } %t11
}

define { i32, i1 } @S_LSHL3_ADD_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = zext i32 %S0_u32 to i64 
  %t2 = zext i32 3 to i64 
  %t3 = and i64 %t2, 63 
  %t4 = shl i64 %t1, %t3 
  %t5 = zext i32 %S1_u32 to i64 
  %t6 = add i64 %t4, %t5 
  %t7 = icmp uge i64 %t6, 4294967296 
  %t8 = select i1 %t7, i1 1, i1 0 
  %t9 = trunc i64 %t6 to i32 
  %t10 = insertvalue { i32, i1 } undef, i32 %t9, 0 
  %t11 = insertvalue { i32, i1 } %t10, i1 %t8, 1 
  ret { i32, i1 } %t11
}

define { i32, i1 } @S_LSHL4_ADD_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = zext i32 %S0_u32 to i64 
  %t2 = zext i32 4 to i64 
  %t3 = and i64 %t2, 63 
  %t4 = shl i64 %t1, %t3 
  %t5 = zext i32 %S1_u32 to i64 
  %t6 = add i64 %t4, %t5 
  %t7 = icmp uge i64 %t6, 4294967296 
  %t8 = select i1 %t7, i1 1, i1 0 
  %t9 = trunc i64 %t6 to i32 
  %t10 = insertvalue { i32, i1 } undef, i32 %t9, 0 
  %t11 = insertvalue { i32, i1 } %t10, i1 %t8, 1 
  ret { i32, i1 } %t11
}

define { i32 } @S_PACK_LL_B32_B16.sem(i32 %S1_u32, i32 %S0_u32) {
  %t1 = trunc i32 %S1_u32 to i16 
  %t2 = trunc i32 %S0_u32 to i16 
  %t3 = zext i16 %t2 to i32 
  %t4 = or i32 0, %t3 
  %t5 = zext i16 %t1 to i32 
  %t6 = shl i32 %t5, 16 
  %t7 = or i32 %t4, %t6 
  %t8 = insertvalue { i32 } undef, i32 %t7, 0 
  ret { i32 } %t8
}

define { i32 } @S_PACK_LH_B32_B16.sem(i32 %S1_u32, i32 %S0_u32) {
  %t1 = lshr i32 %S1_u32, 16 
  %t2 = trunc i32 %t1 to i16 
  %t3 = trunc i32 %S0_u32 to i16 
  %t4 = zext i16 %t3 to i32 
  %t5 = or i32 0, %t4 
  %t6 = zext i16 %t2 to i32 
  %t7 = shl i32 %t6, 16 
  %t8 = or i32 %t5, %t7 
  %t9 = insertvalue { i32 } undef, i32 %t8, 0 
  ret { i32 } %t9
}

define { i32 } @S_PACK_HH_B32_B16.sem(i32 %S1_u32, i32 %S0_u32) {
  %t1 = lshr i32 %S1_u32, 16 
  %t2 = trunc i32 %t1 to i16 
  %t3 = lshr i32 %S0_u32, 16 
  %t4 = trunc i32 %t3 to i16 
  %t5 = zext i16 %t4 to i32 
  %t6 = or i32 0, %t5 
  %t7 = zext i16 %t2 to i32 
  %t8 = shl i32 %t7, 16 
  %t9 = or i32 %t6, %t8 
  %t10 = insertvalue { i32 } undef, i32 %t9, 0 
  ret { i32 } %t10
}

define { i1 } @S_CMP_EQ_I32.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = icmp eq i32 %S0_i32, %S1_i32 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @S_CMP_LG_I32.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = icmp ne i32 %S0_i32, %S1_i32 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @S_CMP_GT_I32.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = icmp sgt i32 %S0_i32, %S1_i32 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @S_CMP_GE_I32.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = icmp sge i32 %S0_i32, %S1_i32 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @S_CMP_LT_I32.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = icmp slt i32 %S0_i32, %S1_i32 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @S_CMP_LE_I32.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = icmp sle i32 %S0_i32, %S1_i32 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @S_CMP_EQ_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = icmp eq i32 %S0_u32, %S1_u32 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @S_CMP_LG_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = icmp ne i32 %S0_u32, %S1_u32 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @S_CMP_GT_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = icmp ugt i32 %S0_u32, %S1_u32 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @S_CMP_GE_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = icmp uge i32 %S0_u32, %S1_u32 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @S_CMP_LT_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = icmp ult i32 %S0_u32, %S1_u32 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @S_CMP_LE_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = icmp ule i32 %S0_u32, %S1_u32 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @S_BITCMP0_B32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = trunc i32 %S1_u32 to i5 
  %t2 = zext i5 %t1 to i32 
  %t3 = lshr i32 %S0_u32, %t2 
  %t4 = trunc i32 %t3 to i1 
  %t5 = icmp eq i1 %t4, 0 
  %t6 = insertvalue { i1 } undef, i1 %t5, 0 
  ret { i1 } %t6
}

define { i1 } @S_BITCMP1_B32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = trunc i32 %S1_u32 to i5 
  %t2 = zext i5 %t1 to i32 
  %t3 = lshr i32 %S0_u32, %t2 
  %t4 = trunc i32 %t3 to i1 
  %t5 = icmp eq i1 %t4, 1 
  %t6 = insertvalue { i1 } undef, i1 %t5, 0 
  ret { i1 } %t6
}

define { i1 } @S_BITCMP0_B64.sem(i64 %S0_u64, i32 %S1_u32) {
  %t1 = trunc i32 %S1_u32 to i6 
  %t2 = zext i6 %t1 to i64 
  %t3 = lshr i64 %S0_u64, %t2 
  %t4 = trunc i64 %t3 to i1 
  %t5 = icmp eq i1 %t4, 0 
  %t6 = insertvalue { i1 } undef, i1 %t5, 0 
  ret { i1 } %t6
}

define { i1 } @S_BITCMP1_B64.sem(i64 %S0_u64, i32 %S1_u32) {
  %t1 = trunc i32 %S1_u32 to i6 
  %t2 = zext i6 %t1 to i64 
  %t3 = lshr i64 %S0_u64, %t2 
  %t4 = trunc i64 %t3 to i1 
  %t5 = icmp eq i1 %t4, 1 
  %t6 = insertvalue { i1 } undef, i1 %t5, 0 
  ret { i1 } %t6
}

define void @S_SETVSKIP.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = trunc i32 %S1_u32 to i5 
  %t2 = zext i5 %t1 to i32 
  %t3 = lshr i32 %S0_u32, %t2 
  %t4 = trunc i32 %t3 to i1 
  ret void
}

define { i1 } @S_CMP_EQ_U64.sem(i64 %S0_u64, i64 %S1_u64) {
  %t1 = icmp eq i64 %S0_u64, %S1_u64 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @S_CMP_LG_U64.sem(i64 %S0_u64, i64 %S1_u64) {
  %t1 = icmp ne i64 %S0_u64, %S1_u64 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i32 } @S_MOVK_I32.sem(i32 %S0_i32) {
  %t1 = trunc i32 %S0_i32 to i16 
  %t2 = sext i16 %t1 to i64 
  %t3 = trunc i64 %t2 to i32 
  %t4 = insertvalue { i32 } undef, i32 %t3, 0 
  ret { i32 } %t4
}

define { i32 } @S_CMOVK_I32.sem(i1 %scc, i32 %S0_i32, i32 %D0) {
  %t1 = trunc i32 %S0_i32 to i16 
  %t2 = sext i16 %t1 to i64 
  %t3 = trunc i64 %t2 to i32 
  %t4 = select i1 %scc, i32 %t3, i32 %D0 
  %t5 = insertvalue { i32 } undef, i32 %t4, 0 
  ret { i32 } %t5
}

define { i1 } @S_CMPK_EQ_I32.sem(i32 %S0_i32, i16 %SIMM16) {
  %t1 = sext i16 %SIMM16 to i64 
  %t2 = trunc i64 %t1 to i32 
  %t3 = icmp eq i32 %S0_i32, %t2 
  %t4 = insertvalue { i1 } undef, i1 %t3, 0 
  ret { i1 } %t4
}

define { i1 } @S_CMPK_LG_I32.sem(i32 %S0_i32, i16 %SIMM16) {
  %t1 = sext i16 %SIMM16 to i64 
  %t2 = trunc i64 %t1 to i32 
  %t3 = icmp ne i32 %S0_i32, %t2 
  %t4 = insertvalue { i1 } undef, i1 %t3, 0 
  ret { i1 } %t4
}

define { i1 } @S_CMPK_GT_I32.sem(i32 %S0_i32, i16 %SIMM16) {
  %t1 = sext i16 %SIMM16 to i64 
  %t2 = trunc i64 %t1 to i32 
  %t3 = icmp sgt i32 %S0_i32, %t2 
  %t4 = insertvalue { i1 } undef, i1 %t3, 0 
  ret { i1 } %t4
}

define { i1 } @S_CMPK_GE_I32.sem(i32 %S0_i32, i16 %SIMM16) {
  %t1 = sext i16 %SIMM16 to i64 
  %t2 = trunc i64 %t1 to i32 
  %t3 = icmp sge i32 %S0_i32, %t2 
  %t4 = insertvalue { i1 } undef, i1 %t3, 0 
  ret { i1 } %t4
}

define { i1 } @S_CMPK_LT_I32.sem(i32 %S0_i32, i16 %SIMM16) {
  %t1 = sext i16 %SIMM16 to i64 
  %t2 = trunc i64 %t1 to i32 
  %t3 = icmp slt i32 %S0_i32, %t2 
  %t4 = insertvalue { i1 } undef, i1 %t3, 0 
  ret { i1 } %t4
}

define { i1 } @S_CMPK_LE_I32.sem(i32 %S0_i32, i16 %SIMM16) {
  %t1 = sext i16 %SIMM16 to i64 
  %t2 = trunc i64 %t1 to i32 
  %t3 = icmp sle i32 %S0_i32, %t2 
  %t4 = insertvalue { i1 } undef, i1 %t3, 0 
  ret { i1 } %t4
}

define { i1 } @S_CMPK_EQ_U32.sem(i32 %S0_u32, i16 %SIMM16) {
  %t1 = zext i16 %SIMM16 to i32 
  %t2 = icmp eq i32 %S0_u32, %t1 
  %t3 = insertvalue { i1 } undef, i1 %t2, 0 
  ret { i1 } %t3
}

define { i1 } @S_CMPK_LG_U32.sem(i32 %S0_u32, i16 %SIMM16) {
  %t1 = zext i16 %SIMM16 to i32 
  %t2 = icmp ne i32 %S0_u32, %t1 
  %t3 = insertvalue { i1 } undef, i1 %t2, 0 
  ret { i1 } %t3
}

define { i1 } @S_CMPK_GT_U32.sem(i32 %S0_u32, i16 %SIMM16) {
  %t1 = zext i16 %SIMM16 to i32 
  %t2 = icmp ugt i32 %S0_u32, %t1 
  %t3 = insertvalue { i1 } undef, i1 %t2, 0 
  ret { i1 } %t3
}

define { i1 } @S_CMPK_GE_U32.sem(i32 %S0_u32, i16 %SIMM16) {
  %t1 = zext i16 %SIMM16 to i32 
  %t2 = icmp uge i32 %S0_u32, %t1 
  %t3 = insertvalue { i1 } undef, i1 %t2, 0 
  ret { i1 } %t3
}

define { i1 } @S_CMPK_LT_U32.sem(i32 %S0_u32, i16 %SIMM16) {
  %t1 = zext i16 %SIMM16 to i32 
  %t2 = icmp ult i32 %S0_u32, %t1 
  %t3 = insertvalue { i1 } undef, i1 %t2, 0 
  ret { i1 } %t3
}

define { i1 } @S_CMPK_LE_U32.sem(i32 %S0_u32, i16 %SIMM16) {
  %t1 = zext i16 %SIMM16 to i32 
  %t2 = icmp ule i32 %S0_u32, %t1 
  %t3 = insertvalue { i1 } undef, i1 %t2, 0 
  ret { i1 } %t3
}

define { i32, i1 } @S_ADDK_I32.sem(i32 %D0, i32 %S0_i32) {
  %t1 = trunc i32 %S0_i32 to i16 
  %t2 = sext i16 %t1 to i64 
  %t3 = trunc i64 %t2 to i32 
  %t4 = add i32 %D0, %t3 
  %t5 = lshr i32 %D0, 31 
  %t6 = trunc i32 %t5 to i1 
  %t7 = trunc i32 %S0_i32 to i16 
  %t8 = trunc i32 15 to i16 
  %t9 = lshr i16 %t7, %t8 
  %t10 = trunc i16 %t9 to i1 
  %t11 = icmp eq i1 %t6, %t10 
  %t12 = lshr i32 %D0, 31 
  %t13 = trunc i32 %t12 to i1 
  %t14 = lshr i32 %t4, 31 
  %t15 = trunc i32 %t14 to i1 
  %t16 = icmp ne i1 %t13, %t15 
  %t17 = and i1 %t11, %t16 
  %t18 = insertvalue { i32, i1 } undef, i32 %t4, 0 
  %t19 = insertvalue { i32, i1 } %t18, i1 %t17, 1 
  ret { i32, i1 } %t19
}

define { i32 } @S_MULK_I32.sem(i32 %D0, i32 %S0_i32) {
  %t1 = trunc i32 %S0_i32 to i16 
  %t2 = sext i16 %t1 to i64 
  %t3 = trunc i64 %t2 to i32 
  %t4 = mul i32 %D0, %t3 
  %t5 = insertvalue { i32 } undef, i32 %t4, 0 
  ret { i32 } %t5
}

define { i64, i64 } @S_CALL_B64.sem(i64 %pc, i16 %SIMM16) {
  %t1 = add i64 %pc, 4 
  %t2 = mul i16 %SIMM16, 4 
  %t3 = sext i16 %t2 to i64 
  %t4 = add i64 %pc, %t3 
  %t5 = add i64 %t4, 4 
  %t6 = insertvalue { i64, i64 } undef, i64 %t1, 0 
  %t7 = insertvalue { i64, i64 } %t6, i64 %t5, 1 
  ret { i64, i64 } %t7
}

define void @S_NOP.sem() {
  ret void
}

define { i1 } @S_ENDPGM.sem() {
  %r = insertvalue { i1 } undef, i1 true, 0
  ret { i1 } %r
}

define { i64 } @S_BRANCH.sem(i64 %pc, i16 %SIMM16) {
  %t1 = mul i16 %SIMM16, 4 
  %t2 = sext i16 %t1 to i64 
  %t3 = add i64 %pc, %t2 
  %t4 = add i64 %t3, 4 
  %t5 = insertvalue { i64 } undef, i64 %t4, 0 
  ret { i64 } %t5
}

define void @S_WAKEUP.sem() {
  ret void
}

define { i64 } @S_CBRANCH_SCC0.sem(i1 %scc, i64 %pc, i16 %SIMM16) {
  %t1 = icmp eq i1 %scc, 0 
  %t2 = mul i16 %SIMM16, 4 
  %t3 = sext i16 %t2 to i64 
  %t4 = add i64 %pc, %t3 
  %t5 = add i64 %t4, 4 
  %t6 = add i64 %pc, 4 
  %t7 = select i1 %t1, i64 %t5, i64 %t6 
  %t8 = insertvalue { i64 } undef, i64 %t7, 0 
  ret { i64 } %t8
}

define { i64 } @S_CBRANCH_SCC1.sem(i1 %scc, i64 %pc, i16 %SIMM16) {
  %t1 = icmp eq i1 %scc, 1 
  %t2 = mul i16 %SIMM16, 4 
  %t3 = sext i16 %t2 to i64 
  %t4 = add i64 %pc, %t3 
  %t5 = add i64 %t4, 4 
  %t6 = add i64 %pc, 4 
  %t7 = select i1 %t1, i64 %t5, i64 %t6 
  %t8 = insertvalue { i64 } undef, i64 %t7, 0 
  ret { i64 } %t8
}

define { i64 } @S_CBRANCH_VCCZ.sem(i64 %vcc, i64 %pc, i16 %SIMM16) {
  %t1 = icmp eq i64 %vcc, 0 
  %t2 = icmp eq i1 %t1, 1 
  %t3 = mul i16 %SIMM16, 4 
  %t4 = sext i16 %t3 to i64 
  %t5 = add i64 %pc, %t4 
  %t6 = add i64 %t5, 4 
  %t7 = add i64 %pc, 4 
  %t8 = select i1 %t2, i64 %t6, i64 %t7 
  %t9 = insertvalue { i64 } undef, i64 %t8, 0 
  ret { i64 } %t9
}

define { i64 } @S_CBRANCH_VCCNZ.sem(i64 %vcc, i64 %pc, i16 %SIMM16) {
  %t1 = icmp eq i64 %vcc, 0 
  %t2 = icmp eq i1 %t1, 0 
  %t3 = mul i16 %SIMM16, 4 
  %t4 = sext i16 %t3 to i64 
  %t5 = add i64 %pc, %t4 
  %t6 = add i64 %t5, 4 
  %t7 = add i64 %pc, 4 
  %t8 = select i1 %t2, i64 %t6, i64 %t7 
  %t9 = insertvalue { i64 } undef, i64 %t8, 0 
  ret { i64 } %t9
}

define { i64 } @S_CBRANCH_EXECZ.sem(i64 %exec, i64 %pc, i16 %SIMM16) {
  %t1 = icmp eq i64 %exec, 0 
  %t2 = icmp eq i1 %t1, 1 
  %t3 = mul i16 %SIMM16, 4 
  %t4 = sext i16 %t3 to i64 
  %t5 = add i64 %pc, %t4 
  %t6 = add i64 %t5, 4 
  %t7 = add i64 %pc, 4 
  %t8 = select i1 %t2, i64 %t6, i64 %t7 
  %t9 = insertvalue { i64 } undef, i64 %t8, 0 
  ret { i64 } %t9
}

define { i64 } @S_CBRANCH_EXECNZ.sem(i64 %exec, i64 %pc, i16 %SIMM16) {
  %t1 = icmp eq i64 %exec, 0 
  %t2 = icmp eq i1 %t1, 0 
  %t3 = mul i16 %SIMM16, 4 
  %t4 = sext i16 %t3 to i64 
  %t5 = add i64 %pc, %t4 
  %t6 = add i64 %t5, 4 
  %t7 = add i64 %pc, 4 
  %t8 = select i1 %t2, i64 %t6, i64 %t7 
  %t9 = insertvalue { i64 } undef, i64 %t8, 0 
  ret { i64 } %t9
}

define void @S_BARRIER.sem() {
  ret void
}

define void @S_SLEEP.sem() {
  ret void
}

define void @S_SETPRIO.sem() {
  ret void
}

define void @S_SENDMSG.sem() {
  ret void
}

define void @S_ICACHE_INV.sem() {
  ret void
}

define void @S_INCPERFLEVEL.sem() {
  ret void
}

define void @S_DECPERFLEVEL.sem() {
  ret void
}

define void @S_TTRACEDATA.sem() {
  ret void
}

define void @S_WAITCNT.sem() {
  ret void
}
