//! A macro's `$e:expr` stays one expression before a `{` of the macro's own,
//! where a struct literal could not be written as it is.

#[derive(Clone, Copy)]
struct Point {
    x: u32,
}

macro_rules! heads {
    ($p:expr) => {{
        let mut n = 0;
        match $p.x {
            1 => n += 1,
            _ => {}
        }
        match &$p {
            _ => n += 1,
        }
        if 1 == $p.x {
            n += 1;
        }
        if let Point { x: 1 } = $p {
            n += 1;
        }
        for _ in 0..$p.x {
            n += 1;
        }
        n
    }};
}

fn main() {
    assert!(matches!(Point { x: 1 }.clone(), Point { x: 1 }));
    assert_eq!(heads!(Point { x: 1 }.clone()), 5);
    assert_eq!(heads!(Point { x: 1 }), 5);
}
