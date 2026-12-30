//! Documents that used to stop the validation, or that it used to pass over in silence.
//!
//! Each of them breaks a rule in one object in a way that another object, or another rule, then has
//! to cope with, so the tests run the whole validation instead of one check.

use crate::{Sbml, SbmlIssue};

const MATHML: &str = "http://www.w3.org/1998/Math/MathML";

/// A Level 3 Version 2 document with `declarations` on its root element and `content` inside it.
fn document(declarations: &str, content: &str) -> String {
    format!(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2" {declarations}>{content}</sbml>"#
    )
}

fn validate(source: &str) -> Vec<SbmlIssue> {
    let document = Sbml::read_str(source).expect("the document is well formed");
    document.validate().expect("the validation finishes")
}

/// The `(rule, element)` pairs of a report, in order.
fn reports(issues: &[SbmlIssue]) -> Vec<(String, String)> {
    issues
        .iter()
        .map(|it| (it.rule().to_string(), it.element().local_name().to_string()))
        .collect()
}

fn count(issues: &[SbmlIssue], rule: &str, element: &str) -> usize {
    reports(issues)
        .iter()
        .filter(|(it_rule, it_element)| it_rule == rule && it_element == element)
        .count()
}

/// A model whose only parameter is the value of `math`.
fn initial_value(math: &str) -> String {
    document(
        "",
        &format!(
            r#"<model><listOfParameters><parameter id="p" constant="true"/></listOfParameters>
               <listOfInitialAssignments><initialAssignment symbol="p">
               <math xmlns="{MATHML}">{math}</math>
               </initialAssignment></listOfInitialAssignments></model>"#
        ),
    )
}

/// The `<logbase>` of a `<log>` is a qualifier and not an argument (rule 10218).
#[test]
fn a_logbase_is_not_an_argument_of_log() {
    let base = "<logbase><cn>2</cn></logbase>";
    for (math, expected) in [
        ("<apply><log/><cn>8</cn></apply>".to_string(), 0),
        (format!("<apply><log/>{base}<cn>8</cn></apply>"), 0),
        (format!("<apply><log/>{base}</apply>"), 1),
        (
            format!("<apply><log/>{base}<cn>8</cn><cn>9</cn></apply>"),
            1,
        ),
    ] {
        let issues = validate(&initial_value(&math));
        let found = issues.iter().filter(|it| it.rule() == "10218").count();
        assert_eq!(found, expected, "{math}: {issues:?}");
    }
}

/// A `<piece>` supplies exactly two arguments, the condition and the value (rule 10218). The
/// suite reports a malformed piece once per `<piecewise>`: 10218-fail-02-10 holds two malformed
/// pieces and lists a single 10218, so the first malformed piece of a piecewise is the report.
#[test]
fn a_piece_supplies_two_arguments() {
    let piecewise = |pieces: &str| {
        initial_value(&format!(
            "<piecewise>{pieces}<otherwise><cn>0</cn></otherwise></piecewise>"
        ))
    };
    // A well-formed piece carries a value and a Boolean condition: two children, no report.
    let issues = validate(&piecewise("<piece><cn>1</cn><true/></piece>"));
    assert_eq!(
        issues.iter().filter(|it| it.rule() == "10218").count(),
        0,
        "{issues:?}"
    );
    // One child and three children each break the rule, once apiece.
    for piece in [
        "<piece><cn>1</cn></piece>",
        "<piece><cn>1</cn><true/><cn>0</cn></piece>",
    ] {
        let issues = validate(&piecewise(piece));
        assert_eq!(
            issues.iter().filter(|it| it.rule() == "10218").count(),
            1,
            "{piece}: {issues:?}"
        );
    }
    // Two malformed pieces in one piecewise are reported once.
    let issues = validate(&piecewise(
        "<piece><cn>1</cn></piece><piece><true/></piece>",
    ));
    assert_eq!(
        issues.iter().filter(|it| it.rule() == "10218").count(),
        1,
        "{issues:?}"
    );
}

/// An `<apply>` with no child supplies no operator, and rule 10218 reports it wherever it is a
/// formula or part of one - in an initial assignment, a rule, a kinetic law, an event trigger -
/// so a document whose formulas are all empty does not pass as valid. The one exception is an
/// empty `<apply/>` that is the whole body of a `<lambda>`: rule 20305 reports that function
/// definition, and the suite's documents of the shape list 20305 alone.
#[test]
fn an_empty_apply_is_reported_except_as_a_function_body() {
    let empty = format!(r#"<math xmlns="{MATHML}"><apply/></math>"#);
    let source = document(
        "",
        &format!(
            r#"<model id="m">
                 <listOfCompartments><compartment id="c" size="1" constant="true"/></listOfCompartments>
                 <listOfSpecies><species id="s" compartment="c" initialAmount="1" hasOnlySubstanceUnits="true" boundaryCondition="false" constant="false"/></listOfSpecies>
                 <listOfParameters><parameter id="p" value="1" constant="false"/></listOfParameters>
                 <listOfRules><assignmentRule variable="p">{empty}</assignmentRule></listOfRules>
                 <listOfReactions>
                   <reaction id="r" reversible="false">
                     <listOfReactants><speciesReference species="s" stoichiometry="1" constant="true"/></listOfReactants>
                     <kineticLaw>{empty}</kineticLaw>
                   </reaction>
                 </listOfReactions>
                 <listOfEvents>
                   <event useValuesFromTriggerTime="true"><trigger initialValue="true" persistent="true">{empty}</trigger></event>
                 </listOfEvents>
               </model>"#
        ),
    );
    let issues = validate(&source);
    assert_eq!(count(&issues, "10218", "apply"), 3, "{issues:?}");

    // Nested inside an operator's arguments it is reported as well.
    let issues = validate(&initial_value("<apply><plus/><cn>1</cn><apply/></apply>"));
    assert_eq!(count(&issues, "10218", "apply"), 1, "{issues:?}");

    // As the body of a function definition it is 20305's report, not this rule's.
    let source = document(
        "",
        &format!(
            r#"<model id="m"><listOfFunctionDefinitions><functionDefinition id="f">
                 <math xmlns="{MATHML}"><lambda><bvar><ci>x</ci></bvar><apply/></lambda></math>
               </functionDefinition></listOfFunctionDefinitions></model>"#
        ),
    );
    let issues = validate(&source);
    assert_eq!(count(&issues, "10218", "apply"), 0, "{issues:?}");
}

/// Rule 10225 reads the species a `rateOf` names and the compartment of that species, and neither
/// of them is the object whose type check guards the read.
#[test]
fn a_rate_of_a_malformed_species_does_not_stop_the_validation() {
    let species = r#"id="s" compartment="c" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false""#;
    let compartment = r#"id="c" constant="false""#;
    let source = |species: &str, compartment: &str| {
        document(
            "",
            &format!(
                r#"<model><listOfCompartments><compartment {compartment}/></listOfCompartments>
                   <listOfSpecies><species {species}/></listOfSpecies>
                   <listOfParameters><parameter id="p" constant="false"/></listOfParameters>
                   <listOfRules>
                     <assignmentRule variable="c"><math xmlns="{MATHML}"><cn>1</cn></math></assignmentRule>
                     <assignmentRule variable="p"><math xmlns="{MATHML}"><apply>
                     <csymbol encoding="text" definitionURL="http://www.sbml.org/sbml/symbols/rateOf">rateOf</csymbol>
                     <ci>s</ci></apply></math></assignmentRule></listOfRules></model>"#
            ),
        )
    };
    // The rule itself still works.
    let issues = validate(&source(species, compartment));
    assert!(issues.iter().any(|it| it.rule() == "10225"), "{issues:?}");

    for (from, to) in [
        (r#"hasOnlySubstanceUnits="false""#, ""),
        (
            r#"hasOnlySubstanceUnits="false""#,
            r#"hasOnlySubstanceUnits="bad""#,
        ),
        (r#"compartment="c""#, ""),
        (r#"compartment="c""#, r#"compartment="1c""#),
    ] {
        let issues = validate(&source(&species.replace(from, to), compartment));
        assert_eq!(count(&issues, "not-validated", "species"), 1, "{issues:?}");
    }
    for constant in ["", r#"constant="bad""#] {
        let compartment = compartment.replace(r#"constant="false""#, constant);
        let issues = validate(&source(species, &compartment));
        assert_eq!(
            count(&issues, "not-validated", "compartment"),
            1,
            "{issues:?}"
        );
    }
}

/// A required child in the wrong namespace is a missing child, because the accessor of the required
/// one does not find it.
#[test]
fn a_required_child_of_another_namespace_is_missing() {
    let layout = document(
        r#"xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1" layout:required="false""#,
        r#"<model><layout:listOfLayouts><layout:layout layout:id="l">
           <layout:dimensions layout:width="1" layout:height="1"/>
           <layout:listOfAdditionalGraphicalObjects><layout:graphicalObject layout:id="g">
           <layout:boundingBox><position/><dimensions/></layout:boundingBox>
           </layout:graphicalObject></layout:listOfAdditionalGraphicalObjects>
           </layout:layout></layout:listOfLayouts></model>"#,
    );
    let issues = validate(&layout);
    assert_eq!(
        count(&issues, "layout-21303", "boundingBox"),
        2,
        "{issues:?}"
    );

    let objective = document(
        r#"xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2" fbc:required="false" xmlns:foo="urn:foo""#,
        r#"<model fbc:strict="true"><fbc:listOfObjectives fbc:activeObjective="o">
           <fbc:objective fbc:id="o" fbc:type="maximize"><foo:listOfFluxObjectives/></fbc:objective>
           </fbc:listOfObjectives></model>"#,
    );
    let issues = validate(&objective);
    assert_eq!(count(&issues, "fbc-20506", "objective"), 1, "{issues:?}");
}

/// Stray character data in element-only MathML content is reported under rule 10202, once
/// per element, instead of validating silently and vanishing from the typed tree: `<math>3</math>`
/// has no children in the typed view, and `<apply><plus/>3<ci>…</ci></apply>` prints as
/// `«unsupported»`, yet both used to validate with zero issues.
#[test]
fn stray_character_data_in_a_formula_is_reported() {
    let issues = validate(&initial_value("3"));
    assert_eq!(count(&issues, "10202", "math"), 1, "{issues:?}");

    let issues = validate(&initial_value("<apply><plus/>3<ci>p</ci></apply>"));
    assert_eq!(count(&issues, "10202", "apply"), 1, "{issues:?}");

    // Whitespace between elements is formatting, and a `cn` payload is text: both stay silent.
    let issues = validate(&initial_value(
        "<apply>\n  <plus/>\n  <cn type=\"integer\">3</cn>\n</apply>",
    ));
    assert_eq!(count(&issues, "10202", "apply"), 0, "{issues:?}");
    assert_eq!(count(&issues, "10202", "math"), 0, "{issues:?}");
}

/// A `<math>` outside the MathML namespace is one mistake, so rule 10201 reports it and the rule
/// that requires the child does not.
#[test]
fn a_math_of_another_namespace_is_reported_once() {
    let source = document(
        "",
        r#"<model><listOfRules><algebraicRule><math><cn>1</cn></math></algebraicRule></listOfRules></model>"#,
    )
    .replace("level3/version2/core", "level3/version1/core")
    .replace(r#"version="2""#, r#"version="1""#);
    let issues = validate(&source);
    assert_eq!(count(&issues, "10201", "algebraicRule"), 1, "{issues:?}");
    assert_eq!(count(&issues, "20907", "algebraicRule"), 0, "{issues:?}");
}

/// A required reference whose value is not an `SId` is reported, because its accessor panics.
#[test]
fn a_malformed_required_reference_is_reported() {
    let source = document(
        "",
        &format!(
            r#"<model><listOfSpecies><species id="s" compartment="1 bad" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/></listOfSpecies>
               <listOfInitialAssignments><initialAssignment symbol="1 bad"/></listOfInitialAssignments>
               <listOfRules><assignmentRule variable="1 bad"/><rateRule variable="1 bad"/></listOfRules>
               <listOfReactions><reaction id="r" reversible="false">
               <listOfReactants><speciesReference species="1 bad" constant="true"/></listOfReactants>
               <listOfModifiers><modifierSpeciesReference species="1 bad"/></listOfModifiers>
               </reaction></listOfReactions>
               <listOfEvents><event useValuesFromTriggerTime="true">
               <trigger initialValue="true" persistent="true"><math xmlns="{MATHML}"><true/></math></trigger>
               <listOfEventAssignments><eventAssignment variable="1 bad"/></listOfEventAssignments>
               </event></listOfEvents></model>"#
        ),
    );
    let issues = validate(&source);
    for element in [
        "species",
        "initialAssignment",
        "assignmentRule",
        "rateRule",
        "speciesReference",
        "modifierSpeciesReference",
        "eventAssignment",
    ] {
        assert_eq!(
            count(&issues, "SANITY_CHECK", element),
            1,
            "{element}: {issues:?}"
        );
        assert_eq!(
            count(&issues, "not-validated", element),
            1,
            "{element}: {issues:?}"
        );
    }
    let issues = validate(&source.replace("1 bad", "good"));
    assert!(
        !issues.iter().any(|it| it.rule() == "SANITY_CHECK"),
        "{issues:?}"
    );
}

/// A `<comp:modelDefinition>` is a model: its content is checked, and its identifiers are its own.
#[test]
fn the_content_of_a_model_definition_is_validated() {
    let source = |definitions: &str| {
        document(
            r#"xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1" comp:required="true""#,
            &format!(
                r#"<model id="m"><listOfParameters><parameter id="a" metaid="x" constant="true"/></listOfParameters></model>
                   <comp:listOfModelDefinitions>{definitions}</comp:listOfModelDefinitions>"#
            ),
        )
    };
    let parameters = |attributes: &[&str]| {
        let items: String = attributes
            .iter()
            .map(|it| format!(r#"<parameter {it} constant="false"/>"#))
            .collect();
        format!("<listOfParameters>{items}</listOfParameters>")
    };
    let definition = |id: &str, content: &str| {
        format!(r#"<comp:modelDefinition id="{id}">{content}</comp:modelDefinition>"#)
    };

    // The same `id` in three models is not a conflict.
    let a = parameters(&[r#"id="a""#]);
    let issues = validate(&source(&(definition("d", &a) + &definition("e", &a))));
    assert!(issues.is_empty(), "{issues:?}");

    // Twice in one definition it is, and a `metaid` is unique in the whole document.
    let issues = validate(&source(&definition(
        "d",
        &parameters(&[r#"id="b""#, r#"id="b""#]),
    )));
    assert_eq!(
        reports(&issues),
        [("10301".to_string(), "parameter".to_string())]
    );
    let issues = validate(&source(&definition(
        "d",
        &parameters(&[r#"id="b" metaid="x""#]),
    )));
    assert_eq!(
        reports(&issues),
        [("10307".to_string(), "parameter".to_string())]
    );

    // A formula of a definition sees the identifiers of the definition and not those of the model.
    let rule = |name: &str| {
        let content = parameters(&[r#"id="b""#, r#"id="c""#])
            + &format!(
                r#"<listOfRules><assignmentRule variable="b"><math xmlns="{MATHML}"><ci>{name}</ci></math></assignmentRule></listOfRules>"#
            );
        validate(&source(&definition("d", &content)))
    };
    assert!(rule("c").is_empty());
    assert_eq!(
        reports(&rule("a")),
        [("10215".to_string(), "ci".to_string())]
    );

    // The content model of the definition is reported once, by the type check.
    let issues = validate(&source(&definition("d", "<bogus/>")));
    assert_eq!(
        reports(&issues),
        [("10102".to_string(), "modelDefinition".to_string())]
    );
}
