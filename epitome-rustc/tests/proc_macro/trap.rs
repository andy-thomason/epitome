//! A macro that reaches a function Epitome cannot lower yet, and one that
//! does not.

extern crate proc_macro;
use proc_macro::TokenStream;

#[proc_macro]
pub fn fine(input: TokenStream) -> TokenStream {
    input
}

/// `Literal::c_string`-like: a function with no body here (a type the
/// lowering cannot work out), so a trap.
#[proc_macro]
pub fn reach(input: TokenStream) -> TokenStream {
    let n: usize = input.to_string().len();
    // (An array whose length is a const the evaluator cannot work out.)
    let v = [0u8; { core::mem::size_of::<usize>() * 0 + 1 }];
    let _ = v;
    if n < 100 {
        proc_macro::Literal::c_string(c"x");
    }
    input
}
