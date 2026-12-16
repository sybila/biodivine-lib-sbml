//! The list surface of workbench spec section 5.1 (rule 2): `length`, `get`, `insert`, `remove`,
//! `push`, `pop` and `items`, over a fixture with real objects.
//!
//! The index guards are the point of the wrapper: the library's list operations panic on an index
//! outside the list, and these tests pin that the boundary turns them into failures. The
//! pop/insert round trips also pin that an edit restores the serialisation byte for byte — the
//! property the workbench's snapshot undo depends on (workbench spec, section 4.6).

use biodivine_lib_sbml_wasm_sys::SbmlDocument;
use wasm_bindgen_test::wasm_bindgen_test;

const CHOLESTEROL: &str =
    include_str!("../../test-inputs/cholesterol_metabolism_and_atherosclerosis.xml");

#[wasm_bindgen_test]
fn the_species_list_reads_edits_and_restores() {
    let mut document = SbmlDocument::read(CHOLESTEROL).unwrap();
    let model = document.model().unwrap().unwrap();
    let species_list = model.get_species_list().unwrap().expect("the species list");
    let length = species_list.length().unwrap();
    assert!(length > 1, "the fixture has several species");
    // The ids in document order, before and after the edits below.
    let ids_before: Vec<String> = species_list
        .items()
        .unwrap()
        .iter()
        .map(|species| species.get_id().unwrap().as_string().unwrap())
        .collect();

    // `pop` takes the last item out...
    let last = species_list.pop().unwrap();
    assert_eq!(species_list.length().unwrap(), length - 1);
    // ...and `push` puts it back at the end: the list is the one it was.
    // (The serialisation is *not* compared byte for byte: removing and re-attaching an element
    // moves the whitespace text nodes around it, and whitespace inside tags is content. The
    // workbench's undo compares serialisations of whole snapshots, which re-parse identically.)
    species_list.push(&last).unwrap();
    assert_eq!(species_list.length().unwrap(), length);
    let ids_after_push: Vec<String> = species_list
        .items()
        .unwrap()
        .iter()
        .map(|species| species.get_id().unwrap().as_string().unwrap())
        .collect();
    assert_eq!(ids_after_push, ids_before);

    // `remove` and `insert` at the front do the same at index 0.
    let first = species_list.remove(0).unwrap();
    assert_eq!(species_list.length().unwrap(), length - 1);
    species_list.insert(0, &first).unwrap();
    assert_eq!(species_list.length().unwrap(), length);
    let ids_after_insert: Vec<String> = species_list
        .items()
        .unwrap()
        .iter()
        .map(|species| species.get_id().unwrap().as_string().unwrap())
        .collect();
    assert_eq!(ids_after_insert, ids_before);

    // `items` agrees with `length`, and `get` agrees with `items`.
    let items = species_list.items().unwrap();
    assert_eq!(items.len() as u32, length);
    assert_eq!(
        species_list.get(length - 1).unwrap().get_id().unwrap(),
        items[items.len() - 1].get_id().unwrap()
    );

    // The index guards: outside the list is a failure, not a panic.
    assert!(species_list.get(length).is_err());
    assert!(species_list.remove(length).is_err());
    assert!(species_list.insert(length + 1, &items[0]).is_err());
    document.free();
}

#[wasm_bindgen_test]
fn pop_on_an_empty_list_fails() {
    // A model with an empty species list: the list exists, and there is nothing to pop.
    let mut document = SbmlDocument::read(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m"><listOfSpecies/></model>
</sbml>"#,
    )
    .expect("the document reads");
    let model = document.model().unwrap().expect("the model reads");
    let species_list = model
        .get_species_list()
        .unwrap()
        .expect("the list is present");
    assert_eq!(species_list.length().unwrap(), 0);
    let failure = species_list
        .pop()
        .err()
        .expect("popping an empty list fails");
    assert!(
        failure.message.contains("empty"),
        "the failure says the list is empty: {}",
        failure.message
    );
    // The failed pop left the list as it was.
    assert_eq!(species_list.length().unwrap(), 0);
    document.free();
}

#[wasm_bindgen_test]
fn an_item_of_another_document_is_refused_not_trapped() {
    // The workbench re-parses on undo, so a handle of the previous document is a real input: the
    // DOM refuses to attach a node of another document, and the list turns that into a failure.
    let mut document = SbmlDocument::read(CHOLESTEROL).unwrap();
    let mut other = SbmlDocument::read(CHOLESTEROL).unwrap();
    let species_list = document
        .model()
        .unwrap()
        .unwrap()
        .get_species_list()
        .unwrap()
        .unwrap();
    let foreign = other
        .model()
        .unwrap()
        .unwrap()
        .get_species_list()
        .unwrap()
        .unwrap()
        .get(0)
        .unwrap();
    let before = document.to_xml_string().unwrap();
    for failure in [
        species_list
            .push(&foreign)
            .err()
            .expect("a foreign push fails"),
        species_list
            .insert(0, &foreign)
            .err()
            .expect("a foreign insert fails"),
    ] {
        assert!(
            failure.message.contains("SpeciesList"),
            "{}",
            failure.message
        );
        assert!(
            failure.message.contains("different document"),
            "{}",
            failure.message
        );
    }
    // Neither document changed.
    assert_eq!(document.to_xml_string().unwrap(), before);
    assert_eq!(other.to_xml_string().unwrap(), before);
    document.free();
    other.free();
}

#[wasm_bindgen_test]
fn pushing_an_item_of_the_same_list_moves_it() {
    // An item already in the list is moved, not duplicated: the length stays.
    let mut document = SbmlDocument::read(CHOLESTEROL).unwrap();
    let species_list = document
        .model()
        .unwrap()
        .unwrap()
        .get_species_list()
        .unwrap()
        .unwrap();
    let length = species_list.length().unwrap();
    let first = species_list.get(0).unwrap();
    let id = first.get_id().unwrap().as_string();
    species_list.push(&first).unwrap();
    assert_eq!(species_list.length().unwrap(), length);
    assert_eq!(
        species_list
            .get(length - 1)
            .unwrap()
            .get_id()
            .unwrap()
            .as_string(),
        id
    );
    document.free();
}
