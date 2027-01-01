#include <arm_sve.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

svint32_t calls(svint32_t, svbool_t);
svint32_t locals(svint32_t, int64_t);
int64_t tail(svint32_t, int64_t);
svint32_t leaf(svint32_t);

#define EACH_Z(X) X(8) X(9) X(10) X(11) X(12) X(13) X(14) X(15) X(16) X(17) X(18) X(19) X(20) X(21) X(22) X(23)
#define EACH_P(X) X(4) X(5) X(6) X(7) X(8) X(9) X(10) X(11) X(12) X(13) X(14) X(15)
#define Z_ZERO(n) "mov z" #n ".b, #0\n"
#define Z_SET(n) "mov z" #n ".b, #" #n "\n"
#define Z_STORE(n) "str z" #n ", [%0, #" #n ", mul vl]\n"
#define P_ZERO(n) "pfalse p" #n ".b\n"
#define P_SET(n) "ptrue p" #n ".b\n"
#define P_STORE(n) "str p" #n ", [%1, #" #n ", mul vl]\n"
#define CLOBBERS \
  "z0", "z1", "z2", "z3", "z4", "z5", "z6", "z7", "z8", "z9", "z10", "z11", "z12", "z13", "z14", "z15", "z16", \
      "z17", "z18", "z19", "z20", "z21", "z22", "z23", "z24", "z25", "z26", "z27", "z28", "z29", "z30", "z31", "p0", \
      "p1", "p2", "p3", "p4", "p5", "p6", "p7", "p8", "p9", "p10", "p11", "p12", "p13", "p14", "p15", "x0", "x1", \
      "x2", "x3", "x4", "x5", "x6", "x7", "x8", "x9", "x10", "x11", "x12", "x13", "x14", "x15", "x16", "x17", "x18", \
      "x30", "cc", "memory"

/* Ordinary functions: they preserve the low 64 bits of z8-z15 only. */
__attribute__((noinline)) void clobber(void) { __asm__ volatile(EACH_Z(Z_ZERO) EACH_P(P_ZERO)::: CLOBBERS); }
__attribute__((noinline)) int64_t plain(int64_t n) {
  clobber();
  return n + 1;
}

static uint8_t z[32 * 256], p[16 * 32];

static void check(const char *name, void *f) {
  memset(z, 0xee, sizeof z);
  memset(p, 0xee, sizeof p);
  __asm__ volatile(EACH_Z(Z_SET) EACH_P(P_SET) "mov z0.s, #3\n ptrue p0.s\n mov x0, #41\n blr %2\n" EACH_Z(Z_STORE)
                       EACH_P(P_STORE)::"r"(z), "r"(p), "r"(f): CLOBBERS);
  int vl = svcntb(), bad = 0;
  for (int i = 8; i < 24; i++)
    for (int j = 0; j < vl; j++) bad += z[i * vl + j] != i;
  for (int i = 4; i < 16; i++)
    for (int j = 0; j < vl / 8; j++) bad += p[i * (vl / 8) + j] != 0xff;
  printf("%s: %d bytes changed\n", name, bad);
}

int main(void) {
  check("calls", (void *)calls);
  check("locals", (void *)locals);
  check("tail", (void *)tail);
  check("leaf", (void *)leaf);
  printf("%d\n", svlastb_s32(svptrue_b32(), calls(svindex_s32(0, 1), svptrue_b32())));
  printf("%d\n", svlastb_s32(svptrue_b32(), locals(svindex_s32(0, 1), 5)));
  printf("%d\n", (int)tail(svdup_s32(1), 41));
  printf("%d\n", svlastb_s32(svptrue_b32(), leaf(svindex_s32(0, 1))));
  return 0;
}
