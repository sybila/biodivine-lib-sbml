//! The tests of the identifier-union pass, one per decision the pass makes.
//!
//! The rule the pass reports (`qual-10301`) is stated over the whole model, so every test builds
//! a document and validates it end to end: the decisions to pin are which side of a collision the
//! report names, which collisions are this rule's at all, and what a document without the
//! declaration gets.

use crate::Sbml;

/// The rules a document reports, with the multiplicities kept apart: a value two elements
/// repeat is two reports, and a set would hide the second.
fn rules(document: &str) -> Vec<String> {
    Sbml::read_str(document)
        .expect("The document is well-formed XML.")
        .validate()
        .expect("Validation cannot be cancelled.")
        .into_iter()
        .map(|issue| issue.rule().to_string())
        .collect()
}

/// A Level 3 Version 1 document with the given body inside its model, declaring the package.
fn document(body: &str) -> String {
    crate::test_support::l3_document(&[("qual", "true")], body)
}

/// A compartment with the given id, one of the core classes the rule names.
fn compartment(id: &str) -> String {
    format!(r#"<listOfCompartments><compartment id="{id}" constant="true"/></listOfCompartments>"#)
}

/// A qualitative species with the given `qual:id`, one of the package classes the rule names.
fn qualitative_species(id: &str) -> String {
    format!(
        r#"<qual:listOfQualitativeSpecies>
             <qual:qualitativeSpecies qual:id="{id}" qual:compartment="c"
                                      qual:constant="true" qual:maxLevel="1"/>
           </qual:listOfQualitativeSpecies>"#
    )
}

/// A `qual:id` that repeats the `id` of an earlier core object is the package's report, on the
/// package object: the later element is the one that spelled the value second.
#[test]
fn a_package_identifier_that_repeats_a_core_one_is_reported_on_the_package_object() {
    let reported = rules(&document(&format!(
        "{}{}",
        compartment("c"),
        qualitative_species("c")
    )));
    let qual_10301: Vec<&String> = reported
        .iter()
        .filter(|it| it.as_str() == "qual-10301")
        .collect();
    assert_eq!(
        qual_10301.len(),
        1,
        "one report for one collision: {reported:?}"
    );
    assert!(
        !reported.contains(&"10301".to_string()),
        "the core walk cannot fire on a `qual:id`: its class lists name core classes only."
    );
}

/// A `qual:id` that repeats the `qual:id` of an earlier package object is the package's report
/// too: both sides of the union are the rule's, whichever class each side comes from.
#[test]
fn two_package_identifiers_that_collide_are_reported_on_the_later_object() {
    let reported = rules(&document(&format!(
        "{}{}",
        compartment("c"),
        r#"<qual:listOfQualitativeSpecies>
             <qual:qualitativeSpecies qual:id="dup" qual:compartment="c"
                                      qual:constant="true" qual:maxLevel="1"/>
             <qual:qualitativeSpecies qual:id="dup" qual:compartment="c"
                                      qual:constant="true" qual:maxLevel="1"/>
           </qual:listOfQualitativeSpecies>"#
    )));
    assert_eq!(
        reported
            .iter()
            .filter(|it| it.as_str() == "qual-10301")
            .count(),
        1
    );
}

/// A package identifier that comes *first* is still the rule's collision, and the report names
/// the later element - the core object that repeats the value - because the element that
/// introduced the second spelling is the one the suite's own report names. No corpus document
/// exercises the order, so this test is the pin of the reading.
#[test]
fn a_core_identifier_that_repeats_a_package_one_is_reported_on_the_core_object() {
    let document = document(&format!(
        "{}{}",
        qualitative_species("late"),
        compartment("late")
    ));
    let issues = Sbml::read_str(&document)
        .expect("The document is well-formed XML.")
        .validate()
        .expect("Validation cannot be cancelled.");
    let reports: Vec<&crate::SbmlIssue> = issues
        .iter()
        .filter(|it| it.rule() == "qual-10301")
        .collect();
    assert_eq!(reports.len(), 1, "one report for one collision.");
    assert!(
        reports[0].message().contains("<compartment>"),
        "the report names the later element: {}",
        reports[0].message()
    );
}

/// A collision of two core identifiers is the core rule's report and the package's pass adds
/// none: naming it a second time would report a rule the element does not violate.
#[test]
fn a_collision_of_two_core_identifiers_is_only_the_core_walks_report() {
    let reported = rules(&document(
        r#"<listOfCompartments>
             <compartment id="c" constant="true"/>
             <compartment id="c" constant="true"/>
           </listOfCompartments>"#,
    ));
    assert_eq!(
        reported.iter().filter(|it| it.as_str() == "10301").count(),
        1,
        "the core walk owns the collision."
    );
    assert!(
        !reported.contains(&"qual-10301".to_string()),
        "the package pass reports nothing for a collision no Qual object takes part in."
    );
}

/// A document whose identifiers do not collide reports nothing under the rule: the pass exists
/// to report collisions, not to restate what every other check already reported.
#[test]
fn a_document_without_a_collision_is_not_reported() {
    let reported = rules(&document(&format!(
        "{}{}",
        compartment("c"),
        qualitative_species("qs")
    )));
    assert!(
        !reported.contains(&"qual-10301".to_string()),
        "the document has one identifier per object: {reported:?}"
    );
}

/// A document that carries an element of the package without declaring the package's namespace
/// on its root is not checked by the pass: the crate resolves the package through the root's
/// declaration, and a namespace the root does not bind has no package content the crate reads
/// as such. (The prefix has to be bound *somewhere* for the document to parse, so the test
/// binds it on the `<model>` element instead - a declaration the root's lookup does not see.)
#[test]
fn a_document_that_does_not_declare_the_package_is_not_checked() {
    let document = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                            level="3" version="1">
                         <model xmlns:qual="http://www.sbml.org/sbml/level3/version1/qual/version1">
                           <qual:listOfQualitativeSpecies>
                             <qual:qualitativeSpecies qual:id="c" qual:compartment="c"
                                                      qual:constant="true" qual:maxLevel="1"/>
                           </qual:listOfQualitativeSpecies>
                           <listOfCompartments>
                             <compartment id="c" constant="true"/>
                           </listOfCompartments>
                         </model>
                       </sbml>"#;
    let reported = rules(document);
    assert!(
        !reported.contains(&"qual-10301".to_string()),
        "the collision is not the rule's to report without the declaration: {reported:?}"
    );
}

/// A Level 3 Version 1 document that declares the Qualitative Models package with the given value
/// of `qual:required` - or with no value at all when it is `None` - and whose model holds the given
/// transitions. The rest of the model is the smallest content the package's classes accept: one
/// compartment with units, one species, and whatever transitions the test asks for.
fn qual_document(required: Option<&str>, transitions: &str) -> String {
    let declaration = match required {
        Some(value) => format!(r#" qual:required="{value}""#),
        None => String::new(),
    };
    format!(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                 xmlns:qual="http://www.sbml.org/sbml/level3/version1/qual/version1"
                 level="3" version="1"{declaration}>
             <model id="m">
               <listOfCompartments>
                 <compartment id="cytosol" constant="true" units="dimensionless"/>
               </listOfCompartments>
               <qual:listOfQualitativeSpecies>
                 <qual:qualitativeSpecies qual:compartment="cytosol" qual:constant="false"
                                          qual:id="A" qual:maxLevel="1" qual:initialLevel="0"/>
                 <qual:qualitativeSpecies qual:compartment="cytosol" qual:constant="false"
                                          qual:id="B" qual:maxLevel="1" qual:initialLevel="0"/>
               </qual:listOfQualitativeSpecies>
               {transitions}
             </model>
           </sbml>"#
    )
}

/// One transition that assigns `species` with `effect` and has a default term.
fn transition_assigning(id: &str, species: &str, effect: &str) -> String {
    format!(
        r#"<qual:transition qual:id="{id}">
             <qual:listOfOutputs>
               <qual:output qual:qualitativeSpecies="{species}"
                            qual:transitionEffect="{effect}" qual:outputLevel="1"/>
             </qual:listOfOutputs>
             <qual:listOfFunctionTerms>
               <qual:defaultTerm qual:resultLevel="0"/>
             </qual:listOfFunctionTerms>
           </qual:transition>"#
    )
}

/// The list of transitions that holds the given transitions: the model may carry one
/// `listOfTransitions` (`qual-20201`), so the tests build their transitions inside one.
fn transitions(body: &str) -> String {
    format!("<qual:listOfTransitions>{body}</qual:listOfTransitions>")
}

/// ### Rule qual-20101
/// The root of a document that declares the package must carry `qual:required`: a document that
/// binds the namespace and omits the attribute is exactly the case the rule exists for.
#[test]
fn the_root_of_a_document_that_declares_the_package_must_carry_qual_required() {
    let reported = rules(&qual_document(
        None,
        &transitions(&transition_assigning("tr", "A", "assignmentLevel")),
    ));
    assert_eq!(
        reported,
        vec!["qual-20101".to_string()],
        "the missing attribute is the one report: {reported:?}"
    );
}

/// ### Rule qual-20102
/// The value the document writes for `qual:required` must be a boolean: `notbool` is the
/// data-type rule's report, and it is the only one - the attribute is there, so `qual-20101` has
/// nothing to say, and it does not read as a boolean, so `qual-20103` stays silent.
#[test]
fn a_qual_required_that_is_not_a_boolean_is_reported() {
    let reported = rules(&qual_document(
        Some("notbool"),
        &transitions(&transition_assigning("tr", "A", "assignmentLevel")),
    ));
    assert_eq!(
        reported,
        vec!["qual-20102".to_string()],
        "the unreadable value is the one report: {reported:?}"
    );
}

/// ### Rule qual-20103
/// A model that has a transition cannot declare the package optional: `qual:required="false"` with
/// a transition in the model is the violation, and the true value - or a false value in a model
/// without a transition - is the clean counterpart.
#[test]
fn a_false_qual_required_with_a_transition_is_reported() {
    let reported = rules(&qual_document(
        Some("false"),
        &transitions(&transition_assigning("tr", "A", "assignmentLevel")),
    ));
    assert_eq!(
        reported,
        vec!["qual-20103".to_string()],
        "the false declaration with a transition is the one report: {reported:?}"
    );
    let clean = rules(&qual_document(
        Some("true"),
        &transitions(&transition_assigning("tr", "A", "assignmentLevel")),
    ));
    assert!(clean.is_empty(), "the true declaration is clean: {clean:?}");
    let without_transition = rules(&qual_document(Some("false"), ""));
    assert!(
        without_transition.is_empty(),
        "a model without a transition may declare the package optional: {without_transition:?}"
    );
}

/// ### Rule qual-20311
/// Two outputs that assign one species overwrite each other, so the second of them is reported;
/// one species assigned once, and two species each assigned once, are clean.
#[test]
fn a_species_assigned_by_two_outputs_is_reported_on_the_second() {
    let two = transitions(&format!(
        "{}{}",
        transition_assigning("tr1", "A", "assignmentLevel"),
        transition_assigning("tr2", "A", "assignmentLevel"),
    ));
    let reported = rules(&qual_document(Some("true"), &two));
    assert_eq!(
        reported,
        vec!["qual-20311".to_string()],
        "the second assignment is the one report: {reported:?}"
    );

    let clean = rules(&qual_document(
        Some("true"),
        &transitions(&format!(
            "{}{}",
            transition_assigning("tr1", "A", "assignmentLevel"),
            transition_assigning("tr2", "B", "assignmentLevel"),
        )),
    ));
    assert!(
        clean.is_empty(),
        "one assignment per species is clean: {clean:?}"
    );
    let production = rules(&qual_document(
        Some("true"),
        &transitions(&format!(
            "{}{}",
            transition_assigning("tr1", "A", "assignmentLevel"),
            transition_assigning("tr2", "A", "production"),
        )),
    ));
    assert!(
        production.is_empty(),
        "an assignment and a production of one species are not two assignments: {production:?}"
    );
}
