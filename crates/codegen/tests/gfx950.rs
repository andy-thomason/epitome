//! The gfx950 (CDNA4, MI355X) description's own checks: every entry
//! encodes, decodes and disassembles as itself.

use epitome_codegen::check;
use epitome_codegen::target::Target;

fn gfx950() -> Target {
    Target::load_path(&format!("{}/targets/gfx950", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[test]
fn description_passes_its_checks() {
    let report = check::check(&gfx950());
    for name in ["encodings", "assembly"] {
        let s = report.sections.iter().find(|s| s.name == name).unwrap();
        assert!(s.errors.is_empty(), "{}", report.render(true));
    }
}
