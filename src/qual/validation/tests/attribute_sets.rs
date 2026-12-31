//! The attribute-set rules of the Qualitative Models classes.
//!
//! Each class of the package states its attribute set in two rules: the Core half ("A
//! `QualitativeSpecies` object may have the optional SBML Level 3 Core attributes `metaid` and
//! `sboTerm`. No other attributes from the SBML Level 3 Core namespaces are permitted on a
//! `QualitativeSpecies`" - `qual-20301`) and the Qualitative Models half ("must have the required
//! attributes `qual:id`, `qual:compartment` and `qual:constant` …" - `qual-20303`). The report of a
//! stray attribute is therefore attributed by the *namespace* of the attribute, which is the
//! two-armed row of `type_check::tag_to_attribute_rule_id`; the corpus's `qual-20301`-`qual-20801`
//! directories are the documents that expect the Core half.
//!
//! The package has one published version, so every class is reached by the typed walk; what the
//! Core half additionally needs is a row of `ALLOWED_ATTRIBUTES` that does *not* permit the core
//! `id` and `name`. `qual-20801` is the class where that mattered: the corpus's
//! `qual-20801-fail-01-01` writes a core `id` on a `<qual:functionTerm>`.
use std::collections::BTreeSet;

/// A Qualitative Models document in the crate's own core namespace, with `body` as the content of
/// its `<model>`. `qual:required="true"` states the declaration the package rules read, and is the
/// value `qual-20103` asks for: the bodies below carry transitions, and a document that declared
/// the package optional while its model has a transition violates that rule on its declaration
/// alone, which is no class test's point.
fn document(body: &str) -> String {
    format!(
        r#"<sbml xmlns="{core}" level="3" version="2"
                 xmlns:qual="{qual}" qual:required="true">
             <model id="m">
               <listOfCompartments><compartment id="c" constant="true" units="dimensionless"/></listOfCompartments>
               {body}
             </model>
           </sbml>"#,
        core = crate::URL_SBML_CORE,
        qual = crate::URL_PACKAGE_QUAL,
    )
}

/// `document` with its core namespace and version changed to Level 3 Version 1.
fn in_level_3_version_1(document: &str) -> String {
    document
        .replace(
            crate::URL_SBML_CORE,
            "http://www.sbml.org/sbml/level3/version1/core",
        )
        .replacen(r#"version="2""#, r#"version="1""#, 1)
}

/// The rules `document` reports.
fn rules_of(body: &str) -> BTreeSet<String> {
    crate::test_support::rules_of(&document(body))
}

/// The `<qual:listOfQualitativeSpecies>` the class tests vary.
fn species(extra: &str) -> String {
    format!(
        r#"<qual:listOfQualitativeSpecies>
             <qual:qualitativeSpecies qual:id="s" qual:compartment="c" qual:constant="false" {extra}/>
           </qual:listOfQualitativeSpecies>"#
    )
}

/// The transition the class tests vary, with every required child present.
fn transition(input: &str, output: &str, default_term: &str, function_term: &str) -> String {
    format!(
        r#"<qual:listOfTransitions>
             <qual:transition qual:id="t">
               <qual:listOfInputs>
                 <qual:input qual:qualitativeSpecies="s" qual:transitionEffect="none" {input}/>
               </qual:listOfInputs>
               <qual:listOfOutputs>
                 <qual:output qual:qualitativeSpecies="s" qual:transitionEffect="production"
                              qual:outputLevel="1" {output}/>
               </qual:listOfOutputs>
               <qual:listOfFunctionTerms>
                 <qual:defaultTerm qual:resultLevel="0" {default_term}/>
                 {function_term}
               </qual:listOfFunctionTerms>
             </qual:transition>
           </qual:listOfTransitions>"#
    )
}

/// The fixture with `attribute` written on the element of the class whose Core-half rule is
/// `core_rule`. One helper for the three tests below, so that a class cannot be exercised through a
/// different element in one of them than in the others.
fn document_with(core_rule: &str, attribute: &str) -> String {
    match core_rule {
        "qual-20301" => format!("{}{}", species(attribute), transition("", "", "", "")),
        "qual-20401" => format!(
            "{}{}",
            species(""),
            transition("", "", "", "").replace(
                r#"<qual:transition qual:id="t">"#,
                &format!(r#"<qual:transition qual:id="t" {attribute}>"#)
            )
        ),
        "qual-20501" => format!("{}{}", species(""), transition(attribute, "", "", "")),
        "qual-20601" => format!("{}{}", species(""), transition("", attribute, "", "")),
        "qual-20701" => format!("{}{}", species(""), transition("", "", attribute, "")),
        "qual-20801" => format!(
            "{}{}",
            species(""),
            transition(
                "",
                "",
                "",
                // A `FunctionTerm` requires exactly one MathML `math` (`qual-20804`), which this
                // fixture supplies so that the only report of the document is the injected
                // attribute.
                &format!(
                    r#"<qual:functionTerm qual:resultLevel="1" {attribute}>
                         <math xmlns="{mathml}"><cn>1</cn></math>
                       </qual:functionTerm>"#,
                    mathml = crate::URL_MATHML,
                )
            )
        ),
        other => panic!("`{other}` is not a class of the package"),
    }
}

/// The six classes, each with the four names the tests below vary: its two rules, a Core attribute
/// the class does not permit and an attribute of the package's namespace it does not permit.
const CLASSES: [(&str, &str, &str, &str); 6] = [
    (
        "qual-20301",
        "qual-20303",
        r#"species="s""#,
        r#"qual:value="1""#,
    ),
    (
        "qual-20401",
        "qual-20403",
        r#"compartment="c""#,
        r#"qual:value="1""#,
    ),
    (
        "qual-20501",
        "qual-20503",
        r#"constant="false""#,
        r#"qual:value="1""#,
    ),
    (
        "qual-20601",
        "qual-20603",
        r#"variable="s""#,
        r#"qual:value="1""#,
    ),
    (
        "qual-20701",
        "qual-20703",
        r#"symbol="s""#,
        r#"qual:value="1""#,
    ),
    ("qual-20801", "qual-20803", r#"id="q""#, r#"qual:value="1""#),
];

#[test]
fn the_fixture_is_clean() {
    let reported = rules_of(&format!("{}{}", species(""), transition("", "", "", "")));
    assert!(
        reported.is_empty(),
        "the clean Qualitative Models fixture: {reported:?}"
    );
}

/// A stray *Core* attribute on a class is reported under the class's Core-half rule, and a stray
/// attribute of the package's namespace under its package-half rule.
#[test]
fn each_class_reports_its_two_attribute_set_halves_apart() {
    for (core_rule, package_rule, core_attribute, package_attribute) in CLASSES {
        let reported = rules_of(&document_with(core_rule, core_attribute));
        assert!(
            reported.contains(core_rule),
            "`{core_attribute}` on the class of {core_rule}: {reported:?}"
        );
        assert!(
            !reported.contains(package_rule),
            "`{core_attribute}` is a Core attribute and not a violation of {package_rule}: \
             {reported:?}"
        );

        let reported = rules_of(&document_with(core_rule, package_attribute));
        assert!(
            reported.contains(package_rule),
            "`{package_attribute}` on the class of {package_rule}: {reported:?}"
        );
        assert!(
            !reported.contains(core_rule),
            "`{package_attribute}` is a package attribute and not a violation of {core_rule}: \
             {reported:?}"
        );
    }
}

/// The six Core-half rules permit exactly `metaid` and `sboTerm`, so a Core `id` or `name` on one of
/// the six classes is reported under the class's Core-half rule - and the two names the sentences
/// *do* permit stay silent.
///
/// This is the test that keeps the `ALLOWED_ATTRIBUTES` rows tight: a row built from
/// `extended_sbase_attributes!` grants the two names the sentences refuse (they are the Core `id`
/// and `name`, while the class's identifier is `qual:id`), and then the Core-half rule has nothing
/// left to report. `qual-20801-fail-01-01` is the one corpus document that exercises the shape - and
/// it exercises it on a single class, which is why the other five are pinned here.
///
/// The document is a Level 3 Version 1 one: in a Version 2 document the core `id` and `name` of a
/// class that declares `qual:id` and `qual:name` *are* those two attributes
/// (`crate::constants::package_identity`, whose tests pin that half).
#[test]
fn the_core_half_of_every_class_permits_no_core_identifier() {
    for (core_rule, _, _, _) in CLASSES {
        for attribute in [r#"id="q""#, r#"name="q""#] {
            let reported = crate::test_support::rules_of(&in_level_3_version_1(&document(
                &document_with(core_rule, attribute),
            )));
            assert!(
                reported.contains(core_rule),
                "`{attribute}` on the class of {core_rule}: {reported:?}"
            );
        }
        for attribute in [r#"metaid="q""#, r#"sboTerm="SBO:0000001""#] {
            let reported = rules_of(&document_with(core_rule, attribute));
            assert!(
                reported.is_empty(),
                "`{attribute}` is permitted by the Core half of {core_rule}: {reported:?}"
            );
        }
    }
}
