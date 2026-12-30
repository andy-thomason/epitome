//! The program that uses `api.rs`: the report is made as it compiles.
use api::{Named, describe, report};

#[describe(a, b = 1)]
fn described() {}

#[derive(Named)]
#[named]
struct Thing {
    x: u32,
}

fn main() {
    let r: &str = report!(fn foo<'a>(x: &'a str) -> u32 { 0xff_u32 + 1.5e3 as u32 } // c
        "str" b"bytes" 'c' ::std::vec![1, 2] r#raw $ # ? @ ~ >>= 'life);
    print!("{r}");
    println!("{DESCRIPTION}");
    println!("{}", Thing::derived());
    let _ = Thing { x: 1 }.x;
    described();
}
