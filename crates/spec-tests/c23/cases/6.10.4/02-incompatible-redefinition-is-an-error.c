// clause: 6.10.4
// expect: error
// gcc: yes
// 6.10.4: a macro is redefined only with an identical definition.
#define M 1
#define M 2
int main(void) { return M; }
