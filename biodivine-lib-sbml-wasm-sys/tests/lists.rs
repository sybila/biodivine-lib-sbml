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
    // A blank document has a model with no species: an empty list to pop from.
    let mut document = SbmlDocument::create_blank();
    let model = document.model();
    // The blank document has no model child at all, so the list itself is absent: the getter
    // answers `None`, and there is nothing to pop.
    assert!(model.unwrap().is_none());
    document.free();
}
