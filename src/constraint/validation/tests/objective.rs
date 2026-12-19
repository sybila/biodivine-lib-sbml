use crate::core::SBase;
use crate::xml::{OptionalXmlChild, RequiredXmlChild, RequiredXmlProperty};
use crate::Sbml;

/// An `fbc:type` that is not one of the two values of the `FbcType` enumeration is a violation of
/// the rule that states the enumeration (`fbc-20505`), on the objective that carries it, and not of
/// the library's own `SANITY_CHECK`.
#[test]
fn an_unknown_fbc_type_is_reported_under_fbc_20505_and_not_as_a_sanity_check() {
    let source = super::example_fbc_with(&[(
        r#"<fbc:objective fbc:id="atp_consume_max" fbc:type="maximize">"#,
        r#"<fbc:objective fbc:id="atp_consume_max" fbc:type="example">"#,
    )]);
    let doc = Sbml::read_str(&source);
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

/// A strict model's `INF` coefficient is read as an infinite number, and the rule that forbids it
/// (`fbc-20608`) is the report the model gets.
///
/// A failure here means either that the special value no longer survives the parse and the typed
/// read, or that a report of another rule now comes first.
#[test]
fn an_infinite_coefficient_of_a_strict_model_is_reported_under_fbc_20608() {
    let source = super::example_fbc_with(&[
        (
            r#"fbc:strict="false" id="tiny_example_12""#,
            r#"fbc:strict="true" id="tiny_example_12""#,
        ),
        (
            r#"fbc:coefficient="1" fbc:reaction="ATPPROD""#,
            r#"fbc:coefficient="INF" fbc:reaction="ATPPROD""#,
        ),
    ]);
    let doc = Sbml::read_str(&source).unwrap();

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

/// A `<listOfFluxObjectives>` that carries no flux objective violates the rule that says it must
/// not be empty (`fbc-20507`), and the report is on the list, not on the objective: rule
/// `fbc-20506` is about the *presence* of the list and this one about its content.
///
/// A document that omits the list entirely is `fbc-20506`'s (`a_document_without_a_list_of_flux_objectives`
/// pins it), so the two rules partition the two mistakes.
#[test]
fn fbc_20507_reports_an_empty_list_of_flux_objectives() {
    let document = document_with_flux_objectives("");
    let issues = Sbml::read_str(&document).unwrap().validate().unwrap();
    let reported: Vec<_> = issues.iter().map(|it| it.rule()).collect();
    // The minimal fixture carries a reaction without reactants or products, which the core rule
    // 21101 reports as well (libSBML reports it too: the fixture is verbatim, the expectation is
    // what the fixture reports).
    assert_eq!(reported, vec!["fbc-20507", "21101"], "{issues:#?}");
    assert_eq!(
        issues[0].element().local_name().as_str(),
        "listOfFluxObjectives"
    );
}

/// The same document with one flux objective in the list is clean, and a document without the list
/// at all keeps the report of the rule about its presence.
#[test]
fn fbc_20507_accepts_a_list_with_a_flux_objective_and_fbc_20506_keeps_the_missing_list() {
    let document = document_with_flux_objectives(
        r#"<fbc:fluxObjective fbc:reaction="r" fbc:coefficient="1"/>"#,
    );
    let issues = Sbml::read_str(&document).unwrap().validate().unwrap();
    let reported: Vec<_> = issues.iter().map(|it| it.rule()).collect();
    // The fixture's reaction has no reactants or products, so the core rule 21101 reports it; no
    // FBC rule of the objective reports, which is what the test is about.
    assert_eq!(reported, vec!["21101"], "{issues:#?}");

    let without_list = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
      xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
      level="3" version="1" fbc:required="false">
  <model id="m" fbc:strict="false">
    <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
    <listOfReactions>
      <reaction id="r" reversible="false" fast="false"/>
    </listOfReactions>
    <fbc:listOfObjectives fbc:activeObjective="obj">
      <fbc:objective fbc:id="obj" fbc:type="maximize"/>
    </fbc:listOfObjectives>
  </model>
</sbml>"#;
    let issues = Sbml::read_str(without_list).unwrap().validate().unwrap();
    // The missing list makes the objective's typed view unusable, so the walk of the objective
    // stops there and says so: the two reports are the rule and its consequence. The fixture's
    // reaction has no reactants or products, so the core rule 21101 reports it as well.
    let reported: Vec<_> = issues
        .iter()
        .map(|it| it.rule())
        .filter(|it| *it != "not-validated")
        .collect();
    assert_eq!(reported, vec!["fbc-20506", "21101"], "{issues:#?}");
}

/// A document with one reaction `r` and one objective whose `<listOfFluxObjectives>` holds
/// `flux_objectives`.
///
/// The FBC namespace is the one this crate writes with (Version 2): the type check walks the
/// elements of the version the crate models, so a document that binds another published version
/// gets no report of an element-table row and none of the requirements this version states (see
/// `crate::constraint::validation::tests::package_version`). The package's *value* rules are the
/// exception, and deliberately so: they reach every published version except the ones its appendix
/// withdraws (`crate::constants::packages::is_withdrawn`).
fn document_with_flux_objectives(flux_objectives: &str) -> String {
    format!(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
      xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
      level="3" version="1" fbc:required="false">
  <model id="m" fbc:strict="false">
    <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
    <listOfReactions>
      <reaction id="r" reversible="false" fast="false"/>
    </listOfReactions>
    <fbc:listOfObjectives fbc:activeObjective="obj">
      <fbc:objective fbc:id="obj" fbc:type="maximize">
        <fbc:listOfFluxObjectives>{flux_objectives}</fbc:listOfFluxObjectives>
      </fbc:objective>
    </fbc:listOfObjectives>
  </model>
</sbml>"#
    )
}
