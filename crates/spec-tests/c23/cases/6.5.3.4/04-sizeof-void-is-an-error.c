// clause: 6.5.3.4
// expect: error
// gcc: yes
// 6.5.3.4: nor to void.
int main(void) {
  return sizeof(void);
}
