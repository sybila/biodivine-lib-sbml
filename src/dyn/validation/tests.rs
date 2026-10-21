//! The firing tests of the Dynamic Structures rules.
//!
//! Every rule this crate reports under its own id has a document that violates it here, and each
//! test answers the same three questions: the report carries the id the specification gives the rule,
//! it carries it once, and no other rule of the package reports on the same document. Two rules are
//! reported together with another when a value violates both of their requirements (an identifier
//! that is malformed names no object either), and those tests state the pair.
//!
//! The documents are built in the tests rather than read from `test-inputs/`, because a document that
//! violates exactly one rule is deliberately invalid and there is nothing to copy. The documents that
//! *are* valid are the four in `test-inputs/dyn/`, and `crate::r#dyn::tests` reads them.
//!
//! The specification's two examples exercise neither `spatialComponent` nor `metaIdRef`, so every
//! test of the spatial half and of the second reference builds its own document.
use crate::{Sbml, SbmlIssue};

/// The core namespace of the documents the tests build.
const CORE: &str = "http://www.sbml.org/sbml/level3/version1/core";
/// The namespace of the package, as the documents declare it.
const DYN: &str = "http://www.sbml.org/sbml/level3/version1/dyn/version1";

/// A document that declares the package with `required="true"`, one compartment and two parameters
/// (one of them constant), holding `body` in its model.
fn document(body: &str) -> String {
    format!(
        r#"<sbml xmlns="{CORE}" level="3" version="1" xmlns:dyn="{DYN}" dyn:required="true">
             <model id="m">
               <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
               <listOfParameters>
                 <parameter id="p" value="1" constant="false"/>
                 <parameter id="k" value="1" constant="true"/>
               </listOfParameters>
               {body}
             </model>
           </sbml>"#
    )
}

/// A document like [`document`], whose one compartment holds `children`.
///
/// The compartment of [`document`] is empty, so a test that gives the compartment children of its
/// own uses this builder rather than a second `listOfCompartments` in the body (a second list is a
/// duplicate child of the model, and the model's type check then stops the walk before the rules of
/// the compartment are read).
fn document_with_compartment(children: &str) -> String {
    format!(
        r#"<sbml xmlns="{CORE}" level="3" version="1" xmlns:dyn="{DYN}" dyn:required="true">
             <model id="m">
               <listOfCompartments>
                 <compartment id="c" constant="true">{children}</compartment>
               </listOfCompartments>
               <listOfParameters>
                 <parameter id="p" value="1" constant="false"/>
                 <parameter id="k" value="1" constant="true"/>
               </listOfParameters>
             </model>
           </sbml>"#
    )
}

/// A document with `declarations` on the root instead of the package declaration.
fn document_with_root(declarations: &str) -> String {
    format!(
        r#"<sbml xmlns="{CORE}" level="3" version="1" {declarations}>
             <model id="m">
               <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
             </model>
           </sbml>"#
    )
}

/// An event whose trigger is a formula, holding `children` as its dynamic-structures children.
fn event(attributes: &str, children: &str) -> String {
    format!(
        r#"<listOfEvents>
             <event useValuesFromTriggerTime="true" {attributes}>
               <trigger initialValue="false" persistent="true">
                 <math xmlns="http://www.w3.org/1998/Math/MathML">
                   <apply><lt/><ci> p </ci><cn> 2 </cn></apply>
                 </math>
               </trigger>
               {children}
             </event>
           </listOfEvents>"#
    )
}

/// One `dynElement` with the given attributes.
fn dyn_element(attributes: &str) -> String {
    format!(r#"<dyn:listOfDynElements><dyn:dynElement {attributes}/></dyn:listOfDynElements>"#)
}

/// One `spatialComponent` with the given attributes.
fn spatial_component(attributes: &str) -> String {
    format!(
        r#"<dyn:listOfSpatialComponents><dyn:spatialComponent {attributes}/></dyn:listOfSpatialComponents>"#
    )
}

/// The issues of a document.
fn issues_of(text: &str) -> Vec<SbmlIssue> {
    Sbml::read_str(text)
        .expect("The test document is well-formed XML.")
        .validate()
        .expect("Validation cannot be cancelled here.")
}

/// The ids of the package's rules that the document reports, in report order.
fn dyn_rules_of(text: &str) -> Vec<String> {
    issues_of(text)
        .into_iter()
        .filter(|it| it.rule().starts_with("dyn-"))
        .map(|it| it.rule().to_string())
        .collect()
}

/// Asserts that the document reports `rule`, once, and no other rule of the package.
fn assert_fires(rule: &str, text: &str) {
    assert_eq!(
        dyn_rules_of(text),
        vec![rule.to_string()],
        "The document should report {rule} and nothing else of the package."
    );
}

/// Asserts that the document reports exactly `rules`, once each, and no other rule of the package.
fn assert_fires_all(rules: &[&str], text: &str) {
    let mut expected = rules.iter().map(|it| it.to_string()).collect::<Vec<_>>();
    expected.sort();
    let mut reported = dyn_rules_of(text);
    reported.sort();
    assert_eq!(reported, expected);
}

/// Asserts that the document reports no rule of the package.
fn assert_silent(text: &str) {
    assert_eq!(
        dyn_rules_of(text),
        Vec::<String>::new(),
        "The document should report no rule of the package."
    );
}

#[test]
fn the_presence_of_the_required_attribute_is_reported() {
    assert_fires(
        "dyn-10201",
        &document_with_root(&format!(r#"xmlns:dyn="{DYN}""#)),
    );
}

#[test]
fn a_required_attribute_that_is_not_a_boolean_is_reported_as_a_type_violation() {
    assert_fires(
        "dyn-10202",
        &document_with_root(&format!(r#"xmlns:dyn="{DYN}" dyn:required="maybe""#)),
    );
}

#[test]
fn a_required_attribute_that_is_false_is_reported_as_a_value_violation() {
    // `1` is a legal boolean and a legal `true`, so it belongs to neither report; `false` and `0`
    // are the two values the rule refuses.
    for value in ["false", "0"] {
        assert_fires(
            "dyn-10203",
            &document_with_root(&format!(r#"xmlns:dyn="{DYN}" dyn:required="{value}""#)),
        );
    }
    assert_silent(&document_with_root(&format!(
        r#"xmlns:dyn="{DYN}" dyn:required="1""#
    )));
}

#[test]
fn an_attribute_the_package_does_not_permit_on_an_event_is_reported() {
    assert_fires(
        "dyn-20201",
        &document(&event(r#"dyn:applyToAll="true" dyn:foo="1""#, "")),
    );
}

#[test]
fn an_apply_to_all_that_is_not_a_boolean_is_reported() {
    assert_fires(
        "dyn-20202",
        &document(&event(r#"dyn:applyToAll="yes""#, "")),
    );
}

#[test]
fn a_second_list_of_dyn_elements_on_one_event_is_reported() {
    let body = event(
        "",
        &format!(
            "{}{}",
            dyn_element(r#"dyn:idRef="p""#),
            dyn_element(r#"dyn:idRef="k""#)
        ),
    );
    assert_fires("dyn-20203", &document(&body));
}

#[test]
fn a_list_of_dyn_elements_that_holds_another_element_is_reported() {
    let body = event(
        "",
        r#"<dyn:listOfDynElements><parameter id="q" constant="false"/></dyn:listOfDynElements>"#,
    );
    assert_fires("dyn-20205", &document(&body));
}

#[test]
fn the_attributes_a_list_of_dyn_elements_permits_are_reported_in_both_halves() {
    // The core half and the package half are one rule, and the two reports are the two halves.
    let core = event("", r#"<dyn:listOfDynElements id="bad"/>"#);
    assert_fires("dyn-20206", &document(&core));
    let package = event("", r#"<dyn:listOfDynElements dyn:id="bad"/>"#);
    assert_fires("dyn-20206", &document(&package));
}

#[test]
fn a_core_attribute_on_a_dyn_element_is_reported() {
    // `dyn:idRef` is a permitted attribute of the package, so the document is otherwise valid; the
    // unprefixed `id` is the core attribute the rule refuses.
    assert_fires(
        "dyn-20301",
        &document(&event("", &dyn_element(r#"id="bad" dyn:idRef="p""#))),
    );
}

#[test]
fn a_dyn_element_that_names_nothing_or_two_objects_is_reported() {
    assert_fires("dyn-20302", &document(&event("", &dyn_element(""))));
    // Two references at once, and the `metaid` names nothing either: the pair is the sum rule and
    // the resolution rule.
    assert_fires_all(
        &["dyn-20302", "dyn-20307"],
        &document(&event(
            "",
            &dyn_element(r#"dyn:idRef="p" dyn:metaIdRef="m1""#),
        )),
    );
}

#[test]
fn an_attribute_the_package_does_not_permit_on_a_dyn_element_is_reported() {
    assert_fires(
        "dyn-20302",
        &document(&event("", &dyn_element(r#"dyn:idRef="p" dyn:foo="1""#))),
    );
}

#[test]
fn a_core_child_of_a_dyn_element_is_reported() {
    let body = event(
        "",
        r#"<dyn:listOfDynElements><dyn:dynElement dyn:idRef="p">
             <parameter id="q" constant="false"/>
           </dyn:dynElement></dyn:listOfDynElements>"#,
    );
    assert_fires("dyn-20303", &document(&body));
}

#[test]
fn a_dyn_child_of_a_dyn_element_is_reported_under_the_core_rule() {
    // No rule of the appendix states which elements of the package a `dynElement` may contain, so
    // the report names core rule 10102 rather than `dyn-20303`, whose text is about the core
    // namespace.
    let body = event(
        "",
        r#"<dyn:listOfDynElements><dyn:dynElement dyn:idRef="p">
             <dyn:dynElement dyn:idRef="k"/>
           </dyn:dynElement></dyn:listOfDynElements>"#,
    );
    let text = document(&body);
    assert!(
        !dyn_rules_of(&text).contains(&"dyn-20303".to_string()),
        "dyn-20303 is about the core namespace: {:?}",
        dyn_rules_of(&text)
    );
    assert!(
        issues_of(&text).iter().any(|it| it.rule() == "10102"),
        "the stray package child is reported under core rule 10102: {:?}",
        issues_of(&text)
            .iter()
            .map(|it| it.rule())
            .collect::<Vec<_>>()
    );
}

#[test]
fn a_reference_whose_syntax_is_wrong_is_reported() {
    // Two requirements fail together: `1bad` is not an `SIdRef` (`dyn-20304`), and it names no object
    // of the model (`dyn-20306`).
    assert_fires_all(
        &["dyn-20304", "dyn-20306"],
        &document(&event("", &dyn_element(r#"dyn:idRef="1bad""#))),
    );
}

#[test]
fn a_meta_id_reference_whose_syntax_is_wrong_is_reported() {
    // The same pair: an XML `ID` cannot begin with a digit (`dyn-20305`), and no object carries it
    // (`dyn-20307`).
    assert_fires_all(
        &["dyn-20305", "dyn-20307"],
        &document(&event("", &dyn_element(r#"dyn:metaIdRef="1bad""#))),
    );
}

#[test]
fn a_reference_to_an_object_the_model_does_not_have_is_reported() {
    assert_fires(
        "dyn-20306",
        &document(&event("", &dyn_element(r#"dyn:idRef="nope""#))),
    );
}

#[test]
fn a_meta_id_reference_to_a_metaid_the_model_does_not_have_is_reported() {
    assert_fires(
        "dyn-20307",
        &document(&event("", &dyn_element(r#"dyn:metaIdRef="nope""#))),
    );
}

#[test]
fn a_meta_id_reference_to_a_metaid_the_model_has_is_accepted() {
    let body = format!(
        r#"<listOfParameters><parameter id="p" value="1" constant="false" metaid="m1"/></listOfParameters>{}"#,
        event("", &dyn_element(r#"dyn:metaIdRef="m1""#))
    );
    assert_silent(&document(&body));
}

#[test]
fn a_second_spatial_list_on_one_compartment_is_reported() {
    let children = format!(
        "{}{}",
        spatial_component(r#"dyn:spatialIndex="cartesianX" dyn:variable="p""#),
        spatial_component(r#"dyn:spatialIndex="cartesianY" dyn:variable="p""#)
    );
    assert_fires("dyn-20401", &document_with_compartment(&children));
}

#[test]
fn an_empty_spatial_list_is_reported() {
    assert_fires(
        "dyn-20402",
        &document_with_compartment("<dyn:listOfSpatialComponents/>"),
    );
}

#[test]
fn a_spatial_list_that_holds_another_element_is_reported() {
    let children = r#"<dyn:listOfSpatialComponents><parameter id="q" constant="false"/></dyn:listOfSpatialComponents>"#;
    // The list holds no `spatialComponent` either, so the container is empty as well.
    assert_fires_all(
        &["dyn-20402", "dyn-20403"],
        &document_with_compartment(children),
    );
}

#[test]
fn the_attributes_a_spatial_list_permits_are_reported_in_both_halves() {
    // Each container is empty as well, so the pair with `dyn-20402` is what the document reports.
    let core = r#"<dyn:listOfSpatialComponents id="bad"/>"#;
    assert_fires_all(
        &["dyn-20402", "dyn-20404"],
        &document_with_compartment(core),
    );
    let package = r#"<dyn:listOfSpatialComponents dyn:id="bad"/>"#;
    assert_fires_all(
        &["dyn-20402", "dyn-20404"],
        &document_with_compartment(package),
    );
}

#[test]
fn a_spatial_component_without_one_of_its_required_attributes_is_reported() {
    assert_fires(
        "dyn-20501",
        &document_with_compartment(&spatial_component(r#"dyn:variable="p""#)),
    );
    assert_fires(
        "dyn-20501",
        &document_with_compartment(&spatial_component(r#"dyn:spatialIndex="cartesianX""#)),
    );
}

#[test]
fn an_attribute_the_package_does_not_permit_on_a_spatial_component_is_reported() {
    assert_fires(
        "dyn-20501",
        &document_with_compartment(&spatial_component(
            r#"dyn:spatialIndex="cartesianX" dyn:variable="p" dyn:foo="1""#,
        )),
    );
}

#[test]
fn a_core_attribute_on_a_spatial_component_is_reported_under_the_core_rule() {
    // Rule `dyn-20502` grants `metaid` and `sboTerm` and states no prohibition, so the element table
    // refuses the attribute under core rule 10102 (the module page has the table).
    let text = document_with_compartment(&spatial_component(
        r#"id="bad" dyn:spatialIndex="cartesianX" dyn:variable="p""#,
    ));
    assert!(
        !dyn_rules_of(&text).contains(&"dyn-20502".to_string()),
        "dyn-20502 states no prohibition: {:?}",
        dyn_rules_of(&text)
    );
    assert!(
        issues_of(&text).iter().any(|it| it.rule() == "10102"),
        "the stray core attribute is reported under core rule 10102"
    );
}

#[test]
fn a_core_child_of_a_spatial_component_is_reported() {
    let children = r#"<dyn:listOfSpatialComponents><dyn:spatialComponent dyn:spatialIndex="cartesianX" dyn:variable="p">
             <parameter id="q" constant="false"/>
           </dyn:spatialComponent></dyn:listOfSpatialComponents>"#;
    assert_fires("dyn-20503", &document_with_compartment(children));
}

#[test]
fn a_dyn_child_of_a_spatial_component_is_reported_under_the_core_rule() {
    let children = r#"<dyn:listOfSpatialComponents><dyn:spatialComponent dyn:spatialIndex="cartesianX" dyn:variable="p">
             <dyn:dynElement dyn:idRef="k"/>
           </dyn:spatialComponent></dyn:listOfSpatialComponents>"#;
    let text = document_with_compartment(children);
    assert!(
        !dyn_rules_of(&text).contains(&"dyn-20503".to_string()),
        "dyn-20503 is about the core namespace: {:?}",
        dyn_rules_of(&text)
    );
    assert!(
        issues_of(&text).iter().any(|it| it.rule() == "10102"),
        "the stray package child is reported under core rule 10102"
    );
}

#[test]
fn a_spatial_index_outside_the_value_space_is_reported() {
    assert_fires(
        "dyn-20504",
        &document_with_compartment(&spatial_component(
            r#"dyn:spatialIndex="cartesianW" dyn:variable="p""#,
        )),
    );
}

#[test]
fn the_nine_spatial_indices_and_their_case_are_accepted() {
    for value in [
        "cartesianX",
        "cartesianY",
        "cartesianZ",
        "alpha",
        "beta",
        "gamma",
        "F_x",
        "F_y",
        "F_z",
        "CARTESIANX",
        "f_x",
    ] {
        let children =
            spatial_component(&format!(r#"dyn:spatialIndex="{value}" dyn:variable="p""#));
        assert_silent(&document_with_compartment(&children));
    }
}

#[test]
fn a_variable_whose_syntax_is_wrong_is_reported() {
    // The same pair as `dyn:idRef`: `1bad` is not an `SIdRef` (`dyn-20506`) and names no parameter
    // (`dyn-20508`).
    assert_fires_all(
        &["dyn-20506", "dyn-20508"],
        &document_with_compartment(&spatial_component(
            r#"dyn:spatialIndex="cartesianX" dyn:variable="1bad""#,
        )),
    );
}

#[test]
fn a_variable_that_names_no_parameter_is_reported() {
    // `c` is the compartment, so the identifier exists in the model but is not a parameter, and the
    // message has to say that rather than that the value is unknown.
    let text = document_with_compartment(&spatial_component(
        r#"dyn:spatialIndex="cartesianX" dyn:variable="c""#,
    ));
    assert_fires("dyn-20508", &text);
    let message = issues_of(&text)
        .into_iter()
        .find(|it| it.rule() == "dyn-20508")
        .expect("the rule fires")
        .message()
        .to_string();
    assert!(
        message.contains("not the identifier of a parameter"),
        "{message}"
    );
}

#[test]
fn a_variable_that_names_a_constant_parameter_is_reported() {
    let text = document_with_compartment(&spatial_component(
        r#"dyn:spatialIndex="cartesianX" dyn:variable="k""#,
    ));
    assert_fires("dyn-20508", &text);
    let message = issues_of(&text)
        .into_iter()
        .find(|it| it.rule() == "dyn-20508")
        .expect("the rule fires")
        .message()
        .to_string();
    assert!(message.contains("constant"), "{message}");
}

#[test]
fn two_faults_of_one_rule_are_reported_twice() {
    // The pass visits each element once, so a document with two faults of the same rule has two
    // reports rather than the four a typed walk that reached an element twice would produce.
    let body = event(
        "",
        "<dyn:listOfDynElements><dyn:dynElement/><dyn:dynElement/></dyn:listOfDynElements>",
    );
    assert_eq!(
        dyn_rules_of(&document(&body)),
        vec!["dyn-20302".to_string(), "dyn-20302".to_string()]
    );
}

#[test]
fn a_package_child_on_an_element_with_no_dyn_row_is_accepted() {
    // `dyn:cboTerm` is the one attribute the extended `SBase` class grants, and the crate honours it
    // on every object: a species carries it without a report.
    let body = r#"<listOfSpecies>
                    <species id="s" compartment="c" hasOnlySubstanceUnits="false"
                             boundaryCondition="false" constant="false"
                             dyn:cboTerm="http://example.org/cbo#Cell"/>
                  </listOfSpecies>"#;
    assert_silent(&document(body));
}

#[test]
fn an_empty_list_of_dyn_elements_is_accepted() {
    // Rule `dyn-20204` says the container "may contain 0 or more" objects, and the crate follows the
    // rule rather than the schema's narrower `oneOrMore`.
    assert_silent(&document(&event("", "<dyn:listOfDynElements/>")));
}

#[test]
fn a_document_that_does_not_declare_the_package_reports_nothing_of_it() {
    // The pass is gated on the declaration, so a document without it is not walked for these rules
    // even when an element of the package appears in it.
    let text = format!(
        r#"<sbml xmlns="{CORE}" level="3" version="1" xmlns:dyn="{DYN}">
             <model id="m"/>
           </sbml>"#
    );
    // This one *does* declare the namespace under a prefix and omits the attribute, and the attribute
    // is the first report.
    assert_fires("dyn-10201", &text);
    let text = format!(
        r#"<sbml xmlns="{CORE}" level="3" version="1">
             <model id="m">
               <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
             </model>
           </sbml>"#
    );
    assert_silent(&text);
}
