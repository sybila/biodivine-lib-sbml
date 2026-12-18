//! The reference family of the core rules: the value of an attribute "must be the identifier of
//! an existing object of one of these classes", and the constant-target rules that follow the same
//! references.
//!
//! Every rule of this module asks the index of the enclosing model ([`ModelIndex`]) a question the
//! index was built for - does an object of this class carry this identifier, and what `constant`
//! attribute does the document write on the object it finds - so the checks share one shape:
//!
//!  * **the class references** (rules `20216`, `20601`, `20617`, `20801`, `20901`, `20902`,
//!    `21107`, `21111`, `21211`) report when the identifier names no object of any permitted
//!    class. A reference the rule reads through a typed property is silent when the property is
//!    missing or does not convert: the type check of the element reports that condition, and a
//!    check may assume only what another rule already reports (task brief 3.5).
//!  * **the constant targets** (rules `20705`, `20903`, `20904`, `21212`) report when the object
//!    the reference names has the wrong `constant` attribute. They stay silent in three cases:
//!    when the reference names no object of a permitted class (the class reference of the same
//!    attribute reports it), when the `constant` attribute is not written at all (the object's own
//!    required-attribute rule reports that, and the default of an absent attribute is the reading
//!    of the rule, not of the index - task brief 3.4), and when the identifier names a package
//!    object, whose `constant` the core index does not carry.
//!
//! # The classes of a variable target, per level
//!
//! The Level 3 texts of rules `20801`, `20901`, `20902`, `20903`, `20904`, `21211` and `21212`
//! permit a `SpeciesReference` as a target; the Level 2 texts of the same rules do not. The class
//! set is therefore chosen by the level the document is read as ([`LevelVersion`]), which is also
//! what makes the Level 2 reading correct for W9 when it turns the Level 2 versions on.
//!
//! # The Level 3 Version 2 package clause
//!
//! The Level 3 Version 2 texts of `20801`, `20901`, `20902`, `21211` widen the permitted targets
//! to "any identifier in the SId namespace of the model belonging to an element defined by an SBML
//! Level 3 package as having with mathematical meaning" (the three variable rules add "and that
//! is allowed to change over the course of a simulation"). The first half of that clause is the
//! clause of rule `10215`, and the table that states it is data:
//! [`MATHEMATICAL_IDENTIFIER_EXTENSIONS`](crate::constants::element::MATHEMATICAL_IDENTIFIER_EXTENSIONS),
//! read here through the one function that walks it
//! ([`package_mathematical_identifiers`]). The
//! "allowed to change" half is a fact about the packages' own semantics that the core does not
//! model: the check admits every identifier the table states (reporting less is the side the task
//! brief's reading rules prefer), and a scoped identifier - a Qual `input`, visible only inside
//! its transition - never reaches these attributes, because none of them sits inside a transition
//! and the scope lookup finds no owner. A document of another version is not checked against the
//! clause at all: the Version 1 texts state no package widening.

use crate::constants::version::{document_level_version, LevelVersion};
use crate::core::sbase::SId;
use crate::core::validation::math::package_mathematical_identifiers;
use crate::core::{
    AssignmentRule, EventAssignment, InitialAssignment, Model, RateRule, Reaction,
    SimpleSpeciesReference, Species,
};
use crate::validation::{ModelIndex, ObjectClass};
use crate::xml::{XmlElement, XmlProperty, XmlWrapper};
use crate::SbmlIssue;

/// Whether the document of `element` is read as a Level 3 document.
///
/// The rules that exist only in Level 3 (`20216`, `20617`, `20705`, `21107`) ask this: their texts
/// are Level 3 texts, and an element of a Level 2 document that spells one of their attributes is
/// not an attribute the Level 2 specification knows (rule `20222` and the type check report it).
fn is_level_3(element: &XmlElement) -> bool {
    document_level_version(element).is_some_and(|it| it.level() == 3)
}

/// Whether the document of `element` is read as a Level 2 document.
fn is_level_2(element: &XmlElement) -> bool {
    document_level_version(element).is_some_and(|it| it.level() == 2)
}

/// The classes the seven variable-target rules of Level 3 permit, and their text.
///
/// The Level 2 texts of the same rules leave the `SpeciesReference` class out.
fn variable_target_classes(element: &XmlElement) -> (&'static [ObjectClass], &'static str) {
    if is_level_2(element) {
        (
            &[
                ObjectClass::Compartment,
                ObjectClass::Species,
                ObjectClass::Parameter,
            ],
            "Compartment, Species or Parameter",
        )
    } else {
        (
            &[
                ObjectClass::Compartment,
                ObjectClass::Species,
                ObjectClass::Parameter,
                ObjectClass::SpeciesReference,
            ],
            "Compartment, Species, Parameter or SpeciesReference",
        )
    }
}

/// The identifiers the packages a document declares contribute to a Level 3 Version 2 variable
/// target, or none when the clause does not apply: the clause is stated by the Version 2 texts of
/// rules `20801`, `20901`, `20902` and `21211` only, and an element of a document that is not
/// read as a modelled pair gets the conservative answer (no widening, task brief 3.4).
fn version_2_package_identifiers(element: &XmlElement) -> Vec<SId> {
    if document_level_version(element) != Some(LevelVersion::L3V2) {
        return Vec::new();
    }
    // The walk reaches every caller from inside a model, so the lookup cannot fail; a detached
    // element gets no widening.
    let Some(model) = Model::for_child_element(element) else {
        return Vec::new();
    };
    // The object element stands in for the formula of the attribute's owner: the local scope of a
    // table row is resolved by walking up from it, and none of these attributes sits inside a
    // transition, so no scoped identifier is ever contributed.
    package_mathematical_identifiers(element, &model)
}

/// Reports `element` under `rule` when the identifier `id` names no object of a permitted class.
#[allow(clippy::too_many_arguments)]
fn check_class_reference(
    element: &XmlElement,
    attr: &str,
    id: &SId,
    classes: &[ObjectClass],
    classes_text: &str,
    package_identifiers: &[SId],
    rule: &str,
    index: &ModelIndex,
    issues: &mut Vec<SbmlIssue>,
) {
    // An identifier can carry objects of more than one class, so the question is asked per class:
    // any object of a permitted class that carries the identifier satisfies the rule.
    if classes
        .iter()
        .any(|class| index.has_class(id.as_str(), *class))
    {
        return;
    }
    if package_identifiers.iter().any(|it| it == id) {
        return;
    }
    let tag = element.tag_name();
    let message = format!(
        "The value of the [{attr}] attribute ('{id}') of <{tag}> is not the identifier of an \
         existing {classes_text} object defined in the model."
    );
    issues.push(SbmlIssue::new(rule, element, message));
}

/// Reports `element` under `rule` when the object the identifier `id` names has the wrong
/// `constant` attribute: `true` where the rule requires `false` (`20903`, `20904`, `21212`), and
/// `false` where it requires `true` (`20705`).
///
/// Three cases stay silent, and each has its reason: the identifier names a package object (the
/// core index carries no `constant` for it), it names no object of a permitted class (the class
/// reference of the same attribute reports it, task brief 3.5), or the `constant` attribute is not
/// written at all at Level 3 (the object's own required-attribute rule reports that, and at Level 3
/// the default of an absent attribute is not the rule's reading - task brief 3.4; the index states
/// what is written and not what is concluded from it). At Level 2 an unwritten attribute reads as
/// the default the Level 2 schema states for the target's class (compartment and parameter `true`,
/// species `false`), which the suite's Level 2 documents of these rules pin; the default is the
/// rule's reading, and the function applies it.
///
/// Under an identifier carried by objects of more than one class the first object's attribute is
/// the one stated, as the index documents; rule `10301` reports the duplicate identifier of one
/// class, and no document of the suite pins the other reading.
#[allow(clippy::too_many_arguments)]
fn check_constant_target(
    element: &XmlElement,
    attr: &str,
    id: &SId,
    classes: &[ObjectClass],
    package_identifiers: &[SId],
    rule: &str,
    must_be_constant: bool,
    index: &ModelIndex,
    issues: &mut Vec<SbmlIssue>,
) {
    if package_identifiers.iter().any(|it| it == id) {
        return;
    }
    if !classes
        .iter()
        .any(|class| index.has_class(id.as_str(), *class))
    {
        return;
    }
    // The `constant` value the rule reads: the written attribute, or - at Level 2, where the
    // schema states a default for it and the suite's Level 2 documents of these rules read an
    // unwritten attribute as its default - the default of the target's class (the component
    // section of the Level 2 specification: compartment and parameter `constant` default to
    // `true`, species to `false`). The default is the rule's reading, which is what the module
    // documentation assigns to it; at Level 3 the check reads the written attribute only, as it
    // always has. An identifier carrying objects of more than one class takes the first class of
    // the index's set that has a default (the set is ordered, so the reading is deterministic).
    let written = index.object_constant(id.as_str());
    let effective = match written {
        Some(Some(value)) => Some(value),
        Some(None)
            if crate::constants::version::document_level_version(element)
                .is_some_and(|version| version.level() == 2) =>
        {
            index
                .classes_of(id.as_str())
                .into_iter()
                .flatten()
                .find_map(|class| match class {
                    ObjectClass::Compartment | ObjectClass::Parameter => Some(true),
                    ObjectClass::Species => Some(false),
                    _ => None,
                })
        }
        _ => None,
    };
    let wrong = match effective {
        Some(value) => value != must_be_constant,
        None => false,
    };
    if !wrong {
        return;
    }
    let tag = element.tag_name();
    let (found, required) = if must_be_constant {
        ("'false'", "'true'")
    } else {
        ("'true'", "'false'")
    };
    let message = format!(
        "The object the [{attr}] attribute ('{id}') of <{tag}> names has its [constant] attribute \
         set to {found}, but this rule requires {required}."
    );
    issues.push(SbmlIssue::new(rule, element, message));
}

/// ### Rule 20216
/// The value of the attribute `conversionFactor` on a [Model] object must be the identifier of an
/// existing [Parameter](crate::core::Parameter) object defined in the Model object's
/// ListOfParameters. A Level 3 rule: the Level 2 specification states no such attribute.
pub(crate) fn apply_rule_20216(model: &Model, index: &ModelIndex, issues: &mut Vec<SbmlIssue>) {
    if !is_level_3(model.xml_element()) {
        return;
    }
    // A missing or unparsable value is the type check's report; the rule asks about a value that
    // reads, and reads only as an identifier.
    let Ok(Some(factor)) = model.conversion_factor().get_checked() else {
        return;
    };
    check_class_reference(
        model.xml_element(),
        "conversionFactor",
        &factor,
        &[ObjectClass::Parameter],
        "Parameter",
        &[],
        "20216",
        index,
        issues,
    );
}

/// ### Rule 20617
/// The value of the attribute `conversionFactor` on a [Species] object must be the identifier of
/// an existing [Parameter](crate::core::Parameter) object defined in the enclosing Model object.
/// A Level 3 rule, as rule `20216` is.
pub(crate) fn apply_rule_20617(species: &Species, index: &ModelIndex, issues: &mut Vec<SbmlIssue>) {
    if !is_level_3(species.xml_element()) {
        return;
    }
    let Ok(Some(factor)) = species.conversion_factor().get_checked() else {
        return;
    };
    check_class_reference(
        species.xml_element(),
        "conversionFactor",
        &factor,
        &[ObjectClass::Parameter],
        "Parameter",
        &[],
        "20617",
        index,
        issues,
    );
}

/// ### Rule 20705
/// A [Parameter](crate::core::Parameter) object referenced by the attribute `conversionFactor` on
/// a [Species] or [Model] object must have a value of `true` for its attribute `constant`. The
/// check reads the `constant` attribute as the document writes it and stays silent when it is not
/// written (the parameter's required-attribute rule reports that) or when no parameter carries the
/// identifier (rules `20216` and `20617` report that). A Level 3 rule.
pub(crate) fn apply_rule_20705(
    element: &XmlElement,
    factor: &SId,
    index: &ModelIndex,
    issues: &mut Vec<SbmlIssue>,
) {
    if !is_level_3(element) {
        return;
    }
    check_constant_target(
        element,
        "conversionFactor",
        factor,
        &[ObjectClass::Parameter],
        &[],
        "20705",
        true,
        index,
        issues,
    );
}

/// ### Rule 20601
/// The value of the attribute `compartment` in a [Species] object must be the identifier of an
/// existing [Compartment](crate::core::Compartment) object defined in the enclosing Model object.
/// The text is stated in every level the crate reads, so the check runs wherever the walk does.
pub(crate) fn apply_rule_20601(species: &Species, index: &ModelIndex, issues: &mut Vec<SbmlIssue>) {
    let Ok(Some(compartment)) = species.compartment().get_checked() else {
        return;
    };
    check_class_reference(
        species.xml_element(),
        "compartment",
        &compartment,
        &[ObjectClass::Compartment],
        "Compartment",
        &[],
        "20601",
        index,
        issues,
    );
}

/// ### Rule 21107
/// The value of the attribute `compartment` in a [Reaction] object is optional, but if present,
/// must be the identifier of an existing [Compartment](crate::core::Compartment) object defined
/// in the model. A Level 3 rule: the Level 2 specification states no such attribute.
pub(crate) fn apply_rule_21107(
    reaction: &Reaction,
    index: &ModelIndex,
    issues: &mut Vec<SbmlIssue>,
) {
    if !is_level_3(reaction.xml_element()) {
        return;
    }
    let Ok(Some(compartment)) = reaction.compartment().get_checked() else {
        return;
    };
    check_class_reference(
        reaction.xml_element(),
        "compartment",
        &compartment,
        &[ObjectClass::Compartment],
        "Compartment",
        &[],
        "21107",
        index,
        issues,
    );
}

/// ### Rule 21111
/// The value of a [SpeciesReference](crate::core::SpeciesReference) object's `species` attribute
/// must be the identifier of an existing [Species] object in the model.
///
/// The suite expects the rule of a `<modifierSpeciesReference>` too (document
/// `21111-fail-01-19-sev2-l3v1`), and the Level 2 texts state it of the species references of
/// every list, so the check runs on all three lists of a reaction through the shared supertype
/// [`SimpleSpeciesReference`].
pub(crate) fn apply_rule_21111<T: SimpleSpeciesReference + XmlWrapper>(
    reference: &T,
    index: &ModelIndex,
    issues: &mut Vec<SbmlIssue>,
) {
    let Ok(Some(id)) = reference.species().get_checked() else {
        return;
    };
    check_class_reference(
        reference.xml_element(),
        "species",
        &id,
        &[ObjectClass::Species],
        "Species",
        &[],
        "21111",
        index,
        issues,
    );
}

/// ### Rule 20801
/// The value of the attribute `symbol` in an [InitialAssignment] object must be the identifier of
/// an existing [Compartment](crate::core::Compartment), [Species],
/// [Parameter](crate::core::Parameter) or [SpeciesReference](crate::core::SpeciesReference)
/// object defined in the model, and in Level 3 Version 2 also any identifier the packages
/// contribute to a variable target (the module documentation states the reading).
pub(crate) fn apply_rule_20801(
    assignment: &InitialAssignment,
    index: &ModelIndex,
    issues: &mut Vec<SbmlIssue>,
) {
    let element = assignment.xml_element();
    let Ok(Some(symbol)) = assignment.symbol().get_checked() else {
        return;
    };
    let (classes, classes_text) = variable_target_classes(element);
    check_class_reference(
        element,
        "symbol",
        &symbol,
        classes,
        classes_text,
        &version_2_package_identifiers(element),
        "20801",
        index,
        issues,
    );
}

/// ### Rules 20901 and 20903
/// The value of an [AssignmentRule] object's `variable`
/// attribute must be the identifier of an existing variable-target object defined in the model
/// (rule `20901`), and that object must have a value of `false` for its `constant` attribute
/// (rule `20903`).
pub(crate) fn apply_rule_20901_and_20903(
    rule: &AssignmentRule,
    index: &ModelIndex,
    issues: &mut Vec<SbmlIssue>,
) {
    let element = rule.xml_element();
    let Ok(Some(variable)) = rule.variable().get_checked() else {
        return;
    };
    let (classes, classes_text) = variable_target_classes(element);
    let package_identifiers = version_2_package_identifiers(element);
    check_class_reference(
        element,
        "variable",
        &variable,
        classes,
        classes_text,
        &package_identifiers,
        "20901",
        index,
        issues,
    );
    check_constant_target(
        element,
        "variable",
        &variable,
        classes,
        &package_identifiers,
        "20903",
        false,
        index,
        issues,
    );
}

/// ### Rules 20902 and 20904
/// The value of a [RateRule] object's `variable` attribute must be
/// the identifier of an existing variable-target object defined in the model (rule `20902`), and
/// that object must have a value of `false` for its `constant` attribute (rule `20904`).
pub(crate) fn apply_rule_20902_and_20904(
    rule: &RateRule,
    index: &ModelIndex,
    issues: &mut Vec<SbmlIssue>,
) {
    let element = rule.xml_element();
    let Ok(Some(variable)) = rule.variable().get_checked() else {
        return;
    };
    let (classes, classes_text) = variable_target_classes(element);
    let package_identifiers = version_2_package_identifiers(element);
    check_class_reference(
        element,
        "variable",
        &variable,
        classes,
        classes_text,
        &package_identifiers,
        "20902",
        index,
        issues,
    );
    check_constant_target(
        element,
        "variable",
        &variable,
        classes,
        &package_identifiers,
        "20904",
        false,
        index,
        issues,
    );
}

/// ### Rules 21211 and 21212
/// The value of the attribute `variable` in an [EventAssignment] object may only be the identifier
/// of an existing variable-target object in the model (rule `21211`), and that object must have a
/// value of `false` for its `constant` attribute (rule `21212`).
pub(crate) fn apply_rule_21211_and_21212(
    assignment: &EventAssignment,
    index: &ModelIndex,
    issues: &mut Vec<SbmlIssue>,
) {
    let element = assignment.xml_element();
    let Ok(Some(variable)) = assignment.variable().get_checked() else {
        return;
    };
    let (classes, classes_text) = variable_target_classes(element);
    let package_identifiers = version_2_package_identifiers(element);
    check_class_reference(
        element,
        "variable",
        &variable,
        classes,
        classes_text,
        &package_identifiers,
        "21211",
        index,
        issues,
    );
    check_constant_target(
        element,
        "variable",
        &variable,
        classes,
        &package_identifiers,
        "21212",
        false,
        index,
        issues,
    );
}
#[cfg(test)]
mod tests {
    use crate::test_support::rules_of;

    /// A Level 3 document of the given version whose `<model>` element carries `attributes` and
    /// whose content is `body`.
    ///
    /// The core namespace is the Version 1 one and the `level`/`version` attributes carry the
    /// version: that is the shape the test-suite harness gives its `l3v2` documents, and the
    /// attributes are what the version predicates of this crate read (they win over the
    /// namespace, as `src/constants/version.rs` documents).
    fn document(version: &str, attributes: &str, body: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="{version}">
  <model {attributes}>{body}</model>
</sbml>"#
        )
    }

    /// The lists the documents share, in the order the content model states them. The documents
    /// that need a parameter add [`PARAMETERS`] themselves.
    const COMPARTMENTS: &str = r#"<listOfCompartments>
      <compartment id="c" constant="true"/>
    </listOfCompartments>"#;
    const SPECIES: &str = r#"<listOfSpecies>
      <species id="s" compartment="c" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/>
    </listOfSpecies>"#;
    const PARAMETERS: &str = r#"<listOfParameters>
      <parameter id="p" constant="true"/>
      <parameter id="q" constant="false"/>
    </listOfParameters>"#;

    /// A `<species>` whose `compartment` is `compartment` and whose `conversionFactor` is
    /// `factor`, over the base compartment.
    fn species(compartment: &str, factor: Option<&str>) -> String {
        let factor = factor.map_or(String::new(), |it| format!(r#" conversionFactor="{it}""#));
        format!(
            r#"<listOfSpecies>
      <species id="s" compartment="{compartment}" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"{factor}/>
    </listOfSpecies>"#
        )
    }

    /// A `<reaction>` with one reactant and one product, over the base body; `attributes` are the
    /// reaction's own attributes.
    fn reaction(attributes: &str, reactant: &str, product: Option<&str>) -> String {
        let product = product.map_or(String::new(), |reference| {
            format!("<listOfProducts>{reference}</listOfProducts>")
        });
        format!(
            r#"<listOfReactions>
      <reaction id="r" reversible="true" fast="false" {attributes}>
        <listOfReactants>{reactant}</listOfReactants>
        {product}
      </reaction>
    </listOfReactions>"#
        )
    }

    /// An `<event>` with one trigger and one event assignment on `variable`.
    fn event(variable: &str) -> String {
        format!(
            r#"<listOfEvents>
      <event id="e" useValuesFromTriggerTime="true">
        <trigger persistent="true" initialValue="true"><math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math></trigger>
        <listOfEventAssignments>
          <eventAssignment variable="{variable}"><math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math></eventAssignment>
        </listOfEventAssignments>
      </event>
    </listOfEvents>"#
        )
    }

    /// Rule 20216: the model's `conversionFactor` must name a parameter of the model. The
    /// breaking document names a parameter the model does not hold, so rule 20705 stays silent:
    /// it asks about a parameter that exists.
    #[test]
    fn the_model_conversion_factor_names_a_parameter_of_the_model() {
        let breaking = document(
            "1",
            r#"conversionFactor="p2""#,
            &format!("{COMPARTMENTS}{SPECIES}"),
        );
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("20216"),
            "the document breaks rule 20216: {rules:?}"
        );
        let fine = document(
            "1",
            r#"conversionFactor="p""#,
            &format!("{COMPARTMENTS}{SPECIES}{PARAMETERS}"),
        );
        let rules = rules_of(&fine);
        assert!(
            !rules.contains("20216") && !rules.contains("20705"),
            "the similar document is fine: {rules:?}"
        );
    }

    /// Rule 20601: the species' `compartment` must name a compartment of the model.
    #[test]
    fn the_species_compartment_names_a_compartment_of_the_model() {
        let breaking = document("1", "", &format!("{COMPARTMENTS}{}", species("nope", None)));
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("20601"),
            "the document breaks rule 20601: {rules:?}"
        );
        let fine = document("1", "", &format!("{COMPARTMENTS}{SPECIES}"));
        let rules = rules_of(&fine);
        assert!(
            !rules.contains("20601"),
            "the similar document is fine: {rules:?}"
        );
    }

    /// Rule 20617: the species' `conversionFactor` must name a parameter of the model.
    #[test]
    fn the_species_conversion_factor_names_a_parameter_of_the_model() {
        let breaking = document(
            "1",
            "",
            &format!("{COMPARTMENTS}{}", species("c", Some("p2"))),
        );
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("20617"),
            "the document breaks rule 20617: {rules:?}"
        );
        let fine = document(
            "1",
            "",
            &format!("{COMPARTMENTS}{}{PARAMETERS}", species("c", Some("p"))),
        );
        let rules = rules_of(&fine);
        assert!(
            !rules.contains("20617") && !rules.contains("20705"),
            "the similar document is fine: {rules:?}"
        );
    }

    /// Rule 20705: the parameter a `conversionFactor` names must be constant. The parameter `q`
    /// exists and is not constant, so rule 20617 stays silent and only 20705 reports.
    #[test]
    fn the_species_conversion_factor_names_a_constant_parameter() {
        let breaking = document(
            "1",
            "",
            &format!("{COMPARTMENTS}{}{PARAMETERS}", species("c", Some("q"))),
        );
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("20705"),
            "the document breaks rule 20705: {rules:?}"
        );
        let fine = document(
            "1",
            "",
            &format!("{COMPARTMENTS}{}{PARAMETERS}", species("c", Some("p"))),
        );
        let rules = rules_of(&fine);
        assert!(
            !rules.contains("20705"),
            "the similar document is fine: {rules:?}"
        );
    }

    /// Rule 20801: the initial assignment's `symbol` must name a variable-target object of the
    /// model.
    #[test]
    fn the_initial_assignment_symbol_names_a_variable_target() {
        let breaking = document(
            "1",
            "",
            &format!(
                "{COMPARTMENTS}{SPECIES}{PARAMETERS}
    <listOfInitialAssignments>
      <initialAssignment symbol=\"nope\"><math xmlns=\"http://www.w3.org/1998/Math/MathML\"><cn>1</cn></math></initialAssignment>
    </listOfInitialAssignments>"
            ),
        );
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("20801"),
            "the document breaks rule 20801: {rules:?}"
        );
        let fine = document(
            "1",
            "",
            &format!(
                "{COMPARTMENTS}{SPECIES}{PARAMETERS}
    <listOfInitialAssignments>
      <initialAssignment symbol=\"p\"><math xmlns=\"http://www.w3.org/1998/Math/MathML\"><ci>p</ci></math></initialAssignment>
    </listOfInitialAssignments>"
            ),
        );
        let rules = rules_of(&fine);
        assert!(
            !rules.contains("20801"),
            "the similar document is fine: {rules:?}"
        );
    }

    /// Rules 20901 and 20902: the rule's `variable` must name a variable-target object of the
    /// model. The species `s` is not constant, so the fine document does not break 20903 or
    /// 20904 either.
    #[test]
    fn the_rule_variable_names_a_variable_target() {
        for (rule_tag, breaking_id, fine_id) in [
            ("assignmentRule", "20901", "20903"),
            ("rateRule", "20902", "20904"),
        ] {
            let breaking = document(
                "1",
                "",
                &format!(
                    "{COMPARTMENTS}{SPECIES}
    <listOfRules>
      <{rule_tag} variable=\"nope\"><math xmlns=\"http://www.w3.org/1998/Math/MathML\"><cn>1</cn></math></{rule_tag}>
    </listOfRules>"
                ),
            );
            let rules = rules_of(&breaking);
            assert!(
                rules.contains(breaking_id),
                "the document breaks rule {breaking_id}: {rules:?}"
            );
            assert!(
                !rules.contains(fine_id),
                "the constant rule stays silent on a broken reference: {rules:?}"
            );
            let fine = document(
                "1",
                "",
                &format!(
                    "{COMPARTMENTS}{SPECIES}
    <listOfRules>
      <{rule_tag} variable=\"s\"><math xmlns=\"http://www.w3.org/1998/Math/MathML\"><cn>1</cn></math></{rule_tag}>
    </listOfRules>"
                ),
            );
            let rules = rules_of(&fine);
            assert!(
                !rules.contains(breaking_id) && !rules.contains(fine_id),
                "the similar document is fine: {rules:?}"
            );
        }
    }

    /// Rule 20903: the assignment rule's variable must not name a constant object. The breaking
    /// document names the constant compartment `c` and the constant product reference `gh`; the
    /// fine document names the species `s`, which is not constant, and the same reference with
    /// `constant="false"`.
    #[test]
    fn the_assignment_rule_variable_is_not_constant() {
        let constant_reference = r#"<speciesReference id="gh" species="s" constant="true"/>"#;
        let breaking = document(
            "1",
            "",
            &format!(
                "{COMPARTMENTS}{SPECIES}
    <listOfRules>
      <assignmentRule variable=\"c\"><math xmlns=\"http://www.w3.org/1998/Math/MathML\"><cn>1</cn></math></assignmentRule>
      <assignmentRule variable=\"gh\"><math xmlns=\"http://www.w3.org/1998/Math/MathML\"><cn>1</cn></math></assignmentRule>
    </listOfRules>
    {}",
                reaction("", constant_reference, None)
            ),
        );
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("20903"),
            "the document breaks rule 20903: {rules:?}"
        );
        let fine = document(
            "1",
            "",
            &format!(
                "{COMPARTMENTS}{SPECIES}
    <listOfRules>
      <assignmentRule variable=\"s\"><math xmlns=\"http://www.w3.org/1998/Math/MathML\"><cn>1</cn></math></assignmentRule>
    </listOfRules>
    {}",
                reaction("", r#"<speciesReference species="s" constant="false"/>"#, None)
            ),
        );
        let rules = rules_of(&fine);
        assert!(
            !rules.contains("20903"),
            "the similar document is fine: {rules:?}"
        );
    }

    /// Rule 20904: the rate rule's variable must not name a constant object, as rule 20903 asks
    /// of the assignment rule.
    #[test]
    fn the_rate_rule_variable_is_not_constant() {
        let breaking = document(
            "1",
            "",
            &format!(
                "{COMPARTMENTS}{SPECIES}
    <listOfRules>
      <rateRule variable=\"c\"><math xmlns=\"http://www.w3.org/1998/Math/MathML\"><cn>1</cn></math></rateRule>
    </listOfRules>"
            ),
        );
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("20904"),
            "the document breaks rule 20904: {rules:?}"
        );
        let fine = document(
            "1",
            "",
            &format!(
                "{COMPARTMENTS}{SPECIES}
    <listOfRules>
      <rateRule variable=\"s\"><math xmlns=\"http://www.w3.org/1998/Math/MathML\"><cn>1</cn></math></rateRule>
    </listOfRules>"
            ),
        );
        let rules = rules_of(&fine);
        assert!(
            !rules.contains("20904"),
            "the similar document is fine: {rules:?}"
        );
    }

    /// Rule 21107: the reaction's optional `compartment` must name a compartment of the model.
    #[test]
    fn the_reaction_compartment_names_a_compartment_of_the_model() {
        let reference = r#"<speciesReference species="s" constant="false"/>"#;
        let breaking = document(
            "1",
            "",
            &format!(
                "{COMPARTMENTS}{SPECIES}{}",
                reaction(r#"compartment="nope""#, reference, None)
            ),
        );
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("21107"),
            "the document breaks rule 21107: {rules:?}"
        );
        let fine = document(
            "1",
            "",
            &format!(
                "{COMPARTMENTS}{SPECIES}{}",
                reaction(r#"compartment="c""#, reference, None)
            ),
        );
        let rules = rules_of(&fine);
        assert!(
            !rules.contains("21107"),
            "the similar document is fine: {rules:?}"
        );
    }

    /// Rule 21111: the species reference's `species` must name a species of the model, on the
    /// reactant list and on the modifier list alike (the suite expects the rule of the modifier
    /// reference, `21111-fail-01-19-sev2-l3v1`).
    #[test]
    fn the_species_reference_names_a_species_of_the_model() {
        let breaking = document(
            "1",
            "",
            &format!(
                "{COMPARTMENTS}{SPECIES}{}",
                reaction(
                    "",
                    r#"<speciesReference species="nope" constant="false"/>"#,
                    None
                )
            ),
        );
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("21111"),
            "the document breaks rule 21111: {rules:?}"
        );
        let fine = document(
            "1",
            "",
            &format!(
                "{COMPARTMENTS}{SPECIES}{}",
                reaction(
                    "",
                    r#"<speciesReference species="s" constant="false"/>"#,
                    None
                )
            ),
        );
        let rules = rules_of(&fine);
        assert!(
            !rules.contains("21111"),
            "the similar document is fine: {rules:?}"
        );

        let breaking = document(
            "1",
            "",
            &format!(
                "{COMPARTMENTS}{SPECIES}
    <listOfReactions>
      <reaction id=\"r\" reversible=\"true\" fast=\"false\">
        <listOfReactants><speciesReference species=\"s\" constant=\"false\"/></listOfReactants>
        <listOfModifiers><modifierSpeciesReference species=\"nope\"/></listOfModifiers>
      </reaction>
    </listOfReactions>"
            ),
        );
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("21111"),
            "the modifier document breaks rule 21111: {rules:?}"
        );
        let fine = document(
            "1",
            "",
            &format!(
                "{COMPARTMENTS}{SPECIES}
    <listOfReactions>
      <reaction id=\"r\" reversible=\"true\" fast=\"false\">
        <listOfReactants><speciesReference species=\"s\" constant=\"false\"/></listOfReactants>
        <listOfModifiers><modifierSpeciesReference species=\"s\"/></listOfModifiers>
      </reaction>
    </listOfReactions>"
            ),
        );
        let rules = rules_of(&fine);
        assert!(
            !rules.contains("21111"),
            "the modifier document that is fine: {rules:?}"
        );
    }

    /// Rules 21211 and 21212: the event assignment's `variable` must name a variable-target
    /// object of the model, and that object must not be constant.
    #[test]
    fn the_event_assignment_variable_names_a_non_constant_variable_target() {
        let breaking = document(
            "1",
            "",
            &format!("{COMPARTMENTS}{SPECIES}{}", event("nope")),
        );
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("21211") && !rules.contains("21212"),
            "the document breaks rule 21211 and not 21212: {rules:?}"
        );
        let breaking = document("1", "", &format!("{COMPARTMENTS}{SPECIES}{}", event("c")));
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("21212") && !rules.contains("21211"),
            "the constant document breaks rule 21212 and not 21211: {rules:?}"
        );
        let fine = document("1", "", &format!("{COMPARTMENTS}{SPECIES}{}", event("s")));
        let rules = rules_of(&fine);
        assert!(
            !rules.contains("21211") && !rules.contains("21212"),
            "the similar document is fine: {rules:?}"
        );
    }

    /// The Level 3 Version 2 package clause of rule 20801: the `symbol` of an initial assignment
    /// may name an identifier a package gives mathematical meaning in a Version 2 document, and
    /// may not in a Version 1 one. The Qual `qualitativeSpecies` is the class the table states.
    #[test]
    fn the_version_2_package_clause_widens_the_symbol_targets() {
        let document_of_version = |version: &str| {
            // The Version 2 document carries the Version 2 core namespace: the version
            // predicates read the attributes either way, but a document that declares a version
            // its namespace does not carry breaks rule 20103 as well.
            format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version{v}/core"
      xmlns:qual="http://www.sbml.org/sbml/level3/version1/qual/version1"
      level="3" version="{version}">
  <model>
    {COMPARTMENTS}{SPECIES}
    <qual:listOfQualitativeSpecies>
      <qual:qualitativeSpecies qual:id="q" qual:compartment="c" qual:constant="false" qual:initialLevel="0" qual:maxLevel="1"/>
    </qual:listOfQualitativeSpecies>
    <listOfInitialAssignments>
      <initialAssignment symbol="q"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci>q</ci></math></initialAssignment>
    </listOfInitialAssignments>
  </model>
</sbml>"#,
                v = if version == "2" { 2 } else { 1 }
            )
        };
        let rules = rules_of(&document_of_version("2"));
        assert!(
            !rules.contains("20801"),
            "the Version 2 document admits the package identifier: {rules:?}"
        );
        let rules = rules_of(&document_of_version("1"));
        assert!(
            rules.contains("20801"),
            "the Version 1 document does not: {rules:?}"
        );
    }
}
