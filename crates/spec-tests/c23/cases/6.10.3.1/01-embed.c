// clause: 6.10.3.1
// expect: run
// gcc: no: gcc 13 has no #embed
// 6.10.3.1 (C23): #embed "file" is a comma-separated list of the bytes of
// the file, as integer constant expressions.
const unsigned char bytes[] = {
#embed "data.bin"
};
const int ints[] = {
#embed "data.bin"
};
int main(void) {
  if (sizeof bytes != 6) return __LINE__;
  if (bytes[0] != 1 || bytes[1] != 2 || bytes[5] != 0xFF) return __LINE__;
  if (sizeof ints != 6 * sizeof(int) || ints[5] != 255) return __LINE__;
  return 0;
}
