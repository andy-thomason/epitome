// clause: 6.8.4.2
// expect: error
// gcc: yes
// 6.8.4.2: the controlling expression has integer type.
int main(void) {
  switch (1.5) { default: return 1; }
}
