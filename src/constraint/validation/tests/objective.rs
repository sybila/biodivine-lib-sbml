use crate::core::SBase;
use crate::xml::{OptionalXmlChild, RequiredXmlChild, RequiredXmlProperty};
use crate::Sbml;

/// An `fbc:type` that is not one of the two values of the `FbcType` enumeration is a violation of
/// the rule that states the enumeration (`fbc-20505`), on the objective that carries it, and not of
/// the library's own `SANITY_CHECK`.
#[test]
pub fn property_type() {
    let doc = Sbml::read_path("test-inputs/test-fbc/property_type_test.xml");
    let issues = doc.unwrap().validate().unwrap();

    let reported: Vec<_> = issues
        .iter()
        .filter(|it| it.rule() == "fbc-20505")
        .collect();
    assert_eq!(reported.len(), 1);
    assert_eq!(reported[0].element().local_name().as_str(), "objective");
    assert!(
        issues.iter().all(|it| it.rule() != "SANITY_CHECK"),
        "{issues:?}"
    );
}

#[test]
fn test_coefficient_special_values() {
    let doc = Sbml::read_path("test-inputs/test-fbc/special_values.xml").unwrap();

    let issues = doc.validate().unwrap();

    assert!(!issues.is_empty());

    let flux_objective = doc
        .sbml_root()
        .model()
        .get()
        .unwrap()
        .objectives()
        .get()
        .unwrap()
        .get(0)
        .flux_objectives()
        .get()
        .get(0);

    assert_eq!(flux_objective.coefficient().get(), f64::INFINITY);
    assert_eq!(issues.first().unwrap().rule(), "fbc-20608")
}
