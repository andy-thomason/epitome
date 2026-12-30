// clause: 6.7.3
// expect: error
// gcc: yes
// 6.7.3: nor through a pointer to const.
int main(void) {
  int x = 1;
  const int *p = &x;
  (*p)++;
  return x;
}
