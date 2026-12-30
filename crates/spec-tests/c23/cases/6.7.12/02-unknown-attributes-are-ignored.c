// clause: 6.7.12
// expect: run
// gcc: no: gcc turns the warning that it ignores an unknown attribute into an error under -pedantic-errors
// 6.7.12: an attribute the implementation does not know is ignored (not an
// error), whether or not it has arguments or a prefix.
[[no_such_attribute]] int x = 1;
[[vendor::unknown(1, "two", three)]] int y = 2;
int main(void) {
  [[also_unknown]] int z = 3;
  return x + y + z == 6 ? 0 : __LINE__;
}
