//! The sweep of workbench spec section 5.6: every fixture of the library's `test-inputs/`
//! directory reads, validates and writes, with no panic.
//!
//! The fixture list is derived from the directory by `build.rs`, never hand-written, so a fixture
//! added to the library joins the sweep automatically. Some fixtures are deliberately broken (the
//! library's own validation tests need them): a fixture that is not well-formed XML is a
//! legitimate outcome of the read, and the test asserts that the boundary reports it as a
//! failure — the counts it prints are the record of what happened to each fixture.

mod fixtures {
    include!(concat!(env!("OUT_DIR"), "/fixtures.rs"));
}

use biodivine_lib_sbml_wasm_sys::SbmlDocument;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::wasm_bindgen_test;

#[wasm_bindgen_test]
fn every_fixture_reads_validates_and_writes_without_panic() {
    let mut read_ok = 0usize;
    let mut read_failed = 0usize;
    let mut issues_total = 0usize;
    for fixture in fixtures::FIXTURES {
        match SbmlDocument::read(fixture.source) {
            Ok(mut document) => {
                read_ok += 1;
                let report = document.validate().unwrap_or_else(|failure| {
                    panic!("{}: validation failed: {failure}", fixture.name)
                });
                issues_total += report.len();
                let written = document.to_xml_string().unwrap_or_else(|failure| {
                    panic!("{}: writing failed: {failure}", fixture.name)
                });
                // The serialisation re-reads, and its report has the same size: the round trip
                // the workbench's undo stack is built on (workbench spec, section 4.6).
                let mut reread = SbmlDocument::read(&written).unwrap_or_else(|failure| {
                    panic!(
                        "{}: the serialisation does not re-read: {failure}",
                        fixture.name
                    )
                });
                let report_again = reread.validate().unwrap_or_else(|failure| {
                    panic!("{}: the re-read does not validate: {failure}", fixture.name)
                });
                assert_eq!(
                    report_again.len(),
                    report.len(),
                    "{}: the round trip changed the size of the report ({} vs {})",
                    fixture.name,
                    report.len(),
                    report_again.len()
                );
                document.free();
                reread.free();
            }
            Err(_) => {
                // Not well-formed XML: the library's own readers refuse it the same way, and the
                // boundary reports the parser's message instead of trapping.
                read_failed += 1;
            }
        }
    }
    log(&format!(
        "fixtures: {} total, {read_ok} read/validated/wrote, {read_failed} not well-formed, {issues_total} issues reported",
        fixtures::FIXTURES.len()
    ));
    assert!(
        !fixtures::FIXTURES.is_empty(),
        "the fixture directory is empty"
    );
    assert!(read_ok > 0, "no fixture read");
}

#[wasm_bindgen_test]
fn a_blank_document_is_a_level_3_version_2_shell() {
    let mut document = SbmlDocument::create_blank();
    assert_eq!(document.level().unwrap(), 3);
    assert_eq!(document.version().unwrap(), 2);
    let written = document.to_xml_string().unwrap();
    assert!(
        written.contains("<sbml"),
        "the blank document writes a <sbml> root: {written}"
    );
    document.free();
}

#[wasm_bindgen_test]
fn level_checked_and_version_checked_answer_null_for_a_missing_attribute() {
    // A document that declares neither attribute: the throwing accessors fail, the checked
    // forms answer `null`.
    let document = SbmlDocument::read(
        r#"<?xml version="1.0" encoding="UTF-8"?>
        <sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"/>"#,
    )
    .expect("a bare <sbml> root reads");
    assert!(document.level().is_err(), "level() throws when missing");
    assert!(document.version().is_err(), "version() throws when missing");
    assert_eq!(document.level_checked().unwrap(), None);
    assert_eq!(document.version_checked().unwrap(), None);

    // A present but non-numeric value still throws, with the attribute and the raw text.
    let mut document = SbmlDocument::read(
        r#"<?xml version="1.0" encoding="UTF-8"?>
        <sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="three" version="2"/>"#,
    )
    .expect("a malformed level still reads as XML");
    let failure = document
        .level_checked()
        .expect_err("`three` is not a number");
    assert_eq!(failure.attribute, "level");
    assert_eq!(failure.raw.as_deref(), Some("three"));
    assert_eq!(document.version_checked().unwrap(), Some(2));

    // A freed document fails the checked form too, instead of trapping.
    document.free();
    let failure = document
        .level_checked()
        .expect_err("a freed document fails");
    assert_eq!(failure.freed_class.as_deref(), Some("SbmlDocument"));
}

#[wasm_bindgen_test]
fn activate_package_declares_a_package_by_name() {
    let mut document = SbmlDocument::create_blank();
    assert_eq!(document.level_checked().unwrap(), Some(3));
    assert_eq!(document.version_checked().unwrap(), Some(2));
    assert_eq!(document.packages().unwrap().length(), 0);

    document
        .activate_package("qual")
        .expect("qual is a typed package");
    // Activating again changes nothing.
    document
        .activate_package("qual")
        .expect("activating twice is fine");
    let packages = document.packages().unwrap();
    assert_eq!(packages.length(), 1);
    let qual = package_entry(&packages, "qual").expect("qual is declared");
    assert_eq!(bool_field(&qual, "required"), Some(false));
    assert_eq!(
        string_field(&qual, "url").as_deref(),
        Some("http://www.sbml.org/sbml/level3/version1/qual/version1")
    );
    let written = document.to_xml_string().unwrap();
    assert!(written.contains("xmlns:qual="), "{written}");
    assert!(written.contains("qual:required=\"false\""), "{written}");

    let failure = document
        .activate_package("no-such-package")
        .expect_err("an unknown package name is refused");
    assert!(failure.message.contains("no-such-package"));
    document.free();
    assert!(document
        .activate_package("qual")
        .is_err_and(|failure| failure.freed_class.as_deref() == Some("SbmlDocument")));
}

#[wasm_bindgen_test]
fn the_declared_packages_carry_their_required_flag() {
    // `model.sbml` declares the layout package as not required...
    let mut document =
        SbmlDocument::read(include_str!("../../test-inputs/model.sbml")).expect("model.sbml reads");
    let packages = document.packages().unwrap();
    let layout = package_entry(&packages, "layout");
    assert!(
        layout.is_some(),
        "layout is declared: {:?}",
        package_names(&packages)
    );
    let layout = layout.as_ref().expect("the assertion above pinned it");
    assert_eq!(
        bool_field(layout, "required"),
        Some(false),
        "model.sbml declares `layout:required=\"false\"`"
    );
    document.free();

    // ...and `test-qual/basic_example.xml` declares the qual package as required. (model.sbml
    // also binds a `qual` namespace, but the *unpublished* Level 3 Version 2 URL: the library
    // reports no qual declaration for it, which is the honest answer and the validation's.)
    let mut document = SbmlDocument::read(include_str!(
        "../../test-inputs/test-qual/basic_example.xml"
    ))
    .expect("basic_example.xml reads");
    let packages = document.packages().unwrap();
    let qual = package_entry(&packages, "qual");
    assert!(
        qual.is_some(),
        "qual is declared: {:?}",
        package_names(&packages)
    );
    let qual = qual.as_ref().expect("the assertion above pinned it");
    assert_eq!(bool_field(qual, "required"), Some(true));
    let url = string_field(qual, "url");
    assert_eq!(
        url.as_deref(),
        Some("http://www.sbml.org/sbml/level3/version1/qual/version1")
    );
    assert_eq!(string_field(qual, "version").as_deref(), Some("1"));
    document.free();
}

/// The entry of one package, or `None` when the document does not declare it.
fn package_entry(packages: &js_sys::Array, name: &str) -> Option<js_sys::Object> {
    for index in 0..packages.length() {
        let entry = packages.get(index);
        let Some(entry) = entry.dyn_ref::<js_sys::Object>() else {
            continue;
        };
        if string_field(entry, "name").as_deref() == Some(name) {
            return Some(entry.clone());
        }
    }
    None
}

/// The names of the declared packages, for the failure messages.
fn package_names(packages: &js_sys::Array) -> Vec<String> {
    (0..packages.length())
        .filter_map(|index| {
            packages
                .get(index)
                .dyn_ref::<js_sys::Object>()
                .and_then(|object| string_field(object, "name"))
        })
        .collect()
}

/// One string field of a package entry.
fn string_field(object: &js_sys::Object, key: &str) -> Option<String> {
    let value: wasm_bindgen::JsValue = object.clone().into();
    js_sys::Reflect::get(&value, &key.into())
        .ok()
        .and_then(|it| it.as_string())
}

/// One boolean field of a package entry.
fn bool_field(object: &js_sys::Object, key: &str) -> Option<bool> {
    let value: wasm_bindgen::JsValue = object.clone().into();
    js_sys::Reflect::get(&value, &key.into())
        .ok()
        .and_then(|it| it.as_bool())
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
