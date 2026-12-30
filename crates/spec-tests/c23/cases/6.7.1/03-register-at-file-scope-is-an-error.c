// clause: 6.7.1
// expect: error
// gcc: yes
// 6.7.1: an object at file scope has no register storage class.
register int r;
int main(void) { return r; }
