//! The validation of the package does not panic on an attribute it cannot read.
//!
//! The rules of the package read the attributes of their own element and of the elements they
//! refer to. A required attribute that is missing, or a value that does not convert, is reported by
//! the type check; the rules only use what they can read, so the validation returns a report
//! instead of panicking. Each test takes a small document and, for every attribute a rule reads,
//! removes or corrupts it on the first element of the class that carries it, and validates the
//! result. One element per class is enough to reach the code of every rule, and a document this
//! small keeps the tests fast in an instrumented (coverage) build.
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

/// Validates both variants of every `(element, attribute)` pair of `source`, failing on a panic.
fn validate_variants(fixture: &str, source: &str, pairs: &[(&str, &str)]) {
    for (element, attribute) in pairs {
        for (index, variant) in variants(source, element, attribute).iter().enumerate() {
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

/// A valid Level 3 Version 1 document with one element of every class in [`PAIRS`]: two
/// qualitative species and a transition from the first to the second. `{level_version}` is replaced
/// by the version of the core namespace and of the `version` attribute.
const DOCUMENT: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version{level_version}/core" level="3" version="{level_version}"
      xmlns:qual="http://www.sbml.org/sbml/level3/version1/qual/version1" qual:required="true">
  <model id="m">
    <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
    <qual:listOfQualitativeSpecies>
      <qual:qualitativeSpecies qual:id="a" qual:compartment="c" qual:constant="false" qual:maxLevel="1"/>
      <qual:qualitativeSpecies qual:id="b" qual:compartment="c" qual:constant="false" qual:maxLevel="1"/>
    </qual:listOfQualitativeSpecies>
    <qual:listOfTransitions>
      <qual:transition qual:id="t">
        <qual:listOfInputs>
          <qual:input qual:id="i" qual:qualitativeSpecies="a" qual:transitionEffect="none"/>
        </qual:listOfInputs>
        <qual:listOfOutputs>
          <qual:output qual:id="o" qual:qualitativeSpecies="b" qual:transitionEffect="assignmentLevel"/>
        </qual:listOfOutputs>
        <qual:listOfFunctionTerms><qual:defaultTerm qual:resultLevel="0"/></qual:listOfFunctionTerms>
      </qual:transition>
    </qual:listOfTransitions>
  </model>
</sbml>"#;

/// A qual document whose package namespace the crate models.
#[test]
fn an_unreadable_attribute_of_the_package_does_not_stop_the_validation() {
    let source = DOCUMENT.replace("{level_version}", "1");
    validate_variants("a Level 3 Version 1 document", &source, &PAIRS);
}

/// A Level 3 Version 2 document that declares the Level 3 Version 1 namespace of the package (as
/// `test-inputs/model.sbml` does): the type check does not read the package's attributes there, so
/// the rules are the only readers.
#[test]
fn an_unreadable_attribute_of_an_unmodelled_package_version_does_not_stop_the_validation() {
    let source = DOCUMENT.replace("{level_version}", "2");
    validate_variants("a Level 3 Version 2 document", &source, &PAIRS);
}
