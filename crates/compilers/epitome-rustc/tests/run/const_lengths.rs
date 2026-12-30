// Array lengths (and other constants) written many ways: each must be
// worked out, and agree with rustc.
use std::mem::size_of;

const fn sq(n: usize) -> usize { n * n }
const fn fact(n: u64) -> u64 { if n == 0 { 1 } else { n * fact(n - 1) } }
const fn pick(b: bool) -> usize { match b { true => 3, false => 5 } }
const fn sum(xs: &[u32]) -> u32 {
    let mut i = 0;
    let mut s = 0;
    while i < xs.len() {
        s += xs[i];
        i += 1;
    }
    s
}
const fn two() -> u8 { 2 }

const A: usize = 7;
const B: usize = A * 2 + 1;
const C: usize = sq(A) - B;
const D: usize = if A > 3 { 10 } else { 20 };
const E: usize = size_of::<u32>() * 3;
const F: usize = (1 << 4) + (0xff >> 6) + (7 % 4) + (9 / 2);
const G: usize = u8::MAX as usize + 1;
const H: usize = [1, 2, 3].len() + "four".len();
const I: usize = sum(&[1, 2, 3, 4]) as usize;
const J: usize = fact(5) as usize;
const K: usize = B.pow(2) % 100;
const L: usize = usize::BITS as usize;

struct W<const N: usize>;
impl<const N: usize> W<N> {
    const LEN: usize = N + 1;
    const DOUBLE: usize = N * 2;
    fn arr() -> [u8; N] { [N as u8; N] }
}
trait HasLen { const LEN: usize; }
struct P;
impl HasLen for P { const LEN: usize = 6; }
struct Q;
impl HasLen for Q { const LEN: usize = P::LEN * 2; }

struct Arr { a: [u8; sq(2)], b: [u16; pick(false)], c: [u8; A + 1] }
static S: [u8; sq(3)] = [7; sq(3)];
static T: [u8; B] = [1; B];

#[repr(u8)] enum E1 { A = two(), B = two() + 1, C = sq(3) as u8 }
#[repr(usize)] enum E2 { A = sq(2), B }
enum E3 { A = two() as isize, B = -(sq(3) as isize) }

fn takes<const N: usize>(_: [u8; N]) -> usize { N }
fn lens<const N: usize>() -> usize { size_of::<[u8; N]>() }

fn show<const N: usize>(name: &str, a: [u8; N]) {
    println!("{name}: len {} size {} sum {}", a.len(), size_of::<[u8; N]>(), a.iter().map(|&x| x as usize).sum::<usize>());
}

fn main() {
    show("lit", [1; 5]);
    show("zero", [1; 0]);
    show("A", [1; A]);
    show("B", [1; B]);
    show("C", [1; C]);
    show("D", [1; D]);
    show("E", [1; E]);
    show("F", [1; F]);
    show("G", [1; G]);
    show("H", [1; H]);
    show("I", [1; I]);
    show("J", [1; J]);
    show("K", [1; K]);
    show("L", [1; L]);
    show("sq", [1; sq(4)]);
    show("fact", [1; fact(4) as usize]);
    show("pick", [1; pick(true) + pick(false)]);
    show("block", [1; { let x = 3; x * 2 }]);
    show("paren", [1; (((9)))]);
    show("hex", [1; 0x1F]);
    show("underscore", [1; 1_0]);
    show("suffix", [1; 4usize]);
    show("brace", [1; { A + 1 }]);
    show("generic", [1; { sq(2) + 1 }]);
    show("assoc", [1; W::<4>::LEN]);
    show("assoc2", [1; W::<{ sq(3) }>::DOUBLE]);
    show("trait", [1; <Q as HasLen>::LEN]);
    show("trait2", [1; P::LEN + Q::LEN]);
    show("w", W::<{ B }>::arr());
    println!("{} {} {}", takes([0u8; sq(3)]), lens::<{ sq(2) + 1 }>(), lens::<K>());
    let x = Arr { a: [1; 4], b: [2; 5], c: [3; 8] };
    println!("{} {} {} {}", x.a.len(), x.b.len(), x.c.len(), size_of::<Arr>());
    println!("{} {}", S.len(), T.len());
    println!("{} {} {} {} {} {}", E1::A as u8, E1::B as u8, E1::C as u8, E2::A as usize, E2::B as usize, E3::B as isize);
    println!("{}", E3::A as isize);
    let m = [[0u8; sq(2)]; pick(true)];
    println!("{} {} {}", m.len(), m[0].len(), size_of::<[[u8; sq(2)]; pick(true)]>());
    const LO: usize = sq(2);
    match 7usize { LO..=9 => println!("range"), _ => println!("out") }
    let v: [i32; fact(3) as usize] = [1; fact(3) as usize];
    println!("{}", v.len());
    // closures with destructuring parameters and bare bodies
    struct Dr(&'static str);
    impl Drop for Dr { fn drop(&mut self) { println!("drop {}", self.0); } }
    let c = |(_, v): (u8, Dr)| v;
    let r = c((1, Dr("bare")));
    println!("got");
    drop(r);
    let r = Some((2u8, Dr("map"))).map(|(_, v)| v);
    println!("mapped");
    drop(r);
}
