//! The executable half of the "reading a value" statement of `VALIDATION.md`.
//!
//! That page states that a `RequiredSbmlProperty` answers with the specification's default when the
//! document's version makes the attribute optional, and that a valid document therefore cannot panic
//! on the read. This program is the check: it reads one Level 2 Version 4 document in which
//! `species@constant` is omitted, and asserts that `Species::constant()` answers `false`.
//!
//! `VALIDATION.md` quotes the read-and-assert core of this program (without its `fn main` wrapper
//! and its two output lines) as the block above that statement, and `make examples` runs this
//! program; the block is prose next to it, so a change here has to change that page in the same
//! commit.
use biodivine_lib_sbml::core::Species;
use biodivine_lib_sbml::xml::{OptionalXmlChild, RequiredXmlProperty};
use biodivine_lib_sbml::Sbml;

fn main() {
    let document = Sbml::read_str(
        r#"
        <sbml xmlns="http://www.sbml.org/sbml/level2/version4" level="2" version="4">
          <model>
            <listOfCompartments><compartment id="c" size="1"/></listOfCompartments>
            <listOfSpecies><species id="s" compartment="c" initialAmount="1"/></listOfSpecies>
          </model>
        </sbml>
    "#,
    )
    .unwrap();
    let model = document.model().get().unwrap();
    let species: Species = model.species().get().unwrap().get(0);
    println!("constant = {}", species.constant().get());
    assert!(!species.constant().get());
    println!("VALIDATION.md example verified");
}
