//! The type check of a flux objective does not panic on an attribute it cannot read.
//!
//! Rule `fbc-20608` compares the coefficient of a flux objective with the `fbc:strict` attribute of
//! the model, and it runs in the type-check pass, which reaches every element. A missing or
//! malformed value of either attribute is reported by the type check of its own element; the rule
//! only uses readable values, so the validation returns a report instead of panicking.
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

#[test]
fn an_unreadable_strict_or_coefficient_does_not_stop_the_validation() {
    validate_variants(
        "test-inputs/test-fbc/strict_model.xml",
        &["fbc:strict", "fbc:coefficient"],
    );
}
