//! The tests of the cross-object rules, one per behaviour the pass adds to the tables.
//!
//! The end-to-end tests of the package ([`crate::groups`]) already pin one document per wired rule;
//! these are the cases in which the pass has a choice to make rather than a rule to report: whether
//! it runs at all, which objects a member may name, and how many reports one circular reference
//! produces.

use crate::Sbml;
use std::collections::BTreeSet;

/// The groups rules a document reports, as a sorted set.
fn groups_rules(document: &str) -> BTreeSet<String> {
    Sbml::read_str(document)
        .expect("The document is well-formed XML.")
        .validate()
        .expect("Validation cannot be cancelled.")
        .into_iter()
        .map(|issue| issue.rule().to_string())
        .filter(|rule| rule.starts_with("groups-"))
        .collect()
}

/// A Level 3 Version 1 document with the given body inside its model, declaring the package.
fn document(body: &str) -> String {
    format!(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1"
                level="3" version="1" groups:required="false">
             <model>
               <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
               <listOfSpecies>
                 <species id="s" compartment="c" constant="false"
                          hasOnlySubstanceUnits="false" boundaryCondition="false"/>
               </listOfSpecies>
               {body}
             </model>
           </sbml>"#
    )
}

/// A group whose single list has one member that refers to `reference`.
fn one_member(reference: &str) -> String {
    format!(
        r#"<groups:listOfGroups>
             <groups:group groups:kind="collection">
               <groups:listOfMembers>
                 <groups:member {reference}/>
               </groups:listOfMembers>
             </groups:group>
           </groups:listOfGroups>"#
    )
}

/// The pass reports nothing for a document that does not declare the package, even when the
/// document carries an element in its namespace: the crate's package resolution starts at the root,
/// and an undeclared namespace has no groups content the crate can read.
#[test]
fn a_document_that_does_not_declare_the_package_is_not_checked() {
    let document = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                            level="3" version="1">
                         <model/>
                       </sbml>"#;
    assert!(groups_rules(document).is_empty());
}

/// The pass reads the model of the document, not a foreign element that spells its tag the same
/// way: a stray `<foo:model>` before the real `<model>` is the type check's report (core rule
/// 10102), and it does not shadow the model whose groups content the rules are about.
#[test]
fn a_foreign_element_spelled_like_a_model_does_not_shadow_the_model() {
    let body = r#"<groups:listOfGroups>
                    <groups:group groups:kind="collection">
                      <groups:listOfMembers>
                        <groups:member groups:idRef="dangling"/>
                      </groups:listOfMembers>
                    </groups:group>
                  </groups:listOfGroups>"#;
    let document = format!(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1"
                xmlns:foo="http://anything"
                level="3" version="1" groups:required="false">
             <foo:model/>
             <model>
               {body}
             </model>
           </sbml>"#
    );
    let rules = groups_rules(&document);
    assert!(
        rules.contains("groups-20405"),
        "the real model's members are the pass's business, not the stray element's: {rules:?}"
    );
}

/// The member of a group may name any object of the model, including one of a package this crate
/// models: the rule says "an existing `SBase` object", not "an object of the core".
#[test]
fn a_member_may_name_an_object_of_another_modelled_package() {
    // The interesting case is a package object whose identifier is in the SId namespace of the
    // model, which is what an FBC gene product carries.
    let body = format!(
        r#"<listOfGeneProducts><geneProduct fbc:id="gp" fbc:label="gp"/></listOfGeneProducts>
           {}"#,
        one_member(r#"groups:idRef="gp""#)
    );
    let document = document(&body)
        .replace(
            r#"xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1""#,
            r#"xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1"
                xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2" fbc:required="false""#,
        )
        .replace(r#"<model>"#, r#"<model fbc:strict="true">"#);
    let rules = groups_rules(&document);
    assert!(
        !rules.contains("groups-20405"),
        "a package identifier of the model resolves: {rules:?}"
    );
}

/// A member may name an object of a package this crate does not model: the rule says "an existing
/// `SBase` object", and an object of another package is one. Reading only the modelled namespaces
/// would report this document, which the rule permits. The object named here is a spatial
/// coordinate component, an element of a package the crate leaves to the reader; the Spatial
/// specification puts its identifier in a namespace of the package's own rather than in the model's
/// `SId` namespace, and the rule does not ask which namespace the identifier of the named object
/// falls in.
#[test]
fn a_member_may_name_an_object_of_an_unmodelled_package() {
    let body = format!(
        r#"<spatial:listOfCoordinateComponents>
             <spatial:coordinateComponent spatial:id="cc"/>
           </spatial:listOfCoordinateComponents>
           {}"#,
        one_member(r#"groups:idRef="cc""#)
    );
    let document = document(&body)
        .replace(
            r#"xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1""#,
            r#"xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1"
                 xmlns:spatial="http://www.sbml.org/sbml/level3/version1/spatial/version1""#,
        )
        .replace(
            r#"groups:required="false">"#,
            r#"groups:required="false" spatial:required="true">"#,
        );
    let rules = groups_rules(&document);
    assert!(
        !rules.contains("groups-20405"),
        "an object of a package the crate does not model is an SBase object: {rules:?}"
    );
    // The reverse direction is unchanged: a reference no object of the document defines is reported.
    let missing = document.replace(r#"groups:idRef="cc""#, r#"groups:idRef="nothing""#);
    assert!(groups_rules(&missing).contains("groups-20405"));
}

/// One circular reference is one report, however many members of the cycle the search starts from.
#[test]
fn one_cycle_is_reported_once() {
    let body = r#"<groups:listOfGroups>
                    <groups:group groups:id="g" groups:kind="collection">
                      <groups:listOfMembers groups:id="l">
                        <groups:member groups:id="m" groups:idRef="g"/>
                      </groups:listOfMembers>
                    </groups:group>
                  </groups:listOfGroups>"#;
    let document = Sbml::read_str(&document(body)).expect("A well-formed document.");
    let issues = document.validate().expect("Validation is not cancelled.");
    let reported = issues
        .iter()
        .filter(|issue| issue.rule() == "groups-20313")
        .count();
    assert_eq!(reported, 1, "{issues:?}");
}

/// The identifier rule reports a conflict only where a groups identifier takes part: two core
/// identifiers that collide are the core rule's report.
#[test]
fn a_conflict_between_two_core_identifiers_is_not_a_groups_report() {
    let body = format!(
        r#"{}<listOfParameters><parameter id="c" constant="true"/></listOfParameters>"#,
        one_member(r#"groups:idRef="s""#)
    );
    let rules = groups_rules(&document(&body));
    assert!(!rules.contains("groups-10301"), "{rules:?}");
}
