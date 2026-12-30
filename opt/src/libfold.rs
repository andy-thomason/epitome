//! Calls to the C library worked out when their arguments are constant
//! strings:
//!
//! - `strlen("text")` is `4`;
//! - `strcmp("a", "b")`, `strncmp("ab", "ac", 1)` and `memcmp("ab", "ac", 2)`
//!   are `-1`, `0` or `1` (the standard promises only the sign);
//!
//! each on a string that is a constant global's initialiser that cannot be
//! replaced at link time, with a known offset. `strncmp` and `memcmp` need
//! their length to be constant and to stay inside the bytes. A string that
//! runs on past the end of its array without a NUL is left to the library.
//! Each replacement is an elective change (autochop).

use epitome_ir::module::*;

use crate::combine::constload::bytes_at;
use crate::ctx::Shared;
use crate::libfuncs::Lib;

/// Compares the strings (up to the first NUL, at most `limit` bytes) as
/// `strcmp` and `strncmp` do; `None` where the bytes do not reach a NUL or
/// the limit.
fn compare_strings(a: &[u8], b: &[u8], limit: usize) -> Option<i64> {
    for k in 0..limit {
        let (x, y) = (*a.get(k)?, *b.get(k)?);
        if x != y {
            return Some(if x < y { -1 } else { 1 });
        }
        if x == 0 {
            return Some(0);
        }
    }
    Some(0)
}

/// Replaces the calls that can be worked out; returns how many.
pub fn run(sh: &Shared, f: &mut Function) -> usize {
    if !f.has_body {
        return 0;
    }
    let mut found: Vec<(BlockId, InstId, i64)> = Vec::new();
    for &b in &f.layout {
        for &i in &f.blocks[b.index()].insts {
            let Op::Call(call) = &f.insts[i.index()].op else { continue };
            let Some(callee) = sh.direct_callee(call) else { continue };
            let Some(lib) = sh.lib(callee) else { continue };
            let arg = |k: usize| call.args.get(k).map(|a| a.value);
            let konst = |v: Option<Value>| -> Option<i64> {
                let Value::Const(c) = v? else { return None };
                let k = crate::combine::eval::int_const(sh.consts(), sh.types(), c)?;
                Some(crate::combine::eval::sext(k.value, k.bits))
            };
            let result = match lib {
                Lib::Strlen => {
                    let s = bytes_at(sh, f, arg(0).unwrap_or(Value::Const(ConstId(0))));
                    s.and_then(|s| s.iter().position(|&c| c == 0)).map(|n| n as i64)
                }
                Lib::Strcmp => match (arg(0), arg(1)) {
                    (Some(a), Some(b)) => match (bytes_at(sh, f, a), bytes_at(sh, f, b)) {
                        (Some(a), Some(b)) => compare_strings(&a, &b, usize::MAX),
                        _ => None,
                    },
                    _ => None,
                },
                Lib::Strncmp | Lib::Memcmp => {
                    let (Some(a), Some(b), Some(n)) = (arg(0), arg(1), konst(arg(2))) else { continue };
                    let n = n as u64 as usize;
                    match (bytes_at(sh, f, a), bytes_at(sh, f, b)) {
                        (Some(a), Some(b)) if lib == Lib::Strncmp => compare_strings(&a, &b, n),
                        (Some(a), Some(b)) => match (a.get(..n), b.get(..n)) {
                            (Some(x), Some(y)) => Some(match x.cmp(y) {
                                std::cmp::Ordering::Less => -1,
                                std::cmp::Ordering::Equal => 0,
                                std::cmp::Ordering::Greater => 1,
                            }),
                            _ => None,
                        },
                        _ => None,
                    }
                }
                _ => None,
            };
            if let Some(v) = result {
                found.push((b, i, v));
            }
        }
    }
    let mut done = 0;
    for (b, i, v) in found {
        if !epitome_ir::chop::allow(|| format!("libfold: {} worked out", epitome_ir::printer::inst_name(f, i))) {
            continue;
        }
        if let Some(r) = f.insts[i.index()].result {
            let ty = f.locals[r.index()].ty;
            let Some(bits) = crate::combine::eval::int_bits(sh.types(), ty) else { continue };
            f.replace_uses(Value::Local(r), sh.int(bits, v));
        }
        f.blocks[b.index()].insts.retain(|&x| x != i);
        done += 1;
    }
    done
}
