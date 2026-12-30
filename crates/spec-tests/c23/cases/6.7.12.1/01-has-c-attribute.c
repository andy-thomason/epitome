// clause: 6.7.12.1
// expect: run
// gcc: no: gcc 13 reports other dates for some of the attributes
// 6.7.12.1: __has_c_attribute(name) is the date (yyyymm) the attribute was
// added, or 0 where it is not supported.
#if !__has_c_attribute(deprecated) || __has_c_attribute(deprecated) != 201904L
#error deprecated
#endif
#if __has_c_attribute(fallthrough) != 201910L || __has_c_attribute(maybe_unused) != 201904L
#error fallthrough or maybe_unused
#endif
#if __has_c_attribute(nodiscard) != 202003L || __has_c_attribute(noreturn) != 202202L
#error nodiscard or noreturn
#endif
#if __has_c_attribute(no_such_attribute) != 0 || !__has_c_attribute(gnu::unused)
#error unknown or vendor
#endif
int main(void) { return 0; }
