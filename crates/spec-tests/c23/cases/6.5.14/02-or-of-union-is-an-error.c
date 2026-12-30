// clause: 6.5.14
// expect: error
// gcc: yes
// 6.5.14: each operand has scalar type.
union U { int a; };
int main(void) {
  union U u = { 1 };
  return u || 0;
}
