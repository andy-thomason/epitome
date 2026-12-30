// clause: 6.10.2
// expect: run
// gcc: yes
// 6.10.2: __has_include answers whether #include would find the file.
#if !__has_include("local.h")
#error local.h
#endif
#if __has_include("no_such_file.h") || __has_include(<no_such_system_file.h>)
#error missing
#endif
int main(void) { return 0; }
