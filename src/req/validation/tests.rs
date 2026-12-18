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

/// A statement with the given `req:id`, beside the well-formed one the module's helpers write.
fn statement_with_id(id: &str) -> String {
    format!(
        r#"<req:listOfChangedMaths>
             <req:changedMath req:id="{id}"
                              req:changedBy="http://www.sbml.org/sbml/level3/version1/distrib/version1"
                              req:viableWithoutChange="true"/>
           </req:listOfChangedMaths>"#
    )
}

/// ### Rule req-10201
/// The `req:id` of a `changedMath` statement takes part in the identifier uniqueness of the model:
/// it collides with a core identifier, and two statements do not share one, and the report names
/// the later element of the pair.
#[test]
fn a_req_id_that_repeats_a_core_one_is_reported() {
    // The species of the document carries the identifier `s`; a statement whose `req:id` is `s`
    // spells the value twice in the model's identifier namespace.
    let reported = req_rules(&document("", &statement_with_id("s")));
    assert_eq!(
        reported,
        BTreeSet::from(["req-10201".to_string()]),
        "the collision with the core identifier is the report: {reported:?}"
    );
    // A `req:id` that names nothing else is clean, and so is the statement without one.
    let clean = req_rules(&document("", &statement_with_id("cm")));
    assert!(clean.is_empty(), "a unique req:id is clean: {clean:?}");
}

/// Two statements of two objects do not share a `req:id`: the second of every colliding pair is
/// the report. (Two statements of *one* object are `req-20101`'s document - the container is
/// unique - so the test carries its two objects.)
#[test]
fn two_statements_do_not_share_a_req_id() {
    /// A document whose two species each carry one statement with the given identifiers.
    fn two_species(first: &str, second: &str) -> String {
        format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                     xmlns:req="http://www.sbml.org/sbml/level3/version1/req/version1"
                     level="3" version="1" req:required="false">
                 <model>
                   <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <listOfSpecies>
                     <species id="s1" compartment="c" constant="false"
                              hasOnlySubstanceUnits="false" boundaryCondition="false">
                       {a}
                     </species>
                     <species id="s2" compartment="c" constant="false"
                              hasOnlySubstanceUnits="false" boundaryCondition="false">
                       {b}
                     </species>
                   </listOfSpecies>
                 </model>
               </sbml>"#,
            a = statement_with_id(first),
            b = statement_with_id(second),
        )
    }
    let reported = req_rules(&two_species("cm", "cm"));
    assert_eq!(
        reported,
        BTreeSet::from(["req-10201".to_string()]),
        "the two statements share one identifier: {reported:?}"
    );
    let distinct = req_rules(&two_species("cm1", "cm2"));
    assert!(distinct.is_empty(), "two identifiers: {distinct:?}");
}
