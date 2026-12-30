// clause: 6.10.3.3
// expect: run
// gcc: no: gcc 13 has no #embed
// 6.10.3.3 (C23): suffix(tokens) follows the data, if there is any.
const unsigned char a[] = {
#embed "data.bin" limit(2) suffix(, 99)
};
const unsigned char b[] = {
#embed "empty.bin" suffix(, 99) if_empty(7)
};
int main(void) { return sizeof a == 3 && a[2] == 99 && sizeof b == 1 && b[0] == 7 ? 0 : __LINE__; }
