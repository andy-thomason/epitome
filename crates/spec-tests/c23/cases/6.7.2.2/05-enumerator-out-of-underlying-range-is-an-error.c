// clause: 6.7.2.2
// expect: error
// gcc: yes
// 6.7.2.2 (C23): with a fixed underlying type the values fit it.
enum E : unsigned char { A = 256 };
int main(void) { return A; }
