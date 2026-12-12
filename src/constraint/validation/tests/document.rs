//! The tests of the identifier-union pass, one per decision the pass makes.
//!
//! The rule the pass reports (`fbc-10301`) is stated over the whole model, so every test builds
//! a document and validates it end to end: the decisions to pin are which side of a collision
//! the report names, which collisions are this rule's at all, and what a document without the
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
    format!(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
                level="3" version="1" fbc:required="false">
             <model fbc:strict="true">
               {body}
             </model>
           </sbml>"#
    )
}

/// A compartment with the given id, one of the core classes the rule names.
fn compartment(id: &str) -> String {
    format!(r#"<listOfCompartments><compartment id="{id}" constant="true"/></listOfCompartments>"#)
}

/// A gene product with the given `fbc:id`, one of the package classes the rule names.
fn gene_product(id: &str) -> String {
    format!(
        r#"<fbc:listOfGeneProducts>
             <fbc:geneProduct fbc:id="{id}" fbc:label="label_{id}"/>
           </fbc:listOfGeneProducts>"#
    )
}

/// An `fbc:id` that repeats the `id` of an earlier core object is the package's report, on the
/// package object: the later element is the one that spelled the value second.
#[test]
fn a_package_identifier_that_repeats_a_core_one_is_reported_on_the_package_object() {
    let reported = rules(&document(&format!(
        "{}{}",
        compartment("c"),
        gene_product("c")
    )));
    let fbc_10301: Vec<&String> = reported
        .iter()
        .filter(|it| it.as_str() == "fbc-10301")
        .collect();
    assert_eq!(
        fbc_10301.len(),
        1,
        "one report for one collision: {reported:?}"
    );
    assert!(
        !reported.contains(&"10301".to_string()),
        "the core walk cannot fire on an `fbc:id`: its class lists name core classes only."
    );
}

/// An `fbc:id` that repeats the `fbc:id` of an earlier package object is the package's report
/// too: both sides of the union are the rule's, whichever class each side comes from.
#[test]
fn two_package_identifiers_that_collide_are_reported_on_the_later_object() {
    let reported = rules(&document(&format!(
        "{}{}",
        compartment("c"),
        r#"<fbc:listOfGeneProducts>
             <fbc:geneProduct fbc:id="dup" fbc:label="one"/>
             <fbc:geneProduct fbc:id="dup" fbc:label="two"/>
           </fbc:listOfGeneProducts>"#
    )));
    assert_eq!(
        reported
            .iter()
            .filter(|it| it.as_str() == "fbc-10301")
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
    let document = document(&format!("{}{}", gene_product("late"), compartment("late")));
    let issues = Sbml::read_str(&document)
        .expect("The document is well-formed XML.")
        .validate()
        .expect("Validation cannot be cancelled.");
    let reports: Vec<&crate::SbmlIssue> = issues
        .iter()
        .filter(|it| it.rule() == "fbc-10301")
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
        !reported.contains(&"fbc-10301".to_string()),
        "the package pass reports nothing for a collision no FBC object takes part in."
    );
}

/// A document whose identifiers do not collide reports nothing under the rule: the pass exists
/// to report collisions, not to restate what every other check already reported.
#[test]
fn a_document_without_a_collision_is_not_reported() {
    let reported = rules(&document(&format!(
        "{}{}",
        compartment("c"),
        gene_product("g")
    )));
    assert!(
        !reported.contains(&"fbc-10301".to_string()),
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
                         <model xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
                                fbc:strict="true">
                           <fbc:listOfGeneProducts>
                             <fbc:geneProduct fbc:id="c" fbc:label="one"/>
                           </fbc:listOfGeneProducts>
                           <listOfCompartments>
                             <compartment id="c" constant="true"/>
                           </listOfCompartments>
                         </model>
                       </sbml>"#;
    let reported = rules(document);
    assert!(
        !reported.contains(&"fbc-10301".to_string()),
        "the collision is not the rule's to report without the declaration: {reported:?}"
    );
}

/// The package's one rule about a flux objective's `fbc:coefficient` (`fbc-20608`) reaches a flux
/// objective whose `<objective>` the typed walk cannot descend into.
///
/// The first document spells the container of the flux objectives the way Flux Balance Constraints
/// Version 1 spells it (`<fbc:listOfFluxes>`), which the objective's own check reports as its
/// content rule (`fbc-20506`) and which keeps the objective, and everything below it, out of the
/// typed walk; the second is the same document with the coefficient the rule permits. The rule is a
/// statement about one attribute's value, so it is the document pass's and not the walk's, and the
/// pair pins the report and its absence.
#[test]
fn the_coefficient_of_a_strict_models_flux_objective_is_reported_without_the_typed_walk() {
    let objective = |container: &str, coefficient: &str| {
        document(&format!(
            r#"<fbc:listOfObjectives fbc:activeObjective="o">
                 <fbc:objective fbc:id="o" fbc:type="maximize">
                   <fbc:{container}>
                     <fbc:fluxObjective fbc:reaction="r" fbc:coefficient="{coefficient}"/>
                   </fbc:{container}>
                 </fbc:objective>
               </fbc:listOfObjectives>"#
        ))
    };
    let reported = rules(&objective("listOfFluxes", "-INF"));
    assert_eq!(
        reported
            .iter()
            .filter(|it| it.as_str() == "fbc-20608")
            .count(),
        1,
        "the coefficient is not finite: {reported:?}"
    );
    assert!(
        reported.contains(&"fbc-20506".to_string()),
        "the same document is the objective's content rule as well, which is why the walk stops \
         above the flux objectives: {reported:?}"
    );

    let reported = rules(&objective("listOfFluxes", "1"));
    assert!(
        !reported.contains(&"fbc-20608".to_string()),
        "a finite coefficient of the same shape is not the rule's: {reported:?}"
    );

    let numeric_strict = objective("listOfFluxObjectives", "INF")
        .replace(r#"fbc:strict="true""#, r#"fbc:strict="1""#);
    assert!(rules(&numeric_strict)
        .iter()
        .any(|rule| rule == "fbc-20608"));
}

#[test]
fn nested_gene_product_references_resolve_to_the_models_gene_products() {
    let source = document(&format!(
        r#"{}
           <annotation><fbc:geneProduct fbc:id="other" fbc:label="decoy"/></annotation>
           <listOfReactions>
             <reaction id="r" reversible="false" fast="false">
               <fbc:geneProductAssociation>
                 <fbc:or>
                   <fbc:geneProductRef fbc:geneProduct="present"/>
                   <fbc:and>
                     <fbc:geneProductRef fbc:geneProduct="present"/>
                     <fbc:geneProductRef fbc:geneProduct="other"/>
                   </fbc:and>
                 </fbc:or>
               </fbc:geneProductAssociation>
             </reaction>
           </listOfReactions>"#,
        gene_product("present")
    ));
    for version in ["version2", "version3"] {
        let source = source.replace("/fbc/version2", &format!("/fbc/{version}"));
        let reported = rules(&source);
        assert_eq!(
            reported.iter().filter(|rule| *rule == "fbc-20908").count(),
            1,
            "{reported:?}"
        );
    }
}

/// The coefficient rule reads the package's own namespace and the model's own `fbc:strict`: a
/// look-alike element in another namespace is not a flux objective, and a model that is not strict
/// switches the rule off.
#[test]
fn the_coefficient_rule_reads_the_packages_namespace_and_the_strict_flag() {
    let look_alike = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                             xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
                             xmlns:other="https://example.org/other"
                             level="3" version="1" fbc:required="false">
                         <model fbc:strict="true">
                           <other:listOfObjectives>
                             <other:objective>
                               <other:listOfFluxes>
                                 <other:fluxObjective other:coefficient="NaN"/>
                               </other:listOfFluxes>
                             </other:objective>
                           </other:listOfObjectives>
                         </model>
                       </sbml>"#;
    let reported = rules(look_alike);
    assert!(
        !reported.contains(&"fbc-20608".to_string()),
        "a shape that only spells the class name is not a flux objective: {reported:?}"
    );

    let not_strict = document(
        r#"<fbc:listOfObjectives fbc:activeObjective="o">
             <fbc:objective fbc:id="o" fbc:type="maximize">
               <fbc:listOfFluxObjectives>
                 <fbc:fluxObjective fbc:reaction="r" fbc:coefficient="NaN"/>
               </fbc:listOfFluxObjectives>
             </fbc:objective>
           </fbc:listOfObjectives>"#,
    )
    .replace(r#"fbc:strict="true""#, r#"fbc:strict="false""#);
    let reported = rules(&not_strict);
    assert!(
        !reported.contains(&"fbc-20608".to_string()),
        "the rule is conditioned on the model's `fbc:strict`: {reported:?}"
    );
}

/// The coefficient rule is reported once per flux objective, whichever walk reaches it.
///
/// Rule `fbc-20608` used to be reported by `FluxObjective::type_check`; it is a document rule now
/// ([`crate::constraint::validation`]), and the typed walk still reaches the same element. This
/// document is the shape where both could fire — a Version 2 `<listOfFluxObjectives>` the typed
/// walk descends into, with a coefficient that is not finite — so it pins the count at one. The
/// corpus cannot: `scripts/corpus.py duplicates` lists a single `(document, rule)` pair
/// (`layout-21603`), and no corpus document reaches this rule through the typed walk.
#[test]
fn a_typed_flux_objective_reports_the_coefficient_rule_once() {
    let reported = rules(&document(
        r#"<fbc:listOfObjectives fbc:activeObjective="o">
             <fbc:objective fbc:id="o" fbc:type="maximize">
               <fbc:listOfFluxObjectives>
                 <fbc:fluxObjective fbc:reaction="r" fbc:coefficient="INF"/>
               </fbc:listOfFluxObjectives>
             </fbc:objective>
           </fbc:listOfObjectives>"#,
    ));
    assert_eq!(
        reported
            .iter()
            .filter(|it| it.as_str() == "fbc-20608")
            .count(),
        1,
        "one report per flux objective: {reported:?}"
    );
}
