// `match` on string literals, and `String` collected from `&char`s (which
// went through a bound that binds an associated type to a projection).

fn f(s: &str) -> u32 {
    match s {
        "identity" => 1,
        "recollect" => 2,
        "" => 3,
        "héllo" => 4,
        _ => 0,
    }
}

fn g(s: &str) -> &'static str {
    match s.len() {
        0 => "empty",
        _ => match s {
            "a" | "b" => "ab",
            x if x.starts_with('z') => "z",
            _ => "other",
        },
    }
}

fn collect<'a, I: IntoIterator<Item = &'a char>>(it: I) -> String {
    let mut s = String::new();
    s.extend(it.into_iter().cloned());
    s
}

fn main() {
    for s in ["identity", "recollect", "", "ident", "identityx", "héllo", "hello"] {
        println!("{s:?} -> {} {}", f(s), g(s));
    }
    println!("{} {}", g("a"), g("zed"));
    let chars: Vec<char> = "ab é".chars().collect();
    let all: String = chars.iter().collect();
    let part: String = chars[1..3].iter().collect();
    println!("{all:?} {part:?} {:?}", collect(&chars));
}
