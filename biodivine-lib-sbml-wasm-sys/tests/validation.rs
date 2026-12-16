//! The rule-package surface of the layer (workbench spec section 6.3, task B3): the package a
//! rule belongs to comes from the library's rule table itself (`RuleDescriptor::package`), not
//! from the rule id's spelling. A library lint belongs to no package, and the layer reports it as
//! `"lint"` — the same word the issue's `kind` uses.
//!
//! The audit this test pins was run over the whole table when the field landed: every rule maps
//! to `core`, one of the ten typed packages, or `lint` — nothing else. The assertions below are
//! that audit, kept executable.

use biodivine_lib_sbml_wasm_sys::validation::rules;
use biodivine_lib_sbml_wasm_sys::SbmlDocument;
use wasm_bindgen_test::wasm_bindgen_test;

/// The ten packages the library types, as the table spells them.
const PACKAGES: &[&str] = &[
    "arrays", "comp", "distrib", "dyn", "fbc", "groups", "layout", "multi", "qual", "req",
];

/// Every rule of the table reports a package of `core`, the ten typed packages, or `lint`.
#[wasm_bindgen_test]
fn every_rule_reports_core_a_typed_package_or_lint() {
    let table = rules();
    let mut lint_count = 0usize;
    for rule in &table {
        let package = rule.rule_package().unwrap();
        let id = rule.id().unwrap();
        let kind = rule.kind().unwrap();
        let known = package == "core" || PACKAGES.contains(&package.as_str());
        assert!(
            known || package == "lint",
            "rule {id} reports the package \"{package}\", which is none of core, the ten typed \
             packages and lint"
        );
        // The kind and the package agree: a lint is the only rule that reports "lint", and every
        // rule the table describes as a specification rule reports a real package.
        if kind == "lint" {
            lint_count += 1;
            assert_eq!(
                package, "lint",
                "the lint {id} reports a package of its own"
            );
        } else {
            assert_ne!(
                package, "lint",
                "the specification rule {id} reports \"lint\""
            );
        }
    }
    // Every lint of the library's own table, and nothing else, reports "lint". The count is read
    // from the library rather than written here, so a lint the library adds does not need a second
    // edit in this test.
    let library_lints = biodivine_lib_sbml::RuleSet::CORE
        .rules()
        .iter()
        .filter(|rule| rule.kind == biodivine_lib_sbml::RuleKind::LibraryLint)
        .count();
    assert_eq!(
        lint_count, library_lints,
        "the layer's table holds {lint_count} lints, the library's {library_lints}"
    );
}

/// The table's statement, sampled by id: a core rule is `core`, a package rule its package, a
/// lint `lint`.
#[wasm_bindgen_test]
fn the_sampled_rules_report_the_package_their_id_spells() {
    let table = rules();
    let cases: &[(&str, &str)] = &[
        ("10102", "core"),
        ("20623", "core"),
        ("fbc-20608", "fbc"),
        ("qual-20303", "qual"),
        ("layout-20508", "layout"),
        ("SANITY_CHECK", "lint"),
        ("not-validated", "lint"),
        ("unmodelled-level", "lint"),
        ("unmodelled-package", "lint"),
        ("unused-namespace", "lint"),
        ("partially-checked-level", "lint"),
    ];
    for (id, expected) in cases {
        let found = table
            .iter()
            .find(|rule| rule.id().unwrap() == *id)
            .unwrap_or_else(|| panic!("the table holds no rule {id}"))
            .rule_package()
            .unwrap();
        assert_eq!(&found, expected, "rule {id}");
    }
}

/// A real report carries the table's statement: the issues of a fixture report the package of
/// their rule, and the lints of that report (`not-validated`, emitted by most fixtures) report
/// `"lint"` and not a prefix of their id.
#[wasm_bindgen_test]
fn the_issues_of_a_fixture_report_the_package_of_their_rule() {
    let mut document = SbmlDocument::read(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
    <listOfCompartments>
      <compartment id="c" constant="true"/>
    </listOfCompartments>
    <listOfSpecies>
      <species id="s" compartment="c"/>
    </listOfSpecies>
  </model>
</sbml>"#,
    )
    .unwrap();
    let issues = document.validate().unwrap();
    assert!(!issues.is_empty(), "the fixture must report something");
    let mut saw_core = false;
    for issue in &issues {
        let package = issue.rule_package().unwrap();
        let rule = issue.rule().unwrap();
        assert_ne!(
            package, "not",
            "the lint {rule} must not report a prefix of its id"
        );
        assert_ne!(package, "unmodelled");
        assert_ne!(package, "unused");
        if rule.chars().next().is_some_and(|c| c.is_ascii_digit()) {
            assert_eq!(package, "core", "rule {rule}");
            saw_core = true;
        }
    }
    assert!(saw_core, "the fixture must report a core rule");
    document.free();
}
