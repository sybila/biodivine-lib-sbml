//! The no-panic rule of workbench spec section 5.1 (rule 3), from both sides: a getter on a
//! malformed attribute fails with the attribute name and the raw text instead of trapping, and a
//! setter validates its input instead of writing garbage.
//!
//! The malformed documents are built the way the library's own `unreadable_attributes` tests
//! build them (a fixture with one attribute value replaced), and the fbc case reuses the fixture
//! of the library's `constraint` validation tests (`test-inputs/test-fbc/strict_model.xml`).

use biodivine_lib_sbml_wasm_sys::{generated::constraint::FluxObjective, SbmlDocument};
use wasm_bindgen_test::wasm_bindgen_test;

const CHOLESTEROL: &str =
    include_str!("../../test-inputs/cholesterol_metabolism_and_atherosclerosis.xml");
const STRICT_MODEL: &str = include_str!("../../test-inputs/test-fbc/strict_model.xml");

/// The first species of the cholesterol model, with one attribute value replaced.
fn cholesterol_with(attribute: &str, old: &str, new: &str) -> SbmlDocument {
    let edited = CHOLESTEROL.replacen(
        &format!("{attribute}=\"{old}\""),
        &format!("{attribute}=\"{new}\""),
        1,
    );
    assert_ne!(
        edited, CHOLESTEROL,
        "the fixture writes {attribute}=\"{old}\"; the test needs the replacement to apply"
    );
    SbmlDocument::read(&edited).expect("the edited document is well-formed XML")
}

#[wasm_bindgen_test]
fn a_malformed_number_fails_with_the_attribute_and_the_raw_text() {
    let mut document = cholesterol_with("initialConcentration", "1051", "1 bad");
    let model = document.model().unwrap().expect("the model reads");
    let species_list = model
        .get_species_list()
        .unwrap()
        .expect("the species list reads");
    let species = species_list.get(0).unwrap();
    let failure = species
        .get_initial_concentration()
        .expect_err("a malformed number is a failure, not a value");
    assert_eq!(failure.attribute, "initialConcentration");
    assert_eq!(failure.raw.as_deref(), Some("1 bad"));
    assert!(failure.freed_class.is_none());
    // The document itself is intact: a failed read does not damage it, and the next call works.
    let written = document.to_xml_string().unwrap();
    assert!(written.contains("1 bad"));
    document.free();
}

#[wasm_bindgen_test]
fn a_malformed_identifier_fails_instead_of_reading_as_absent() {
    // An `SId` that is not an identifier reads as *absent* from the library's typed view (the
    // attribute tables report it as their own issue); the binding tells the two apart with the
    // raw text, so the UI can show and repair the broken value.
    let mut document = cholesterol_with("compartment", "Intake", "1 bad");
    let model = document.model().unwrap().expect("the model reads");
    let species_list = model
        .get_species_list()
        .unwrap()
        .expect("the species list reads");
    let species = species_list.get(0).unwrap();
    let failure = species
        .get_compartment()
        .expect_err("`1 bad` is not an identifier");
    assert_eq!(failure.attribute, "compartment");
    assert_eq!(failure.raw.as_deref(), Some("1 bad"));
    document.free();
}

#[wasm_bindgen_test]
fn a_malformed_boolean_fails_with_the_raw_text() {
    let mut document = cholesterol_with("boundaryCondition", "true", "bad");
    let model = document.model().unwrap().expect("the model reads");
    let species_list = model
        .get_species_list()
        .unwrap()
        .expect("the species list reads");
    let species = species_list.get(0).unwrap();
    let failure = species
        .get_boundary_condition()
        .expect_err("`bad` is not a boolean");
    assert_eq!(failure.attribute, "boundaryCondition");
    assert_eq!(failure.raw.as_deref(), Some("bad"));
    document.free();
}

#[wasm_bindgen_test]
fn the_malformed_package_attribute_of_the_library_fixtures_fails_the_same_way() {
    // The fbc case of the library's `unreadable_attributes` suite: a coefficient that is neither
    // a number nor absent. The typed getter fails with the attribute and the raw text, and the
    // document still validates without trapping (the library reports the attribute as its own
    // issue, the way the library's own test pins).
    let edited = STRICT_MODEL.replacen("fbc:coefficient=\"1\"", "fbc:coefficient=\"1 bad\"", 1);
    assert_ne!(edited, STRICT_MODEL, "the fixture writes the coefficient");
    let mut document = SbmlDocument::read(&edited).expect("the edited document is well-formed");
    // The report exists and contains the malformed attribute's issue: validation did not trap.
    let report = document.validate().unwrap();
    assert!(!report.is_empty(), "the malformed coefficient is reported");
    let model = document.model().unwrap().expect("the model reads");
    let objectives = model
        .get_objectives_list()
        .unwrap()
        .expect("the objectives list");
    let objective = objectives.get(0).unwrap();
    let flux_objectives = objective
        .get_flux_objectives_list()
        .unwrap()
        .expect("the flux objective list");
    let flux_objective: FluxObjective = flux_objectives.get(0).unwrap();
    let failure = flux_objective
        .get_coefficient()
        .expect_err("`1 bad` is not a coefficient");
    assert_eq!(failure.attribute, "coefficient");
    assert_eq!(failure.raw.as_deref(), Some("1 bad"));
    document.free();
}

#[wasm_bindgen_test]
fn a_setter_validates_its_input_and_round_trips() {
    let mut document = SbmlDocument::read(CHOLESTEROL).unwrap();
    let model = document.model().unwrap().unwrap();
    let species_list = model.get_species_list().unwrap().unwrap();
    let species = species_list.get(0).unwrap();
    // A numeric string is accepted (a form field hands over its text)...
    species
        .set_initial_concentration(&"42.5".into())
        .expect("`42.5` is a number");
    let value = species.get_initial_concentration().unwrap();
    assert_eq!(value.as_f64(), Some(42.5));
    // ...and anything else fails without writing.
    let failure = species
        .set_initial_concentration(&"abc".into())
        .expect_err("`abc` is not a number");
    assert_eq!(failure.attribute, "initialConcentration");
    assert_eq!(
        species.get_initial_concentration().unwrap().as_f64(),
        Some(42.5)
    );
    // `undefined` clears an optional attribute.
    species
        .clear_initial_concentration()
        .expect("the attribute clears");
    assert!(species.get_initial_concentration().unwrap().is_undefined());
    // A required attribute refuses to be cleared.
    let failure = species
        .set_compartment(&wasm_bindgen::JsValue::UNDEFINED)
        .expect_err("a required attribute is not cleared");
    assert!(failure.message.contains("required"));
    document.free();
}

#[wasm_bindgen_test]
fn a_freed_object_fails_instead_of_trapping() {
    let mut document = SbmlDocument::read(CHOLESTEROL).unwrap();
    document.free();
    let failure = document.level().expect_err("a freed document fails");
    assert_eq!(failure.freed_class.as_deref(), Some("SbmlDocument"));
}
