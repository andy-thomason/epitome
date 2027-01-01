; Vector ALU. Written by gen_gfx950.py.
define void @V_NOP.VOP1() "enc"="01111110000000000000000000000000" "asm"="v_nop" "asmonly" {
  ret void
}
define void @V_MOV_B32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00000001 src0_0:9=src0 }" "asm"="v_mov_b32_e32 {vdst}, {src0}" "asmonly" "sem"="V_MOV_B32.sem" "in"="src0" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MOV_B32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00000001011111111 }" "asm"="v_mov_b32_e32 {vdst}, {lit:h32}" "asmonly" "sem"="V_MOV_B32.sem" "in"="lit" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MOV_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00 neg0_61:1=(src0>>9)&1 00000000000000000000 src0_32:9=src0&511 11010001010000010 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mov_b32_e64 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_READFIRSTLANE_B32.VOP1(i32 "enum"="e14" %vdst, i32 "enum"="e0" %src0) "enc"="{ if((vdst<128)|(vdst>208)) if((vdst<235)|(vdst>238)) if((vdst<240)|(vdst>248)) if((vdst<256)|(vdst>636)) if((vdst<638)|(vdst>720)) if((vdst<747)|(vdst>760)) if((vdst<763)|(vdst>765)) if((vdst<768)|(vdst>1023)) if((src0<0)|(src0>255)) 0111111 vdst_17:8=vdst 00000010 src0_0:9=src0 }" "asm"="v_readfirstlane_b32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_I32_F64.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e19" %src0) "enc"="{ if((vdst<256)|(vdst>511)) 0111111 vdst_17:8=vdst 00000011 src0_0:9=src0 }" "asm"="v_cvt_i32_f64_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_I32_F64.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00000011011111111 }" "asm"="v_cvt_i32_f64_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_I32_F64.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e20" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101000011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_i32_f64_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_F64_I32.VOP1(i32 "enum"="e1" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00000100 src0_0:9=src0 }" "asm"="v_cvt_f64_i32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_F64_I32.VOP1.lit.lit(i32 "enum"="e1" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) literal_32:32=lit 0111111 vdst_17:8=vdst 00000100011111111 }" "asm"="v_cvt_f64_i32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_F64_I32.VOP3(i32 "enum"="e1" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101000100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_f64_i32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_F32_I32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00000101 src0_0:9=src0 }" "asm"="v_cvt_f32_i32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_F32_I32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00000101011111111 }" "asm"="v_cvt_f32_i32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_F32_I32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101000101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_f32_i32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_F32_U32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00000110 src0_0:9=src0 }" "asm"="v_cvt_f32_u32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_F32_U32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00000110011111111 }" "asm"="v_cvt_f32_u32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_F32_U32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101000110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_f32_u32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_U32_F32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00000111 src0_0:9=src0 }" "asm"="v_cvt_u32_f32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_U32_F32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00000111011111111 }" "asm"="v_cvt_u32_f32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_U32_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101000111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_u32_f32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_I32_F32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00001000 src0_0:9=src0 }" "asm"="v_cvt_i32_f32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_I32_F32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00001000011111111 }" "asm"="v_cvt_i32_f32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_I32_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101001000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_i32_f32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_F16_F32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00001010 src0_0:9=src0 }" "asm"="v_cvt_f16_f32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_F16_F32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00001010011111111 }" "asm"="v_cvt_f16_f32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_F16_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101001010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_f16_f32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_F32_F16.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00001011 src0_0:9=src0 }" "asm"="v_cvt_f32_f16_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_F32_F16.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00001011011111111 }" "asm"="v_cvt_f32_f16_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_F32_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101001011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_f32_f16_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_RPI_I32_F32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00001100 src0_0:9=src0 }" "asm"="v_cvt_rpi_i32_f32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_RPI_I32_F32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00001100011111111 }" "asm"="v_cvt_rpi_i32_f32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_RPI_I32_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) if((mods<2)|(mods>7)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101001100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_rpi_i32_f32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_FLR_I32_F32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00001101 src0_0:9=src0 }" "asm"="v_cvt_flr_i32_f32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_FLR_I32_F32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00001101011111111 }" "asm"="v_cvt_flr_i32_f32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_FLR_I32_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) if((mods<2)|(mods>7)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101001101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_flr_i32_f32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_OFF_F32_I4.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00001110 src0_0:9=src0 }" "asm"="v_cvt_off_f32_i4_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_OFF_F32_I4.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00001110011111111 }" "asm"="v_cvt_off_f32_i4_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_OFF_F32_I4.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101001110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_off_f32_i4_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_F32_F64.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e19" %src0) "enc"="{ if((vdst<256)|(vdst>511)) 0111111 vdst_17:8=vdst 00001111 src0_0:9=src0 }" "asm"="v_cvt_f32_f64_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_F32_F64.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00001111011111111 }" "asm"="v_cvt_f32_f64_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_F32_F64.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e20" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101001111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_f32_f64_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_F64_F32.VOP1(i32 "enum"="e1" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00010000 src0_0:9=src0 }" "asm"="v_cvt_f64_f32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_F64_F32.VOP1.lit.lit(i32 "enum"="e1" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) literal_32:32=lit 0111111 vdst_17:8=vdst 00010000011111111 }" "asm"="v_cvt_f64_f32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_F64_F32.VOP3(i32 "enum"="e1" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101010000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_f64_f32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_F32_UBYTE0.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00010001 src0_0:9=src0 }" "asm"="v_cvt_f32_ubyte0_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_F32_UBYTE0.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00010001011111111 }" "asm"="v_cvt_f32_ubyte0_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_F32_UBYTE0.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101010001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_f32_ubyte0_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_F32_UBYTE1.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00010010 src0_0:9=src0 }" "asm"="v_cvt_f32_ubyte1_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_F32_UBYTE1.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00010010011111111 }" "asm"="v_cvt_f32_ubyte1_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_F32_UBYTE1.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101010010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_f32_ubyte1_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_F32_UBYTE2.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00010011 src0_0:9=src0 }" "asm"="v_cvt_f32_ubyte2_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_F32_UBYTE2.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00010011011111111 }" "asm"="v_cvt_f32_ubyte2_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_F32_UBYTE2.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101010011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_f32_ubyte2_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_F32_UBYTE3.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00010100 src0_0:9=src0 }" "asm"="v_cvt_f32_ubyte3_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_F32_UBYTE3.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00010100011111111 }" "asm"="v_cvt_f32_ubyte3_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_F32_UBYTE3.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101010100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_f32_ubyte3_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_U32_F64.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e19" %src0) "enc"="{ if((vdst<256)|(vdst>511)) 0111111 vdst_17:8=vdst 00010101 src0_0:9=src0 }" "asm"="v_cvt_u32_f64_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_U32_F64.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00010101011111111 }" "asm"="v_cvt_u32_f64_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_U32_F64.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e20" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101010101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_u32_f64_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_F64_U32.VOP1(i32 "enum"="e1" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00010110 src0_0:9=src0 }" "asm"="v_cvt_f64_u32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_F64_U32.VOP1.lit.lit(i32 "enum"="e1" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) literal_32:32=lit 0111111 vdst_17:8=vdst 00010110011111111 }" "asm"="v_cvt_f64_u32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_F64_U32.VOP3(i32 "enum"="e1" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101010110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_f64_u32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_TRUNC_F64.VOP1(i32 "enum"="e1" %vdst, i32 "enum"="e19" %src0) "enc"="0111111 vdst_17:8=vdst 00010111 src0_0:9=src0" "asm"="v_trunc_f64_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_TRUNC_F64.VOP1.lit.lit(i32 "enum"="e1" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 0111111 vdst_17:8=vdst 00010111011111111 }" "asm"="v_trunc_f64_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_TRUNC_F64.VOP3(i32 "enum"="e1" %vdst, i32 "enum"="e20" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101010111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_trunc_f64_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CEIL_F64.VOP1(i32 "enum"="e1" %vdst, i32 "enum"="e19" %src0) "enc"="0111111 vdst_17:8=vdst 00011000 src0_0:9=src0" "asm"="v_ceil_f64_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CEIL_F64.VOP1.lit.lit(i32 "enum"="e1" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 0111111 vdst_17:8=vdst 00011000011111111 }" "asm"="v_ceil_f64_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CEIL_F64.VOP3(i32 "enum"="e1" %vdst, i32 "enum"="e20" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101011000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_ceil_f64_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_RNDNE_F64.VOP1(i32 "enum"="e1" %vdst, i32 "enum"="e19" %src0) "enc"="0111111 vdst_17:8=vdst 00011001 src0_0:9=src0" "asm"="v_rndne_f64_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_RNDNE_F64.VOP1.lit.lit(i32 "enum"="e1" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 0111111 vdst_17:8=vdst 00011001011111111 }" "asm"="v_rndne_f64_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_RNDNE_F64.VOP3(i32 "enum"="e1" %vdst, i32 "enum"="e20" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101011001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_rndne_f64_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_FLOOR_F64.VOP1(i32 "enum"="e1" %vdst, i32 "enum"="e19" %src0) "enc"="0111111 vdst_17:8=vdst 00011010 src0_0:9=src0" "asm"="v_floor_f64_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_FLOOR_F64.VOP1.lit.lit(i32 "enum"="e1" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 0111111 vdst_17:8=vdst 00011010011111111 }" "asm"="v_floor_f64_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_FLOOR_F64.VOP3(i32 "enum"="e1" %vdst, i32 "enum"="e20" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101011010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_floor_f64_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_FRACT_F32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00011011 src0_0:9=src0 }" "asm"="v_fract_f32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_FRACT_F32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00011011011111111 }" "asm"="v_fract_f32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_FRACT_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101011011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_fract_f32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_TRUNC_F32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00011100 src0_0:9=src0 }" "asm"="v_trunc_f32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_TRUNC_F32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00011100011111111 }" "asm"="v_trunc_f32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_TRUNC_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101011100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_trunc_f32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CEIL_F32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00011101 src0_0:9=src0 }" "asm"="v_ceil_f32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CEIL_F32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00011101011111111 }" "asm"="v_ceil_f32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CEIL_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101011101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_ceil_f32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_RNDNE_F32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00011110 src0_0:9=src0 }" "asm"="v_rndne_f32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_RNDNE_F32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00011110011111111 }" "asm"="v_rndne_f32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_RNDNE_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101011110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_rndne_f32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_FLOOR_F32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00011111 src0_0:9=src0 }" "asm"="v_floor_f32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_FLOOR_F32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00011111011111111 }" "asm"="v_floor_f32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_FLOOR_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101011111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_floor_f32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_EXP_F32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00100000 src0_0:9=src0 }" "asm"="v_exp_f32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_EXP_F32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00100000011111111 }" "asm"="v_exp_f32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_EXP_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101100000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_exp_f32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_LOG_F32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00100001 src0_0:9=src0 }" "asm"="v_log_f32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_LOG_F32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00100001011111111 }" "asm"="v_log_f32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_LOG_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101100001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_log_f32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_RCP_F32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00100010 src0_0:9=src0 }" "asm"="v_rcp_f32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_RCP_F32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00100010011111111 }" "asm"="v_rcp_f32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_RCP_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101100010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_rcp_f32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_RCP_IFLAG_F32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00100011 src0_0:9=src0 }" "asm"="v_rcp_iflag_f32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_RCP_IFLAG_F32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00100011011111111 }" "asm"="v_rcp_iflag_f32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_RCP_IFLAG_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101100011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_rcp_iflag_f32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_RSQ_F32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00100100 src0_0:9=src0 }" "asm"="v_rsq_f32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_RSQ_F32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00100100011111111 }" "asm"="v_rsq_f32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_RSQ_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101100100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_rsq_f32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_RCP_F64.VOP1(i32 "enum"="e1" %vdst, i32 "enum"="e19" %src0) "enc"="0111111 vdst_17:8=vdst 00100101 src0_0:9=src0" "asm"="v_rcp_f64_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_RCP_F64.VOP1.lit.lit(i32 "enum"="e1" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 0111111 vdst_17:8=vdst 00100101011111111 }" "asm"="v_rcp_f64_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_RCP_F64.VOP3(i32 "enum"="e1" %vdst, i32 "enum"="e20" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101100101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_rcp_f64_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_RSQ_F64.VOP1(i32 "enum"="e1" %vdst, i32 "enum"="e19" %src0) "enc"="0111111 vdst_17:8=vdst 00100110 src0_0:9=src0" "asm"="v_rsq_f64_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_RSQ_F64.VOP1.lit.lit(i32 "enum"="e1" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 0111111 vdst_17:8=vdst 00100110011111111 }" "asm"="v_rsq_f64_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_RSQ_F64.VOP3(i32 "enum"="e1" %vdst, i32 "enum"="e20" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101100110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_rsq_f64_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_SQRT_F32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00100111 src0_0:9=src0 }" "asm"="v_sqrt_f32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_SQRT_F32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00100111011111111 }" "asm"="v_sqrt_f32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_SQRT_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101100111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_sqrt_f32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_SQRT_F64.VOP1(i32 "enum"="e1" %vdst, i32 "enum"="e19" %src0) "enc"="0111111 vdst_17:8=vdst 00101000 src0_0:9=src0" "asm"="v_sqrt_f64_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_SQRT_F64.VOP1.lit.lit(i32 "enum"="e1" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 0111111 vdst_17:8=vdst 00101000011111111 }" "asm"="v_sqrt_f64_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_SQRT_F64.VOP3(i32 "enum"="e1" %vdst, i32 "enum"="e20" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101101000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_sqrt_f64_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_SIN_F32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00101001 src0_0:9=src0 }" "asm"="v_sin_f32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_SIN_F32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00101001011111111 }" "asm"="v_sin_f32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_SIN_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101101001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_sin_f32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_COS_F32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00101010 src0_0:9=src0 }" "asm"="v_cos_f32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_COS_F32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00101010011111111 }" "asm"="v_cos_f32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_COS_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101101010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cos_f32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_NOT_B32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00101011 src0_0:9=src0 }" "asm"="v_not_b32_e32 {vdst}, {src0}" "asmonly" "sem"="V_NOT_B32.sem" "in"="src0" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_NOT_B32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00101011011111111 }" "asm"="v_not_b32_e32 {vdst}, {lit:h32}" "asmonly" "sem"="V_NOT_B32.sem" "in"="lit" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_NOT_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00 neg0_61:1=(src0>>9)&1 00000000000000000000 src0_32:9=src0&511 11010001011010110 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_not_b32_e64 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_BFREV_B32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00101100 src0_0:9=src0 }" "asm"="v_bfrev_b32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_BFREV_B32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00101100011111111 }" "asm"="v_bfrev_b32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_BFREV_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00 neg0_61:1=(src0>>9)&1 00000000000000000000 src0_32:9=src0&511 11010001011011000 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_bfrev_b32_e64 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_FFBH_U32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00101101 src0_0:9=src0 }" "asm"="v_ffbh_u32_e32 {vdst}, {src0}" "asmonly" "sem"="V_FFBH_U32.sem" "in"="src0" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_FFBH_U32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00101101011111111 }" "asm"="v_ffbh_u32_e32 {vdst}, {lit:h32}" "asmonly" "sem"="V_FFBH_U32.sem" "in"="lit" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_FFBH_U32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00 neg0_61:1=(src0>>9)&1 00000000000000000000 src0_32:9=src0&511 11010001011011010 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_ffbh_u32_e64 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_FFBL_B32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00101110 src0_0:9=src0 }" "asm"="v_ffbl_b32_e32 {vdst}, {src0}" "asmonly" "sem"="V_FFBL_B32.sem" "in"="src0" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_FFBL_B32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00101110011111111 }" "asm"="v_ffbl_b32_e32 {vdst}, {lit:h32}" "asmonly" "sem"="V_FFBL_B32.sem" "in"="lit" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_FFBL_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00 neg0_61:1=(src0>>9)&1 00000000000000000000 src0_32:9=src0&511 11010001011011100 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_ffbl_b32_e64 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_FFBH_I32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00101111 src0_0:9=src0 }" "asm"="v_ffbh_i32_e32 {vdst}, {src0}" "asmonly" "sem"="V_FFBH_I32.sem" "in"="src0" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_FFBH_I32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00101111011111111 }" "asm"="v_ffbh_i32_e32 {vdst}, {lit:h32}" "asmonly" "sem"="V_FFBH_I32.sem" "in"="lit" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_FFBH_I32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00 neg0_61:1=(src0>>9)&1 00000000000000000000 src0_32:9=src0&511 11010001011011110 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_ffbh_i32_e64 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_FREXP_EXP_I32_F64.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e19" %src0) "enc"="{ if((vdst<256)|(vdst>511)) 0111111 vdst_17:8=vdst 00110000 src0_0:9=src0 }" "asm"="v_frexp_exp_i32_f64_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_FREXP_EXP_I32_F64.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00110000011111111 }" "asm"="v_frexp_exp_i32_f64_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_FREXP_EXP_I32_F64.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e20" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101110000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_frexp_exp_i32_f64_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_FREXP_MANT_F64.VOP1(i32 "enum"="e1" %vdst, i32 "enum"="e19" %src0) "enc"="0111111 vdst_17:8=vdst 00110001 src0_0:9=src0" "asm"="v_frexp_mant_f64_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_FREXP_MANT_F64.VOP1.lit.lit(i32 "enum"="e1" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 0111111 vdst_17:8=vdst 00110001011111111 }" "asm"="v_frexp_mant_f64_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_FREXP_MANT_F64.VOP3(i32 "enum"="e1" %vdst, i32 "enum"="e20" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101110001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_frexp_mant_f64_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_FRACT_F64.VOP1(i32 "enum"="e1" %vdst, i32 "enum"="e19" %src0) "enc"="0111111 vdst_17:8=vdst 00110010 src0_0:9=src0" "asm"="v_fract_f64_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_FRACT_F64.VOP1.lit.lit(i32 "enum"="e1" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 0111111 vdst_17:8=vdst 00110010011111111 }" "asm"="v_fract_f64_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_FRACT_F64.VOP3(i32 "enum"="e1" %vdst, i32 "enum"="e20" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101110010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_fract_f64_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_FREXP_EXP_I32_F32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00110011 src0_0:9=src0 }" "asm"="v_frexp_exp_i32_f32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_FREXP_EXP_I32_F32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00110011011111111 }" "asm"="v_frexp_exp_i32_f32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_FREXP_EXP_I32_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) if((mods<2)|(mods>7)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101110011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_frexp_exp_i32_f32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_FREXP_MANT_F32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00110100 src0_0:9=src0 }" "asm"="v_frexp_mant_f32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_FREXP_MANT_F32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00110100011111111 }" "asm"="v_frexp_mant_f32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_FREXP_MANT_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101110100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_frexp_mant_f32_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CLREXCP.VOP1() "enc"="01111110000000000110101000000000" "asm"="v_clrexcp" "asmonly" {
  ret void
}
define void @V_SCREEN_PARTITION_4SE_B32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00110111 src0_0:9=src0 }" "asm"="v_screen_partition_4se_b32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_SCREEN_PARTITION_4SE_B32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00110111011111111 }" "asm"="v_screen_partition_4se_b32_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_SCREEN_PARTITION_4SE_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00 neg0_61:1=(src0>>9)&1 00000000000000000000 src0_32:9=src0&511 11010001011101110 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_screen_partition_4se_b32_e64 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_MOV_B64.VOP1(i32 "enum"="e1" %vdst, i32 "enum"="e19" %src0) "enc"="0111111 vdst_17:8=vdst 00111000 src0_0:9=src0" "asm"="v_mov_b64_e32 {vdst}, {src0}" "asmonly" "sem"="V_MOV_B64.sem" "in"="src0" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MOV_B64.VOP1.lit.lit(i32 "enum"="e1" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) literal_32:32=lit 0111111 vdst_17:8=vdst 00111000011111111 }" "asm"="v_mov_b64_e32 {vdst}, {lit:h32}" "asmonly" "sem"="V_MOV_B64.sem" "in"="lit" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MOV_B64.VOP3(i32 "enum"="e1" %vdst, i32 "enum"="e19" %src0) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) 00 neg0_61:1=(src0>>9)&1 00000000000000000000 src0_32:9=src0&511 11010001011110000 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mov_b64_e64 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_F16_U16.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00111001 src0_0:9=src0 }" "asm"="v_cvt_f16_u16_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_F16_U16.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00111001011111111 }" "asm"="v_cvt_f16_u16_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_F16_U16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101111001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_f16_u16_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_F16_I16.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00111010 src0_0:9=src0 }" "asm"="v_cvt_f16_i16_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_F16_I16.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00111010011111111 }" "asm"="v_cvt_f16_i16_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_F16_I16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101111010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_f16_i16_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_U16_F16.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00111011 src0_0:9=src0 }" "asm"="v_cvt_u16_f16_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_U16_F16.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00111011011111111 }" "asm"="v_cvt_u16_f16_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_U16_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101111011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_u16_f16_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_I16_F16.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00111100 src0_0:9=src0 }" "asm"="v_cvt_i16_f16_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_I16_F16.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00111100011111111 }" "asm"="v_cvt_i16_f16_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_I16_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101111100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_i16_f16_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_RCP_F16.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00111101 src0_0:9=src0 }" "asm"="v_rcp_f16_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_RCP_F16.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00111101011111111 }" "asm"="v_rcp_f16_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_RCP_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101111101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_rcp_f16_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_SQRT_F16.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00111110 src0_0:9=src0 }" "asm"="v_sqrt_f16_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_SQRT_F16.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00111110011111111 }" "asm"="v_sqrt_f16_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_SQRT_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101111110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_sqrt_f16_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_RSQ_F16.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 00111111 src0_0:9=src0 }" "asm"="v_rsq_f16_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_RSQ_F16.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 00111111011111111 }" "asm"="v_rsq_f16_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_RSQ_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000101111111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_rsq_f16_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_LOG_F16.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 01000000 src0_0:9=src0 }" "asm"="v_log_f16_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_LOG_F16.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 01000000011111111 }" "asm"="v_log_f16_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_LOG_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000110000000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_log_f16_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_EXP_F16.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 01000001 src0_0:9=src0 }" "asm"="v_exp_f16_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_EXP_F16.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 01000001011111111 }" "asm"="v_exp_f16_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_EXP_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000110000001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_exp_f16_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_FREXP_MANT_F16.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 01000010 src0_0:9=src0 }" "asm"="v_frexp_mant_f16_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_FREXP_MANT_F16.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 01000010011111111 }" "asm"="v_frexp_mant_f16_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_FREXP_MANT_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000110000010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_frexp_mant_f16_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_FREXP_EXP_I16_F16.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 01000011 src0_0:9=src0 }" "asm"="v_frexp_exp_i16_f16_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_FREXP_EXP_I16_F16.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 01000011011111111 }" "asm"="v_frexp_exp_i16_f16_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_FREXP_EXP_I16_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000110000011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_frexp_exp_i16_f16_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_FLOOR_F16.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 01000100 src0_0:9=src0 }" "asm"="v_floor_f16_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_FLOOR_F16.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 01000100011111111 }" "asm"="v_floor_f16_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_FLOOR_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000110000100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_floor_f16_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CEIL_F16.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 01000101 src0_0:9=src0 }" "asm"="v_ceil_f16_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CEIL_F16.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 01000101011111111 }" "asm"="v_ceil_f16_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CEIL_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000110000101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_ceil_f16_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_TRUNC_F16.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 01000110 src0_0:9=src0 }" "asm"="v_trunc_f16_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_TRUNC_F16.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 01000110011111111 }" "asm"="v_trunc_f16_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_TRUNC_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000110000110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_trunc_f16_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_RNDNE_F16.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 01000111 src0_0:9=src0 }" "asm"="v_rndne_f16_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_RNDNE_F16.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 01000111011111111 }" "asm"="v_rndne_f16_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_RNDNE_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000110000111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_rndne_f16_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_FRACT_F16.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 01001000 src0_0:9=src0 }" "asm"="v_fract_f16_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_FRACT_F16.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 01001000011111111 }" "asm"="v_fract_f16_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_FRACT_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000110001000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_fract_f16_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_SIN_F16.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 01001001 src0_0:9=src0 }" "asm"="v_sin_f16_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_SIN_F16.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 01001001011111111 }" "asm"="v_sin_f16_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_SIN_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000110001001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_sin_f16_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_COS_F16.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 01001010 src0_0:9=src0 }" "asm"="v_cos_f16_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_COS_F16.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 01001010011111111 }" "asm"="v_cos_f16_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_COS_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000110001010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cos_f16_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_NORM_I16_F16.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 01001101 src0_0:9=src0 }" "asm"="v_cvt_norm_i16_f16_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_NORM_I16_F16.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 01001101011111111 }" "asm"="v_cvt_norm_i16_f16_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_NORM_I16_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000110001101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_norm_i16_f16_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_NORM_U16_F16.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 01001110 src0_0:9=src0 }" "asm"="v_cvt_norm_u16_f16_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_NORM_U16_F16.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 01001110011111111 }" "asm"="v_cvt_norm_u16_f16_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_NORM_U16_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000110001110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_norm_u16_f16_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_SAT_PK_U8_I16.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 01001111 src0_0:9=src0 }" "asm"="v_sat_pk_u8_i16_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_SAT_PK_U8_I16.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 01001111011111111 }" "asm"="v_sat_pk_u8_i16_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_SAT_PK_U8_I16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00 neg0_61:1=(src0>>9)&1 00000000000000000000 src0_32:9=src0&511 11010001100011110 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_sat_pk_u8_i16_e64 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_SWAP_B32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e0" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<0)|(src0>255)) 0111111 vdst_17:8=vdst 01010001 src0_0:9=src0 }" "asm"="v_swap_b32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_ACCVGPR_MOV_B32.VOP1(i32 "enum"="e23" %vdst, i32 "enum"="e24" %src0) "enc"="0111111 vdst_17:8=vdst 01010010 src0_0:9=src0" "asm"="v_accvgpr_mov_b32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_F32_FP8.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 01010100 src0_0:9=src0 }" "asm"="v_cvt_f32_fp8_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_F32_FP8.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 01010100011111111 }" "asm"="v_cvt_f32_fp8_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_F32_FP8.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000110010100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_f32_fp8_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_F32_BF8.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 01010101 src0_0:9=src0 }" "asm"="v_cvt_f32_bf8_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_F32_BF8.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 01010101011111111 }" "asm"="v_cvt_f32_bf8_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_F32_BF8.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000110010101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_f32_bf8_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_PK_F32_FP8.VOP1(i32 "enum"="e1" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 01010110 src0_0:9=src0 }" "asm"="v_cvt_pk_f32_fp8_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_PK_F32_FP8.VOP3(i32 "enum"="e1" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000110010110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_pk_f32_fp8_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_PK_F32_BF8.VOP1(i32 "enum"="e1" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 01010111 src0_0:9=src0 }" "asm"="v_cvt_pk_f32_bf8_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_PK_F32_BF8.VOP3(i32 "enum"="e1" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000110010111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_pk_f32_bf8_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_PRNG_B32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 01011000 src0_0:9=src0 }" "asm"="v_prng_b32_e32 {vdst}, {src0}" "asmonly" "sem"="V_PRNG_B32.sem" "in"="src0" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_PRNG_B32.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 01011000011111111 }" "asm"="v_prng_b32_e32 {vdst}, {lit:h32}" "asmonly" "sem"="V_PRNG_B32.sem" "in"="lit" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_PRNG_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00 neg0_61:1=(src0>>9)&1 00000000000000000000 src0_32:9=src0&511 11010001100110000 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_prng_b32_e64 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_PERMLANE16_SWAP_B32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e0" %src0) "enc"="{ if((vdst<209)|(vdst>234)) if((vdst<249)|(vdst>250)) if((vdst<255)|(vdst>511)) if((src0<0)|(src0>255)) 0111111 vdst_17:8=vdst 01011001 src0_0:9=src0 }" "asm"="v_permlane16_swap_b32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_PERMLANE16_SWAP_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e0" %src0) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<209)|(vdst>234)) if((vdst<249)|(vdst>250)) if((vdst<255)|(vdst>511)) if((src0<0)|(src0>255)) 00 neg0_61:1=(src0>>9)&1 00000000000000000000 src0_32:9=src0&511 11010001100110010 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_permlane16_swap_b32_e64 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_PERMLANE16_SWAP_B32.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e25" %src0) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)!=0) if((vdst<209)|(vdst>234)) if((vdst<249)|(vdst>250)) if((vdst<255)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 00000000000000000000 src0_32:9=src0&511 11010001100110010 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_permlane16_swap_b32_e64 {vdst}, {src0} fi:1" "asmonly" {
  ret void
}
define void @V_PERMLANE32_SWAP_B32.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e0" %src0) "enc"="{ if((vdst<209)|(vdst>234)) if((vdst<249)|(vdst>250)) if((vdst<255)|(vdst>511)) if((src0<0)|(src0>255)) 0111111 vdst_17:8=vdst 01011010 src0_0:9=src0 }" "asm"="v_permlane32_swap_b32_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_PERMLANE32_SWAP_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e0" %src0) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<209)|(vdst>234)) if((vdst<249)|(vdst>250)) if((vdst<255)|(vdst>511)) if((src0<0)|(src0>255)) 00 neg0_61:1=(src0>>9)&1 00000000000000000000 src0_32:9=src0&511 11010001100110100 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_permlane32_swap_b32_e64 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_PERMLANE32_SWAP_B32.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e25" %src0) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)!=0) if((vdst<209)|(vdst>234)) if((vdst<249)|(vdst>250)) if((vdst<255)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 00000000000000000000 src0_32:9=src0&511 11010001100110100 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_permlane32_swap_b32_e64 {vdst}, {src0} fi:1" "asmonly" {
  ret void
}
define void @V_CVT_F32_BF16.VOP1(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0111111 vdst_17:8=vdst 01011011 src0_0:9=src0 }" "asm"="v_cvt_f32_bf16_e32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CVT_F32_BF16.VOP1.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=15906) if(lit!=16128) if(lit!=16256) if(lit!=16384) if(lit!=16512) if(lit!=48896) if(lit!=49024) if(lit!=49152) if(lit!=49280) if((vdst<256)|(vdst>511)) literal_32:32=lit 0111111 vdst_17:8=vdst 01011011011111111 }" "asm"="v_cvt_f32_bf16_e32 {vdst}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_CVT_F32_BF16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e21" %mods) "enc"="{ if(((vdst>>8)&1)+((src0>>11)&1)==0) if((vdst<256)|(vdst>511)) 00 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000000000000 src0_32:9=src0&511 1101000110011011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 00 op_sel0_11:1=(src0>>11)&1 00 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_f32_bf16_e64 {vdst}, {src0}{mods}" "asmonly" {
  ret void
}
define void @V_CNDMASK_B32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e26" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) 0000000 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cndmask_b32_e32 {vdst}, {src0}, {vsrc1}, vcc" "asmonly" {
  ret void
}
define void @V_CNDMASK_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e27" %src0, i32 "enum"="e27" %src1, i32 "enum"="e4" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*(((src0&511)!=(src2&511))|((src0&511)<128))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*(((src1&511)!=(src2&511))|((src1&511)<128))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if(src2!=126) if((src2<128)|(src2>208)) if((src2<240)|(src2>248)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010001000000000 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cndmask_b32_e64 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_ADD_F32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0000001 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_add_f32_e32 {vdst}, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_ADD_F32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0000001 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_add_f32_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_ADD_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100000001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_add_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_SUB_F32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0000010 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_sub_f32_e32 {vdst}, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_SUB_F32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0000010 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_sub_f32_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_SUB_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100000010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_sub_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_SUBREV_F32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0000011 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_subrev_f32_e32 {vdst}, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_SUBREV_F32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0000011 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_subrev_f32_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_SUBREV_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100000011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_subrev_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_MUL_F32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0000101 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_mul_f32_e32 {vdst}, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_MUL_F32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0000101 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_mul_f32_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_MUL_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100000101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mul_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_MUL_I32_I24.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0000110 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_mul_i32_i24_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_MUL_I32_I24.sem" "in"="src0 vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MUL_I32_I24.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0000110 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_mul_i32_i24_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_MUL_I32_I24.sem" "in"="lit vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MUL_I32_I24.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100000110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mul_i32_i24_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_MUL_HI_I32_I24.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0000111 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_mul_hi_i32_i24_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_MUL_HI_I32_I24.sem" "in"="src0 vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MUL_HI_I32_I24.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0000111 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_mul_hi_i32_i24_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_MUL_HI_I32_I24.sem" "in"="lit vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MUL_HI_I32_I24.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010001000001110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mul_hi_i32_i24_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_MUL_U32_U24.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0001000 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_mul_u32_u24_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_MUL_U32_U24.sem" "in"="src0 vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MUL_U32_U24.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0001000 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_mul_u32_u24_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_MUL_U32_U24.sem" "in"="lit vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MUL_U32_U24.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100001000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mul_u32_u24_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_MUL_HI_U32_U24.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0001001 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_mul_hi_u32_u24_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_MUL_HI_U32_U24.sem" "in"="src0 vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MUL_HI_U32_U24.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0001001 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_mul_hi_u32_u24_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_MUL_HI_U32_U24.sem" "in"="lit vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MUL_HI_U32_U24.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010001000010010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mul_hi_u32_u24_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_MIN_F32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0001010 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_min_f32_e32 {vdst}, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_MIN_F32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0001010 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_min_f32_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_MIN_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100001010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_min_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_MAX_F32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0001011 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_max_f32_e32 {vdst}, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_MAX_F32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0001011 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_max_f32_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_MAX_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100001011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_max_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_MIN_I32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0001100 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_min_i32_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_MIN_I32.sem" "in"="src0 vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MIN_I32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0001100 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_min_i32_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_MIN_I32.sem" "in"="lit vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MIN_I32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010001000011000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_min_i32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_MAX_I32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0001101 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_max_i32_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_MAX_I32.sem" "in"="src0 vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MAX_I32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0001101 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_max_i32_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_MAX_I32.sem" "in"="lit vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MAX_I32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010001000011010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_max_i32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_MIN_U32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0001110 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_min_u32_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_MIN_U32.sem" "in"="src0 vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MIN_U32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0001110 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_min_u32_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_MIN_U32.sem" "in"="lit vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MIN_U32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010001000011100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_min_u32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_MAX_U32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0001111 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_max_u32_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_MAX_U32.sem" "in"="src0 vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MAX_U32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0001111 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_max_u32_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_MAX_U32.sem" "in"="lit vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MAX_U32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010001000011110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_max_u32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_LSHRREV_B32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0010000 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_lshrrev_b32_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_LSHRREV_B32.sem" "in"="vsrc1 src0" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_LSHRREV_B32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0010000 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_lshrrev_b32_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_LSHRREV_B32.sem" "in"="vsrc1 lit" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_LSHRREV_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010001000100000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_lshrrev_b32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_ASHRREV_I32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0010001 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_ashrrev_i32_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_ASHRREV_I32.sem" "in"="vsrc1 src0" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_ASHRREV_I32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0010001 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_ashrrev_i32_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_ASHRREV_I32.sem" "in"="vsrc1 lit" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_ASHRREV_I32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010001000100010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_ashrrev_i32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_LSHLREV_B32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0010010 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_lshlrev_b32_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_LSHLREV_B32.sem" "in"="vsrc1 src0" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_LSHLREV_B32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0010010 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_lshlrev_b32_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_LSHLREV_B32.sem" "in"="vsrc1 lit" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_LSHLREV_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010001000100100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_lshlrev_b32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_AND_B32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0010011 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_and_b32_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_AND_B32.sem" "in"="src0 vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_AND_B32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0010011 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_and_b32_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_AND_B32.sem" "in"="lit vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_AND_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010001000100110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_and_b32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_OR_B32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0010100 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_or_b32_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_OR_B32.sem" "in"="src0 vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_OR_B32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0010100 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_or_b32_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_OR_B32.sem" "in"="lit vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_OR_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010001000101000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_or_b32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_XOR_B32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0010101 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_xor_b32_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_XOR_B32.sem" "in"="src0 vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_XOR_B32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0010101 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_xor_b32_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_XOR_B32.sem" "in"="lit vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_XOR_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010001000101010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_xor_b32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_DOT2C_F32_BF16.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0010110 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_dot2c_f32_bf16_e32 {vdst}, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_DOT2C_F32_BF16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=15906) if(lit!=16128) if(lit!=16256) if(lit!=16384) if(lit!=16512) if(lit!=48896) if(lit!=49024) if(lit!=49152) if(lit!=49280) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0010110 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_dot2c_f32_bf16_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_DOT2C_F32_BF16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100010110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_dot2c_f32_bf16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_FMAMK_F32.VOP2.lit(i32 "enum"="e0" %vdst, i32 "enum"="e26" %src0, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0010111 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_fmamk_f32 {vdst}, {src0}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_FMAMK_F32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0010111 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_fmamk_f32 {vdst}, {lit:h32}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_FMAAK_F32.VOP2.lit(i32 "enum"="e0" %vdst, i32 "enum"="e26" %src0, i32 "enum"="e0" %vsrc1, i64 "imm" %lit) "enc"="{ if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0011000 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_fmaak_f32 {vdst}, {src0}, {vsrc1}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_FMAAK_F32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0011000 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_fmaak_f32 {vdst}, {lit:h32}, {vsrc1}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_ADD_CO_U32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0011001 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_add_co_u32_e32 {vdst}, vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_ADD_CO_U32.sem" "in"="src0 vsrc1" "out"="vdst vcc" "lanes"="1" {
  ret void
}
define void @V_ADD_CO_U32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0011001 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_add_co_u32_e32 {vdst}, vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_ADD_CO_U32.sem" "in"="lit vsrc1" "out"="vdst vcc" "lanes"="1" {
  ret void
}
define void @V_ADD_CO_U32.VOP3_SDST_ENC(i32 "enum"="e0" %vdst, i32 "enum"="e4" %sdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((vdst<256)|(vdst>511)) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100011001 clamp_15:1=mods&1 sdst_8:7=sdst vdst_0:8=vdst }" "asm"="v_add_co_u32_e64 {vdst}, {sdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_SUB_CO_U32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0011010 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_sub_co_u32_e32 {vdst}, vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_SUB_CO_U32.sem" "in"="src0 vsrc1" "out"="vdst vcc" "lanes"="1" {
  ret void
}
define void @V_SUB_CO_U32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0011010 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_sub_co_u32_e32 {vdst}, vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_SUB_CO_U32.sem" "in"="lit vsrc1" "out"="vdst vcc" "lanes"="1" {
  ret void
}
define void @V_SUB_CO_U32.VOP3_SDST_ENC(i32 "enum"="e0" %vdst, i32 "enum"="e4" %sdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((vdst<256)|(vdst>511)) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100011010 clamp_15:1=mods&1 sdst_8:7=sdst vdst_0:8=vdst }" "asm"="v_sub_co_u32_e64 {vdst}, {sdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_SUBREV_CO_U32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0011011 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_subrev_co_u32_e32 {vdst}, vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_SUBREV_CO_U32.sem" "in"="vsrc1 src0" "out"="vdst vcc" "lanes"="1" {
  ret void
}
define void @V_SUBREV_CO_U32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0011011 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_subrev_co_u32_e32 {vdst}, vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_SUBREV_CO_U32.sem" "in"="vsrc1 lit" "out"="vdst vcc" "lanes"="1" {
  ret void
}
define void @V_SUBREV_CO_U32.VOP3_SDST_ENC(i32 "enum"="e0" %vdst, i32 "enum"="e4" %sdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((vdst<256)|(vdst>511)) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100011011 clamp_15:1=mods&1 sdst_8:7=sdst vdst_0:8=vdst }" "asm"="v_subrev_co_u32_e64 {vdst}, {sdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_ADDC_CO_U32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e26" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) 0011100 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_addc_co_u32_e32 {vdst}, vcc, {src0}, {vsrc1}, vcc" "asmonly" {
  ret void
}
define void @V_SUBB_CO_U32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e26" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) 0011101 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_subb_co_u32_e32 {vdst}, vcc, {src0}, {vsrc1}, vcc" "asmonly" {
  ret void
}
define void @V_SUBBREV_CO_U32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e26" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) 0011110 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_subbrev_co_u32_e32 {vdst}, vcc, {src0}, {vsrc1}, vcc" "asmonly" {
  ret void
}
define void @V_ADD_F16.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0011111 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_add_f16_e32 {vdst}, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_ADD_F16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0011111 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_add_f16_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_ADD_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100011111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_add_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_SUB_F16.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0100000 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_sub_f16_e32 {vdst}, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_SUB_F16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0100000 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_sub_f16_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_SUB_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100100000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_sub_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_SUBREV_F16.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0100001 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_subrev_f16_e32 {vdst}, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_SUBREV_F16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0100001 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_subrev_f16_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_SUBREV_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100100001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_subrev_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_MUL_F16.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0100010 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_mul_f16_e32 {vdst}, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_MUL_F16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0100010 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_mul_f16_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_MUL_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100100010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mul_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_MAC_F16.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0100011 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_mac_f16_e32 {vdst}, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_MAC_F16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0100011 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_mac_f16_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_MAC_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100100011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mac_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_MADMK_F16.VOP2.lit(i32 "enum"="e0" %vdst, i32 "enum"="e26" %src0, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0100100 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_madmk_f16 {vdst}, {src0}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_MADMK_F16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0100100 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_madmk_f16 {vdst}, {lit:h32}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_MADAK_F16.VOP2.lit(i32 "enum"="e0" %vdst, i32 "enum"="e26" %src0, i32 "enum"="e0" %vsrc1, i64 "imm" %lit) "enc"="{ if(lit<65536) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0100101 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_madak_f16 {vdst}, {src0}, {vsrc1}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_MADAK_F16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0100101 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_madak_f16 {vdst}, {lit:h32}, {vsrc1}, {lit:h32}" "asmonly" {
  ret void
}
define void @V_ADD_U16.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0100110 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_add_u16_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_ADD_U16.sem" "in"="src0 vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_ADD_U16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0100110 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_add_u16_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_ADD_U16.sem" "in"="lit vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_ADD_U16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100100110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_add_u16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_SUB_U16.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0100111 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_sub_u16_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_SUB_U16.sem" "in"="src0 vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_SUB_U16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0100111 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_sub_u16_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_SUB_U16.sem" "in"="lit vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_SUB_U16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100100111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_sub_u16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_SUBREV_U16.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0101000 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_subrev_u16_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_SUBREV_U16.sem" "in"="vsrc1 src0" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_SUBREV_U16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0101000 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_subrev_u16_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_SUBREV_U16.sem" "in"="vsrc1 lit" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_SUBREV_U16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100101000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_subrev_u16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_MUL_LO_U16.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0101001 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_mul_lo_u16_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_MUL_LO_U16.sem" "in"="src0 vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MUL_LO_U16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0101001 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_mul_lo_u16_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_MUL_LO_U16.sem" "in"="lit vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MUL_LO_U16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010001001010010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mul_lo_u16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_LSHLREV_B16.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0101010 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_lshlrev_b16_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_LSHLREV_B16.sem" "in"="vsrc1 src0" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_LSHLREV_B16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0101010 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_lshlrev_b16_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_LSHLREV_B16.sem" "in"="vsrc1 lit" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_LSHLREV_B16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010001001010100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_lshlrev_b16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_LSHRREV_B16.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0101011 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_lshrrev_b16_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_LSHRREV_B16.sem" "in"="vsrc1 src0" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_LSHRREV_B16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0101011 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_lshrrev_b16_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_LSHRREV_B16.sem" "in"="vsrc1 lit" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_LSHRREV_B16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010001001010110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_lshrrev_b16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_ASHRREV_I16.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0101100 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_ashrrev_i16_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_ASHRREV_I16.sem" "in"="vsrc1 src0" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_ASHRREV_I16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0101100 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_ashrrev_i16_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_ASHRREV_I16.sem" "in"="vsrc1 lit" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_ASHRREV_I16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010001001011000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_ashrrev_i16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_MAX_F16.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0101101 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_max_f16_e32 {vdst}, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_MAX_F16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0101101 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_max_f16_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_MAX_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100101101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_max_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_MIN_F16.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0101110 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_min_f16_e32 {vdst}, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_MIN_F16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0101110 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_min_f16_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_MIN_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100101110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_min_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_MAX_U16.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0101111 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_max_u16_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_MAX_U16.sem" "in"="src0 vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MAX_U16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0101111 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_max_u16_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_MAX_U16.sem" "in"="lit vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MAX_U16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010001001011110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_max_u16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_MAX_I16.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0110000 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_max_i16_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_MAX_I16.sem" "in"="src0 vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MAX_I16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0110000 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_max_i16_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_MAX_I16.sem" "in"="lit vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MAX_I16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010001001100000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_max_i16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_MIN_U16.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0110001 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_min_u16_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_MIN_U16.sem" "in"="src0 vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MIN_U16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0110001 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_min_u16_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_MIN_U16.sem" "in"="lit vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MIN_U16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010001001100010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_min_u16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_MIN_I16.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0110010 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_min_i16_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_MIN_I16.sem" "in"="src0 vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MIN_I16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0110010 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_min_i16_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_MIN_I16.sem" "in"="lit vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_MIN_I16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010001001100100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_min_i16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_LDEXP_F16.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0110011 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_ldexp_f16_e32 {vdst}, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_LDEXP_F16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0110011 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_ldexp_f16_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_LDEXP_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e14" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100110011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_ldexp_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_ADD_U32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0110100 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_add_u32_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_ADD_U32.sem" "in"="src0 vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_ADD_U32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0110100 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_add_u32_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_ADD_U32.sem" "in"="lit vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_ADD_U32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100110100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_add_u32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_SUB_U32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0110101 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_sub_u32_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_SUB_U32.sem" "in"="src0 vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_SUB_U32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0110101 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_sub_u32_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_SUB_U32.sem" "in"="lit vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_SUB_U32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100110101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_sub_u32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_SUBREV_U32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0110110 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_subrev_u32_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_SUBREV_U32.sem" "in"="vsrc1 src0" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_SUBREV_U32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0110110 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_subrev_u32_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_SUBREV_U32.sem" "in"="vsrc1 lit" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_SUBREV_U32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100110110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_subrev_u32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_DOT2C_F32_F16.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0110111 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_dot2c_f32_f16_e32 {vdst}, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_DOT2C_F32_F16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0110111 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_dot2c_f32_f16_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_DOT2C_F32_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100110111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_dot2c_f32_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_DOT2C_I32_I16.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0111000 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_dot2c_i32_i16_e32 {vdst}, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_DOT2C_I32_I16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0111000 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_dot2c_i32_i16_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_DOT2C_I32_I16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100111000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_dot2c_i32_i16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_DOT4C_I32_I8.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0111001 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_dot4c_i32_i8_e32 {vdst}, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_DOT4C_I32_I8.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0111001 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_dot4c_i32_i8_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_DOT4C_I32_I8.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100111001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_dot4c_i32_i8_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_DOT8C_I32_I4.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0111010 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_dot8c_i32_i4_e32 {vdst}, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_DOT8C_I32_I4.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0111010 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_dot8c_i32_i4_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_DOT8C_I32_I4.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100111010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_dot8c_i32_i4_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_FMAC_F32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0111011 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_fmac_f32_e32 {vdst}, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_FMAC_F32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0111011 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_fmac_f32_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_FMAC_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000100111011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_fmac_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_PK_FMAC_F16.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0111100 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_pk_fmac_f16_e32 {vdst}, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_PK_FMAC_F16.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0111100 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_pk_fmac_f16_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_XNOR_B32.VOP2(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 0111101 vdst_17:8=vdst vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_xnor_b32_e32 {vdst}, {src0}, {vsrc1}" "asmonly" "sem"="V_XNOR_B32.sem" "in"="src0 vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_XNOR_B32.VOP2.lit.lit(i32 "enum"="e0" %vdst, i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vdst<256)|(vdst>511)) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 0111101 vdst_17:8=vdst vsrc1_9:8=vsrc1 011111111 }" "asm"="v_xnor_b32_e32 {vdst}, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_XNOR_B32.sem" "in"="lit vsrc1" "out"="vdst" "lanes"="1" {
  ret void
}
define void @V_XNOR_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010001001111010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_xnor_b32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_MAD_I32_I24.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<2)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111000010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mad_i32_i24 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MAD_U32_U24.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<2)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111000011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mad_u32_u24 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_CUBEID_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e22" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111000100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cubeid_f32 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_CUBESC_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e22" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111000101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cubesc_f32 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_CUBETC_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e22" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111000110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cubetc_f32 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_CUBEMA_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e22" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111000111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cubema_f32 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_BFE_U32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010001110010000 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_bfe_u32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_BFE_I32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010001110010010 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_bfe_i32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_BFI_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010001110010100 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_bfi_b32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_FMA_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e22" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111001011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_fma_f32 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_LERP_U8.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010001110011010 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_lerp_u8 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_ALIGNBIT_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010001110011100 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_alignbit_b32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_ALIGNBYTE_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010001110011110 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_alignbyte_b32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_MIN3_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e22" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111010000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_min3_f32 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MIN3_I32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010001110100010 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_min3_i32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_MIN3_U32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010001110100100 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_min3_u32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_MAX3_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e22" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111010011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_max3_f32 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MAX3_I32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010001110101000 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_max3_i32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_MAX3_U32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010001110101010 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_max3_u32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_MED3_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e22" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111010110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_med3_f32 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MED3_I32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010001110101110 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_med3_i32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_MED3_U32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010001110110000 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_med3_u32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_SAD_U8.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<2)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111011001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_sad_u8 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_SAD_HI_U8.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<2)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111011010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_sad_hi_u8 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_SAD_U16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<2)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111011011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_sad_u16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_SAD_U32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<2)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111011100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_sad_u32 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_PK_U8_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e14" %src1, i32 "enum"="e14" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((mods<2)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111011101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_pk_u8_f32 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_DIV_FIXUP_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e22" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111011110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_div_fixup_f32 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_DIV_SCALE_F32.VOP3_SDST_ENC(i32 "enum"="e0" %vdst, i32 "enum"="e4" %sdst, i32 "enum"="e28" %src0, i32 "enum"="e28" %src1, i32 "enum"="e28" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if((vdst<256)|(vdst>511)) if((sdst<128)|(sdst>208)) if((sdst<235)|(sdst>248)) if((sdst<251)|(sdst>253)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111100000 clamp_15:1=mods&1 sdst_8:7=sdst vdst_0:8=vdst }" "asm"="v_div_scale_f32 {vdst}, {sdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_DIV_FMAS_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e27" %src0, i32 "enum"="e27" %src1, i32 "enum"="e27" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111100010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_div_fmas_f32 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MSAD_U8.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<2)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111100100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_msad_u8 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_QSAD_PK_U16_U8.VOP3(i32 "enum"="e1" %vdst, i32 "enum"="e19" %src0, i32 "enum"="e7" %src1, i32 "enum"="e19" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*(((src1&511)!=(src2&511))|((src1&511)<128))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((mods<2)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111100101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_qsad_pk_u16_u8 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MQSAD_PK_U16_U8.VOP3(i32 "enum"="e1" %vdst, i32 "enum"="e19" %src0, i32 "enum"="e7" %src1, i32 "enum"="e19" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*(((src1&511)!=(src2&511))|((src1&511)<128))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((mods<2)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111100110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mqsad_pk_u16_u8 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MQSAD_U32_U8.VOP3(i32 "enum"="e2" %vdst, i32 "enum"="e19" %src0, i32 "enum"="e7" %src1, i32 "enum"="e29" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*(((src0&511)!=(src2&511))|((src0&511)<128))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*(((src1&511)!=(src2&511))|((src1&511)<128))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((mods<2)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111100111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mqsad_u32_u8 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MAD_LEGACY_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e22" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111101010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mad_legacy_f16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MAD_LEGACY_U16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<240)|(src2>248)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<2)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111101011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mad_legacy_u16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MAD_LEGACY_I16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<240)|(src2>248)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<2)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111101100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mad_legacy_i16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_PERM_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010001111011010 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_perm_b32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_FMA_LEGACY_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e22" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111101110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_fma_legacy_f16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_DIV_FIXUP_LEGACY_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e22" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111101111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_div_fixup_legacy_f16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_PKACCUM_U8_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e14" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000111110000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_pkaccum_u8_f32 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_MAD_U32_U16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<2)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111110001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mad_u32_u16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MAD_U32_U16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((src0<240)|(src0>248)) if((src0<2288)|(src0>2296)) if((src1<240)|(src1>248)) if((src1<2288)|(src1>2296)) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111110001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mad_u32_u16 {vdst}, {src0}, {src1}, {src2}{mods} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_MAD_U32_U16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((src0<240)|(src0>248)) if((src0<2288)|(src0>2296)) if((src1<240)|(src1>248)) if((src1<2288)|(src1>2296)) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111110001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mad_u32_u16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" "nodecode" {
  ret void
}
define void @V_MAD_I32_I16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<2)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111110010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mad_i32_i16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MAD_I32_I16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((src0<240)|(src0>248)) if((src0<2288)|(src0>2296)) if((src1<240)|(src1>248)) if((src1<2288)|(src1>2296)) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111110010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mad_i32_i16 {vdst}, {src0}, {src1}, {src2}{mods} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_MAD_I32_I16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((src0<240)|(src0>248)) if((src0<2288)|(src0>2296)) if((src1<240)|(src1>248)) if((src1<2288)|(src1>2296)) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111110010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mad_i32_i16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" "nodecode" {
  ret void
}
define void @V_XAD_U32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010001111100110 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_xad_u32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_MIN3_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e22" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111110100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_min3_f16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MIN3_F16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1, i32 "enum"="e30" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111110100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_min3_f16 {vdst}, {src0}, {src1}, {src2}{mods} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_MIN3_F16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1, i32 "enum"="e30" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111110100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_min3_f16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" "nodecode" {
  ret void
}
define void @V_MIN3_I16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<240)|(src2>248)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<2)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111110101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_min3_i16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MIN3_I16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((src0<240)|(src0>248)) if((src0<2288)|(src0>2296)) if((src1<240)|(src1>248)) if((src1<2288)|(src1>2296)) if((src2<240)|(src2>248)) if((src2<2288)|(src2>2296)) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111110101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_min3_i16 {vdst}, {src0}, {src1}, {src2}{mods} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_MIN3_I16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((src0<240)|(src0>248)) if((src0<2288)|(src0>2296)) if((src1<240)|(src1>248)) if((src1<2288)|(src1>2296)) if((src2<240)|(src2>248)) if((src2<2288)|(src2>2296)) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111110101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_min3_i16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" "nodecode" {
  ret void
}
define void @V_MIN3_U16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<240)|(src2>248)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<2)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111110110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_min3_u16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MIN3_U16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((src0<240)|(src0>248)) if((src0<2288)|(src0>2296)) if((src1<240)|(src1>248)) if((src1<2288)|(src1>2296)) if((src2<240)|(src2>248)) if((src2<2288)|(src2>2296)) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111110110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_min3_u16 {vdst}, {src0}, {src1}, {src2}{mods} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_MIN3_U16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((src0<240)|(src0>248)) if((src0<2288)|(src0>2296)) if((src1<240)|(src1>248)) if((src1<2288)|(src1>2296)) if((src2<240)|(src2>248)) if((src2<2288)|(src2>2296)) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111110110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_min3_u16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" "nodecode" {
  ret void
}
define void @V_MAX3_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e22" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111110111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_max3_f16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MAX3_F16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1, i32 "enum"="e30" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111110111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_max3_f16 {vdst}, {src0}, {src1}, {src2}{mods} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_MAX3_F16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1, i32 "enum"="e30" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111110111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_max3_f16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" "nodecode" {
  ret void
}
define void @V_MAX3_I16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<240)|(src2>248)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<2)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111111000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_max3_i16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MAX3_I16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((src0<240)|(src0>248)) if((src0<2288)|(src0>2296)) if((src1<240)|(src1>248)) if((src1<2288)|(src1>2296)) if((src2<240)|(src2>248)) if((src2<2288)|(src2>2296)) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111111000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_max3_i16 {vdst}, {src0}, {src1}, {src2}{mods} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_MAX3_I16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((src0<240)|(src0>248)) if((src0<2288)|(src0>2296)) if((src1<240)|(src1>248)) if((src1<2288)|(src1>2296)) if((src2<240)|(src2>248)) if((src2<2288)|(src2>2296)) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111111000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_max3_i16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" "nodecode" {
  ret void
}
define void @V_MAX3_U16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<240)|(src2>248)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<2)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111111001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_max3_u16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MAX3_U16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((src0<240)|(src0>248)) if((src0<2288)|(src0>2296)) if((src1<240)|(src1>248)) if((src1<2288)|(src1>2296)) if((src2<240)|(src2>248)) if((src2<2288)|(src2>2296)) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111111001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_max3_u16 {vdst}, {src0}, {src1}, {src2}{mods} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_MAX3_U16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((src0<240)|(src0>248)) if((src0<2288)|(src0>2296)) if((src1<240)|(src1>248)) if((src1<2288)|(src1>2296)) if((src2<240)|(src2>248)) if((src2<2288)|(src2>2296)) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111111001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_max3_u16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" "nodecode" {
  ret void
}
define void @V_MED3_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e22" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111111010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_med3_f16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MED3_F16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1, i32 "enum"="e30" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111111010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_med3_f16 {vdst}, {src0}, {src1}, {src2}{mods} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_MED3_F16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1, i32 "enum"="e30" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111111010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_med3_f16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" "nodecode" {
  ret void
}
define void @V_MED3_I16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<240)|(src2>248)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<2)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111111011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_med3_i16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MED3_I16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((src0<240)|(src0>248)) if((src0<2288)|(src0>2296)) if((src1<240)|(src1>248)) if((src1<2288)|(src1>2296)) if((src2<240)|(src2>248)) if((src2<2288)|(src2>2296)) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111111011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_med3_i16 {vdst}, {src0}, {src1}, {src2}{mods} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_MED3_I16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((src0<240)|(src0>248)) if((src0<2288)|(src0>2296)) if((src1<240)|(src1>248)) if((src1<2288)|(src1>2296)) if((src2<240)|(src2>248)) if((src2<2288)|(src2>2296)) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111111011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_med3_i16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" "nodecode" {
  ret void
}
define void @V_MED3_U16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<240)|(src2>248)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<2)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111111100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_med3_u16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MED3_U16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((src0<240)|(src0>248)) if((src0<2288)|(src0>2296)) if((src1<240)|(src1>248)) if((src1<2288)|(src1>2296)) if((src2<240)|(src2>248)) if((src2<2288)|(src2>2296)) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111111100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_med3_u16 {vdst}, {src0}, {src1}, {src2}{mods} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_MED3_U16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((src0<240)|(src0>248)) if((src0<2288)|(src0>2296)) if((src1<240)|(src1>248)) if((src1<2288)|(src1>2296)) if((src2<240)|(src2>248)) if((src2<2288)|(src2>2296)) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101000111111100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_med3_u16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" "nodecode" {
  ret void
}
define void @V_LSHL_ADD_U32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010001111111010 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_lshl_add_u32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_ADD_LSHL_U32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010001111111100 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_add_lshl_u32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_ADD3_U32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010001111111110 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_add3_u32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_LSHL_OR_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010000000000 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_lshl_or_b32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_AND_OR_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010000000010 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_and_or_b32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_OR3_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010000000100 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_or3_b32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_MAD_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e22" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101001000000011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mad_f16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MAD_F16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1, i32 "enum"="e30" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101001000000011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mad_f16 {vdst}, {src0}, {src1}, {src2}{mods} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_MAD_F16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1, i32 "enum"="e30" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101001000000011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mad_f16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" "nodecode" {
  ret void
}
define void @V_MAD_U16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<240)|(src2>248)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<2)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101001000000100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mad_u16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MAD_U16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((src0<240)|(src0>248)) if((src0<2288)|(src0>2296)) if((src1<240)|(src1>248)) if((src1<2288)|(src1>2296)) if((src2<240)|(src2>248)) if((src2<2288)|(src2>2296)) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101001000000100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mad_u16 {vdst}, {src0}, {src1}, {src2}{mods} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_MAD_U16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((src0<240)|(src0>248)) if((src0<2288)|(src0>2296)) if((src1<240)|(src1>248)) if((src1<2288)|(src1>2296)) if((src2<240)|(src2>248)) if((src2<2288)|(src2>2296)) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101001000000100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mad_u16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" "nodecode" {
  ret void
}
define void @V_MAD_I16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<240)|(src2>248)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<2)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101001000000101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mad_i16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MAD_I16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((src0<240)|(src0>248)) if((src0<2288)|(src0>2296)) if((src1<240)|(src1>248)) if((src1<2288)|(src1>2296)) if((src2<240)|(src2>248)) if((src2<2288)|(src2>2296)) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101001000000101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mad_i16 {vdst}, {src0}, {src1}, {src2}{mods} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_MAD_I16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((src0<240)|(src0>248)) if((src0<2288)|(src0>2296)) if((src1<240)|(src1>248)) if((src1<2288)|(src1>2296)) if((src2<240)|(src2>248)) if((src2<2288)|(src2>2296)) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101001000000101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mad_i16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" "nodecode" {
  ret void
}
define void @V_FMA_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e22" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101001000000110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_fma_f16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_FMA_F16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1, i32 "enum"="e30" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101001000000110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_fma_f16 {vdst}, {src0}, {src1}, {src2}{mods} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_FMA_F16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1, i32 "enum"="e30" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101001000000110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_fma_f16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" "nodecode" {
  ret void
}
define void @V_DIV_FIXUP_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e22" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101001000000111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_div_fixup_f16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_DIV_FIXUP_F16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1, i32 "enum"="e30" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101001000000111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_div_fixup_f16 {vdst}, {src0}, {src1}, {src2}{mods} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_DIV_FIXUP_F16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1, i32 "enum"="e30" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) if((mods<1)|(mods>7)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101001000000111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_div_fixup_f16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" "nodecode" {
  ret void
}
define void @V_LSHL_ADD_U64.VOP3(i32 "enum"="e1" %vdst, i32 "enum"="e19" %src0, i32 "enum"="e7" %src1, i32 "enum"="e19" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*(((src1&511)!=(src2&511))|((src1&511)<128))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010000010000 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_lshl_add_u64 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_FP8_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e22" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010001101010 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_fp8_f32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_FP8_F32.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1, i32 "enum"="e30" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010001101010 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_fp8_f32 {vdst}, {src0}, {src1}, {src2} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_FP8_F32.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1, i32 "enum"="e30" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010001101010 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_fp8_f32 {vdst}, {src0}, {src1}, {src2}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_PK_BF8_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e22" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010001101100 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_bf8_f32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_BF8_F32.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1, i32 "enum"="e30" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010001101100 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_bf8_f32 {vdst}, {src0}, {src1}, {src2} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_BF8_F32.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1, i32 "enum"="e30" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010001101100 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_bf8_f32 {vdst}, {src0}, {src1}, {src2}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_SR_FP8_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e7" %src1, i32 "enum"="e22" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010001101110 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_fp8_f32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_SR_FP8_F32.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e7" %src1, i32 "enum"="e30" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010001101110 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_fp8_f32 {vdst}, {src0}, {src1}, {src2} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_SR_FP8_F32.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e7" %src1, i32 "enum"="e30" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010001101110 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_fp8_f32 {vdst}, {src0}, {src1}, {src2}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_SR_BF8_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e7" %src1, i32 "enum"="e22" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010001110000 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_bf8_f32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_SR_BF8_F32.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e7" %src1, i32 "enum"="e30" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010001110000 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_bf8_f32 {vdst}, {src0}, {src1}, {src2} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_SR_BF8_F32.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e7" %src1, i32 "enum"="e30" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010001110000 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_bf8_f32 {vdst}, {src0}, {src1}, {src2}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_PK_F32_FP8.VOP3(i32 "enum"="e1" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e22" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010001110010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_f32_fp8 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_F32_FP8.VOP3.opsel(i32 "enum"="e31" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010001110010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_f32_fp8 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_F32_FP8.VOP3.opsel.names(i32 "enum"="e31" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010001110010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_f32_fp8 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_PK_F32_BF8.VOP3(i32 "enum"="e1" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e22" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010001110100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_f32_bf8 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_F32_BF8.VOP3.opsel(i32 "enum"="e31" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010001110100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_f32_bf8 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_F32_BF8.VOP3.opsel.names(i32 "enum"="e31" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010001110100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_f32_bf8 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_F32_FP8.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e22" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010001110110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_f32_fp8 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_F32_FP8.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010001110110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_f32_fp8 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_F32_FP8.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010001110110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_f32_fp8 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_F32_BF8.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e22" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010001111000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_f32_bf8 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_F32_BF8.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010001111000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_f32_bf8 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_F32_BF8.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010001111000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_f32_bf8 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_PK_FP4_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e22" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010001111010 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_fp4_f32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_FP4_F32.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1, i32 "enum"="e30" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010001111010 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_fp4_f32 {vdst}, {src0}, {src1}, {src2} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_FP4_F32.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1, i32 "enum"="e30" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010001111010 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_fp4_f32 {vdst}, {src0}, {src1}, {src2}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_SR_PK_FP4_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e32" %src0, i32 "enum"="e7" %src1, i32 "enum"="e22" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*(((src0&511)!=(src2&511))|((src0&511)<128))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010001111100 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_pk_fp4_f32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_SR_PK_FP4_F32.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e33" %src0, i32 "enum"="e7" %src1, i32 "enum"="e30" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*(((src0&511)!=(src2&511))|((src0&511)<128))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010001111100 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_pk_fp4_f32 {vdst}, {src0}, {src1}, {src2} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_SR_PK_FP4_F32.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e33" %src0, i32 "enum"="e7" %src1, i32 "enum"="e30" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*(((src0&511)!=(src2&511))|((src0&511)<128))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010001111100 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_pk_fp4_f32 {vdst}, {src0}, {src1}, {src2}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_PK_F32_FP4.VOP3(i32 "enum"="e1" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e22" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010001111110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_f32_fp4 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_F32_FP4.VOP3.opsel(i32 "enum"="e31" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010001111110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_f32_fp4 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_F32_FP4.VOP3.opsel.names(i32 "enum"="e31" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010001111110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_f32_fp4 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_PK_FP8_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010000000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_fp8_f16 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_FP8_F16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010000000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_fp8_f16 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_FP8_F16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010000000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_fp8_f16 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_PK_BF8_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010000010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_bf8_f16 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_BF8_F16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010000010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_bf8_f16 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_BF8_F16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010000010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_bf8_f16 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_SR_FP8_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e7" %src1, i32 "enum"="e22" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010010000100 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_fp8_f16 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_SR_FP8_F16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e7" %src1, i32 "enum"="e30" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010010000100 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_fp8_f16 {vdst}, {src0}, {src1}, {src2} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_SR_FP8_F16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e7" %src1, i32 "enum"="e30" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010010000100 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_fp8_f16 {vdst}, {src0}, {src1}, {src2}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_SR_BF8_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e7" %src1, i32 "enum"="e22" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010010000110 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_bf8_f16 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_SR_BF8_F16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e7" %src1, i32 "enum"="e30" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010010000110 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_bf8_f16 {vdst}, {src0}, {src1}, {src2} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_SR_BF8_F16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e7" %src1, i32 "enum"="e30" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010010000110 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_bf8_f16 {vdst}, {src0}, {src1}, {src2}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_PK_FP8_BF16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010001000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_fp8_bf16 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_FP8_BF16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010001000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_fp8_bf16 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_FP8_BF16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010001000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_fp8_bf16 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_PK_BF8_BF16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010001010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_bf8_bf16 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_BF8_BF16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010001010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_bf8_bf16 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_BF8_BF16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010001010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_bf8_bf16 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_SR_FP8_BF16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e7" %src1, i32 "enum"="e22" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010010001100 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_fp8_bf16 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_SR_FP8_BF16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e7" %src1, i32 "enum"="e30" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010010001100 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_fp8_bf16 {vdst}, {src0}, {src1}, {src2} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_SR_FP8_BF16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e7" %src1, i32 "enum"="e30" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010010001100 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_fp8_bf16 {vdst}, {src0}, {src1}, {src2}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_SR_BF8_BF16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e7" %src1, i32 "enum"="e22" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010010001110 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_bf8_bf16 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_SR_BF8_BF16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e7" %src1, i32 "enum"="e30" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010010001110 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_bf8_bf16 {vdst}, {src0}, {src1}, {src2} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_SR_BF8_BF16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e7" %src1, i32 "enum"="e30" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010010001110 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_bf8_bf16 {vdst}, {src0}, {src1}, {src2}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_PK_F16_FP8.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e22" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010010000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_f16_fp8 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_F16_FP8.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010010000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_f16_fp8 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_F16_FP8.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010010000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_f16_fp8 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_PK_F16_BF8.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e22" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010010010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_f16_bf8 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_F16_BF8.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010010010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_f16_bf8 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_F16_BF8.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010010010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_f16_bf8 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_F16_FP8.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e22" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010010100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_f16_fp8 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_F16_FP8.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010010100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_f16_fp8 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_F16_FP8.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010010100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_f16_fp8 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_F16_BF8.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e22" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010010110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_f16_bf8 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_F16_BF8.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010010110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_f16_bf8 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_F16_BF8.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010010110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_f16_bf8 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_PK_FP4_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010011000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_fp4_f16 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_FP4_F16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010011000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_fp4_f16 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},0,{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_FP4_F16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010011000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_fp4_f16 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_PK_FP4_BF16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010011010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_fp4_bf16 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_FP4_BF16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010011010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_fp4_bf16 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},0,{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_FP4_BF16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010011010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_fp4_bf16 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_SR_PK_FP4_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e7" %src1, i32 "enum"="e22" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010010011100 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_pk_fp4_f16 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_SR_PK_FP4_F16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e7" %src1, i32 "enum"="e30" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010010011100 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_pk_fp4_f16 {vdst}, {src0}, {src1}, {src2} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_SR_PK_FP4_F16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e7" %src1, i32 "enum"="e30" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010010011100 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_pk_fp4_f16 {vdst}, {src0}, {src1}, {src2}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_SR_PK_FP4_BF16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e7" %src1, i32 "enum"="e22" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010010011110 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_pk_fp4_bf16 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_SR_PK_FP4_BF16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e7" %src1, i32 "enum"="e30" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010010011110 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_pk_fp4_bf16 {vdst}, {src0}, {src1}, {src2} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_SR_PK_FP4_BF16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e7" %src1, i32 "enum"="e30" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010010011110 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_pk_fp4_bf16 {vdst}, {src0}, {src1}, {src2}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_PK_F16_FP4.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e22" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010100000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_f16_fp4 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_F16_FP4.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010100000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_f16_fp4 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_F16_FP4.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010100000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_f16_fp4 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_PK_BF16_FP4.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e22" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010100010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_bf16_fp4 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_BF16_FP4.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010100010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_bf16_fp4 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_BF16_FP4.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010100010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_bf16_fp4 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_SR_PK32_FP6_F32.VOP3(i32 "enum"="e34" %vdst, i32 "enum"="e35" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*(((src0&511)!=(src2&511))|((src0&511)<128))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010010101000 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_pk32_fp6_f32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_SR_PK32_BF6_F32.VOP3(i32 "enum"="e34" %vdst, i32 "enum"="e35" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*(((src0&511)!=(src2&511))|((src0&511)<128))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010010101010 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_pk32_bf6_f32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK32_F32_FP6.VOP3(i32 "enum"="e36" %vdst, i32 "enum"="e37" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010101100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk32_f32_fp6 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK32_F32_BF6.VOP3(i32 "enum"="e36" %vdst, i32 "enum"="e37" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010101110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk32_f32_bf6 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK32_FP6_F16.VOP3(i32 "enum"="e34" %vdst, i32 "enum"="e38" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010110000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk32_fp6_f16 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK32_FP6_BF16.VOP3(i32 "enum"="e34" %vdst, i32 "enum"="e38" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010110010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk32_fp6_bf16 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK32_BF6_F16.VOP3(i32 "enum"="e34" %vdst, i32 "enum"="e38" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010110100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk32_bf6_f16 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK32_BF6_BF16.VOP3(i32 "enum"="e34" %vdst, i32 "enum"="e38" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010010110110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk32_bf6_bf16 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_SR_PK32_FP6_F16.VOP3(i32 "enum"="e34" %vdst, i32 "enum"="e38" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*(((src0&511)!=(src2&511))|((src0&511)<128))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010010111000 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_pk32_fp6_f16 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_SR_PK32_FP6_BF16.VOP3(i32 "enum"="e34" %vdst, i32 "enum"="e38" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*(((src0&511)!=(src2&511))|((src0&511)<128))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010010111010 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_pk32_fp6_bf16 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_SR_PK32_BF6_F16.VOP3(i32 "enum"="e34" %vdst, i32 "enum"="e38" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*(((src0&511)!=(src2&511))|((src0&511)<128))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010010111100 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_pk32_bf6_f16 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_SR_PK32_BF6_BF16.VOP3(i32 "enum"="e34" %vdst, i32 "enum"="e38" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*(((src0&511)!=(src2&511))|((src0&511)<128))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010010111110 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_sr_pk32_bf6_bf16 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK32_F16_FP6.VOP3(i32 "enum"="e39" %vdst, i32 "enum"="e37" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010011000000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk32_f16_fp6 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK32_BF16_FP6.VOP3(i32 "enum"="e39" %vdst, i32 "enum"="e37" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010011000010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk32_bf16_fp6 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK32_F16_BF6.VOP3(i32 "enum"="e39" %vdst, i32 "enum"="e37" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010011000100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk32_f16_bf6 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK32_BF16_BF6.VOP3(i32 "enum"="e39" %vdst, i32 "enum"="e37" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010011000110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk32_bf16_bf6 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_ASHR_PK_I8_I32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010011001010 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_ashr_pk_i8_i32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_ASHR_PK_I8_I32.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010011001010 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_ashr_pk_i8_i32 {vdst}, {src0}, {src1}, {src2} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_ASHR_PK_I8_I32.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010011001010 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_ashr_pk_i8_i32 {vdst}, {src0}, {src1}, {src2}" "asmonly" "nodecode" {
  ret void
}
define void @V_ASHR_PK_U8_I32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010011001100 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_ashr_pk_u8_i32 {vdst}, {src0}, {src1}, {src2}" "asmonly" {
  ret void
}
define void @V_ASHR_PK_U8_I32.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010011001100 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_ashr_pk_u8_i32 {vdst}, {src0}, {src1}, {src2} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(src2>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_ASHR_PK_U8_I32.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)!=0) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 11010010011001100 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_ashr_pk_u8_i32 {vdst}, {src0}, {src1}, {src2}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_PK_F16_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001001100111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_pk_f16_f32 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_PK_BF16_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001001101000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_pk_bf16_f32 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_BF16_FP8.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e22" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010011010010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_bf16_fp8 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_BF16_FP8.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010011010010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_bf16_fp8 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_BF16_FP8.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010011010010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_bf16_fp8 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SCALEF32_PK_BF16_BF8.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e22" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010011010100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_bf16_bf8 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_BF16_BF8.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010011010100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_bf16_bf8 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SCALEF32_PK_BF16_BF8.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010011010100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_scalef32_pk_bf16_bf8 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_LDEXP_F64.VOP3(i32 "enum"="e1" %vdst, i32 "enum"="e20" %src0, i32 "enum"="e14" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001010000100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_ldexp_f64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_MUL_LO_U32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010100001010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mul_lo_u32 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_MUL_HI_U32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010100001100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mul_hi_u32 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_MUL_HI_I32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010100001110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mul_hi_i32 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_LDEXP_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e14" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001010001000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_ldexp_f32 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_READLANE_B32.VOP3(i32 "enum"="e14" %vdst, i32 "enum"="e0" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<235)|(vdst>238)) if((vdst<240)|(vdst>248)) if((vdst<256)|(vdst>636)) if((vdst<638)|(vdst>720)) if((vdst<747)|(vdst>760)) if((vdst<763)|(vdst>765)) if((vdst<768)|(vdst>1023)) if((src0<0)|(src0>255)) if((src1<256)|(src1>511)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010100010010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_readlane_b32 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_BCNT_U32_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010100010110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_bcnt_u32_b32 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_MBCNT_LO_U32_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010100011000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mbcnt_lo_u32_b32 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_MBCNT_HI_U32_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010100011010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mbcnt_hi_u32_b32 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_TRIG_PREOP_F64.VOP3(i32 "enum"="e1" %vdst, i32 "enum"="e20" %src0, i32 "enum"="e14" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001010010010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_trig_preop_f64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_BFM_B32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010100100110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_bfm_b32 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_PKNORM_I16_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001010010100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_pknorm_i16_f32 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_PKNORM_U16_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001010010101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_pknorm_u16_f32 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_PKRTZ_F16_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001010010110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_pkrtz_f16_f32 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_PK_U16_U32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010100101110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_pk_u16_u32 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_PK_I16_I32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010100110000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_pk_i16_i32 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_PKNORM_I16_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001010011001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_pknorm_i16_f16 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_PKNORM_I16_F16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) if((mods<1)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001010011001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_pknorm_i16_f16 {vdst}, {src0}, {src1}{mods} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_PKNORM_I16_F16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) if((mods<1)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001010011001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_pknorm_i16_f16 {vdst}, {src0}, {src1}{mods}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_PKNORM_U16_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001010011010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_pknorm_u16_f16 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_PKNORM_U16_F16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) if((mods<1)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001010011010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_pknorm_u16_f16 {vdst}, {src0}, {src1}{mods} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_PKNORM_U16_F16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) if((mods<1)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001010011010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_pknorm_u16_f16 {vdst}, {src0}, {src1}{mods}" "asmonly" "nodecode" {
  ret void
}
define void @V_ADD_I32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001010011100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_add_i32 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_SUB_I32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001010011101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_sub_i32 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_ADD_I16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001010011110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_add_i16 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_ADD_I16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) if((src0<240)|(src0>248)) if((src0<2288)|(src0>2296)) if((src1<240)|(src1>248)) if((src1<2288)|(src1>2296)) if((mods<1)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001010011110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_add_i16 {vdst}, {src0}, {src1}{mods} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_ADD_I16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) if((src0<240)|(src0>248)) if((src0<2288)|(src0>2296)) if((src1<240)|(src1>248)) if((src1<2288)|(src1>2296)) if((mods<1)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001010011110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_add_i16 {vdst}, {src0}, {src1}{mods}" "asmonly" "nodecode" {
  ret void
}
define void @V_SUB_I16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001010011111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_sub_i16 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_SUB_I16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) if((src0<240)|(src0>248)) if((src0<2288)|(src0>2296)) if((src1<240)|(src1>248)) if((src1<2288)|(src1>2296)) if((mods<1)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001010011111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_sub_i16 {vdst}, {src0}, {src1}{mods} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_SUB_I16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) if((src0<240)|(src0>248)) if((src0<2288)|(src0>2296)) if((src1<240)|(src1>248)) if((src1<2288)|(src1>2296)) if((mods<1)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001010011111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_sub_i16 {vdst}, {src0}, {src1}{mods}" "asmonly" "nodecode" {
  ret void
}
define void @V_PACK_B32_F16.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001010100000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_pack_b32_f16 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_PACK_B32_F16.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) if((mods<1)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001010100000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_pack_b32_f16 {vdst}, {src0}, {src1}{mods} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_PACK_B32_F16.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) if((mods<1)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001010100000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_pack_b32_f16 {vdst}, {src0}, {src1}{mods}" "asmonly" "nodecode" {
  ret void
}
define void @V_MUL_LEGACY_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101001010100001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_mul_legacy_f32 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CVT_PK_FP8_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010101000100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_pk_fp8_f32 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_PK_FP8_F32.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010101000100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_pk_fp8_f32 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_PK_FP8_F32.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010101000100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_pk_fp8_f32 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_PK_BF8_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010101000110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_pk_bf8_f32 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_PK_BF8_F32.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010101000110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_pk_bf8_f32 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_PK_BF8_F32.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e30" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010101000110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_pk_bf8_f32 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SR_FP8_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010101001000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_sr_fp8_f32 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SR_FP8_F32.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010101001000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_sr_fp8_f32 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},0,{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SR_FP8_F32.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010101001000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_sr_fp8_f32 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SR_BF8_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010101001010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_sr_bf8_f32 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SR_BF8_F32.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010101001010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_sr_bf8_f32 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},0,{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SR_BF8_F32.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010101001010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_sr_bf8_f32 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SR_F16_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010101001100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_sr_f16_f32 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SR_F16_F32.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010101001100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_sr_f16_f32 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SR_F16_F32.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010101001100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_sr_f16_f32 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_CVT_SR_BF16_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<256)|(vdst>511)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010101001110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_sr_bf16_f32 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CVT_SR_BF16_F32.VOP3.opsel(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010101001110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_sr_bf16_f32 {vdst}, {src0}, {src1} op_sel:[{=(src0>>11)&1},{=(src1>>11)&1},{=(vdst>>8)&1}]" "asmonly" {
  ret void
}
define void @V_CVT_SR_BF16_F32.VOP3.opsel.names(i32 "enum"="e0" %vdst, i32 "enum"="e30" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)!=0) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010010101001110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cvt_sr_bf16_f32 {vdst}, {src0}, {src1}" "asmonly" "nodecode" {
  ret void
}
define void @V_MINIMUM3_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e22" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101001010101000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_minimum3_f32 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_MAXIMUM3_F32.VOP3(i32 "enum"="e0" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e22" %src2, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)+((src2>>11)&1)==0) if((vdst<256)|(vdst>511)) neg2_63:1=(src2>>9)&1 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 src2_50:9=src2&511 src1_41:9=src1&511 src0_32:9=src0&511 1101001010101001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 op_sel2_13:1=(src2>>11)&1 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 abs2_10:1=(src2>>10)&1 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_maximum3_f32 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_PK_MAD_I16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e40" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 src2_50:9=src2 src1_41:9=src1 src0_32:9=src0 1101001110000000 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_pk_mad_i16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_PK_MUL_LO_U16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e41" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 000000000 src1_41:9=src1 src0_32:9=src0 1101001110000001 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_pk_mul_lo_u16 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_PK_ADD_I16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e41" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 000000000 src1_41:9=src1 src0_32:9=src0 1101001110000010 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_pk_add_i16 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_PK_SUB_I16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e41" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 000000000 src1_41:9=src1 src0_32:9=src0 1101001110000011 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_pk_sub_i16 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_PK_LSHLREV_B16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e41" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 000000000 src1_41:9=src1 src0_32:9=src0 1101001110000100 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_pk_lshlrev_b16 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_PK_LSHRREV_B16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e41" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 000000000 src1_41:9=src1 src0_32:9=src0 1101001110000101 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_pk_lshrrev_b16 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_PK_ASHRREV_I16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e41" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 000000000 src1_41:9=src1 src0_32:9=src0 1101001110000110 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_pk_ashrrev_i16 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_PK_MAX_I16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e41" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 000000000 src1_41:9=src1 src0_32:9=src0 1101001110000111 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_pk_max_i16 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_PK_MIN_I16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e41" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 000000000 src1_41:9=src1 src0_32:9=src0 1101001110001000 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_pk_min_i16 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_PK_MAD_U16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e40" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 src2_50:9=src2 src1_41:9=src1 src0_32:9=src0 1101001110001001 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_pk_mad_u16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_PK_ADD_U16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e41" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 000000000 src1_41:9=src1 src0_32:9=src0 1101001110001010 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_pk_add_u16 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_PK_SUB_U16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e41" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 000000000 src1_41:9=src1 src0_32:9=src0 1101001110001011 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_pk_sub_u16 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_PK_MAX_U16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e41" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 000000000 src1_41:9=src1 src0_32:9=src0 1101001110001100 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_pk_max_u16 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_PK_MIN_U16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e41" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 000000000 src1_41:9=src1 src0_32:9=src0 1101001110001101 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_pk_min_u16 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_PK_FMA_F16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e40" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 src2_50:9=src2 src1_41:9=src1 src0_32:9=src0 1101001110001110 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_pk_fma_f16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_PK_ADD_F16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e41" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 000000000 src1_41:9=src1 src0_32:9=src0 1101001110001111 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_pk_add_f16 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_PK_MUL_F16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e41" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 000000000 src1_41:9=src1 src0_32:9=src0 1101001110010000 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_pk_mul_f16 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_PK_MIN_F16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e41" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 000000000 src1_41:9=src1 src0_32:9=src0 1101001110010001 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_pk_min_f16 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_PK_MAX_F16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e41" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 000000000 src1_41:9=src1 src0_32:9=src0 1101001110010010 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_pk_max_f16 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_DOT2_F32_BF16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e40" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<0)|(mods>7167)) if((mods<7296)|(mods>8191)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 src2_50:9=src2 src1_41:9=src1 src0_32:9=src0 1101001110011010 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_dot2_f32_bf16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_PK_MINIMUM3_F16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e40" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 src2_50:9=src2 src1_41:9=src1 src0_32:9=src0 1101001110011011 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_pk_minimum3_f16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_PK_MAXIMUM3_F16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e40" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 src2_50:9=src2 src1_41:9=src1 src0_32:9=src0 1101001110011100 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_pk_maximum3_f16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_DOT2_F32_F16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e40" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<0)|(mods>7167)) if((mods<7296)|(mods>8191)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 src2_50:9=src2 src1_41:9=src1 src0_32:9=src0 1101001110100011 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_dot2_f32_f16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_DOT2_I32_I16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e40" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<0)|(mods>7167)) if((mods<7296)|(mods>8191)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 src2_50:9=src2 src1_41:9=src1 src0_32:9=src0 1101001110100110 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_dot2_i32_i16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_DOT2_U32_U16.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e40" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<0)|(mods>7167)) if((mods<7296)|(mods>8191)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 src2_50:9=src2 src1_41:9=src1 src0_32:9=src0 1101001110100111 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_dot2_u32_u16 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_DOT4_I32_I8.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e40" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<0)|(mods>7167)) if((mods<7296)|(mods>8191)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 src2_50:9=src2 src1_41:9=src1 src0_32:9=src0 1101001110101000 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_dot4_i32_i8 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_DOT4_U32_U8.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e40" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<0)|(mods>7167)) if((mods<7296)|(mods>8191)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 src2_50:9=src2 src1_41:9=src1 src0_32:9=src0 1101001110101001 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_dot4_u32_u8 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_DOT8_I32_I4.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e40" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<0)|(mods>7167)) if((mods<7296)|(mods>8191)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 src2_50:9=src2 src1_41:9=src1 src0_32:9=src0 1101001110101010 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_dot8_i32_i4 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_DOT8_U32_U4.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1, i32 "enum"="e7" %src2, i32 "enum"="e40" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src0&511)!=(src2&511))==0) if((((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src2&511)<128)|(((src2&511)>234)&((src2&511)<240))|(((src2&511)>248)&((src2&511)<256)))*((src1&511)!=(src2&511))==0) if((vdst<256)|(vdst>511)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) if((src2<2048)|(src2>2172)) if((src2<2174)|(src2>2256)) if((src2<2283)|(src2>2296)) if((src2<2299)|(src2>2301)) if((src2<2304)|(src2>2559)) if((mods<0)|(mods>7167)) if((mods<7296)|(mods>8191)) neg_61:3=(mods>>1)&7 op_sel_hi_59:2=(mods>>10)&3 src2_50:9=src2 src1_41:9=src1 src0_32:9=src0 1101001110101011 clamp_15:1=mods&1 op_sel_hi_14:1=(mods>>12)&1 op_sel_11:3=(mods>>7)&7 neg_hi_8:3=(mods>>4)&7 vdst_0:8=vdst }" "asm"="v_dot8_u32_u4 {vdst}, {src0}, {src1}, {src2}{mods}" "asmonly" {
  ret void
}
define void @V_ACCVGPR_READ.VOP3P(i32 "enum"="e0" %vdst, i32 "enum"="e24" %src0) "enc"="{ if((vdst<256)|(vdst>511)) 00011000000000000000000 src0_32:9=src0 110100111101100001000000 vdst_0:8=vdst }" "asm"="v_accvgpr_read_b32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_ACCVGPR_WRITE.VOP3P(i32 "enum"="e23" %vdst, i32 "enum"="e7" %src0) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) 00011000000000000000000 src0_32:9=src0 110100111101100101000000 vdst_0:8=vdst }" "asm"="v_accvgpr_write_b32 {vdst}, {src0}" "asmonly" {
  ret void
}
define void @V_CMP_CLASS_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000000100000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_class_f32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_CLASS_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000010000 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_class_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_CLASS_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000010000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_class_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_CLASS_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000000100010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_class_f32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_CLASS_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000010001 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_class_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_CLASS_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000010001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_class_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_CLASS_F64.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e20" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000000100100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_class_f64_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_CLASS_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vsrc1<256)|(vsrc1>511)) 011111000010010 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_class_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_CLASS_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000010010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_class_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_CLASS_F64.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e20" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*(((src0&511)!=(src1&511))|((src0&511)<128))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000000100110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_class_f64_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_CLASS_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((vsrc1<256)|(vsrc1>511)) 011111000010011 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_class_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_CLASS_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000010011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_class_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_CLASS_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000000101000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_class_f16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_CLASS_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000010100 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_class_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_CLASS_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000010100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_class_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_CLASS_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000000101010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_class_f16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_CLASS_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000010101 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_class_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_CLASS_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000010101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_class_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_F_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000100000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_f_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_F_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000100000 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_f_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_F_F16.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_F_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000100000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_f_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_F_F16.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LT_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000100001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_lt_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_LT_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000100001 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_lt_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_LT_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000100001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_lt_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_EQ_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000100010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_eq_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_EQ_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000100010 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_eq_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_EQ_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000100010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_eq_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_LE_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000100011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_le_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_LE_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000100011 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_le_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_LE_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000100011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_le_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_GT_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000100100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_gt_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_GT_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000100100 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_gt_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_GT_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000100100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_gt_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_LG_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000100101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_lg_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_LG_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000100101 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_lg_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_LG_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000100101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_lg_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_GE_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000100110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_ge_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_GE_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000100110 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_ge_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_GE_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000100110 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_ge_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_O_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000100111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_o_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_O_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000100111 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_o_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_O_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000100111 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_o_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_U_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000101000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_u_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_U_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000101000 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_u_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_U_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000101000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_u_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NGE_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000101001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_nge_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_NGE_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000101001 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_nge_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NGE_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000101001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_nge_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NLG_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000101010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_nlg_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_NLG_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000101010 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_nlg_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NLG_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000101010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_nlg_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NGT_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000101011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_ngt_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_NGT_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000101011 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_ngt_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NGT_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000101011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_ngt_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NLE_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000101100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_nle_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_NLE_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000101100 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_nle_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NLE_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000101100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_nle_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NEQ_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000101101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_neq_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_NEQ_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000101101 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_neq_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NEQ_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000101101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_neq_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NLT_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000101110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_nlt_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_NLT_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000101110 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_nlt_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NLT_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000101110 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_nlt_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_TRU_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000101111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_tru_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_TRU_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000101111 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_tru_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_TRU_F16.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_TRU_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000101111 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_tru_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_TRU_F16.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMPX_F_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000110000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_f_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_F_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000110000 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_f_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_F_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000110000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_f_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LT_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000110001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_lt_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_LT_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000110001 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_lt_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LT_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000110001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_lt_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_EQ_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000110010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_eq_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_EQ_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000110010 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_eq_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_EQ_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000110010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_eq_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LE_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000110011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_le_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_LE_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000110011 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_le_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LE_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000110011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_le_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GT_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000110100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_gt_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_GT_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000110100 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_gt_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GT_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000110100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_gt_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LG_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000110101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_lg_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_LG_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000110101 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_lg_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LG_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000110101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_lg_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GE_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000110110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_ge_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_GE_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000110110 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_ge_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GE_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000110110 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_ge_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_O_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000110111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_o_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_O_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000110111 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_o_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_O_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000110111 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_o_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_U_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000111000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_u_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_U_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000111000 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_u_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_U_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000111000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_u_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NGE_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000111001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_nge_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_NGE_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000111001 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_nge_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NGE_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000111001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_nge_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NLG_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000111010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_nlg_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_NLG_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000111010 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_nlg_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NLG_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000111010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_nlg_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NGT_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000111011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_ngt_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_NGT_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000111011 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_ngt_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NGT_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000111011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_ngt_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NLE_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000111100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_nle_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_NLE_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000111100 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_nle_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NLE_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000111100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_nle_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NEQ_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000111101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_neq_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_NEQ_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000111101 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_neq_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NEQ_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000111101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_neq_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NLT_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000111110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_nlt_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_NLT_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000111110 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_nlt_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NLT_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000111110 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_nlt_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_TRU_F16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000000111111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_tru_f16_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_TRU_F16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111000111111 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_tru_f16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_TRU_F16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((lit<65520)|(lit>65535)) if(lit!=12568) if(lit!=14336) if(lit!=15360) if(lit!=16384) if(lit!=17408) if(lit!=47104) if(lit!=48128) if(lit!=49152) if(lit!=50176) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111000111111 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_tru_f16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_F_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001000000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_f_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_F_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001000000 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_f_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_F_F32.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_F_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001000000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_f_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_F_F32.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LT_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001000001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_lt_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_LT_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001000001 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_lt_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_LT_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001000001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_lt_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_EQ_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001000010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_eq_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_EQ_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001000010 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_eq_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_EQ_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001000010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_eq_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_LE_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001000011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_le_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_LE_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001000011 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_le_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_LE_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001000011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_le_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_GT_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001000100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_gt_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_GT_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001000100 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_gt_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_GT_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001000100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_gt_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_LG_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001000101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_lg_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_LG_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001000101 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_lg_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_LG_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001000101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_lg_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_GE_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001000110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_ge_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_GE_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001000110 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_ge_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_GE_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001000110 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_ge_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_O_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001000111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_o_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_O_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001000111 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_o_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_O_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001000111 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_o_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_U_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001001000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_u_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_U_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001001000 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_u_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_U_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001001000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_u_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NGE_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001001001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_nge_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_NGE_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001001001 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_nge_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NGE_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001001001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_nge_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NLG_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001001010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_nlg_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_NLG_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001001010 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_nlg_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NLG_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001001010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_nlg_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NGT_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001001011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_ngt_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_NGT_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001001011 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_ngt_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NGT_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001001011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_ngt_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NLE_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001001100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_nle_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_NLE_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001001100 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_nle_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NLE_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001001100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_nle_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NEQ_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001001101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_neq_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_NEQ_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001001101 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_neq_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NEQ_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001001101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_neq_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NLT_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001001110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_nlt_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_NLT_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001001110 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_nlt_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NLT_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001001110 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_nlt_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_TRU_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001001111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_tru_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMP_TRU_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001001111 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_tru_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_TRU_F32.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_TRU_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001001111 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_tru_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_TRU_F32.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMPX_F_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001010000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_f_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_F_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001010000 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_f_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_F_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001010000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_f_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LT_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001010001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_lt_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_LT_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001010001 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_lt_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LT_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001010001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_lt_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_EQ_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001010010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_eq_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_EQ_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001010010 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_eq_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_EQ_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001010010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_eq_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LE_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001010011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_le_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_LE_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001010011 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_le_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LE_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001010011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_le_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GT_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001010100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_gt_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_GT_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001010100 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_gt_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GT_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001010100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_gt_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LG_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001010101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_lg_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_LG_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001010101 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_lg_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LG_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001010101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_lg_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GE_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001010110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_ge_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_GE_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001010110 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_ge_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GE_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001010110 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_ge_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_O_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001010111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_o_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_O_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001010111 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_o_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_O_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001010111 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_o_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_U_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001011000 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_u_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_U_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001011000 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_u_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_U_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001011000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_u_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NGE_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001011001 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_nge_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_NGE_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001011001 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_nge_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NGE_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001011001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_nge_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NLG_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001011010 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_nlg_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_NLG_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001011010 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_nlg_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NLG_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001011010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_nlg_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NGT_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001011011 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_ngt_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_NGT_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001011011 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_ngt_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NGT_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001011011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_ngt_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NLE_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001011100 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_nle_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_NLE_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001011100 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_nle_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NLE_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001011100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_nle_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NEQ_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001011101 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_neq_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_NEQ_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001011101 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_neq_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NEQ_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001011101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_neq_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NLT_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001011110 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_nlt_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_NLT_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001011110 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_nlt_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NLT_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001011110 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_nlt_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_TRU_F32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e22" %src0, i32 "enum"="e22" %src1, i32 "enum"="e21" %mods) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((mods<2)|(mods>7)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 omod_59:2=(mods>>1)&3 000000000 src1_41:9=src1&511 src0_32:9=src0&511 1101000001011111 clamp_15:1=mods&1 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_tru_f32_e64 {vdst}, {src0}, {src1}{mods}" "asmonly" {
  ret void
}
define void @V_CMPX_TRU_F32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111001011111 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_tru_f32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_TRU_F32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111001011111 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_tru_f32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_F_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001100000 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_f_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_F_F64.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_F_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001100000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_f_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_F_F64.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LT_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001100001 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_lt_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_LT_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001100001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_lt_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_EQ_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001100010 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_eq_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_EQ_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001100010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_eq_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_LE_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001100011 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_le_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_LE_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001100011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_le_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_GT_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001100100 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_gt_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_GT_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001100100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_gt_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_LG_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001100101 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_lg_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_LG_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001100101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_lg_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_GE_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001100110 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_ge_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_GE_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001100110 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_ge_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_O_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001100111 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_o_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_O_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001100111 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_o_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_U_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001101000 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_u_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_U_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001101000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_u_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NGE_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001101001 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_nge_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NGE_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001101001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_nge_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NLG_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001101010 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_nlg_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NLG_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001101010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_nlg_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NGT_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001101011 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_ngt_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NGT_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001101011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_ngt_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NLE_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001101100 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_nle_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NLE_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001101100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_nle_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NEQ_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001101101 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_neq_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NEQ_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001101101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_neq_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NLT_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001101110 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_nlt_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_NLT_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001101110 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_nlt_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_TRU_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001101111 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_tru_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_TRU_F64.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_TRU_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001101111 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_tru_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_TRU_F64.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMPX_F_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001110000 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_f_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_F_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001110000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_f_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LT_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001110001 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_lt_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LT_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001110001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_lt_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_EQ_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001110010 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_eq_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_EQ_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001110010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_eq_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LE_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001110011 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_le_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LE_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001110011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_le_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GT_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001110100 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_gt_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GT_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001110100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_gt_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LG_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001110101 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_lg_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LG_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001110101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_lg_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GE_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001110110 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_ge_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GE_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001110110 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_ge_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_O_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001110111 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_o_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_O_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001110111 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_o_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_U_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001111000 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_u_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_U_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001111000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_u_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NGE_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001111001 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_nge_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NGE_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001111001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_nge_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NLG_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001111010 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_nlg_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NLG_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001111010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_nlg_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NGT_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001111011 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_ngt_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NGT_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001111011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_ngt_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NLE_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001111100 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_nle_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NLE_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001111100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_nle_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NEQ_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001111101 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_neq_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NEQ_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001111101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_neq_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NLT_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001111110 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_nlt_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NLT_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001111110 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_nlt_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_TRU_F64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111001111111 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_tru_f64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_TRU_F64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) if(lit!=1071644672) if(lit!=1072693248) if(lit!=1073741824) if(lit!=1074790400) if(lit!=3219128320) if(lit!=3220176896) if(lit!=3221225472) if(lit!=3222274048) literal_32:32=lit 011111001111111 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_tru_f64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_F_I16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101000000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_f_i16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_F_I16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010100000 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_f_i16_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_F_I16.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_F_I16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010100000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_f_i16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_F_I16.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LT_I16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101000010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_lt_i16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_LT_I16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010100001 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_lt_i16_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_LT_I16.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LT_I16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010100001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_lt_i16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_LT_I16.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_EQ_I16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101000100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_eq_i16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_EQ_I16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010100010 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_eq_i16_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_EQ_I16.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_EQ_I16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010100010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_eq_i16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_EQ_I16.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LE_I16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101000110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_le_i16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_LE_I16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010100011 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_le_i16_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_LE_I16.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LE_I16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010100011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_le_i16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_LE_I16.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_GT_I16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101001000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_gt_i16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_GT_I16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010100100 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_gt_i16_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_GT_I16.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_GT_I16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010100100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_gt_i16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_GT_I16.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_NE_I16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101001010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_ne_i16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_NE_I16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010100101 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_ne_i16_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_NE_I16.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_NE_I16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010100101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_ne_i16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_NE_I16.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_GE_I16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101001100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_ge_i16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_GE_I16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010100110 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_ge_i16_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_GE_I16.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_GE_I16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010100110 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_ge_i16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_GE_I16.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_T_I16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101001110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_t_i16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_T_I16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010100111 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_t_i16_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_T_I16.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_T_I16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010100111 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_t_i16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_T_I16.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_F_U16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101010000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_f_u16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_F_U16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010101000 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_f_u16_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_F_U16.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_F_U16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010101000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_f_u16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_F_U16.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LT_U16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101010010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_lt_u16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_LT_U16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010101001 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_lt_u16_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_LT_U16.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LT_U16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010101001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_lt_u16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_LT_U16.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_EQ_U16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101010100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_eq_u16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_EQ_U16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010101010 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_eq_u16_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_EQ_U16.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_EQ_U16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010101010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_eq_u16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_EQ_U16.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LE_U16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101010110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_le_u16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_LE_U16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010101011 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_le_u16_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_LE_U16.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LE_U16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010101011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_le_u16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_LE_U16.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_GT_U16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101011000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_gt_u16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_GT_U16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010101100 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_gt_u16_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_GT_U16.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_GT_U16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010101100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_gt_u16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_GT_U16.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_NE_U16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101011010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_ne_u16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_NE_U16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010101101 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_ne_u16_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_NE_U16.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_NE_U16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010101101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_ne_u16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_NE_U16.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_GE_U16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101011100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_ge_u16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_GE_U16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010101110 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_ge_u16_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_GE_U16.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_GE_U16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010101110 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_ge_u16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_GE_U16.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_T_U16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101011110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_t_u16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_T_U16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010101111 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_t_u16_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_T_U16.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_T_U16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010101111 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_t_u16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_T_U16.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMPX_F_I16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101100000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_f_i16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_F_I16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010110000 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_f_i16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_F_I16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010110000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_f_i16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LT_I16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101100010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_lt_i16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_LT_I16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010110001 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_lt_i16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LT_I16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010110001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_lt_i16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_EQ_I16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101100100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_eq_i16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_EQ_I16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010110010 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_eq_i16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_EQ_I16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010110010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_eq_i16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LE_I16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101100110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_le_i16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_LE_I16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010110011 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_le_i16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LE_I16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010110011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_le_i16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GT_I16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101101000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_gt_i16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_GT_I16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010110100 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_gt_i16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GT_I16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010110100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_gt_i16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NE_I16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101101010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_ne_i16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_NE_I16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010110101 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_ne_i16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NE_I16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010110101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_ne_i16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GE_I16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101101100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_ge_i16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_GE_I16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010110110 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_ge_i16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GE_I16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010110110 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_ge_i16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_T_I16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101101110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_t_i16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_T_I16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010110111 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_t_i16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_T_I16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010110111 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_t_i16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_F_U16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101110000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_f_u16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_F_U16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010111000 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_f_u16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_F_U16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010111000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_f_u16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LT_U16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101110010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_lt_u16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_LT_U16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010111001 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_lt_u16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LT_U16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010111001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_lt_u16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_EQ_U16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101110100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_eq_u16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_EQ_U16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010111010 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_eq_u16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_EQ_U16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010111010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_eq_u16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LE_U16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101110110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_le_u16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_LE_U16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010111011 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_le_u16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LE_U16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010111011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_le_u16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GT_U16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101111000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_gt_u16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_GT_U16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010111100 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_gt_u16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GT_U16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010111100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_gt_u16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NE_U16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101111010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_ne_u16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_NE_U16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010111101 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_ne_u16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NE_U16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010111101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_ne_u16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GE_U16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101111100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_ge_u16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_GE_U16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010111110 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_ge_u16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GE_U16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010111110 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_ge_u16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_T_U16.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<240)|(src1>248)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000101111110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_t_u16_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_T_U16.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<240)|(src0>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111010111111 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_t_u16_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_T_U16.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit<65536) if(lit>64) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111010111111 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_t_u16_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_F_I32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110000000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_f_i32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_F_I32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011000000 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_f_i32_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_F_I32.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_F_I32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011000000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_f_i32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_F_I32.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LT_I32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110000010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_lt_i32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_LT_I32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011000001 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_lt_i32_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_LT_I32.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LT_I32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011000001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_lt_i32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_LT_I32.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_EQ_I32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110000100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_eq_i32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_EQ_I32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011000010 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_eq_i32_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_EQ_I32.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_EQ_I32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011000010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_eq_i32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_EQ_I32.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LE_I32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110000110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_le_i32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_LE_I32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011000011 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_le_i32_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_LE_I32.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LE_I32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011000011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_le_i32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_LE_I32.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_GT_I32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110001000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_gt_i32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_GT_I32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011000100 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_gt_i32_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_GT_I32.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_GT_I32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011000100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_gt_i32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_GT_I32.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_NE_I32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110001010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_ne_i32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_NE_I32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011000101 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_ne_i32_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_NE_I32.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_NE_I32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011000101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_ne_i32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_NE_I32.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_GE_I32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110001100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_ge_i32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_GE_I32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011000110 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_ge_i32_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_GE_I32.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_GE_I32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011000110 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_ge_i32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_GE_I32.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_T_I32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110001110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_t_i32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_T_I32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011000111 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_t_i32_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_T_I32.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_T_I32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011000111 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_t_i32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_T_I32.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_F_U32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110010000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_f_u32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_F_U32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011001000 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_f_u32_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_F_U32.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_F_U32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011001000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_f_u32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_F_U32.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LT_U32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110010010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_lt_u32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_LT_U32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011001001 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_lt_u32_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_LT_U32.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LT_U32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011001001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_lt_u32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_LT_U32.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_EQ_U32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110010100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_eq_u32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_EQ_U32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011001010 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_eq_u32_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_EQ_U32.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_EQ_U32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011001010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_eq_u32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_EQ_U32.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LE_U32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110010110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_le_u32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_LE_U32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011001011 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_le_u32_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_LE_U32.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LE_U32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011001011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_le_u32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_LE_U32.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_GT_U32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110011000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_gt_u32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_GT_U32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011001100 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_gt_u32_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_GT_U32.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_GT_U32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011001100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_gt_u32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_GT_U32.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_NE_U32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110011010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_ne_u32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_NE_U32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011001101 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_ne_u32_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_NE_U32.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_NE_U32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011001101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_ne_u32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_NE_U32.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_GE_U32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110011100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_ge_u32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_GE_U32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011001110 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_ge_u32_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_GE_U32.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_GE_U32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011001110 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_ge_u32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_GE_U32.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_T_U32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110011110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmp_t_u32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMP_T_U32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011001111 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmp_t_u32_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_T_U32.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_T_U32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011001111 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_t_u32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_T_U32.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMPX_F_I32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110100000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_f_i32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_F_I32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011010000 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_f_i32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_F_I32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011010000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_f_i32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LT_I32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110100010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_lt_i32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_LT_I32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011010001 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_lt_i32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LT_I32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011010001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_lt_i32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_EQ_I32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110100100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_eq_i32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_EQ_I32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011010010 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_eq_i32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_EQ_I32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011010010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_eq_i32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LE_I32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110100110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_le_i32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_LE_I32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011010011 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_le_i32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LE_I32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011010011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_le_i32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GT_I32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110101000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_gt_i32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_GT_I32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011010100 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_gt_i32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GT_I32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011010100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_gt_i32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NE_I32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110101010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_ne_i32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_NE_I32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011010101 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_ne_i32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NE_I32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011010101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_ne_i32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GE_I32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110101100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_ge_i32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_GE_I32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011010110 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_ge_i32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GE_I32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011010110 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_ge_i32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_T_I32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110101110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_t_i32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_T_I32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011010111 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_t_i32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_T_I32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011010111 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_t_i32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_F_U32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110110000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_f_u32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_F_U32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011011000 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_f_u32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_F_U32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011011000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_f_u32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LT_U32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110110010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_lt_u32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_LT_U32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011011001 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_lt_u32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LT_U32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011011001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_lt_u32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_EQ_U32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110110100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_eq_u32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_EQ_U32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011011010 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_eq_u32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_EQ_U32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011011010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_eq_u32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LE_U32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110110110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_le_u32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_LE_U32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011011011 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_le_u32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LE_U32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011011011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_le_u32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GT_U32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110111000 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_gt_u32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_GT_U32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011011100 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_gt_u32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GT_U32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011011100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_gt_u32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NE_U32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110111010 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_ne_u32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_NE_U32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011011101 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_ne_u32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NE_U32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011011101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_ne_u32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GE_U32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110111100 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_ge_u32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_GE_U32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011011110 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_ge_u32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GE_U32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011011110 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_ge_u32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_T_U32.VOP3(i32 "enum"="e4" %vdst, i32 "enum"="e7" %src0, i32 "enum"="e7" %src1) "enc"="{ if((((src0&511)<128)|(((src0&511)>234)&((src0&511)<240))|(((src0&511)>248)&((src0&511)<256)))*(((src1&511)<128)|(((src1&511)>234)&((src1&511)<240))|(((src1&511)>248)&((src1&511)<256)))*((src0&511)!=(src1&511))==0) if(((vdst>>8)&1)+((src0>>11)&1)+((src1>>11)&1)==0) if((vdst<128)|(vdst>208)) if((vdst<240)|(vdst>248)) if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((src1<2048)|(src1>2172)) if((src1<2174)|(src1>2256)) if((src1<2283)|(src1>2296)) if((src1<2299)|(src1>2301)) if((src1<2304)|(src1>2559)) 0 neg1_62:1=(src1>>9)&1 neg0_61:1=(src0>>9)&1 00000000000 src1_41:9=src1&511 src0_32:9=src0&511 11010000110111110 op_sel3_14:1=(vdst>>8)&1 0 op_sel1_12:1=(src1>>11)&1 op_sel0_11:1=(src0>>11)&1 0 abs1_9:1=(src1>>10)&1 abs0_8:1=(src0>>10)&1 vdst_0:8=vdst&255 }" "asm"="v_cmpx_t_u32_e64 {vdst}, {src0}, {src1}" "asmonly" {
  ret void
}
define void @V_CMPX_T_U32.VOPC(i32 "enum"="e7" %src0, i32 "enum"="e0" %vsrc1) "enc"="{ if((src0<2048)|(src0>2172)) if((src0<2174)|(src0>2256)) if((src0<2283)|(src0>2296)) if((src0<2299)|(src0>2301)) if((src0<2304)|(src0>2559)) if((vsrc1<256)|(vsrc1>511)) 011111011011111 vsrc1_9:8=vsrc1 src0_0:9=src0 }" "asm"="v_cmpx_t_u32_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_T_U32.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e0" %vsrc1) "enc"="{ if(lit>64) if((lit<4294967280)|(lit>4294967295)) if(lit!=1042479491) if(lit!=1056964608) if(lit!=1065353216) if(lit!=1073741824) if(lit!=1082130432) if(lit!=3204448256) if(lit!=3212836864) if(lit!=3221225472) if(lit!=3229614080) if((vsrc1<256)|(vsrc1>511)) literal_32:32=lit 011111011011111 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_t_u32_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMP_F_I64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011100000 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_f_i64_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_F_I64.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_F_I64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011100000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_f_i64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_F_I64.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LT_I64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011100001 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_lt_i64_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_LT_I64.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LT_I64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011100001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_lt_i64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_LT_I64.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_EQ_I64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011100010 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_eq_i64_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_EQ_I64.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_EQ_I64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011100010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_eq_i64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_EQ_I64.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LE_I64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011100011 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_le_i64_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_LE_I64.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LE_I64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011100011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_le_i64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_LE_I64.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_GT_I64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011100100 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_gt_i64_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_GT_I64.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_GT_I64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011100100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_gt_i64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_GT_I64.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_NE_I64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011100101 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_ne_i64_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_NE_I64.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_NE_I64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011100101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_ne_i64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_NE_I64.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_GE_I64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011100110 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_ge_i64_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_GE_I64.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_GE_I64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011100110 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_ge_i64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_GE_I64.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_T_I64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011100111 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_t_i64_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_T_I64.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_T_I64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011100111 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_t_i64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_T_I64.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_F_U64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011101000 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_f_u64_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_F_U64.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_F_U64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011101000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_f_u64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_F_U64.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LT_U64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011101001 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_lt_u64_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_LT_U64.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LT_U64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011101001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_lt_u64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_LT_U64.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_EQ_U64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011101010 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_eq_u64_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_EQ_U64.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_EQ_U64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011101010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_eq_u64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_EQ_U64.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LE_U64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011101011 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_le_u64_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_LE_U64.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_LE_U64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011101011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_le_u64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_LE_U64.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_GT_U64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011101100 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_gt_u64_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_GT_U64.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_GT_U64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011101100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_gt_u64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_GT_U64.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_NE_U64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011101101 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_ne_u64_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_NE_U64.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_NE_U64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011101101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_ne_u64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_NE_U64.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_GE_U64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011101110 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_ge_u64_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_GE_U64.sem" "in"="src0 vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_GE_U64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011101110 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_ge_u64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_GE_U64.sem" "in"="lit vsrc1" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_T_U64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011101111 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmp_t_u64_e32 vcc, {src0}, {vsrc1}" "asmonly" "sem"="V_CMP_T_U64.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMP_T_U64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011101111 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmp_t_u64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" "sem"="V_CMP_T_U64.sem" "in"="" "out"="vcc" "lanes"="1" {
  ret void
}
define void @V_CMPX_F_I64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011110000 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_f_i64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_F_I64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011110000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_f_i64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LT_I64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011110001 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_lt_i64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LT_I64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011110001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_lt_i64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_EQ_I64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011110010 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_eq_i64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_EQ_I64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011110010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_eq_i64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LE_I64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011110011 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_le_i64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LE_I64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011110011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_le_i64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GT_I64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011110100 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_gt_i64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GT_I64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011110100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_gt_i64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NE_I64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011110101 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_ne_i64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NE_I64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011110101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_ne_i64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GE_I64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011110110 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_ge_i64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GE_I64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011110110 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_ge_i64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_T_I64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011110111 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_t_i64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_T_I64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011110111 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_t_i64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_F_U64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011111000 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_f_u64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_F_U64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011111000 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_f_u64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LT_U64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011111001 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_lt_u64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LT_U64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011111001 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_lt_u64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_EQ_U64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011111010 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_eq_u64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_EQ_U64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011111010 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_eq_u64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LE_U64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011111011 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_le_u64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_LE_U64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011111011 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_le_u64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GT_U64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011111100 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_gt_u64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GT_U64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011111100 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_gt_u64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NE_U64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011111101 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_ne_u64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_NE_U64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011111101 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_ne_u64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GE_U64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011111110 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_ge_u64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_GE_U64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011111110 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_ge_u64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_T_U64.VOPC(i32 "enum"="e19" %src0, i32 "enum"="e1" %vsrc1) "enc"="011111011111111 vsrc1_9:8=vsrc1 src0_0:9=src0" "asm"="v_cmpx_t_u64_e32 vcc, {src0}, {vsrc1}" "asmonly" {
  ret void
}
define void @V_CMPX_T_U64.VOPC.lit.lit(i64 "imm" %lit, i32 "enum"="e1" %vsrc1) "enc"="{ if(lit>64) literal_32:32=lit 011111011111111 vsrc1_9:8=vsrc1 011111111 }" "asm"="v_cmpx_t_u64_e32 vcc, {lit:h32}, {vsrc1}" "asmonly" {
  ret void
}
define { i32 } @V_MOV_B32.sem(i32 %S0_u32) {
  %t1 = insertvalue { i32 } undef, i32 %S0_u32, 0 
  ret { i32 } %t1
}

define { i32 } @V_NOT_B32.sem(i32 %S0_u32) {
  %t1 = xor i32 %S0_u32, -1 
  %t2 = insertvalue { i32 } undef, i32 %t1, 0 
  ret { i32 } %t2
}

define { i32 } @V_FFBH_U32.sem(i32 %S0_u32) {
  %v.D0 = alloca i32
  %v.i = alloca i32
  %t1 = sub i32 0, 1 
  store i32 %t1, ptr %v.D0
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
  store i32 %t15, ptr %v.D0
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
  %t19 = load i32, ptr %v.D0 
  %t20 = insertvalue { i32 } undef, i32 %t19, 0 
  ret { i32 } %t20
}

define { i32 } @V_FFBL_B32.sem(i32 %S0_u32) {
  %v.D0 = alloca i32
  %v.i = alloca i32
  %t1 = sub i32 0, 1 
  store i32 %t1, ptr %v.D0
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
  store i32 %t14, ptr %v.D0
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
  %t18 = load i32, ptr %v.D0 
  %t19 = insertvalue { i32 } undef, i32 %t18, 0 
  ret { i32 } %t19
}

define { i32 } @V_FFBH_I32.sem(i32 %S0_i32) {
  %v.D0 = alloca i32
  %v.i = alloca i32
  %t1 = sub i32 0, 1 
  store i32 %t1, ptr %v.D0
  store i32 1, ptr %v.i
  br label %for2
for2:
  %t5 = load i32, ptr %v.i 
  %t6 = icmp sle i32 %t5, 31 
  br i1 %t6, label %body3, label %done4
body3:
  %t8 = load i32, ptr %v.i 
  %t9 = sub i32 31, %t8 
  %t10 = lshr i32 %S0_i32, %t9 
  %t11 = trunc i32 %t10 to i1 
  %t12 = lshr i32 %S0_i32, 31 
  %t13 = trunc i32 %t12 to i1 
  %t14 = icmp ne i1 %t11, %t13 
  br i1 %t14, label %then15, label %else16
then15:
  %t17 = load i32, ptr %v.i 
  store i32 %t17, ptr %v.D0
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
  %t21 = load i32, ptr %v.D0 
  %t22 = insertvalue { i32 } undef, i32 %t21, 0 
  ret { i32 } %t22
}

define { i64 } @V_MOV_B64.sem(i64 %S0_u64) {
  %t1 = insertvalue { i64 } undef, i64 %S0_u64, 0 
  ret { i64 } %t1
}

define { i32 } @V_PRNG_B32.sem(i32 %S0_u32) {
  %t1 = and i32 1, 31 
  %t2 = shl i32 %S0_u32, %t1 
  %t3 = lshr i32 %S0_u32, 31 
  %t4 = trunc i32 %t3 to i1 
  %t5 = select i1 %t4, i32 197, i32 0 
  %t6 = xor i32 %t2, %t5 
  %t7 = insertvalue { i32 } undef, i32 %t6, 0 
  ret { i32 } %t7
}

define { i32 } @V_MUL_I32_I24.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = trunc i32 %S0_i32 to i24 
  %t2 = sext i24 %t1 to i32 
  %t3 = trunc i32 %S1_i32 to i24 
  %t4 = sext i24 %t3 to i32 
  %t5 = mul i32 %t2, %t4 
  %t6 = insertvalue { i32 } undef, i32 %t5, 0 
  ret { i32 } %t6
}

define { i32 } @V_MUL_HI_I32_I24.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = trunc i32 %S0_i32 to i24 
  %t2 = sext i24 %t1 to i64 
  %t3 = trunc i32 %S1_i32 to i24 
  %t4 = sext i24 %t3 to i64 
  %t5 = mul i64 %t2, %t4 
  %t6 = zext i32 32 to i64 
  %t7 = and i64 %t6, 63 
  %t8 = ashr i64 %t5, %t7 
  %t9 = trunc i64 %t8 to i32 
  %t10 = insertvalue { i32 } undef, i32 %t9, 0 
  ret { i32 } %t10
}

define { i32 } @V_MUL_U32_U24.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = trunc i32 %S0_u32 to i24 
  %t2 = zext i24 %t1 to i32 
  %t3 = trunc i32 %S1_u32 to i24 
  %t4 = zext i24 %t3 to i32 
  %t5 = mul i32 %t2, %t4 
  %t6 = insertvalue { i32 } undef, i32 %t5, 0 
  ret { i32 } %t6
}

define { i32 } @V_MUL_HI_U32_U24.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = trunc i32 %S0_u32 to i24 
  %t2 = zext i24 %t1 to i64 
  %t3 = trunc i32 %S1_u32 to i24 
  %t4 = zext i24 %t3 to i64 
  %t5 = mul i64 %t2, %t4 
  %t6 = zext i32 32 to i64 
  %t7 = and i64 %t6, 63 
  %t8 = lshr i64 %t5, %t7 
  %t9 = trunc i64 %t8 to i32 
  %t10 = insertvalue { i32 } undef, i32 %t9, 0 
  ret { i32 } %t10
}

define { i32 } @V_MIN_I32.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = icmp slt i32 %S0_i32, %S1_i32 
  %t2 = select i1 %t1, i32 %S0_i32, i32 %S1_i32 
  %t3 = insertvalue { i32 } undef, i32 %t2, 0 
  ret { i32 } %t3
}

define { i32 } @V_MAX_I32.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = icmp sge i32 %S0_i32, %S1_i32 
  %t2 = select i1 %t1, i32 %S0_i32, i32 %S1_i32 
  %t3 = insertvalue { i32 } undef, i32 %t2, 0 
  ret { i32 } %t3
}

define { i32 } @V_MIN_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = icmp ult i32 %S0_u32, %S1_u32 
  %t2 = select i1 %t1, i32 %S0_u32, i32 %S1_u32 
  %t3 = insertvalue { i32 } undef, i32 %t2, 0 
  ret { i32 } %t3
}

define { i32 } @V_MAX_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = icmp uge i32 %S0_u32, %S1_u32 
  %t2 = select i1 %t1, i32 %S0_u32, i32 %S1_u32 
  %t3 = insertvalue { i32 } undef, i32 %t2, 0 
  ret { i32 } %t3
}

define { i32 } @V_LSHRREV_B32.sem(i32 %S1_u32, i32 %S0_u32) {
  %t1 = trunc i32 %S0_u32 to i5 
  %t2 = zext i5 %t1 to i32 
  %t3 = and i32 %t2, 31 
  %t4 = lshr i32 %S1_u32, %t3 
  %t5 = insertvalue { i32 } undef, i32 %t4, 0 
  ret { i32 } %t5
}

define { i32 } @V_ASHRREV_I32.sem(i32 %S1_i32, i32 %S0_u32) {
  %t1 = trunc i32 %S0_u32 to i5 
  %t2 = zext i5 %t1 to i32 
  %t3 = and i32 %t2, 31 
  %t4 = ashr i32 %S1_i32, %t3 
  %t5 = insertvalue { i32 } undef, i32 %t4, 0 
  ret { i32 } %t5
}

define { i32 } @V_LSHLREV_B32.sem(i32 %S1_u32, i32 %S0_u32) {
  %t1 = trunc i32 %S0_u32 to i5 
  %t2 = zext i5 %t1 to i32 
  %t3 = and i32 %t2, 31 
  %t4 = shl i32 %S1_u32, %t3 
  %t5 = insertvalue { i32 } undef, i32 %t4, 0 
  ret { i32 } %t5
}

define { i32 } @V_AND_B32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = and i32 %S0_u32, %S1_u32 
  %t2 = insertvalue { i32 } undef, i32 %t1, 0 
  ret { i32 } %t2
}

define { i32 } @V_OR_B32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = or i32 %S0_u32, %S1_u32 
  %t2 = insertvalue { i32 } undef, i32 %t1, 0 
  ret { i32 } %t2
}

define { i32 } @V_XOR_B32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = xor i32 %S0_u32, %S1_u32 
  %t2 = insertvalue { i32 } undef, i32 %t1, 0 
  ret { i32 } %t2
}

define { i32, i1 } @V_ADD_CO_U32.sem(i32 %S0_u32, i32 %S1_u32) {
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

define { i32, i1 } @V_SUB_CO_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = sub i32 %S0_u32, %S1_u32 
  %t2 = icmp ugt i32 %S1_u32, %S0_u32 
  %t3 = select i1 %t2, i1 1, i1 0 
  %t4 = insertvalue { i32, i1 } undef, i32 %t1, 0 
  %t5 = insertvalue { i32, i1 } %t4, i1 %t3, 1 
  ret { i32, i1 } %t5
}

define { i32, i1 } @V_SUBREV_CO_U32.sem(i32 %S1_u32, i32 %S0_u32) {
  %t1 = sub i32 %S1_u32, %S0_u32 
  %t2 = icmp ugt i32 %S0_u32, %S1_u32 
  %t3 = select i1 %t2, i1 1, i1 0 
  %t4 = insertvalue { i32, i1 } undef, i32 %t1, 0 
  %t5 = insertvalue { i32, i1 } %t4, i1 %t3, 1 
  ret { i32, i1 } %t5
}

define { i16 } @V_ADD_U16.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = trunc i32 %S0_u32 to i16 
  %t2 = trunc i32 %S1_u32 to i16 
  %t3 = add i16 %t1, %t2 
  %t4 = insertvalue { i16 } undef, i16 %t3, 0 
  ret { i16 } %t4
}

define { i16 } @V_SUB_U16.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = trunc i32 %S0_u32 to i16 
  %t2 = trunc i32 %S1_u32 to i16 
  %t3 = sub i16 %t1, %t2 
  %t4 = insertvalue { i16 } undef, i16 %t3, 0 
  ret { i16 } %t4
}

define { i16 } @V_SUBREV_U16.sem(i32 %S1_u32, i32 %S0_u32) {
  %t1 = trunc i32 %S1_u32 to i16 
  %t2 = trunc i32 %S0_u32 to i16 
  %t3 = sub i16 %t1, %t2 
  %t4 = insertvalue { i16 } undef, i16 %t3, 0 
  ret { i16 } %t4
}

define { i16 } @V_MUL_LO_U16.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = trunc i32 %S0_u32 to i16 
  %t2 = trunc i32 %S1_u32 to i16 
  %t3 = mul i16 %t1, %t2 
  %t4 = insertvalue { i16 } undef, i16 %t3, 0 
  ret { i16 } %t4
}

define { i16 } @V_LSHLREV_B16.sem(i32 %S1_u32, i32 %S0_u32) {
  %t1 = trunc i32 %S1_u32 to i16 
  %t2 = trunc i32 %S0_u32 to i4 
  %t3 = zext i4 %t2 to i32 
  %t4 = trunc i32 %t3 to i16 
  %t5 = and i16 %t4, 15 
  %t6 = shl i16 %t1, %t5 
  %t7 = insertvalue { i16 } undef, i16 %t6, 0 
  ret { i16 } %t7
}

define { i16 } @V_LSHRREV_B16.sem(i32 %S1_u32, i32 %S0_u32) {
  %t1 = trunc i32 %S1_u32 to i16 
  %t2 = trunc i32 %S0_u32 to i4 
  %t3 = zext i4 %t2 to i32 
  %t4 = trunc i32 %t3 to i16 
  %t5 = and i16 %t4, 15 
  %t6 = lshr i16 %t1, %t5 
  %t7 = insertvalue { i16 } undef, i16 %t6, 0 
  ret { i16 } %t7
}

define { i16 } @V_ASHRREV_I16.sem(i32 %S1_i32, i32 %S0_u32) {
  %t1 = trunc i32 %S1_i32 to i16 
  %t2 = trunc i32 %S0_u32 to i4 
  %t3 = zext i4 %t2 to i32 
  %t4 = trunc i32 %t3 to i16 
  %t5 = and i16 %t4, 15 
  %t6 = ashr i16 %t1, %t5 
  %t7 = insertvalue { i16 } undef, i16 %t6, 0 
  ret { i16 } %t7
}

define { i16 } @V_MAX_U16.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = trunc i32 %S0_u32 to i16 
  %t2 = trunc i32 %S1_u32 to i16 
  %t3 = icmp uge i16 %t1, %t2 
  %t4 = trunc i32 %S0_u32 to i16 
  %t5 = trunc i32 %S1_u32 to i16 
  %t6 = select i1 %t3, i16 %t4, i16 %t5 
  %t7 = insertvalue { i16 } undef, i16 %t6, 0 
  ret { i16 } %t7
}

define { i16 } @V_MAX_I16.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = trunc i32 %S0_i32 to i16 
  %t2 = trunc i32 %S1_i32 to i16 
  %t3 = icmp sge i16 %t1, %t2 
  %t4 = trunc i32 %S0_i32 to i16 
  %t5 = trunc i32 %S1_i32 to i16 
  %t6 = select i1 %t3, i16 %t4, i16 %t5 
  %t7 = insertvalue { i16 } undef, i16 %t6, 0 
  ret { i16 } %t7
}

define { i16 } @V_MIN_U16.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = trunc i32 %S0_u32 to i16 
  %t2 = trunc i32 %S1_u32 to i16 
  %t3 = icmp ult i16 %t1, %t2 
  %t4 = trunc i32 %S0_u32 to i16 
  %t5 = trunc i32 %S1_u32 to i16 
  %t6 = select i1 %t3, i16 %t4, i16 %t5 
  %t7 = insertvalue { i16 } undef, i16 %t6, 0 
  ret { i16 } %t7
}

define { i16 } @V_MIN_I16.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = trunc i32 %S0_i32 to i16 
  %t2 = trunc i32 %S1_i32 to i16 
  %t3 = icmp slt i16 %t1, %t2 
  %t4 = trunc i32 %S0_i32 to i16 
  %t5 = trunc i32 %S1_i32 to i16 
  %t6 = select i1 %t3, i16 %t4, i16 %t5 
  %t7 = insertvalue { i16 } undef, i16 %t6, 0 
  ret { i16 } %t7
}

define { i32 } @V_ADD_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = add i32 %S0_u32, %S1_u32 
  %t2 = insertvalue { i32 } undef, i32 %t1, 0 
  ret { i32 } %t2
}

define { i32 } @V_SUB_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = sub i32 %S0_u32, %S1_u32 
  %t2 = insertvalue { i32 } undef, i32 %t1, 0 
  ret { i32 } %t2
}

define { i32 } @V_SUBREV_U32.sem(i32 %S1_u32, i32 %S0_u32) {
  %t1 = sub i32 %S1_u32, %S0_u32 
  %t2 = insertvalue { i32 } undef, i32 %t1, 0 
  ret { i32 } %t2
}

define { i32 } @V_XNOR_B32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = xor i32 %S0_u32, %S1_u32 
  %t2 = xor i32 %t1, -1 
  %t3 = insertvalue { i32 } undef, i32 %t2, 0 
  ret { i32 } %t3
}

define { i1 } @V_CMP_F_F16.sem() {
  %t1 = insertvalue { i1 } undef, i1 0, 0 
  ret { i1 } %t1
}

define { i1 } @V_CMP_TRU_F16.sem() {
  %t1 = insertvalue { i1 } undef, i1 1, 0 
  ret { i1 } %t1
}

define { i1 } @V_CMP_F_F32.sem() {
  %t1 = insertvalue { i1 } undef, i1 0, 0 
  ret { i1 } %t1
}

define { i1 } @V_CMP_TRU_F32.sem() {
  %t1 = insertvalue { i1 } undef, i1 1, 0 
  ret { i1 } %t1
}

define { i1 } @V_CMP_F_F64.sem() {
  %t1 = insertvalue { i1 } undef, i1 0, 0 
  ret { i1 } %t1
}

define { i1 } @V_CMP_TRU_F64.sem() {
  %t1 = insertvalue { i1 } undef, i1 1, 0 
  ret { i1 } %t1
}

define { i1 } @V_CMP_F_I16.sem() {
  %t1 = insertvalue { i1 } undef, i1 0, 0 
  ret { i1 } %t1
}

define { i1 } @V_CMP_LT_I16.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = trunc i32 %S0_i32 to i16 
  %t2 = trunc i32 %S1_i32 to i16 
  %t3 = icmp slt i16 %t1, %t2 
  %t4 = insertvalue { i1 } undef, i1 %t3, 0 
  ret { i1 } %t4
}

define { i1 } @V_CMP_EQ_I16.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = trunc i32 %S0_i32 to i16 
  %t2 = trunc i32 %S1_i32 to i16 
  %t3 = icmp eq i16 %t1, %t2 
  %t4 = insertvalue { i1 } undef, i1 %t3, 0 
  ret { i1 } %t4
}

define { i1 } @V_CMP_LE_I16.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = trunc i32 %S0_i32 to i16 
  %t2 = trunc i32 %S1_i32 to i16 
  %t3 = icmp sle i16 %t1, %t2 
  %t4 = insertvalue { i1 } undef, i1 %t3, 0 
  ret { i1 } %t4
}

define { i1 } @V_CMP_GT_I16.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = trunc i32 %S0_i32 to i16 
  %t2 = trunc i32 %S1_i32 to i16 
  %t3 = icmp sgt i16 %t1, %t2 
  %t4 = insertvalue { i1 } undef, i1 %t3, 0 
  ret { i1 } %t4
}

define { i1 } @V_CMP_NE_I16.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = trunc i32 %S0_i32 to i16 
  %t2 = trunc i32 %S1_i32 to i16 
  %t3 = icmp ne i16 %t1, %t2 
  %t4 = insertvalue { i1 } undef, i1 %t3, 0 
  ret { i1 } %t4
}

define { i1 } @V_CMP_GE_I16.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = trunc i32 %S0_i32 to i16 
  %t2 = trunc i32 %S1_i32 to i16 
  %t3 = icmp sge i16 %t1, %t2 
  %t4 = insertvalue { i1 } undef, i1 %t3, 0 
  ret { i1 } %t4
}

define { i1 } @V_CMP_T_I16.sem() {
  %t1 = insertvalue { i1 } undef, i1 1, 0 
  ret { i1 } %t1
}

define { i1 } @V_CMP_F_U16.sem() {
  %t1 = insertvalue { i1 } undef, i1 0, 0 
  ret { i1 } %t1
}

define { i1 } @V_CMP_LT_U16.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = trunc i32 %S0_u32 to i16 
  %t2 = trunc i32 %S1_u32 to i16 
  %t3 = icmp ult i16 %t1, %t2 
  %t4 = insertvalue { i1 } undef, i1 %t3, 0 
  ret { i1 } %t4
}

define { i1 } @V_CMP_EQ_U16.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = trunc i32 %S0_u32 to i16 
  %t2 = trunc i32 %S1_u32 to i16 
  %t3 = icmp eq i16 %t1, %t2 
  %t4 = insertvalue { i1 } undef, i1 %t3, 0 
  ret { i1 } %t4
}

define { i1 } @V_CMP_LE_U16.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = trunc i32 %S0_u32 to i16 
  %t2 = trunc i32 %S1_u32 to i16 
  %t3 = icmp ule i16 %t1, %t2 
  %t4 = insertvalue { i1 } undef, i1 %t3, 0 
  ret { i1 } %t4
}

define { i1 } @V_CMP_GT_U16.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = trunc i32 %S0_u32 to i16 
  %t2 = trunc i32 %S1_u32 to i16 
  %t3 = icmp ugt i16 %t1, %t2 
  %t4 = insertvalue { i1 } undef, i1 %t3, 0 
  ret { i1 } %t4
}

define { i1 } @V_CMP_NE_U16.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = trunc i32 %S0_u32 to i16 
  %t2 = trunc i32 %S1_u32 to i16 
  %t3 = icmp ne i16 %t1, %t2 
  %t4 = insertvalue { i1 } undef, i1 %t3, 0 
  ret { i1 } %t4
}

define { i1 } @V_CMP_GE_U16.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = trunc i32 %S0_u32 to i16 
  %t2 = trunc i32 %S1_u32 to i16 
  %t3 = icmp uge i16 %t1, %t2 
  %t4 = insertvalue { i1 } undef, i1 %t3, 0 
  ret { i1 } %t4
}

define { i1 } @V_CMP_T_U16.sem() {
  %t1 = insertvalue { i1 } undef, i1 1, 0 
  ret { i1 } %t1
}

define { i1 } @V_CMP_F_I32.sem() {
  %t1 = insertvalue { i1 } undef, i1 0, 0 
  ret { i1 } %t1
}

define { i1 } @V_CMP_LT_I32.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = icmp slt i32 %S0_i32, %S1_i32 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @V_CMP_EQ_I32.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = icmp eq i32 %S0_i32, %S1_i32 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @V_CMP_LE_I32.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = icmp sle i32 %S0_i32, %S1_i32 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @V_CMP_GT_I32.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = icmp sgt i32 %S0_i32, %S1_i32 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @V_CMP_NE_I32.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = icmp ne i32 %S0_i32, %S1_i32 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @V_CMP_GE_I32.sem(i32 %S0_i32, i32 %S1_i32) {
  %t1 = icmp sge i32 %S0_i32, %S1_i32 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @V_CMP_T_I32.sem() {
  %t1 = insertvalue { i1 } undef, i1 1, 0 
  ret { i1 } %t1
}

define { i1 } @V_CMP_F_U32.sem() {
  %t1 = insertvalue { i1 } undef, i1 0, 0 
  ret { i1 } %t1
}

define { i1 } @V_CMP_LT_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = icmp ult i32 %S0_u32, %S1_u32 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @V_CMP_EQ_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = icmp eq i32 %S0_u32, %S1_u32 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @V_CMP_LE_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = icmp ule i32 %S0_u32, %S1_u32 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @V_CMP_GT_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = icmp ugt i32 %S0_u32, %S1_u32 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @V_CMP_NE_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = icmp ne i32 %S0_u32, %S1_u32 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @V_CMP_GE_U32.sem(i32 %S0_u32, i32 %S1_u32) {
  %t1 = icmp uge i32 %S0_u32, %S1_u32 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @V_CMP_T_U32.sem() {
  %t1 = insertvalue { i1 } undef, i1 1, 0 
  ret { i1 } %t1
}

define { i1 } @V_CMP_F_I64.sem() {
  %t1 = insertvalue { i1 } undef, i1 0, 0 
  ret { i1 } %t1
}

define { i1 } @V_CMP_LT_I64.sem(i64 %S0_i64, i64 %S1_i64) {
  %t1 = icmp slt i64 %S0_i64, %S1_i64 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @V_CMP_EQ_I64.sem(i64 %S0_i64, i64 %S1_i64) {
  %t1 = icmp eq i64 %S0_i64, %S1_i64 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @V_CMP_LE_I64.sem(i64 %S0_i64, i64 %S1_i64) {
  %t1 = icmp sle i64 %S0_i64, %S1_i64 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @V_CMP_GT_I64.sem(i64 %S0_i64, i64 %S1_i64) {
  %t1 = icmp sgt i64 %S0_i64, %S1_i64 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @V_CMP_NE_I64.sem(i64 %S0_i64, i64 %S1_i64) {
  %t1 = icmp ne i64 %S0_i64, %S1_i64 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @V_CMP_GE_I64.sem(i64 %S0_i64, i64 %S1_i64) {
  %t1 = icmp sge i64 %S0_i64, %S1_i64 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @V_CMP_T_I64.sem() {
  %t1 = insertvalue { i1 } undef, i1 1, 0 
  ret { i1 } %t1
}

define { i1 } @V_CMP_F_U64.sem() {
  %t1 = insertvalue { i1 } undef, i1 0, 0 
  ret { i1 } %t1
}

define { i1 } @V_CMP_LT_U64.sem(i64 %S0_u64, i64 %S1_u64) {
  %t1 = icmp ult i64 %S0_u64, %S1_u64 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @V_CMP_EQ_U64.sem(i64 %S0_u64, i64 %S1_u64) {
  %t1 = icmp eq i64 %S0_u64, %S1_u64 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @V_CMP_LE_U64.sem(i64 %S0_u64, i64 %S1_u64) {
  %t1 = icmp ule i64 %S0_u64, %S1_u64 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @V_CMP_GT_U64.sem(i64 %S0_u64, i64 %S1_u64) {
  %t1 = icmp ugt i64 %S0_u64, %S1_u64 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @V_CMP_NE_U64.sem(i64 %S0_u64, i64 %S1_u64) {
  %t1 = icmp ne i64 %S0_u64, %S1_u64 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @V_CMP_GE_U64.sem(i64 %S0_u64, i64 %S1_u64) {
  %t1 = icmp uge i64 %S0_u64, %S1_u64 
  %t2 = insertvalue { i1 } undef, i1 %t1, 0 
  ret { i1 } %t2
}

define { i1 } @V_CMP_T_U64.sem() {
  %t1 = insertvalue { i1 } undef, i1 1, 0 
  ret { i1 } %t1
}
define void @V_MFMA_F32_16X16X32_BF16.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0110101 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x32_bf16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X32_BF16.VOP3P_MFMA.zero(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0110101 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x32_bf16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X32_BF16.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_a4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0110101 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x32_bf16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X32_BF16.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0110101 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x32_bf16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_16X16X64_I8.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0110110 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_16x16x64_i8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_16X16X64_I8.VOP3P_MFMA.zero(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0110110 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_16x16x64_i8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_16X16X64_I8.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_a4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0110110 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_16x16x64_i8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_16X16X64_I8.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0110110 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_16x16x64_i8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X16_BF16.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0110111 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x16_bf16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X16_BF16.VOP3P_MFMA.zero(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0110111 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x16_bf16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X16_BF16.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_a16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0110111 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x16_bf16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X16_BF16.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0110111 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x16_bf16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_32X32X32_I8.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0111000 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_32x32x32_i8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_32X32X32_I8.VOP3P_MFMA.zero(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0111000 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_32x32x32_i8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_32X32X32_I8.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_a16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0111000 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_32x32x32_i8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_32X32X32_I8.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0111000 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_32x32x32_i8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_16X16X64_BF16.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0111001 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_16x16x64_bf16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_16X16X64_BF16.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0111001 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_16x16x64_bf16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_I32_16X16X128_I8.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0111010 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_i32_16x16x128_i8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_I32_16X16X128_I8.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0111010 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_i32_16x16x128_i8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_16X16X128_BF8_BF8.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0111011 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_16x16x128_bf8_bf8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_16X16X128_BF8_BF8.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0111011 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_16x16x128_bf8_bf8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_16X16X128_BF8_FP8.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0111100 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_16x16x128_bf8_fp8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_16X16X128_BF8_FP8.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0111100 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_16x16x128_bf8_fp8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_16X16X128_FP8_BF8.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0111101 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_16x16x128_fp8_bf8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_16X16X128_FP8_BF8.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 0111101 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_16x16x128_fp8_bf8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X1_2B_F32.VOP3P_MFMA(i32 "enum"="mfma_v32" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_v32" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000000 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x1_2b_f32 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X1_2B_F32.VOP3P_MFMA.zero(i32 "enum"="mfma_v32" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000000 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x1_2b_f32 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X1_2B_F32.VOP3P_MFMA.acc(i32 "enum"="mfma_a32" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_a32" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000000 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x1_2b_f32 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X1_2B_F32.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a32" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000000 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x1_2b_f32 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X1_4B_F32.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_v16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000001 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x1_4b_f32 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X1_4B_F32.VOP3P_MFMA.zero(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000001 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x1_4b_f32 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X1_4B_F32.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_a16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000001 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x1_4b_f32 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X1_4B_F32.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000001 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x1_4b_f32 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_4X4X1_16B_F32.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_v4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000010 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_4x4x1_16b_f32 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_4X4X1_16B_F32.VOP3P_MFMA.zero(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000010 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_4x4x1_16b_f32 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_4X4X1_16B_F32.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_a4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000010 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_4x4x1_16b_f32 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_4X4X1_16B_F32.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000010 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_4x4x1_16b_f32 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_16X16X128_FP8_FP8.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000011 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_16x16x128_fp8_fp8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_16X16X128_FP8_FP8.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000011 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_16x16x128_fp8_fp8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X2_F32.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_v16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000100 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x2_f32 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X2_F32.VOP3P_MFMA.zero(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000100 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x2_f32 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X2_F32.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_a16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000100 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x2_f32 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X2_F32.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000100 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x2_f32 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X4_F32.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_v4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000101 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x4_f32 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X4_F32.VOP3P_MFMA.zero(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000101 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x4_f32 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X4_F32.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_a4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000101 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x4_f32 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X4_F32.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000101 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x4_f32 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_32X32X32_BF16.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000110 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_32x32x32_bf16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_32X32X32_BF16.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000110 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_32x32x32_bf16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_I32_32X32X64_I8.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000111 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_i32_32x32x64_i8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_I32_32X32X64_I8.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1000111 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_i32_32x32x64_i8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X4_2B_F16.VOP3P_MFMA(i32 "enum"="mfma_v32" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_v32" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001000 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x4_2b_f16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X4_2B_F16.VOP3P_MFMA.zero(i32 "enum"="mfma_v32" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001000 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x4_2b_f16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X4_2B_F16.VOP3P_MFMA.acc(i32 "enum"="mfma_a32" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_a32" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001000 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x4_2b_f16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X4_2B_F16.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a32" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001000 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x4_2b_f16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X4_4B_F16.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_v16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001001 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x4_4b_f16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X4_4B_F16.VOP3P_MFMA.zero(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001001 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x4_4b_f16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X4_4B_F16.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_a16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001001 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x4_4b_f16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X4_4B_F16.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001001 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x4_4b_f16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_4X4X4_16B_F16.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_v4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001010 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_4x4x4_16b_f16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_4X4X4_16B_F16.VOP3P_MFMA.zero(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001010 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_4x4x4_16b_f16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_4X4X4_16B_F16.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_a4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001010 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_4x4x4_16b_f16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_4X4X4_16B_F16.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001010 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_4x4x4_16b_f16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_32X32X64_BF8_BF8.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001011 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_32x32x64_bf8_bf8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_32X32X64_BF8_BF8.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001011 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_32x32x64_bf8_bf8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X8_F16.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_v16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001100 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x8_f16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X8_F16.VOP3P_MFMA.zero(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001100 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x8_f16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X8_F16.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_a16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001100 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x8_f16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X8_F16.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001100 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x8_f16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X16_F16.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_v4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001101 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x16_f16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X16_F16.VOP3P_MFMA.zero(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001101 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x16_f16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X16_F16.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_a4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001101 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x16_f16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X16_F16.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001101 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x16_f16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_32X32X64_BF8_FP8.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001110 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_32x32x64_bf8_fp8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_32X32X64_BF8_FP8.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001110 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_32x32x64_bf8_fp8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_32X32X64_FP8_BF8.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001111 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_32x32x64_fp8_bf8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_32X32X64_FP8_BF8.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1001111 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_32x32x64_fp8_bf8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_32X32X4_2B_I8.VOP3P_MFMA(i32 "enum"="mfma_v32" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_v32" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010000 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_32x32x4_2b_i8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_32X32X4_2B_I8.VOP3P_MFMA.zero(i32 "enum"="mfma_v32" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010000 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_32x32x4_2b_i8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_32X32X4_2B_I8.VOP3P_MFMA.acc(i32 "enum"="mfma_a32" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_a32" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010000 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_32x32x4_2b_i8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_32X32X4_2B_I8.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a32" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010000 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_32x32x4_2b_i8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_16X16X4_4B_I8.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_v16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010001 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_16x16x4_4b_i8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_16X16X4_4B_I8.VOP3P_MFMA.zero(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010001 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_16x16x4_4b_i8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_16X16X4_4B_I8.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_a16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010001 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_16x16x4_4b_i8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_16X16X4_4B_I8.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010001 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_16x16x4_4b_i8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_4X4X4_16B_I8.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_v4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010010 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_4x4x4_16b_i8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_4X4X4_16B_I8.VOP3P_MFMA.zero(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010010 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_4x4x4_16b_i8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_4X4X4_16B_I8.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_a4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010010 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_4x4x4_16b_i8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_4X4X4_16B_I8.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t1" %src0, i32 "enum"="mfma_t1" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010010 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_4x4x4_16b_i8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_32X32X64_FP8_FP8.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010011 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_32x32x64_fp8_fp8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_32X32X64_FP8_FP8.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010011 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_32x32x64_fp8_fp8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X32_F16.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010100 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x32_f16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X32_F16.VOP3P_MFMA.zero(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010100 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x32_f16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X32_F16.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_a4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010100 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x32_f16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X32_F16.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010100 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x32_f16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X16_F16.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010101 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x16_f16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X16_F16.VOP3P_MFMA.zero(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010101 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x16_f16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X16_F16.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_a16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010101 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x16_f16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X16_F16.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010101 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x16_f16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_32X32X16_I8.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_v16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010110 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_32x32x16_i8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_32X32X16_I8.VOP3P_MFMA.zero(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010110 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_32x32x16_i8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_32X32X16_I8.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_a16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010110 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_32x32x16_i8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_32X32X16_I8.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010110 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_32x32x16_i8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_16X16X32_I8.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_v4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010111 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_16x16x32_i8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_16X16X32_I8.VOP3P_MFMA.zero(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010111 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_16x16x32_i8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_16X16X32_I8.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_a4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010111 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_16x16x32_i8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_I32_16X16X32_I8.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1010111 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_i32_16x16x32_i8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_16X16X64_F16.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1011010 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_16x16x64_f16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_16X16X64_F16.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1011010 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_16x16x64_f16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_32X32X32_F16.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1011011 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_32x32x32_f16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_32X32X32_F16.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t4" %src0, i32 "enum"="mfma_t8" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1011011 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_32x32x32_f16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X4_2B_BF16.VOP3P_MFMA(i32 "enum"="mfma_v32" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_v32" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1011101 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x4_2b_bf16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X4_2B_BF16.VOP3P_MFMA.zero(i32 "enum"="mfma_v32" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1011101 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x4_2b_bf16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X4_2B_BF16.VOP3P_MFMA.acc(i32 "enum"="mfma_a32" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_a32" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1011101 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x4_2b_bf16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X4_2B_BF16.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a32" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1011101 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x4_2b_bf16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X4_4B_BF16.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_v16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1011110 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x4_4b_bf16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X4_4B_BF16.VOP3P_MFMA.zero(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1011110 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x4_4b_bf16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X4_4B_BF16.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_a16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1011110 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x4_4b_bf16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X4_4B_BF16.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1011110 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x4_4b_bf16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_4X4X4_16B_BF16.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_v4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1011111 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_4x4x4_16b_bf16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_4X4X4_16B_BF16.VOP3P_MFMA.zero(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1011111 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_4x4x4_16b_bf16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_4X4X4_16B_BF16.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_a4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1011111 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_4x4x4_16b_bf16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_4X4X4_16B_BF16.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1011111 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_4x4x4_16b_bf16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X8_BF16.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_v16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1100000 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x8_bf16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X8_BF16.VOP3P_MFMA.zero(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1100000 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x8_bf16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X8_BF16.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_a16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1100000 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x8_bf16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X8_BF16.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1100000 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x8_bf16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X16_BF16.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_v4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1100001 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x16_bf16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X16_BF16.VOP3P_MFMA.zero(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1100001 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x16_bf16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X16_BF16.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_a4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1100001 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x16_bf16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X16_BF16.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1100001 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x16_bf16 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_16X16X32_F16.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1100010 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_16x16x32_f16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_16X16X32_F16.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1100010 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_16x16x32_f16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_32X32X16_F16.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1100100 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_32x32x16_f16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_32X32X16_F16.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1100100 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_32x32x16_f16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_16X16X32_BF16.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1100110 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_16x16x32_bf16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_16X16X32_BF16.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1100110 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_16x16x32_bf16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_32X32X16_BF16.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1101000 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_32x32x16_bf16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_32X32X16_BF16.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1101000 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_32x32x16_bf16 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_I32_16X16X64_I8.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1101010 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_i32_16x16x64_i8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_I32_16X16X64_I8.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1101010 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_i32_16x16x64_i8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_I32_32X32X32_I8.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1101100 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_i32_32x32x32_i8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_I32_32X32X32_I8.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1101100 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_i32_32x32x32_i8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_MFMA_F64_16X16X4_F64.VOP3P_MFMA(i32 "enum"="mfma_v8" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_v8" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_neg" %neg) "enc"="neg_61:3=neg a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1101110 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f64_16x16x4_f64 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{neg}" "asmonly" {
  ret void
}
define void @V_MFMA_F64_16X16X4_F64.VOP3P_MFMA.zero(i32 "enum"="mfma_v8" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_neg" %neg) "enc"="neg_61:3=neg a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1101110 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f64_16x16x4_f64 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{neg}" "asmonly" {
  ret void
}
define void @V_MFMA_F64_16X16X4_F64.VOP3P_MFMA.acc(i32 "enum"="mfma_a8" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_a8" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_neg" %neg) "enc"="neg_61:3=neg a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1101110 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f64_16x16x4_f64 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{neg}" "asmonly" {
  ret void
}
define void @V_MFMA_F64_16X16X4_F64.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a8" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_neg" %neg) "enc"="neg_61:3=neg a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1101110 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f64_16x16x4_f64 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{neg}" "asmonly" {
  ret void
}
define void @V_MFMA_F64_4X4X4_4B_F64.VOP3P_MFMA(i32 "enum"="mfma_v2" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_v2" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_neg" %neg) "enc"="neg_61:3=neg a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1101111 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f64_4x4x4_4b_f64 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{neg}" "asmonly" {
  ret void
}
define void @V_MFMA_F64_4X4X4_4B_F64.VOP3P_MFMA.zero(i32 "enum"="mfma_v2" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_neg" %neg) "enc"="neg_61:3=neg a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1101111 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f64_4x4x4_4b_f64 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{neg}" "asmonly" {
  ret void
}
define void @V_MFMA_F64_4X4X4_4B_F64.VOP3P_MFMA.acc(i32 "enum"="mfma_a2" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_a2" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_neg" %neg) "enc"="neg_61:3=neg a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1101111 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f64_4x4x4_4b_f64 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{neg}" "asmonly" {
  ret void
}
define void @V_MFMA_F64_4X4X4_4B_F64.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a2" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_neg" %neg) "enc"="neg_61:3=neg a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1101111 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f64_4x4x4_4b_f64 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{neg}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X32_BF8_BF8.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_v4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110000 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x32_bf8_bf8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X32_BF8_BF8.VOP3P_MFMA.zero(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110000 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x32_bf8_bf8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X32_BF8_BF8.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_a4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110000 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x32_bf8_bf8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X32_BF8_BF8.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110000 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x32_bf8_bf8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X32_BF8_FP8.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_v4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110001 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x32_bf8_fp8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X32_BF8_FP8.VOP3P_MFMA.zero(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110001 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x32_bf8_fp8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X32_BF8_FP8.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_a4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110001 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x32_bf8_fp8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X32_BF8_FP8.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110001 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x32_bf8_fp8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X32_FP8_BF8.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_v4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110010 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x32_fp8_bf8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X32_FP8_BF8.VOP3P_MFMA.zero(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110010 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x32_fp8_bf8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X32_FP8_BF8.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_a4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110010 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x32_fp8_bf8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X32_FP8_BF8.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110010 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x32_fp8_bf8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X32_FP8_FP8.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_v4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110011 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x32_fp8_fp8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X32_FP8_FP8.VOP3P_MFMA.zero(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110011 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x32_fp8_fp8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X32_FP8_FP8.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_a4" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110011 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x32_fp8_fp8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_16X16X32_FP8_FP8.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110011 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_16x16x32_fp8_fp8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X16_BF8_BF8.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_v16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110100 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x16_bf8_bf8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X16_BF8_BF8.VOP3P_MFMA.zero(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110100 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x16_bf8_bf8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X16_BF8_BF8.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_a16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110100 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x16_bf8_bf8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X16_BF8_BF8.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110100 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x16_bf8_bf8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X16_BF8_FP8.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_v16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110101 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x16_bf8_fp8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X16_BF8_FP8.VOP3P_MFMA.zero(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110101 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x16_bf8_fp8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X16_BF8_FP8.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_a16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110101 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x16_bf8_fp8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X16_BF8_FP8.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110101 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x16_bf8_fp8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X16_FP8_BF8.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_v16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110110 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x16_fp8_bf8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X16_FP8_BF8.VOP3P_MFMA.zero(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110110 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x16_fp8_bf8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X16_FP8_BF8.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_a16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110110 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x16_fp8_bf8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X16_FP8_BF8.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110110 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x16_fp8_bf8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X16_FP8_FP8.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_v16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110111 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x16_fp8_fp8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X16_FP8_FP8.VOP3P_MFMA.zero(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110111 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x16_fp8_fp8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X16_FP8_FP8.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_a16" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110111 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x16_fp8_fp8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_MFMA_F32_32X32X16_FP8_FP8.VOP3P_MFMA.acc.zero(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t2" %src1, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid, i32 "enum"="mfma_blgp" %blgp) "enc"="blgp_61:3=blgp a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 010000000 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1110111 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_mfma_f32_32x32x16_fp8_fp8 {vdst}, {src0}, {src1}, 0{cbsz}{abid}{blgp}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_16X16X64_BF8_BF8.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1111000 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_16x16x64_bf8_bf8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_16X16X64_BF8_BF8.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1111000 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_16x16x64_bf8_bf8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_16X16X64_BF8_FP8.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1111001 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_16x16x64_bf8_fp8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_16X16X64_BF8_FP8.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1111001 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_16x16x64_bf8_fp8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_16X16X64_FP8_BF8.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1111010 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_16x16x64_fp8_bf8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_16X16X64_FP8_BF8.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1111010 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_16x16x64_fp8_bf8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_16X16X64_FP8_FP8.VOP3P_MFMA(i32 "enum"="mfma_v4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1111011 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_16x16x64_fp8_fp8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_16X16X64_FP8_FP8.VOP3P_MFMA.acc(i32 "enum"="mfma_a4" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1111011 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_16x16x64_fp8_fp8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_32X32X32_BF8_BF8.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1111100 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_32x32x32_bf8_bf8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_32X32X32_BF8_BF8.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1111100 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_32x32x32_bf8_bf8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_32X32X32_BF8_FP8.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1111101 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_32x32x32_bf8_fp8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_32X32X32_BF8_FP8.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1111101 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_32x32x32_bf8_fp8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_32X32X32_FP8_BF8.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1111110 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_32x32x32_fp8_bf8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_32X32X32_FP8_BF8.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1111110 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_32x32x32_fp8_bf8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_32X32X32_FP8_FP8.VOP3P_MFMA(i32 "enum"="mfma_v16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1111111 0 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_32x32x32_fp8_fp8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
define void @V_SMFMAC_F32_32X32X32_FP8_FP8.VOP3P_MFMA.acc(i32 "enum"="mfma_a16" %vdst, i32 "enum"="mfma_t2" %src0, i32 "enum"="mfma_t4" %src1, i32 "enum"="mfma_v1" %src2, i32 "enum"="mfma_cbsz" %cbsz, i32 "enum"="mfma_abid" %abid) "enc"="000 a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1 1 src2_50:8=src2 1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 1111111 1 abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst" "asm"="v_smfmac_f32_32x32x32_fp8_fp8 {vdst}, {src0}, {src1}, {src2}{cbsz}{abid}" "asmonly" {
  ret void
}
