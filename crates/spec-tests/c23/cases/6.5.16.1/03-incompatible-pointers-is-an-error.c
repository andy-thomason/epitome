// clause: 6.5.16.1
// expect: error
// gcc: yes
// 6.5.16.1: pointers to incompatible types are not assigned without a cast.
int main(void) {
  long l = 1;
  int *p = &l;
  return *p;
}
