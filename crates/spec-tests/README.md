# spec-tests: one directory per language

Tests written from a language standard's own clauses, one or two programs
for each clause, run against the Epitome front end for that language.

| Directory | Language | Front end | Standard |
|---|---|---|---|
| [`c23/`](c23) | C23 | `epitome-cc` | WG14 N3088 (ISO/IEC 9899:2023 draft), clauses 5 and 6 |

Another language is another directory here, with the same layout.

## Layout of one language (`c23/`)

```
cases/<clause>/NN-name.c   the programs, filed under the clause they test
clauses.txt                every clause of the standard (number, title)
waivers.txt                clauses with no program, and why
known-failures.txt         cases the front end does not pass yet, and why
tests/spec.rs              the harness
```

A case is a small program with a header:

```c
// clause: 6.5.3.2
// expect: run          # or: error
// gcc: yes             # or: no: why gcc cannot say
```

- `expect: run`: it compiles, and when run exits with 0. The exit code of a
  failed check is its source line, so the failure says where.
- `expect: error`: a violated constraint or syntax rule; it must be
  rejected with a diagnostic (and without a crash).
- `gcc: yes`: gcc 13 `-std=c2x -pedantic-errors` does what the case says.
  That checks the *case*, not the front end (`gcc_agrees`, see below).
  `gcc: no: why` where gcc 13 lacks the feature (`#embed`, `_BitInt`,
  `nullptr_t`, ...) or deviates; those cases follow the standard's text.

Cases with files of their own (headers for `#include`, data for `#embed`)
keep them in the same directory.

## Running

```
cargo test -p epitome-spec-c23                          # the front end, as known-failures.txt says
cargo test -p epitome-spec-c23 -- --ignored gcc_agrees  # the cases against gcc
```

The tests:

- `every_clause_has_a_case_or_a_reason`: each clause in `clauses.txt` has a
  directory under `cases/` or a line in `waivers.txt`.
- `epitome_cc_as_listed`: every case is run; one that fails and is not in
  `known-failures.txt` fails the test, and so does one in the list that now
  passes. The list is the conformance gap, and it only shrinks.
- `gcc_agrees` (ignored; needs gcc): every `gcc: yes` case does what it
  says under gcc.

## Where C23 stands

362 programs for 182 clauses (227 that run, 135 that must be rejected);
345 of them are checked with gcc, 17 follow the text alone.

| Clauses | Cases | Pass | Not yet |
|---|---|---|---|
| 5 Environment | 35 | 33 | 2 |
| 6.2 Concepts | 28 | 26 | 2 |
| 6.3 Conversions | 20 | 18 | 2 |
| 6.4 Lexical elements | 37 | 35 | 2 |
| 6.5 Expressions | 71 | 71 | 0 |
| 6.6 Constant expressions | 5 | 5 | 0 |
| 6.7 Declarations | 83 | 83 | 0 |
| 6.8 Statements | 31 | 31 | 0 |
| 6.9 External definitions | 6 | 6 | 0 |
| 6.10 Preprocessing directives | 46 | 46 | 0 |
| **Total** | **362** | **354** | **8** |

The 8 left (in `known-failures.txt`) are three features not done:

- **`_BitInt`** (3 cases): an error today, `_BitInt(N)` types and `5wb` constants and the
  `BITINT_MAXWIDTH` macro.
- **Decimal floating types** (2): `_Decimal32/64/128`, `1.5df` constants.
- **Complex numbers** (3): `_Complex`, `<complex.h>`; the compiler says so with
  `__STDC_NO_COMPLEX__`.

Clause 7 (the library) and the annexes are not covered; the tests that use
library functions (`mblen`, `signal`, `atexit`, `<stdatomic.h>`, `<threads.h>`) are for what a
language clause needs.
