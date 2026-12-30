// clause: 6.7.3
// expect: error
// gcc: yes
// 6.7.3: restrict qualifies a pointer type only.
int main(void) {
  restrict int x = 1;
  return x;
}
