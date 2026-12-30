// clause: 6.10.6
// expect: run
// gcc: no: gcc 13 reports #warning under -pedantic-errors
// 6.10.6 (C23): #warning produces a diagnostic and translation goes on.
#warning this is only a warning
int main(void) { return 0; }
