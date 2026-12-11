//! Rule `fbc-20205`: a `<listOfFluxBounds>` permits `metaid` and `sboTerm` and nothing else.
//!
//! The sentence covers the two namespaces at once ("No other attributes from the SBML Level 3 Core
//! namespace or the Flux Balance Constraints namespace are permitted on a `<listOfFluxBounds>`
//! object"), and the two halves are reported by two rows of two tables: the Core-namespace half by
//! the element's row of `ALLOWED_ATTRIBUTES`, which `crate::constraint::validation` applies to the
//! element because the type check does not reach it (the container has no typed class), and the Flux
//! Balance Constraints half by the element's row of `PACKAGE_ATTRIBUTE_RULES`. The corpus's two fail
//! documents write the violation in the two namespaces, which is why both are pinned here.
//!
//! Flux Balance Constraints Version 3 retired the rule together with the construct, so the same
//! document that binds the Version 3 URL reports nothing for the container - while a rule Version 3
//! keeps (`fbc-20505`) is still reported on it, so the silence is the withdrawal and not a document
//! the checks never look at.
use crate::constants::namespaces::{FBC_NAMESPACE_URLS, URL_PACKAGE_FBC_V3};
use crate::Sbml;

/// An FBC document in the version `version` (an URL of [`FBC_NAMESPACE_URLS`]) whose
/// `<listOfFluxBounds>` carries `extra` besides the two attributes the rule permits, and whose
/// objective's `fbc:type` is `objective_type`.
fn document(version: &str, extra: &str, objective_type: &str) -> String {
    format!(
        r#"<sbml xmlns="{core}" level="3" version="2"
                 xmlns:fbc="{version}" fbc:required="false">
             <model id="m">
               <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
               <fbc:listOfFluxBounds metaid="fb" sboTerm="SBO:0000001" {extra}>
                 <fbc:fluxBound fbc:id="b" fbc:reaction="r" fbc:operation="equal" fbc:value="1"/>
               </fbc:listOfFluxBounds>
               <fbc:listOfObjectives fbc:activeObjective="o">
                 <fbc:objective fbc:id="o" fbc:type="{objective_type}">
                   <fbc:listOfFluxObjectives>
                     <fbc:fluxObjective fbc:reaction="r" fbc:coefficient="1"/>
                   </fbc:listOfFluxObjectives>
                 </fbc:objective>
               </fbc:listOfObjectives>
               <listOfReactions><reaction id="r" reversible="false"/></listOfReactions>
             </model>
           </sbml>"#,
        core = crate::URL_SBML_CORE,
    )
}

/// The rule ids `document` reports.
fn rules_of(document: &str) -> std::collections::BTreeSet<&'static str> {
    Sbml::read_str(document)
        .expect("well-formed XML")
        .validate()
        .expect("validation cannot be cancelled")
        .into_iter()
        .map(|issue| issue.rule())
        .collect()
}

/// The two corpus fail documents in one test: a core `id` and an `fbc:id`.
#[test]
fn a_flux_bounds_container_permits_only_metaid_and_sboterm() {
    let versions: Vec<&str> = FBC_NAMESPACE_URLS
        .iter()
        .copied()
        .filter(|it| *it != URL_PACKAGE_FBC_V3)
        .collect();
    assert_eq!(versions.len(), 2, "Version 1 and Version 2 state the rule");
    for extra in [r#"id="fb""#, r#"fbc:id="fb""#, r#"name="fb""#] {
        for version in &versions {
            let reported = rules_of(&document(version, extra, "maximize"));
            assert!(
                reported.contains("fbc-20205"),
                "`{extra}` on a <listOfFluxBounds> of a document that binds {version}: \
                 {reported:?}"
            );
        }
    }
    // The container with only the attributes the rule permits, and the two the rule does not name
    // in the document at all, is clean.
    let clean = rules_of(&document(FBC_NAMESPACE_URLS[0], "", "maximize"));
    assert!(
        clean.is_empty(),
        "`metaid` and `sboTerm` are permitted, and the document is otherwise valid: {clean:?}"
    );
}

/// Flux Balance Constraints Version 3 retired the rule, and the withdrawal table is what says so.
#[test]
fn the_retired_version_does_not_report_the_rule() {
    let reported = rules_of(&document(URL_PACKAGE_FBC_V3, r#"fbc:id="fb""#, "maximize"));
    assert!(
        !reported.contains("fbc-20205"),
        "Version 3 retired the rule: {reported:?}"
    );
    // The document is still checked - and the rule of the same container is not the only one
    // Version 3 keeps: a bad `fbc:type` is `fbc-20505` in every version.
    let reported = rules_of(&document(URL_PACKAGE_FBC_V3, r#"fbc:id="fb""#, "bogus"));
    assert!(
        reported.contains("fbc-20505"),
        "a rule Version 3 does state must be reported on the same document: {reported:?}"
    );
    assert!(
        !reported.contains("fbc-20205"),
        "and the retired one must not: {reported:?}"
    );
}
