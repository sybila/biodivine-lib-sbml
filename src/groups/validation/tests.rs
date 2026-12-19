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

/// Two lists of members of different groups that reference one object carry the `sboTerm` the rule
/// compares: two terms of different branches of the ontology are inconsistent, a term and its
/// descendant or two terms of one branch are consistent, and the report names the list that
/// introduced the inconsistency, once per object.
#[test]
fn two_lists_referencing_one_object_must_carry_consistent_sbo_terms() {
    /// Two groups whose lists carry the given terms, each with one member that names the species.
    /// An empty term writes no `sboTerm` attribute at all.
    fn two_groups(term1: &str, term2: &str) -> String {
        let attr = |term: &str| match term {
            "" => String::new(),
            term => format!(r#" sboTerm="{term}""#),
        };
        format!(
            r#"<groups:listOfGroups>
                 <groups:group groups:id="g1" groups:kind="collection">
                   <groups:listOfMembers{a1}>
                     <groups:member groups:idRef="s"/>
                   </groups:listOfMembers>
                 </groups:group>
                 <groups:group groups:id="g2" groups:kind="collection">
                   <groups:listOfMembers{a2}>
                     <groups:member groups:idRef="s"/>
                   </groups:listOfMembers>
                 </groups:group>
               </groups:listOfGroups>"#,
            a1 = attr(term1),
            a2 = attr(term2),
        )
    }
    // SBO:0000003 (participant role) and SBO:0000002 (parameter) stand in different branches: the
    // corpus's own documents for the rule are exactly this pair.
    let inconsistent = groups_rules(&document(&two_groups("SBO:0000003", "SBO:0000002")));
    assert_eq!(
        inconsistent,
        BTreeSet::from(["groups-20312".to_string()]),
        "the two terms of different branches are the report: {inconsistent:?}"
    );
    // The same pair in the other order blames the same list: the second one in the document.
    let other_order = groups_rules(&document(&two_groups("SBO:0000002", "SBO:0000003")));
    assert_eq!(
        other_order,
        BTreeSet::from(["groups-20312".to_string()]),
        "{other_order:?}"
    );
    // SBO:0000044 and SBO:0000045 are two children of one term (mass action rate laws for
    // irreversible reactions, first and second order): the corpus's pass document is this pair,
    // and a term and its descendant are consistent as well (SBO:0000041 above SBO:0000044).
    for (term1, term2) in [
        ("SBO:0000044", "SBO:0000045"),
        ("SBO:0000041", "SBO:0000044"),
        ("SBO:0000003", "SBO:0000003"),
        // The root of the ontology has no ancestry once the root is removed, but two lists that
        // carry the same term agree whatever the term is.
        ("SBO:0000000", "SBO:0000000"),
    ] {
        let consistent = groups_rules(&document(&two_groups(term1, term2)));
        assert!(
            consistent.is_empty(),
            "{term1} and {term2} are consistent: {consistent:?}"
        );
    }
    // A term the ontology does not hold is not compared: the rule cannot establish what its
    // consistency would mean, and reports nothing.
    let unknown = groups_rules(&document(&two_groups("SBO:9999999", "SBO:0000003")));
    assert!(
        unknown.is_empty(),
        "an unknown term is not compared: {unknown:?}"
    );
    // One list without a term and one with: the pair is inconsistent.
    let missing = groups_rules(&document(&two_groups("", "SBO:0000003")));
    assert_eq!(
        missing,
        BTreeSet::from(["groups-20312".to_string()]),
        "a term and no term are not consistent: {missing:?}"
    );
}

/// A list of members that is itself referenced by a member takes part in the comparison through the
/// term it carries: the list that references it must be consistent with it, and a referenced list
/// without a term of its own carries no requirement.
#[test]
fn a_referenced_list_carries_its_own_term_into_the_comparison() {
    /// Two groups: the first's list carries `term1` and is named by the second's member; the
    /// second's list carries `term2`.
    fn referenced(term1: &str, term2: &str) -> String {
        format!(
            r#"<groups:listOfGroups>
                 <groups:group groups:id="g1" groups:kind="collection">
                   <groups:listOfMembers {attr1} groups:id="lom1">
                     <groups:member groups:idRef="s"/>
                   </groups:listOfMembers>
                 </groups:group>
                 <groups:group groups:id="g2" groups:kind="collection">
                   <groups:listOfMembers {attr2} groups:id="lom2">
                     <groups:member groups:idRef="lom1"/>
                   </groups:listOfMembers>
                 </groups:group>
               </groups:listOfGroups>"#,
            attr1 = match term1 {
                "" => String::new(),
                term => format!(r#"sboTerm="{term}""#),
            },
            attr2 = match term2 {
                "" => String::new(),
                term => format!(r#"sboTerm="{term}""#),
            },
        )
    }
    // The corpus's fail-01-04: the referenced list carries SBO:0000003 and the referencing one
    // SBO:0000002.
    let reported = groups_rules(&document(&referenced("SBO:0000003", "SBO:0000002")));
    assert_eq!(
        reported,
        BTreeSet::from(["groups-20312".to_string()]),
        "the referencing list is inconsistent with the referenced one: {reported:?}"
    );
    // The reference the other way round: the referenced list carries no term, and the corpus's
    // pass documents state that no requirement arises.
    let clean = groups_rules(&document(&referenced("", "SBO:0000002")));
    assert!(
        clean.is_empty(),
        "a referenced list without a term carries no requirement: {clean:?}"
    );
    let consistent = groups_rules(&document(&referenced("SBO:0000041", "SBO:0000044")));
    assert!(
        consistent.is_empty(),
        "a descendant is consistent with its ancestor: {consistent:?}"
    );
}

/// A member that names an object by `groups:idRef` and a member that names it by
/// `groups:metaIdRef` name it all the same, so the two lists' terms are compared.
#[test]
fn an_id_reference_and_a_meta_reference_name_the_same_object() {
    let document = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                            xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1"
                            level="3" version="1" groups:required="false">
                         <model>
                           <listOfCompartments>
                             <compartment id="c" constant="true"/>
                           </listOfCompartments>
                           <listOfSpecies>
                             <species id="s" metaid="__s" compartment="c" constant="false"
                                      hasOnlySubstanceUnits="false" boundaryCondition="false"/>
                           </listOfSpecies>
                           <groups:listOfGroups>
                             <groups:group groups:kind="collection">
                               <groups:listOfMembers sboTerm="SBO:0000003">
                                 <groups:member groups:idRef="s"/>
                               </groups:listOfMembers>
                             </groups:group>
                             <groups:group groups:kind="collection">
                               <groups:listOfMembers sboTerm="SBO:0000002">
                                 <groups:member groups:metaIdRef="__s"/>
                               </groups:listOfMembers>
                             </groups:group>
                           </groups:listOfGroups>
                         </model>
                       </sbml>"#;
    let reported = groups_rules(document);
    assert_eq!(
        reported,
        BTreeSet::from(["groups-20312".to_string()]),
        "the two spellings name one object: {reported:?}"
    );
}
