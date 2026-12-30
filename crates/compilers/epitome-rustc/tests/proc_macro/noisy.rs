//! Proc macros that print, panic, or return the character the host used
//! to mark its result.

extern crate proc_macro;
use proc_macro::TokenStream;

#[proc_macro]
pub fn shout(input: TokenStream) -> TokenStream {
    println!("SHOUT {input}");
    eprintln!("SHOUT-ERR");
    input
}

#[proc_macro]
pub fn boom(input: TokenStream) -> TokenStream {
    println!("BOOM {input}");
    panic!("boom")
}

#[proc_macro]
pub fn marker(_input: TokenStream) -> TokenStream {
    println!("\u{1}");
    "\"\u{1}\"".parse().unwrap()
}

use std::sync::atomic::{AtomicUsize, Ordering};

static DROPS: AtomicUsize = AtomicUsize::new(0);

struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        DROPS.fetch_add(1, Ordering::SeqCst);
    }
}

/// Panics under a `catch_unwind` of its own, with guards on the way out:
/// what it returns says that the panic was caught and the guards dropped.
#[proc_macro]
pub fn caught(_input: TokenStream) -> TokenStream {
    let before = DROPS.load(Ordering::SeqCst);
    let r = std::panic::catch_unwind(|| {
        let _a = Guard;
        let v = vec![Guard, Guard];
        if v.len() == 2 {
            panic!("inside the macro");
        }
    });
    let drops = DROPS.load(Ordering::SeqCst) - before;
    format!("\"caught={} drops={}\"", r.is_err(), drops).parse().unwrap()
}

/// A panic that is not caught: the guard is dropped on the way out.
#[proc_macro]
pub fn boom_guard(_input: TokenStream) -> TokenStream {
    let _g = Guard;
    panic!("boom with a guard")
}

#[proc_macro]
pub fn drops(_input: TokenStream) -> TokenStream {
    format!("\"{}\"", DROPS.load(Ordering::SeqCst)).parse().unwrap()
}
