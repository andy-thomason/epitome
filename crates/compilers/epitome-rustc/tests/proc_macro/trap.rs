//! A macro that reaches a function Epitome cannot lower yet, and one that
//! does not.

extern crate proc_macro;
use proc_macro::TokenStream;

#[proc_macro]
pub fn fine(input: TokenStream) -> TokenStream {
    input
}

/// `Path::components` reaches a function of `std` that Epitome cannot
/// lower yet (`parse_single_component`: a literal pattern of a type in
/// memory), so a trap. (When that is lowered, find another.)
#[proc_macro]
pub fn reach(input: TokenStream) -> TokenStream {
    let n: usize = input.to_string().len();
    if n < 100 {
        let _ = std::path::Path::new("a/b").components().count();
    }
    input
}
