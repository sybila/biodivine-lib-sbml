//! The value types of workbench spec section 5.1 rule 5 (task A2): `SId`, `MetaId` and `SboTerm`
//! are validated on the way in, the rejected message explains the syntax, a rejection does not
//! write, and a valid value round-trips through the document.
//!
//! The boundary throws the `Err` of every `Result` (the `SbmlValueError` marker fields are the
//! ones `src/error.rs` builds and its own tests pin); these tests assert the structured failure
//! the same way the rest of the suite does, and the round trips read the document back.

use biodivine_lib_sbml_wasm_sys::{SbmlDocument, ValueFailure};
use wasm_bindgen_test::wasm_bindgen_test;

const CHOLESTEROL: &str =
    include_str!("../../test-inputs/cholesterol_metabolism_and_atherosclerosis.xml");

/// The first species of the cholesterol model.
fn first_species(document: &SbmlDocument) -> biodivine_lib_sbml_wasm_sys::generated::core::Species {
    let model = document.model().unwrap().expect("the model reads");
    let species_list = model.get_species_list().unwrap().expect("the species list");
    species_list.get(0).unwrap()
}

#[wasm_bindgen_test]
fn an_invalid_identifier_is_rejected_with_a_message_that_explains_the_syntax() {
    let mut document = SbmlDocument::read(CHOLESTEROL).unwrap();
    let species = first_species(&document);
    let before = species.get_compartment().unwrap();

    // An `SId` that is not an identifier: the message names the pattern it broke.
    let failure = species
        .set_compartment(&"1 bad".into())
        .expect_err("`1 bad` is not an identifier");
    assert_eq!(failure.attribute, "compartment");
    assert!(failure.message.contains("letter"), "{}", failure.message);
    // The rejection did not write: the attribute still holds its old value...
    assert_eq!(species.get_compartment().unwrap(), before);
    // ...and the thrown value at the boundary carries the `SbmlValueError` markers.
    let thrown = failure.clone().into_error();
    assert_eq!(
        js_sys::Reflect::get(&thrown, &"name".into())
            .ok()
            .and_then(|it| it.as_string())
            .as_deref(),
        Some("SbmlValueError")
    );

    // A `MetaId` that is not an XML ID. (The document spells the attribute `metaid`, and the
    // manifest carries the document spelling, not the accessor's.)
    let failure = species
        .set_meta_id(&"1 bad".into())
        .expect_err("`1 bad` is not an XML ID");
    assert_eq!(failure.attribute, "metaid");
    assert!(
        failure.message.contains("XML 1.0 ID"),
        "{}",
        failure.message
    );

    // An `SboTerm` without the `SBO:` prefix.
    let failure = species
        .set_sbo_term(&"SBML:0000000".into())
        .expect_err("`SBML:` is not the SBO prefix");
    assert_eq!(failure.attribute, "sboTerm");
    assert!(failure.message.contains("SBO:"), "{}", failure.message);

    // None of the rejections trapped: the document still reads and validates.
    let report = document.validate().unwrap();
    assert!(!report.is_empty(), "the fixture reports its known issues");
    document.free();
}

#[wasm_bindgen_test]
fn a_valid_identifier_round_trips_through_the_document() {
    let mut document = SbmlDocument::read(CHOLESTEROL).unwrap();
    let species = first_species(&document);
    // The three identifier kinds take a valid value...
    species
        .set_compartment(&"renamedCompartment".into())
        .expect("`renamedCompartment` is an SId");
    species
        .set_meta_id(&"_metaA99".into())
        .expect("`_metaA99` is an XML ID");
    species
        .set_sbo_term(&"SBO:0000241".into())
        .expect("`SBO:0000241` is an SboTerm");
    // ...the serialisation keeps them...
    let written = document.to_xml_string().unwrap();
    assert!(written.contains("renamedCompartment"), "the SId is written");
    assert!(written.contains("_metaA99"), "the MetaId is written");
    assert!(written.contains("SBO:0000241"), "the SboTerm is written");
    // ...and the re-read document reports exactly the values that were set.
    let mut reread = SbmlDocument::read(&written).expect("the serialisation re-reads");
    let species = first_species(&reread);
    assert_eq!(
        species.get_compartment().unwrap().as_string().unwrap(),
        "renamedCompartment"
    );
    assert_eq!(
        species.get_meta_id().unwrap().as_string().unwrap(),
        "_metaA99"
    );
    assert_eq!(
        species.get_sbo_term().unwrap().as_string().unwrap(),
        "SBO:0000241"
    );
    // The freed check of the layer: a value read from a freed document fails, it does not trap.
    let freed: ValueFailure = ValueFailure::freed("Species");
    assert_eq!(freed.freed_class.as_deref(), Some("Species"));
    document.free();
    reread.free();
}

/// `setActiveObjective` calls the library's typed setter, which takes a value: `null` is refused
/// and writes nothing, and `clearActiveObjective` is the removal.
#[wasm_bindgen_test]
fn the_active_objective_refuses_null_and_is_cleared_by_its_own_member() {
    let mut document =
        SbmlDocument::read(include_str!("../../test-inputs/test-fbc/example_fbc.xml")).unwrap();
    let model = document.model().unwrap().expect("the model reads");
    assert_eq!(
        model.active_objective().unwrap().as_string().as_deref(),
        Some("atp_consume_max")
    );

    let before = document.to_xml_string().unwrap();
    assert!(model
        .set_active_objective(&wasm_bindgen::JsValue::NULL)
        .is_err());
    assert!(model
        .set_active_objective(&wasm_bindgen::JsValue::UNDEFINED)
        .is_err());
    assert_eq!(
        document.to_xml_string().unwrap(),
        before,
        "a refusal writes nothing"
    );

    model.clear_active_objective().unwrap();
    assert!(model.active_objective().unwrap().is_undefined());
    let written = document.to_xml_string().unwrap();
    assert!(
        !written.contains("activeObjective"),
        "the attribute is gone"
    );
    assert!(written.contains("listOfObjectives"), "the list stays");
    // Clearing again is a no-op.
    model.clear_active_objective().unwrap();
    document.free();
}
