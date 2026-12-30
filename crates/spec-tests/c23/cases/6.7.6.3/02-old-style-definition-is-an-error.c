// clause: 6.7.6.3
// expect: error
// gcc: yes
// 6.7.6.3 (C23): the old-style (identifier list) function definition is gone.
int f(a, b)
  int a;
  int b;
{
  return a + b;
}
int main(void) { return f(1, 2); }
