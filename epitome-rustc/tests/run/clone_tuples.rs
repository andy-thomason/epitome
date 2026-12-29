//! A tuple's `clone`, and a closure's, clone each value held: copying the
//! bytes would share what they own and free it twice.

struct Noisy(String);

impl Clone for Noisy {
    fn clone(&self) -> Self {
        Noisy(format!("{}'", self.0))
    }
}

fn main() {
    let t = (Noisy("a".to_string()), (7u8, Box::new(3), vec![1]), ());
    let c = t.clone();
    println!("{} {:?} {} {:?}", c.0 .0, c.1, t.0 .0, t.1);

    let n = Noisy("b".to_string());
    let f = move || {
        let n = &n;
        println!("{}", n.0)
    };
    let g = f.clone();
    f();
    g();

    let by_reference = vec![4];
    let h = || by_reference.len();
    println!("{} {}", h.clone()(), h());

    let a = [(Noisy("d".to_string()), 1)];
    println!("{}", a.clone()[0].0 .0);
}
