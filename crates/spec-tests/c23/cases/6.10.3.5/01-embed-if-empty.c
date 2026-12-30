// clause: 6.10.3.5
// expect: run
// gcc: no: gcc 13 has no #embed
// 6.10.3.5 (C23): if_empty(tokens) replaces the whole directive where the
// resource is empty, and is ignored otherwise.
const unsigned char a[] = {
#embed "empty.bin" if_empty(10, 20)
};
const unsigned char b[] = {
#embed "data.bin" limit(1) if_empty(10, 20)
};
int main(void) { return sizeof a == 2 && a[1] == 20 && sizeof b == 1 && b[0] == 1 ? 0 : __LINE__; }
