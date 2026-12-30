// clause: 6.7.2.4
// expect: error
// gcc: yes
// 6.7.2.4: the type in _Atomic(...) is not an array, function, atomic or
// qualified type.
_Atomic(int[3]) a;
int main(void) { return 0; }
