// clause: 6.10.3.4
// expect: run
// gcc: no: gcc 13 has no #embed
// 6.10.3.4 (C23): prefix(tokens) comes before the data, if there is any.
const unsigned char a[] = {
#embed "data.bin" limit(2) prefix(50, 60,)
};
int main(void) { return sizeof a == 4 && a[0] == 50 && a[1] == 60 && a[2] == 1 && a[3] == 2 ? 0 : __LINE__; }
