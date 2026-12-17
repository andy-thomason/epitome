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
