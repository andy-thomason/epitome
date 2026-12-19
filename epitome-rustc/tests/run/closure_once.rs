// A closure that moves one of its captures out is called once, and the one
// that called it must not drop it again.
struct D(&'static str);
impl Drop for D {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn call<F: FnOnce() -> D>(f: F) -> D { f() }

fn main() {
    let t = D("a");
    let c = move || {
        println!("in c");
        drop(t);
    };
    c();
    println!("after c");

    let u = D("b");
    let c2 = move || u;
    let v = c2();
    println!("after c2");
    drop(v);

    let w = D("c");
    let c3 = || w;
    let x = c3();
    println!("after c3");
    drop(x);

    let y = D("d");
    let z = call(move || y);
    println!("after call");
    drop(z);

    let s = String::from("cap");
    let c4 = move || s;
    println!("{}", c4());

    println!("end");
}
