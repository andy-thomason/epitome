//! Normalization Form C, which identifiers are compared in (UAX #15): the
//! code of `proc_macro/nfc.rs`, which Epitome's `proc_macro` crate shares.

#[path = "../../proc_macro/nfc.rs"]
mod nfc_impl;
pub use nfc_impl::{combining_class, nfc};

#[cfg(test)]
mod tests {
    use super::nfc;

    #[test]
    fn composes() {
        assert_eq!(nfc("\u{212a}"), "K");
        assert_eq!(nfc("e\u{301}"), "\u{e9}");
        assert_eq!(nfc("a\u{301}\u{323}"), "\u{1ea1}\u{301}");
        assert_eq!(nfc("\u{1100}\u{1161}\u{11a8}"), "\u{ac01}");
    }
}
