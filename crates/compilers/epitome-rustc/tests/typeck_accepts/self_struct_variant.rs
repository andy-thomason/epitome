//! `Self::Variant { .. }` in a trait's `impl` is the enum's variant, not an
//! associated type of the trait.

enum Shape {
    Square { side: u32 },
    Empty,
}

impl Clone for Shape {
    fn clone(&self) -> Shape {
        match self {
            Self::Square { side } => Self::Square { side: *side },
            Self::Empty => Self::Empty,
        }
    }
}

// (`Self::Name { }` of an associated type is still one.)
struct Point {
    x: u32,
}

trait Origin {
    type At;
    fn origin() -> Self::At;
}

impl Origin for Shape {
    type At = Point;
    fn origin() -> Self::At {
        Self::At { x: 0 }
    }
}

fn main() {
    let square = Shape::Square { side: 2 };
    assert!(matches!(square.clone(), Shape::Square { side: 2 }));
    assert_eq!(Shape::origin().x, 0);
}
