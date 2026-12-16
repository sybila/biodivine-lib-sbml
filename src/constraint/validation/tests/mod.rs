mod association;
mod attribute_sets;
mod document;
mod fbc_reaction;
mod flux_bounds;
mod gene_product;
mod objective;
mod package_version;
mod unreadable_attributes;

use crate::Sbml;

/// The crate's example FBC document (`test-inputs/test-fbc/example_fbc.xml`), edited.
///
/// The tests of this module that need a document with a few lines changed build that document
/// here from the example instead of keeping a near-copy fixture: every replacement must apply
/// exactly once, so a changed base document fails the test loudly rather than silently
/// validating a different one.
pub(super) fn example_fbc_with(edits: &[(&str, &str)]) -> String {
    let base = std::fs::read_to_string("test-inputs/test-fbc/example_fbc.xml")
        .expect("the example FBC document is readable");
    let mut result = base;
    for (old, new) in edits {
        let found = result.matches(old).count();
        assert_eq!(
            found, 1,
            "the base document holds {found} copies of {old:?}"
        );
        result = result.replacen(old, new, 1);
    }
    result
}

/// The rules each fixture reports, in the order of the report.
#[test]
fn every_fixture_reports_exactly_its_rules() {
    for (name, expected) in [
        ("strict_model", &["fbc-20716"][..]),
        ("test_fbc_20705", &["fbc-20705"][..]),
        ("test_fbc_20707", &["fbc-20707"][..]),
        ("test_fbc_20708", &["fbc-20708"][..]),
        ("test_fbc_20709", &["fbc-20709"][..]),
        ("test_fbc_20710", &["fbc-20710"][..]),
        ("test_fbc_20711", &["fbc-20711"][..]),
        ("test_fbc_20712", &["fbc-20712"][..]),
        ("test_fbc_20713", &["fbc-20713"][..]),
    ] {
        let path = format!("test-inputs/test-fbc/{name}.xml");
        let issues = Sbml::read_path(&path).unwrap().validate().unwrap();
        let rules: Vec<&str> = issues.iter().map(|issue| issue.rule()).collect();
        assert_eq!(rules, expected, "{name}: {issues:#?}");
    }
}
