/* <stdckdint.h> of C23 (7.20): checked integer arithmetic. Used where the system has no such header. */
#ifndef _EPITOME_STDCKDINT_H
#define _EPITOME_STDCKDINT_H

#define __STDC_VERSION_STDCKDINT_H__ 202311L

/* Each stores the result, as the type *r has, and says whether it was wrong (did not fit). */
#define ckd_add(r, a, b) __builtin_add_overflow((a), (b), (r))
#define ckd_sub(r, a, b) __builtin_sub_overflow((a), (b), (r))
#define ckd_mul(r, a, b) __builtin_mul_overflow((a), (b), (r))

#endif
