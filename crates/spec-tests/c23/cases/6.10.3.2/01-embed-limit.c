// clause: 6.10.3.2
// expect: run
// gcc: no: gcc 13 has no #embed
// 6.10.3.2 (C23): limit(n) takes at most n bytes.
const unsigned char two[] = {
#embed "data.bin" limit(2)
};
const unsigned char all[] = {
#embed "data.bin" limit(100)
};
const unsigned char none[] = { 0
#embed "data.bin" limit(0)
};
int main(void) { return sizeof two == 2 && two[1] == 2 && sizeof all == 6 && sizeof none == 1 ? 0 : __LINE__; }
