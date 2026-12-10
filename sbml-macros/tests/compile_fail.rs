//! Pins every diagnostic the macros can emit: each case in `tests/ui/` is a declaration that
//! must fail to compile, for exactly the reason the recorded output next to it shows.

#[test]
fn the_diagnostics_of_a_bad_declaration() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/ui/*.rs");
}
