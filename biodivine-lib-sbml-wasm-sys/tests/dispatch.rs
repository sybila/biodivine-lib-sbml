//! The dispatch table of workbench spec section 5.2 (task A2): every class of the manifest is
//! exercised, an element no class claims stays with the generic `XmlElement` wrapper, and the
//! fixture table the test walks is the generated one (`DISPATCH_FIXTURES`), so a class added to
//! the library joins the coverage without an edit here.
//!
//! The rows carry the element to build (tag, namespace, `xsi:type`) and the class dispatch must
//! resolve it to. A concrete class resolves to itself; a *supertype* row resolves to its most
//! specific subtype — the dispatch answers the most specific class by design, and the row records
//! that decision as data.

use biodivine_lib_sbml::set_xsi_type;
use biodivine_lib_sbml::xml::{Document, XmlElement as RustElement};
use biodivine_lib_sbml_wasm_sys::element::XmlElement;
use biodivine_lib_sbml_wasm_sys::generated::dispatch::{
    dispatch, dispatch_class, DISPATCH_FIXTURES,
};
use biodivine_lib_sbml_wasm_sys::generated::manifest::sbml_manifest;
use biodivine_lib_sbml_wasm_sys::SbmlDocument;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::wasm_bindgen_test;

/// Builds the element one fixture row describes.
fn fixture_element(
    fixture: &biodivine_lib_sbml_wasm_sys::generated::dispatch::DispatchFixture,
) -> RustElement {
    let document = Document::parse_string("<?xml version=\"1.0\"?><probe/>")
        .expect("a well-formed probe document");
    let element = RustElement::new_qualified(document, fixture.tag, fixture.namespace);
    if let Some(xsi) = fixture.xsi_type {
        set_xsi_type(&element, xsi);
    }
    element
}

#[wasm_bindgen_test]
fn every_class_of_the_manifest_is_exercised_by_dispatch() {
    // The fixture table and the manifest agree on the class set: neither carries a class the
    // other does not know (the test reads the manifest the same way the workbench does).
    let manifest_classes: Vec<String> = (0..sbml_manifest().length())
        .filter_map(|index| string_field(&sbml_manifest().get(index), "class"))
        .collect();
    let mut fixtures: Vec<String> = DISPATCH_FIXTURES
        .iter()
        .map(|fixture| fixture.class.to_string())
        .collect();
    fixtures.sort();
    fixtures.dedup();
    let mut manifest = manifest_classes.clone();
    manifest.sort();
    manifest.dedup();
    assert_eq!(
        manifest, fixtures,
        "the manifest and the fixture table cover the same classes"
    );
    assert!(
        manifest.len() > 100,
        "the class set moved unexpectedly: {}",
        manifest.len()
    );

    // Every row resolves to the class the generator simulated, and the statistics of the table
    // are the record the workbench's C0 smoke test reads.
    let mut most_specific = 0usize;
    let mut supertype_rows = 0usize;
    for fixture in DISPATCH_FIXTURES {
        let element = fixture_element(fixture);
        let resolved = dispatch_class(&element);
        assert_eq!(
            resolved, fixture.expected,
            "the `<{}>` element of {} must resolve to {:?} (the fixture stands for `{}`)",
            fixture.tag, fixture.namespace.1, fixture.expected, fixture.class
        );
        assert!(
            manifest.contains(&resolved.unwrap_or("").to_string()),
            "the resolved class `{}` is a class of the manifest",
            resolved.unwrap_or("")
        );
        if resolved == Some(fixture.class) {
            most_specific += 1;
        } else {
            supertype_rows += 1;
        }
    }
    assert!(
        supertype_rows > 0,
        "the table must contain supertype rows (the most-specific rule needs them)"
    );
    log(&format!(
        "dispatch: {} classes, {} fixture rows, {most_specific} resolve to themselves, \
         {supertype_rows} rows resolve to another class (a supertype to its most specific \
         subtype, a package view to its core class)",
        manifest.len(),
        DISPATCH_FIXTURES.len()
    ));
}

#[wasm_bindgen_test]
fn an_element_no_class_claims_stays_with_the_generic_wrapper() {
    // The render package: the library does not type it (workbench spec section 1.2), so its
    // elements resolve to the generic wrapper, not to a typed class.
    let document = Document::parse_string("<?xml version=\"1.0\"?><probe/>").unwrap();
    let render = RustElement::new_qualified(
        document,
        "model",
        (
            "render",
            "http://www.sbml.org/sbml/level3/version1/render/version1",
        ),
    );
    assert_eq!(
        dispatch_class(&render),
        None,
        "a render element has no typed class"
    );
    // A fabricated tag in the core namespace: the same answer.
    let document = Document::parse_string("<?xml version=\"1.0\"?><probe/>").unwrap();
    let fabricated = RustElement::new_qualified(
        document,
        "notAnSbmlElement",
        biodivine_lib_sbml::NS_SBML_CORE,
    );
    assert_eq!(
        dispatch_class(&fabricated),
        None,
        "a fabricated tag has no typed class"
    );
    // A `<listOf*>` container: a structural element, not an object of the model.
    let document = Document::parse_string("<?xml version=\"1.0\"?><probe/>").unwrap();
    let container =
        RustElement::new_qualified(document, "listOfSpecies", biodivine_lib_sbml::NS_SBML_CORE);
    assert_eq!(
        dispatch_class(&container),
        None,
        "a list container has no typed class"
    );

    // And `typed()` answers `undefined` for them: the workbench keeps the generic wrapper.
    for element in [render, fabricated, container] {
        let wrapper = XmlElement::from_rust(element);
        assert!(
            wrapper.typed().expect("typed does not fail").is_undefined(),
            "an untyped element answers `undefined`"
        );
    }
}

#[wasm_bindgen_test]
fn a_real_element_dispatches_to_its_typed_class() {
    // The end-to-end path the workbench uses: a read document, an element from it, and the
    // typed class `typed()` answers.
    let mut document = SbmlDocument::read(include_str!(
        "../../test-inputs/cholesterol_metabolism_and_atherosclerosis.xml"
    ))
    .expect("the fixture reads");
    let model = document.model().unwrap().expect("the model reads");
    let species_list = model.get_species_list().unwrap().expect("the species list");
    let species = species_list.get(0).unwrap();
    let element = species.element().unwrap();
    let typed = element.typed().expect("typed does not fail");
    assert!(
        !typed.is_undefined(),
        "a `<species>` element has a typed class"
    );
    // The instance is the core `Species`, with the core accessors, even though the document
    // declares fbc: `FbcSpecies` is a package view of every species, reached by its cast, and
    // answering it would hide the compartment, the amounts and the flags.
    let has = |name: &str| {
        js_sys::Reflect::get(&typed, &name.into())
            .ok()
            .map(|it| it.is_function())
            .unwrap_or(false)
    };
    assert!(
        has("getCompartment"),
        "the typed instance carries the core `Species` methods"
    );
    assert!(
        !has("getCharge"),
        "the typed instance is not the `FbcSpecies` view"
    );
    // The identity surface agrees with the dispatch.
    assert_eq!(
        dispatch_class(&element.rust().unwrap()).as_deref(),
        Some("Species")
    );
    // The view stays one cast away.
    let view =
        biodivine_lib_sbml_wasm_sys::generated::constraint::FbcSpecies::cast_from_super(&species)
            .expect("a species of an fbc document casts to its fbc view");
    assert!(view.get_charge().is_ok());
    assert!(species.is_element().expect("the identity check runs"));
    // `dispatch` wraps the same element the class the dispatch names.
    assert!(dispatch(&element.rust().unwrap()).is_some());
    document.free();
}

/// One string field of a manifest entry.
fn string_field(value: &wasm_bindgen::JsValue, key: &str) -> Option<String> {
    js_sys::Reflect::get(value, &key.into())
        .ok()
        .and_then(|it| it.as_string())
}

/// Prints one line to the console (`js-sys` 0.3 has no `console` module of its own).
fn log(message: &str) {
    let global = js_sys::global();
    let Some(console) = js_sys::Reflect::get(&global, &"console".into()).ok() else {
        return;
    };
    let Some(log) = js_sys::Reflect::get(&console, &"log".into()).ok() else {
        return;
    };
    let Some(log) = log.dyn_ref::<js_sys::Function>() else {
        return;
    };
    let _ = log.call1(&console, &wasm_bindgen::JsValue::from_str(message));
}
