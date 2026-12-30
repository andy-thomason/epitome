// clause: 6.10.2
// expect: error
// gcc: yes
// 6.10.2: the named file must exist.
#include "this_header_does_not_exist.h"
int main(void) { return 0; }
