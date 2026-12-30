// clause: 6.5.3.4
// expect: error
// gcc: yes
// 6.5.3.4: sizeof does not apply to an incomplete type.
struct Incomplete;
int main(void) {
  return sizeof(struct Incomplete);
}
