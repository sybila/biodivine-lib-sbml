//! The undeclared-unit family of the core rules: seven modelling rules, one per place a unit can
//! be declared, that report when neither the object nor the model declares the unit its quantity
//! is measured in.
//!
//!  * rules `20511`, `20512` and `20513` - the compartment: the `spatialDimensions` attribute of
//!    a [`Compartment`](crate::core::Compartment) selects which model-level attribute names its
//!    size unit (1 for `lengthUnits`, 2 for `areaUnits`, 3 for `volumeUnits`); the rule reports
//!    when the compartment writes no `units` and neither does the model;
//!  * rule `20518` - the compartment that writes neither `units` nor `spatialDimensions`, so no
//!    model-level attribute can stand for its size unit either;
//!  * rule `20616` - the species: no `substanceUnits` on the [`Species`](crate::core::Species)
//!    and none on the model;
//!  * rule `20702` - the [`Parameter`](crate::core::Parameter): no `units`, and no model-level
//!    attribute stands in for a parameter's unit, so the rule has no inheritance step;
//!  * rule `21174` - the local parameter of a kinetic law: no `units`
//!    (Level 3 Version 2 only).
//!
//! # What "not set" means, and the one fact the check reads
//!
//! A rule of this family asks a single question of the document: *is the attribute written?* The
//! answer is the written attribute and nothing concluded from it - an attribute that is present
//! with a value that is malformed, that names no unit definition, or that the unit algebra cannot
//! expand is *set* for this family: the rules of `10311` and `10313` own a malformed or dangling
//! reference, and a check may assume only what another rule already reports (task brief 3.5).
//! A dangling unit reference is *set* for this family, so it suppresses a report of this
//! family (rules 10311/10313 own the dangling reference itself): the rule text speaks of
//! the attribute *not being set*, and nothing else.
//!
//! # The inheritance step
//!
//! Rules `20511`, `20512`, `20513` and `20616` name a model-level attribute of the same kind as
//! the object's own. The report sits only when the attribute is absent from the object **and**
//! from the enclosing model; a model that declares `volumeUnits` leaves every volume compartment
//! with a unit, and the suite's pass documents pin exactly this (for instance
//! `20511-pass-00-02-sev1-l3v1`). The model-level attribute is read from the same `<model>` whose
//! walk is running, so a `<comp:modelDefinition>` of the composition package is checked against
//! the attributes of its own definition: it is a model with a scope of its own.
//!
//! # The spatialDimensions value, per the suite
//!
//! Rules `20511` to `20513` key on the `spatialDimensions` value of the compartment, and the
//! value is a double: the check compares it to 1, 2 and 3 after the conversion the document's own
//! value admits (`"1"`, `"1.0"` and `"1e0"` are the same compartment). A value that is not a
//! double at all leaves the value to rule `20514`, which owns the attribute's type, and this
//! family stays silent (task brief 3.4). A value that is a double but none of 1, 2 or 3 - `0`,
//! `4`, `3.5` - selects no rule of the family: the suite's `20518-pass-00-03-sev1-l3v1` is a
//! compartment with `spatialDimensions="3.5"` and no units that must not report, and libSBML
//! agrees on every such shape tried.
//!
//! # Levels, and the one rule libSBML does not implement
//!
//! The six rules of the compartments, the species and the parameter are stated by both Level 3
//! versions, and a Level 2 document states none of them - a Level 2 model has no `spatialDimensions`
//! and no `lengthUnits`/`areaUnits`/`volumeUnits`/`substanceUnits` attribute of the shape these
//! rules read. Rule `21174` is stated by Level 3 Version 2 alone.
//!
//! libSBML reports no `21174` on any document tried, including a valid Level 3 Version 2 one with
//! a unitless local parameter; the suite has no document of the rule. The specification text
//! states the rule and decides (task brief 3.6): the check implements the text, and the doc
//! comment of the check names the disagreement.
//!
//! # Profiles and the corpus comparison
//!
//! The seven ids are exactly the rules [`crate::ValidationProfile::recommended`]
//! (`crate::validation::profile::RECOMMENDED_EXCLUDED_RULES`) leaves out: a report that repeats
//! "no unit declared" for every element that leaves its units implicit buries the findings a
//! caller acts on. The rows of the rule table carry
//! [`RuleCategory::Modeling`](crate::validation::RuleCategory::Modeling) like every rule of the
//! family, so `complete()` - and an explicit `with_rule(...)` - reports all seven, while
//! `recommended()` (the default) reports none. The seven stay `#` lines in
//! `validated-rules.txt`: they are emitted, but not compared with the suite, because libSBML
//! suppresses them on documents with a core error and reports them once per submodel
//! instantiation in comp models, while this check reports each declared object once and does not
//! hide warnings because of errors. See the module documentation of `crate::validation`
//! ("Emitted, but not compared: the undeclared-unit family").

use crate::cancellation::CancellationCheck;
use crate::constants::version::{document_level_version, LevelVersion};
use crate::core::Model;
use crate::xml::{OptionalXmlChild, XmlProperty, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;

/// The undeclared-unit family of the model, in one pass over the typed lists.
///
/// The call site is the model walk, next to the uniqueness family: every rule of the family
/// reads the model's own attributes and the typed lists of its objects, so the pass belongs to
/// the model, once per model per validation call.
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of
/// the current thread has fired.
pub(crate) fn apply_rules(
    model: &Model,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    // The family is stated by Level 3 only - both versions share the six rules of the
    // compartments, the species and the parameter - and one member of it (21174) is Version 2's
    // alone, which the gate below reads.
    if !document_level_version(model.xml_element()).is_some_and(|it| it.level() == 3) {
        return Ok(());
    }

    apply_compartment_rules(model, issues, check)?;
    apply_species_rule(model, issues, check)?;
    apply_parameter_rule(model, issues, check)?;
    if document_level_version(model.xml_element()) == Some(LevelVersion::L3V2) {
        apply_local_parameter_rule(model, issues, check)?;
    }
    Ok(())
}

/// ### Rules 20511, 20512, 20513 and 20518
/// The unit of a compartment's size is declared on the compartment (`units`) or inherited from
/// the model-level attribute its `spatialDimensions` selects. The report sits on the compartment,
/// as the suite's documents state it, and only when neither the compartment nor the model writes
/// the attribute that decides its unit.
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of
/// the current thread has fired.
fn apply_compartment_rules(
    model: &Model,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    let Some(compartments) = model.compartments().get() else {
        return Ok(());
    };
    for compartment in compartments.as_vec() {
        check.tick()?;
        // An attribute that is present is *set*, whatever its value: rules 10311 and 10313 own a
        // malformed or dangling unit reference (task brief 3.5).
        if compartment.units().is_set() {
            continue;
        }
        // The spatialDimensions value selects the model-level attribute; a value that is not a
        // double is rule 20514's report and stays out of this family, and a double that selects
        // no dimension (0, 4, 3.5 …) states no rule of the family (module documentation).
        match compartment.spatial_dimensions().get_checked() {
            Ok(Some(1.0)) => {
                if !model.length_units().is_set() {
                    let message = "The <compartment> has a spatialDimensions value of 1, no units \
                         of its own, and the model declares no lengthUnits: the unit of \
                         compartment size is undefined.";
                    issues.push(SbmlIssue::new("20511", compartment.xml_element(), message));
                }
            }
            Ok(Some(2.0)) => {
                if !model.area_units().is_set() {
                    let message = "The <compartment> has a spatialDimensions value of 2, no units \
                         of its own, and the model declares no areaUnits: the unit of \
                         compartment size is undefined.";
                    issues.push(SbmlIssue::new("20512", compartment.xml_element(), message));
                }
            }
            Ok(Some(3.0)) => {
                if !model.volume_units().is_set() {
                    let message = "The <compartment> has a spatialDimensions value of 3, no units \
                         of its own, and the model declares no volumeUnits: the unit of \
                         compartment size is undefined.";
                    issues.push(SbmlIssue::new("20513", compartment.xml_element(), message));
                }
            }
            // A double that selects no dimension states no rule of this family; an Err is a
            // value that is not a double at all, which rule 20514 reports.
            Ok(Some(_)) | Err(_) => {}
            // Neither attribute is written: no model-level attribute can stand in either.
            Ok(None) => {
                let message = "The <compartment> declares no units and no spatialDimensions: the \
                     unit of compartment size is undefined.";
                issues.push(SbmlIssue::new("20518", compartment.xml_element(), message));
            }
        }
    }
    Ok(())
}

/// ### Rule 20616
/// The unit of a species' quantity is declared on the species (`substanceUnits`) or inherited
/// from the model's `substanceUnits`. The report sits on the species, as the suite's documents
/// state it, and only when neither writes the attribute.
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of
/// the current thread has fired.
fn apply_species_rule(
    model: &Model,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    if model.substance_units().is_set() {
        return Ok(());
    }
    let Some(species) = model.species().get() else {
        return Ok(());
    };
    for species in species.as_vec() {
        check.tick()?;
        if species.substance_units().is_set() {
            continue;
        }
        let message = "The <species> declares no substanceUnits and the model declares no \
             substanceUnits either: the unit of the species' quantity is undefined.";
        issues.push(SbmlIssue::new("20616", species.xml_element(), message));
    }
    Ok(())
}

/// ### Rule 20702
/// The unit of a parameter's value is declared on the parameter (`units`); no model-level
/// attribute stands in for it, so the rule has no inheritance step. The report sits on the
/// parameter, as the suite's documents state it.
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of
/// the current thread has fired.
fn apply_parameter_rule(
    model: &Model,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    let Some(parameters) = model.parameters().get() else {
        return Ok(());
    };
    for parameter in parameters.as_vec() {
        check.tick()?;
        if parameter.units().is_set() {
            continue;
        }
        let message = "The <parameter> declares no units: the unit of its value is undefined.";
        issues.push(SbmlIssue::new("20702", parameter.xml_element(), message));
    }
    Ok(())
}

/// ### Rule 21174 (Level 3 Version 2 only)
/// The unit of a local parameter's value is declared on the local parameter (`units`), and no
/// other attribute stands in for it. The report sits on the local parameter.
///
/// libSBML reports no rule of this id on any document tried, the suite holds no document of it,
/// and the specification text states the rule - the text decides (task brief 3.6), and this check
/// implements the text.
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of
/// the current thread has fired.
fn apply_local_parameter_rule(
    model: &Model,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    let Some(reactions) = model.reactions().get() else {
        return Ok(());
    };
    for reaction in reactions.as_vec() {
        check.tick()?;
        let Some(kinetic_law) = reaction.kinetic_law().get() else {
            continue;
        };
        let Some(local_parameters) = kinetic_law.local_parameters().get() else {
            continue;
        };
        for local_parameter in local_parameters.as_vec() {
            check.tick()?;
            if local_parameter.units().is_set() {
                continue;
            }
            let message = "The <localParameter> declares no units: the unit of its value is \
                 undefined.";
            issues.push(SbmlIssue::new(
                "21174",
                local_parameter.xml_element(),
                message,
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::test_support::rules_of;
    use crate::{Sbml, ValidationProfile};

    /// The seven ids of the family, for the silence assertions.
    const FAMILY: [&str; 7] = [
        "20511", "20512", "20513", "20518", "20616", "20702", "21174",
    ];

    /// A Level 3 document of the given version whose `<model>` carries `body` and the
    /// model-level attributes `model_attributes`.
    ///
    /// The core namespace is the Version 1 one and the `level`/`version` attributes carry the
    /// version: that is the shape the test-suite harness gives its documents, and the
    /// attributes are what the version predicates of this crate read.
    fn l3(version: &str, model_attributes: &str, body: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="{version}">
  <model{model_attributes}>{body}</model>
</sbml>"#
        )
    }

    /// A Level 2 document of the given version whose `<model>` carries `body`.
    fn l2(version: &str, body: &str) -> String {
        let namespace = if version == "1" {
            "http://www.sbml.org/sbml/level2".to_string()
        } else {
            format!("http://www.sbml.org/sbml/level2/version{version}")
        };
        format!(
            r#"<sbml xmlns="{namespace}" level="2" version="{version}"><model>{body}</model></sbml>"#
        )
    }

    /// The rules of `document` under the default (recommended) profile.
    fn recommended_rules(document: &str) -> Vec<String> {
        Sbml::read_str(document)
            .expect("the test document is well-formed XML")
            .validate()
            .expect("validation runs")
            .iter()
            .map(|issue| issue.rule().to_string())
            .collect()
    }

    fn compartment(spatial_dimensions: Option<&str>, units: Option<&str>) -> String {
        let dimensions =
            spatial_dimensions.map_or(String::new(), |it| format!(r#" spatialDimensions="{it}""#));
        let units = units.map_or(String::new(), |it| format!(r#" units="{it}""#));
        format!(
            r#"<listOfCompartments><compartment id="c" constant="true"{dimensions}{units} size="1"/></listOfCompartments>"#
        )
    }

    /// Rules 20511, 20512 and 20513: a compartment of dimension 1, 2 or 3 with no `units` of
    /// its own and no model-level unit of the same kind reports; a model-level unit of the
    /// same kind, or the compartment's own `units`, leaves it silent.
    #[test]
    fn a_compartment_of_each_dimension_reports_without_a_unit() {
        for (dimensions, rule, model_attribute) in [
            ("1", "20511", "lengthUnits"),
            ("2", "20512", "areaUnits"),
            ("3", "20513", "volumeUnits"),
        ] {
            let breaking = l3("1", "", &compartment(Some(dimensions), None));
            let rules = rules_of(&breaking);
            assert!(
                rules.contains(rule),
                "spatialDimensions={dimensions} breaks {rule}: {rules:?}"
            );

            // The unit is inherited from the model.
            let inherited = l3(
                "1",
                &format!(r#" {model_attribute}="metre""#),
                &compartment(Some(dimensions), None),
            );
            let rules = rules_of(&inherited);
            assert!(
                !rules.contains(rule),
                "model {model_attribute} is inherited: {rules:?}"
            );

            // The compartment declares its own unit.
            let own = l3("1", "", &compartment(Some(dimensions), Some("metre")));
            let rules = rules_of(&own);
            assert!(!rules.contains(rule), "own units are declared: {rules:?}");
        }
        // The same at Level 3 Version 2.
        let rules = rules_of(&l3("2", "", &compartment(Some("3"), None)));
        assert!(
            rules.contains("20513"),
            "Version 2 reports 20513: {rules:?}"
        );
        // A dimension written as a double is the same dimension.
        for spelling in ["1.0", "1e0"] {
            let rules = rules_of(&l3("1", "", &compartment(Some(spelling), None)));
            assert!(
                rules.contains("20511"),
                "spatialDimensions=\"{spelling}\" is dimension 1: {rules:?}"
            );
        }
    }

    /// Rule 20518: a compartment with neither `units` nor `spatialDimensions` reports; a
    /// written `spatialDimensions` (even one no rule of the family keys on, such as `3.5`)
    /// or a written `units` leaves it silent.
    #[test]
    fn a_compartment_without_units_or_dimensions_reports_20518() {
        let breaking = l3("1", "", &compartment(None, None));
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("20518"),
            "no units, no dimensions: {rules:?}"
        );

        for dimensions in ["3.5", "0", "4"] {
            let rules = rules_of(&l3("1", "", &compartment(Some(dimensions), None)));
            assert!(
                !rules.contains("20518"),
                "spatialDimensions=\"{dimensions}\" is written: {rules:?}"
            );
            assert!(
                FAMILY.iter().all(|id| !rules.contains(*id)),
                "spatialDimensions=\"{dimensions}\" selects no rule of the family: {rules:?}"
            );
        }
        let own = l3("1", "", &compartment(None, Some("litre")));
        let rules = rules_of(&own);
        assert!(
            !rules.contains("20518"),
            "own units are declared: {rules:?}"
        );
    }

    /// A `spatialDimensions` that is not a double is rule 20514's report; this family stays
    /// silent rather than guessing a dimension from it.
    #[test]
    fn a_non_double_spatial_dimensions_stays_out_of_the_family() {
        let rules = rules_of(&l3("1", "", &compartment(Some("abc"), None)));
        assert!(rules.contains("20514"), "the type is reported: {rules:?}");
        assert!(
            FAMILY.iter().all(|id| !rules.contains(*id)),
            "no undeclared-unit rule guesses a dimension: {rules:?}"
        );
    }

    /// A written unit reference is *set* for this family whatever it names: a dangling or
    /// malformed reference is rules 10313/10311's report, and no undeclared-unit rule fires
    /// beside it.
    #[test]
    fn a_dangling_or_malformed_unit_reference_is_set_for_the_family() {
        // Dangling: 10313 reports, 20513 does not.
        let rules = rules_of(&l3("1", "", &compartment(Some("3"), Some("noSuchUnit"))));
        assert!(rules.contains("10313"), "the dangling reference: {rules:?}");
        assert!(!rules.contains("20513"), "the reference is set: {rules:?}");

        // Malformed: 10311 reports, 20513 does not.
        let rules = rules_of(&l3("1", "", &compartment(Some("3"), Some("9bad"))));
        assert!(
            rules.contains("10311"),
            "the malformed reference: {rules:?}"
        );
        assert!(!rules.contains("20513"), "the reference is set: {rules:?}");

        // The same for a parameter: 10313 reports, 20702 does not.
        let parameter = r#"<listOfParameters><parameter id="p" constant="true" units="noSuchUnit"/></listOfParameters>"#;
        let rules = rules_of(&l3("1", "", parameter));
        assert!(rules.contains("10313"), "the dangling reference: {rules:?}");
        assert!(!rules.contains("20702"), "the reference is set: {rules:?}");
    }

    /// Rule 20616: a species with no `substanceUnits` of its own and no model-level
    /// `substanceUnits` reports; either declaration leaves it silent.
    #[test]
    fn a_species_reports_without_substance_units() {
        let body = |substance_units: Option<&str>| {
            let units =
                substance_units.map_or(String::new(), |it| format!(r#" substanceUnits="{it}""#));
            format!(
                r#"{}<listOfSpecies><species id="s" compartment="c" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false" initialAmount="1"{units}/></listOfSpecies>"#,
                compartment(Some("3"), Some("litre"))
            )
        };
        let rules = rules_of(&l3("1", "", &body(None)));
        assert!(
            rules.contains("20616"),
            "no substanceUnits anywhere: {rules:?}"
        );

        let rules = rules_of(&l3("1", r#" substanceUnits="mole""#, &body(None)));
        assert!(
            !rules.contains("20616"),
            "the model declares substanceUnits: {rules:?}"
        );

        let rules = rules_of(&l3("1", "", &body(Some("mole"))));
        assert!(
            !rules.contains("20616"),
            "the species declares substanceUnits: {rules:?}"
        );
    }

    /// Rule 20702: a parameter with no `units` reports; a written `units` leaves it silent.
    #[test]
    fn a_parameter_reports_without_units() {
        let parameter = |units: Option<&str>| {
            let units = units.map_or(String::new(), |it| format!(r#" units="{it}""#));
            format!(
                r#"<listOfParameters><parameter id="p" constant="true" value="1"{units}/></listOfParameters>"#
            )
        };
        let rules = rules_of(&l3("1", "", &parameter(None)));
        assert!(rules.contains("20702"), "no units: {rules:?}");

        let rules = rules_of(&l3("1", "", &parameter(Some("second"))));
        assert!(!rules.contains("20702"), "units are declared: {rules:?}");
    }

    /// Rule 21174 (Level 3 Version 2 only): a unitless local parameter reports at Version 2
    /// and is silent at Version 1, and a written `units` leaves it silent at Version 2.
    #[test]
    fn a_local_parameter_reports_without_units_at_version_2_only() {
        let body = |units: Option<&str>| {
            let units = units.map_or(String::new(), |it| format!(r#" units="{it}""#));
            format!(
                r#"<listOfReactions><reaction id="r" reversible="true" fast="false">
                  <kineticLaw><listOfLocalParameters><localParameter id="k" value="1"{units}/></listOfLocalParameters>
                  <math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math></kineticLaw>
                </reaction></listOfReactions>"#
            )
        };
        let rules = rules_of(&l3("2", "", &body(None)));
        assert!(
            rules.contains("21174"),
            "Version 2 reports 21174: {rules:?}"
        );

        let rules = rules_of(&l3("1", "", &body(None)));
        assert!(
            !rules.contains("21174"),
            "Version 1 states no 21174: {rules:?}"
        );

        let rules = rules_of(&l3("2", "", &body(Some("second"))));
        assert!(!rules.contains("21174"), "units are declared: {rules:?}");
    }

    /// A Level 2 document states none of the seven: a model of unitless compartments, species
    /// and parameters reports none of them there.
    #[test]
    fn the_family_is_silent_at_level_2() {
        let body = r#"<listOfCompartments><compartment id="c" size="1"/></listOfCompartments>
          <listOfSpecies><species id="s" compartment="c" initialAmount="1" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/></listOfSpecies>
          <listOfParameters><parameter id="p" constant="true" value="1"/></listOfParameters>"#;
        let rules = rules_of(&l2("5", body));
        assert!(
            FAMILY.iter().all(|id| !rules.contains(*id)),
            "Level 2 states none of the family: {rules:?}"
        );
    }

    /// The seven are reported only through `complete()` (or an explicit `with_rule`):
    /// `recommended()`, the default that `Sbml::validate` runs, reports none of them on a
    /// document that breaks all four shapes it can carry at once.
    #[test]
    fn the_family_is_reported_only_through_the_complete_profile() {
        let body = format!(
            r#"{}
              <listOfSpecies><species id="s" compartment="c" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false" initialAmount="1"/></listOfSpecies>
              <listOfParameters><parameter id="p" constant="true" value="1"/></listOfParameters>
              <listOfReactions><reaction id="r" reversible="true" fast="false">
                <kineticLaw><listOfLocalParameters><localParameter id="k" value="1"/></listOfLocalParameters>
                <math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math></kineticLaw>
              </reaction></listOfReactions>"#,
            compartment(None, None)
        );
        let document = l3("2", "", &body);
        let complete = rules_of(&document);
        for id in ["20518", "20616", "20702", "21174"] {
            assert!(
                complete.contains(id),
                "complete() reports {id}: {complete:?}"
            );
        }
        let recommended = recommended_rules(&document);
        for id in FAMILY {
            assert!(
                !recommended.contains(&id.to_string()),
                "recommended() leaves {id} out: {recommended:?}"
            );
        }
        // And an explicit `with_rule` brings one back under the recommended profile.
        let explicit = Sbml::read_str(&document)
            .expect("the test document is well-formed XML")
            .validate_profile(&ValidationProfile::recommended().with_rule("20702"), &[])
            .expect("validation runs");
        assert!(
            explicit.iter().any(|issue| issue.rule() == "20702"),
            "with_rule(\"20702\") reports it: {explicit:?}"
        );
        assert!(
            !explicit.iter().any(|issue| issue.rule() == "21174"),
            "the other family rules stay out: {explicit:?}"
        );
    }
}
