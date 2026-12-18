//! A destructor that panics while a panic unwinds: the process aborts
//! ("panic in a destructor during cleanup"), as rustc's does.

struct Bad;
impl Drop for Bad {
    fn drop(&mut self) {
        println!("Bad::drop");
        panic!("second panic");
    }
}

fn main() {
    let _b = Bad;
    println!("before");
    if std::hint::black_box(true) {
        panic!("first panic");
    }
    println!("not reached");
}
