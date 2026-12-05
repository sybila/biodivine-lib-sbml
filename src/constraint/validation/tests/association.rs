use crate::validation::RuleKind;
use crate::Sbml;

/// The ids of the *specification* rules a document violates, in report order.
///
/// The fixtures of this module are compiled examples that also bind the Hierarchical Model
/// Composition package, which this crate does not type, so each of them carries the
/// `unmodelled-package` library lint. The assertions below are about the rules of the FBC package,
/// and a lint is not one of them, so the filter states what the test is about instead of making the
/// test count issues (a count would encode the absence of a lint that has nothing to do with FBC).
fn violated_spec_rules(document: &Sbml) -> Vec<String> {
    document
        .validate()
        .expect("the tests register no cancellation trigger")
        .into_iter()
        .filter(|issue| issue.kind() == RuleKind::SpecRule)
        .map(|issue| issue.rule().to_string())
        .collect()
}

#[test]
fn check_fbc_21103() {
    let doc = Sbml::read_path("test-inputs/test-fbc/test_fbc_21103.xml").unwrap();

    assert_eq!(violated_spec_rules(&doc), vec!["fbc-21103".to_string()]);
}

#[test]
fn check_fbc_20908() {
    let doc = Sbml::read_path("test-inputs/test-fbc/test_fbc_20908.xml").unwrap();

    assert_eq!(violated_spec_rules(&doc), vec!["fbc-20908".to_string()]);
}
