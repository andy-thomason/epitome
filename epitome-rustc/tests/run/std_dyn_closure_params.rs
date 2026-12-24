//! A closure given to `Box::new` where a `Box<dyn Fn(..)>` is wanted takes its parameter
//! types from the `dyn Fn`: `|info| info.payload()` has no written type for `info`, and a
//! method call on it needs one at once. (A `dyn` is unsized, so it is no hint for most
//! arguments, `Box::new(x)` as `Box<[T]>` among them; for a closure it is the signature.)

use std::collections::HashMap;

fn apply(f: Box<dyn Fn(&str) -> usize>, s: &str) -> usize {
    f(s)
}

fn main() {
    println!("{}", apply(Box::new(|s| s.trim().len()), "  hello  "));

    let mut table: HashMap<&str, Box<dyn Fn(&[i64]) -> i64>> = HashMap::new();
    table.insert("sum", Box::new(|v| v.iter().sum()));
    table.insert("max", Box::new(|v| *v.iter().max().unwrap()));
    table.insert("first", Box::new(|v| v[0]));
    let data = [3i64, 9, -4];
    let mut names: Vec<_> = table.keys().copied().collect();
    names.sort();
    for n in names {
        println!("{n} {}", table[n](&data));
    }

    let steps: Vec<Box<dyn FnMut(&mut Vec<i32>)>> = vec![Box::new(|v| v.push(v.len() as i32)), Box::new(|v| v.reverse())];
    let mut v = vec![5, 6];
    for mut s in steps {
        s(&mut v);
    }
    println!("{v:?}");

    // The panic hook's parameter is `&PanicHookInfo`, said only by `set_hook`'s type.
    std::panic::set_hook(Box::new(|info| {
        let msg = match info.payload().downcast_ref::<&str>() {
            Some(s) => s.to_string(),
            None => "?".to_string(),
        };
        println!("hook: {msg}");
    }));
    let r = std::panic::catch_unwind(|| {
        if data.len() == 3 {
            panic!("boom");
        }
    });
    println!("{}", r.is_err());
}
