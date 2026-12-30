// clause: 6.8.5.3
// expect: error
// gcc: yes
// 6.8.5.3: the declaration in the first clause declares only auto and
// register objects.
int main(void) {
  for (static int i = 0; i < 2; i++) { }
  return 0;
}
