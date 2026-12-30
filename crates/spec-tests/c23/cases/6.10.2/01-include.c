// clause: 6.10.2
// expect: run
// gcc: yes
// 6.10.2: #include "file" looks first beside the including file, then as
// <file>; the text of the file is inserted; macro-expanded forms; a header
// included twice with a guard is read once.
#include "local.h"
#include "guarded.h"
#include "guarded.h"
#include "nested.h"
#define HEADER "macro_included.h"
#include HEADER
#include <stddef.h>
int main(void) {
  if (LOCAL_VALUE != 7 || guarded_reads != 1 || NESTED_VALUE != 70 || MACRO_INCLUDED != 5) return __LINE__;
  if (sizeof(size_t) != 8) return __LINE__;
  return 0;
}
