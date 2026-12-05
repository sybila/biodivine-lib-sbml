//! The validation of the package does not panic on an attribute it cannot read.
//!
//! The rules of the package read the attributes of their own element and of the elements they
//! refer to. A required attribute that is missing, or a value that does not convert, is reported by
//! the type check; the rules only use what they can read, so the validation returns a report
//! instead of panicking. Each test takes a fixture, removes or corrupts one occurrence of an
//! attribute at a time, and validates the result.
use crate::Sbml;

/// Every variant of `source` with one occurrence of `attribute` removed, or set to a value that is
/// neither an identifier nor a number nor a keyword.
fn variants(source: &str, attribute: &str) -> Vec<String> {
    let needle = format!(r#"{attribute}=""#);
    let mut result = Vec::new();
    for (start, _) in source.match_indices(&needle) {
        let value_start = start + needle.len();
        let value_end = value_start
            + source[value_start..]
                .find('"')
                .expect("an attribute value is closed");
        result.push(format!("{}{}", &source[..start], &source[value_end + 1..]));
        result.push(format!(
            "{}1 bad{}",
            &source[..value_start],
            &source[value_end..]
        ));
    }
    result
}

/// Validates every variant of every attribute of `fixture` and fails on the first panic.
fn validate_variants(fixture: &str, attributes: &[&str]) {
    let source = std::fs::read_to_string(fixture).expect("the fixture is readable");
    for attribute in attributes {
        let variants = variants(&source, attribute);
        assert!(!variants.is_empty(), "{fixture} writes {attribute}");
        for (index, variant) in variants.iter().enumerate() {
            let document = Sbml::read_str(variant).expect("the variant is well formed");
            let result =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| document.validate()));
            assert!(
                matches!(result, Ok(Ok(_))),
                "{fixture}: variant {index} of {attribute} did not produce a report"
            );
        }
    }
}

/// A qual document whose package namespace the crate models.
#[test]
fn an_unreadable_attribute_of_the_package_does_not_stop_the_validation() {
    validate_variants(
        "test-inputs/test-qual/basic_example.xml",
        &[
            "qual:qualitativeSpecies",
            "qual:transitionEffect",
            "qual:compartment",
            "qual:constant",
            "qual:maxLevel",
        ],
    );
}

/// A Level 3 Version 2 document that declares the Level 3 Version 1 namespace of the package: the
/// type check does not read the package's attributes there, so the rules are the only readers.
#[test]
fn an_unreadable_attribute_of_an_unmodelled_package_version_does_not_stop_the_validation() {
    validate_variants(
        "test-inputs/model.sbml",
        &[
            "qual:qualitativeSpecies",
            "qual:transitionEffect",
            "qual:constant",
            "qual:maxLevel",
        ],
    );
}
