// clause: 6.7.2.2
// expect: run
// gcc: yes
// 6.7.2.2 (C23): an enumeration can name its underlying type, which also
// forward-declares it.
enum Small : unsigned char;
enum Small : unsigned char { S0 = 1, S1 = 255 };
enum Wide : long long { W = 0x1'0000'0000 };
enum Plain { P };
int main(void) {
  if (sizeof(enum Small) != 1 || sizeof(enum Wide) != 8) return __LINE__;
  if (S1 != 255 || W != 4294967296LL) return __LINE__;
  enum Small s = S1; s++;
  if (s != 0) return __LINE__;                       // wraps in unsigned char
  if (sizeof(W) != 8 || sizeof(S0) != 1) return __LINE__;
  (void)P;
  return 0;
}
