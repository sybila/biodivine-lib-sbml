//! The validation of the package does not panic on an attribute it cannot read.
//!
//! The rules of the package read the attributes of their own element and of the elements they
//! refer to. A required attribute that is missing, or a value that does not convert, is reported by
//! the type check; the rules only use what they can read, so the validation returns a report
//! instead of panicking. Each test takes a fixture and, for every attribute a rule reads, removes or
//! corrupts it on the first element of the class that carries it, and validates the result. One
//! element per class is enough to reach the code of every rule, and it keeps the tests fast enough
//! for an instrumented (coverage) build.
use crate::Sbml;

/// The two variants of `source` in which `attribute` of the first `<element>` is removed, or set to
/// a value that is neither an identifier nor a number nor a keyword.
fn variants(source: &str, element: &str, attribute: &str) -> Vec<String> {
    let opening = format!("<{element}");
    let start = source
        .match_indices(&opening)
        .map(|(start, _)| start)
        .find(|start| {
            source[start + opening.len()..]
                .starts_with(|c: char| c.is_whitespace() || c == '>' || c == '/')
        })
        .unwrap_or_else(|| panic!("the fixture has a <{element}>"));
    let end = start + source[start..].find('>').expect("the start tag is closed");
    let needle = format!(r#"{attribute}=""#);
    let position = start
        + source[start..end]
            .find(&needle)
            .unwrap_or_else(|| panic!("the first <{element}> writes {attribute}"));
    let value_start = position + needle.len();
    let value_end = value_start
        + source[value_start..]
            .find('"')
            .expect("the value is closed");
    vec![
        format!("{}{}", &source[..position], &source[value_end + 1..]),
        format!("{}1 bad{}", &source[..value_start], &source[value_end..]),
    ]
}

/// Validates both variants of every `(element, attribute)` pair of `fixture`, failing on a panic.
fn validate_variants(fixture: &str, pairs: &[(&str, &str)]) {
    let source = std::fs::read_to_string(fixture).expect("the fixture is readable");
    for (element, attribute) in pairs {
        for (index, variant) in variants(&source, element, attribute).iter().enumerate() {
            let document = Sbml::read_str(variant).expect("the variant is well formed");
            let result =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| document.validate()));
            assert!(
                matches!(result, Ok(Ok(_))),
                "{fixture}: variant {index} of {attribute} on <{element}> did not produce a report"
            );
        }
    }
}

/// The attributes the rules of the package read, on the element that carries each of them.
const PAIRS: [(&str, &str); 7] = [
    ("qual:input", "qual:qualitativeSpecies"),
    ("qual:input", "qual:transitionEffect"),
    ("qual:output", "qual:qualitativeSpecies"),
    ("qual:output", "qual:transitionEffect"),
    ("qual:qualitativeSpecies", "qual:compartment"),
    ("qual:qualitativeSpecies", "qual:constant"),
    ("qual:qualitativeSpecies", "qual:maxLevel"),
];

/// A qual document whose package namespace the crate models.
#[test]
fn an_unreadable_attribute_of_the_package_does_not_stop_the_validation() {
    validate_variants("test-inputs/test-qual/basic_example.xml", &PAIRS);
}

/// A Level 3 Version 2 document that declares the Level 3 Version 1 namespace of the package: the
/// type check does not read the package's attributes there, so the rules are the only readers.
#[test]
fn an_unreadable_attribute_of_an_unmodelled_package_version_does_not_stop_the_validation() {
    validate_variants("test-inputs/model.sbml", &PAIRS);
}
