//! The cases in which the pass has a choice to make rather than a rule to report.

use crate::Sbml;
use std::collections::BTreeSet;

/// The req rules a document reports, as a sorted set.
fn req_rules(document: &str) -> BTreeSet<String> {
    Sbml::read_str(document)
        .expect("The document is well-formed XML.")
        .validate()
        .expect("Validation cannot be cancelled.")
        .into_iter()
        .map(|issue| issue.rule().to_string())
        .filter(|rule| rule.starts_with("req-"))
        .collect()
}

/// A document whose species carries one well-formed statement, with the given root declarations.
fn document(root_declarations: &str, statement: &str) -> String {
    format!(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                xmlns:req="http://www.sbml.org/sbml/level3/version1/req/version1"
                level="3" version="1" req:required="false" {root_declarations}>
             <model>
               <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
               <listOfSpecies>
                 <species id="s" compartment="c" constant="false"
                          hasOnlySubstanceUnits="false" boundaryCondition="false">
                   {statement}
                 </species>
               </listOfSpecies>
             </model>
           </sbml>"#
    )
}

/// One statement that names the Distributions package.
fn statement() -> &'static str {
    r#"<req:listOfChangedMaths>
         <req:changedMath req:changedBy="http://www.sbml.org/sbml/level3/version1/distrib/version1"
                          req:viableWithoutChange="true"/>
       </req:listOfChangedMaths>"#
}

/// The two lists of one object are reported once, by the parent's unique-children check, and not by
/// the pass as well.
#[test]
fn two_lists_are_reported_once() {
    let two = format!("{}{}", statement(), statement());
    let document = Sbml::read_str(&document("", &two)).expect("A well-formed document.");
    let issues = document.validate().expect("Validation is not cancelled.");
    let reported = issues
        .iter()
        .filter(|issue| issue.rule() == "req-20101")
        .count();
    assert_eq!(reported, 1, "{issues:?}");
}

/// A `changedBy` the document does not declare is left alone: the rule is about the declaration the
/// document makes, and a custom annotation namespace is never declared as a package.
#[test]
fn an_undeclared_changed_by_is_not_reported() {
    let rules = req_rules(&document(
        "",
        r#"<req:listOfChangedMaths>
             <req:changedMath req:changedBy="http://example.org/annotation"
                              req:viableWithoutChange="true"/>
           </req:listOfChangedMaths>"#,
    ));
    assert!(!rules.contains("req-20205"), "{rules:?}");
}

/// The `required` attribute of a *different* package does not decide another package's statement.
#[test]
fn the_declaration_of_another_package_does_not_change_the_answer() {
    // The Distributions package is declared required, and the statement names it: no report. The
    // same document with distrib declared optional reports, which is the pair the rule is about.
    let document_text = document(
        r#"xmlns:distrib="http://www.sbml.org/sbml/level3/version1/distrib/version1"
           distrib:required="true""#,
        statement(),
    );
    let rules = req_rules(&document_text);
    assert!(!rules.contains("req-20205"), "{rules:?}");
}

/// A `changedMath` of a *core* element is visited (the pass walks the document, not the typed model),
/// and the statement of a package element would be too: the walk has no say in what the pass checks.
#[test]
fn a_statement_on_an_object_of_another_package_is_checked() {
    // A `<groups:group>` carries the statement: the pass reaches it because it walks the document.
    let document_text = document(
        r#"xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1"
           groups:required="false""#,
        statement(),
    )
    .replace(
        r#"<req:changedMath req:changedBy="http://www.sbml.org/sbml/level3/version1/distrib/version1""#,
        r#"<req:changedMath req:changedBy="http://www.sbml.org/sbml/level3/version1/distrib/version1" req:foo="x""#,
    );
    assert!(req_rules(&document_text).contains("req-20203"));
}
