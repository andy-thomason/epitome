// clause: 6.10.6
// expect: error
// gcc: yes
// 6.10.6: #error makes the implementation produce a diagnostic with the
// text.
#error this must stop the translation
int main(void) { return 0; }
