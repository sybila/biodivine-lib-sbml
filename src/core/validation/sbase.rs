use crate::core::validation::{
    check_identifier_uniqueness, is_level_3_version_1, matches_sboterm_pattern,
    matches_sid_pattern, matches_xml_id_pattern,
};
use crate::core::{MetaId, SBase, SId};
use crate::xml::{OptionalXmlChild, OptionalXmlProperty, XmlElement, XmlProperty, XmlWrapper};
use crate::SbmlIssue;
use std::collections::HashSet;

/// Validation of rules that are relevant to *all* objects that implement [SBase].
pub(crate) fn validate_sbase<T: SBase>(
    object: &T,
    issues: &mut Vec<SbmlIssue>,
    identifiers: &mut HashSet<SId>,
    meta_ids: &mut HashSet<MetaId>,
) {
    let xml_element = object.xml_element();
    let id = object.id();
    let meta_id = object.meta_id();
    let sbo_term = object.sbo_term();

    // These rules have to be checked first, because they validate the format of each attribute.
    apply_rule_10310(id.get_raw(), xml_element, issues);
    apply_rule_10309(meta_id.get_raw(), xml_element, issues);
    apply_rule_10308(sbo_term.get_raw(), xml_element, issues);

    apply_rule_10307(meta_id.get(), xml_element, issues, meta_ids);
    if let Ok(id) = id.get_checked() {
        apply_rule_10301(id, xml_element, issues, identifiers);
    }

    if let Some(annotation) = object.annotation().get() {
        apply_rule_10401(&annotation, issues);
        apply_rule_10402(&annotation, issues);
    }
}

/// ### Rule 10301
/// The value of the attribute id on every instance of the following classes of objects must be unique
/// across the set of all id attribute values of all such objects in a model:
/// [AlgebraicRule](crate::core::rule::AlgebraicRule), [AssignmentRule](crate::core::rule::AssignmentRule),
/// [Compartment](crate::core::Compartment), [Constraint](crate::core::Constraint), [Delay](crate::core::Delay),
/// [Event](crate::core::Event), [EventAssignment](crate::core::EventAssignment),
/// [FunctionDefinition](crate::core::FunctionDefinition),
/// [InitialAssignment](crate::core::InitialAssignment), [KineticLaw](crate::core::KineticLaw),
/// [ListOfCompartments](crate::core::Model::compartments), [ListOfConstraints](crate::core::Model::constraints),
/// [ListOfEventAssignments](crate::core::Event::event_assignments), [ListOfEvents](crate::core::Model::events),
/// [ListOfFunctionDefinitions](crate::core::Model::function_definitions),
/// [ListOfInitialAssignments](crate::core::Model::initial_assignments),
/// [ListOfLocalParameters](crate::core::KineticLaw::local_parameters),
/// [ListOfModifierSpeciesReferences](crate::core::Reaction::modifiers), [ListOfParameters](crate::core::Model::parameters),
/// [ListOfReactions](crate::core::Model::reactions), [ListOfRules](crate::core::Model::rules),
/// [ListOfSpecies](crate::core::Model::species), [ListOfSpeciesReferences](crate::core::Reaction::reactants),
/// [ListOfUnitDefinitions](crate::core::Model::unit_definitions), [ListOfUnits](crate::core::UnitDefinition::units),
/// [Model](crate::core::Model), [ModifierSpeciesReference](crate::core::ModifierSpeciesReference),
/// [Parameter](crate::core::Parameter), [Priority](crate::core::Priority), [RateRule](crate::core::RateRule),
/// [Reaction](crate::core::Reaction), [Species](crate::core::Species), [SpeciesReference](crate::core::SpeciesReference),
/// [Trigger](crate::core::Trigger), and [Unit](crate::core::Unit), plus the *id* attribute values of any SBML Level 3 package
/// element defined to be in the *SId* namespace of the [Model](crate::core::Model).
///
/// The package half of the rule ("plus the id attribute values of any SBML Level 3 package
/// element") is not this check's: each package states the identifier namespace of its own
/// classes in a rule of its own (for example `multi-10301`, which extends the uniqueness of the
/// core identifiers to the identifiers of the multi classes), and the package's document pass is
/// the check that reports it.
pub(crate) fn apply_rule_10301(
    id: Option<SId>,
    xml_element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    identifiers: &mut HashSet<SId>,
) {
    // The rule names its classes explicitly, and it is not a rule about "every object with an id":
    // a `UnitDefinition` has its own rule (10302), a `LocalParameter` has its own (10303), and an
    // object of a class the list does not name is not covered by this rule at all. Reporting an id
    // conflict on such an object is a false positive - the corpus has 30 of them, all of the shape
    // "two unit definitions or two local parameters share an id" - so the class is checked first.
    // The class list is a property of the document's version: the Level 3 Version 1 text names nine
    // classes and the Version 2 text names the longer list below, so a Version 1 document is
    // checked against its own list (a conflict on a class only Version 2 names is not a 10301
    // there).
    let classes = if is_level_3_version_1(xml_element) {
        RULES_10301_CLASSES_L3V1
    } else {
        RULES_10301_CLASSES
    };
    if !classes.contains(&xml_element.tag_name().as_str()) {
        return;
    }
    check_identifier_uniqueness("10301", "id", id, xml_element, issues, identifiers);
}

/// The classes whose `id` has to be unique across a model, as the Level 3 Version 1 rule 10301
/// names them: nine of them, `Model`, `FunctionDefinition`, `Compartment`, `Species`,
/// `Reaction`, `SpeciesReference`, `ModifierSpeciesReference`, `Event` and `Parameter`.
///
/// A class the Version 2 list adds (a rule, a constraint, a delay, the container classes, ...) is
/// not part of the Version 1 rule, so a Version 1 document is not reported for a conflict on one
/// of them.
pub(crate) const RULES_10301_CLASSES_L3V1: &[&str] = &[
    "model",
    "functionDefinition",
    "compartment",
    "species",
    "reaction",
    "speciesReference",
    "modifierSpeciesReference",
    "event",
    "parameter",
];

/// The classes whose `id` has to be unique across a model, as L3V2 rule 10301 names them.
///
/// The list is the rule text of the specification: the Level 3 Version 2 class list, which
/// contains the container classes as well as the object classes, because the rule names both.
/// It deliberately does not contain `UnitDefinition`, `LocalParameter` or
/// `LocalSpeciesReference`: they have rules of their own (10302 and 10303) and are therefore
/// not part of this one.
pub(crate) const RULES_10301_CLASSES: &[&str] = &[
    "algebraicRule",
    "assignmentRule",
    "compartment",
    "constraint",
    "delay",
    "event",
    "eventAssignment",
    "functionDefinition",
    "initialAssignment",
    "kineticLaw",
    "listOfCompartments",
    "listOfConstraints",
    "listOfEventAssignments",
    "listOfEvents",
    "listOfFunctionDefinitions",
    "listOfInitialAssignments",
    "listOfLocalParameters",
    "listOfModifierSpeciesReferences",
    "listOfParameters",
    "listOfReactions",
    "listOfRules",
    "listOfSpecies",
    "listOfSpeciesReferences",
    "listOfUnitDefinitions",
    "listOfUnits",
    "model",
    "modifierSpeciesReference",
    "parameter",
    "priority",
    "rateRule",
    "reaction",
    "species",
    "speciesReference",
    "trigger",
    "unit",
];

/// ### Rule 10307
/// Every *metaid* attribute value must be unique across the set of all *metaid* values in a model.
pub(crate) fn apply_rule_10307(
    meta_id: Option<MetaId>,
    xml_element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    meta_ids: &mut HashSet<MetaId>,
) {
    check_identifier_uniqueness("10307", "meta_id", meta_id, xml_element, issues, meta_ids);
}

/// ### Rule 10308
/// The value of the attribute *sboTerm* must always conform to the syntax of the SBML data type
/// **SBOTerm**, which is a string consisting of the characters `S', `B', `O', ':', followed by
/// exactly seven digits.
pub(crate) fn apply_rule_10308(
    sbo_term: Option<String>,
    xml_element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
) {
    if !matches_sboterm_pattern(sbo_term.as_deref()) {
        let message = format!(
            "The [sboTerm] attribute value ('{0}') does not conform to the syntax of SBOTerm data type.",
            sbo_term.unwrap()
        );
        issues.push(SbmlIssue::new("10308", xml_element, message))
    }
}

/// ### Rule 10309
/// The value of a *metaid* attribute must always conform to the syntax of the *XML* data type **ID**.
pub(crate) fn apply_rule_10309(
    meta_id: Option<String>,
    xml_element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
) {
    if !matches_xml_id_pattern(meta_id.as_deref()) {
        let message = format!(
            "The [metaId] attribute value ('{0}') does not conform to the syntax of XML 1.0 ID data type.",
            meta_id.unwrap()
        );
        issues.push(SbmlIssue::new("10309", xml_element, message))
    }
}

/// ### Rule 10310
/// The value of an *id* attribute must always conform to the syntax of the SBML data type **SId**.
pub(crate) fn apply_rule_10310(
    id: Option<String>,
    xml_element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
) {
    if !matches_sid_pattern(id.as_deref()) {
        let message = format!(
            "The [id] attribute value ('{0}') does not conform to the syntax of SId data type.",
            id.unwrap()
        );
        issues.push(SbmlIssue::new("10310", xml_element, message))
    }
}

//  Rule 10312 ("the value of a `name` attribute must always conform to the syntax of type
//  `string`") has no check, and it is listed as a disabled rule in `validated-rules.txt`.
//
//  `xs:string` is the value space of every character sequence XML admits, so a document the parser
//  accepted cannot violate it: the only values that are not `string` values, the control characters
//  and the two non-characters `U+FFFE` and `U+FFFF`, cannot appear in a parsed document at all. The
//  check that used to be here tested the *escaped* spelling of the value against a pattern that
//  forbade `&`, `'` and `"`, but `biodivine-lib-xml-dom` unescapes an attribute value before the
//  library reads it, so a model named `A & B` (written `name="A &amp; B"`) was reported as a
//  violation. Removing the check is therefore the whole repair, and the rule stays out of the
//  comparison set: enabling it would ask the corpus harness for a rule no input can trigger.

/// ### Rule 10401
/// Every top-level XML element within an **Annotation** object must have an XML namespace declared.
pub(crate) fn apply_rule_10401(annotation: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let top_level_elements = annotation.child_elements();

    for element in top_level_elements {
        // "Declared" includes a namespace an ancestor declares: an element that inherits the
        // document's default namespace has one, and only an element in *no* namespace violates
        // the rule. `namespace_url` answers "" exactly for that element.
        if element.namespace_url().is_empty() {
            let message = format!(
                "XML namespace not declared for '{0}' in annotation.",
                element.full_name()
            );
            issues.push(SbmlIssue::new("10401", element.xml_element(), message))
        }
    }
}

/// ### Rule 10402
/// A given XML namespace cannot be the namespace of more than *one* top-level element within a
/// given **Annotation** object.
pub(crate) fn apply_rule_10402(annotation: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let top_level_elements =
        annotation.child_elements_filtered(|el| !el.namespace_url().is_empty());
    let mut unique_namespaces: HashSet<String> = HashSet::new();

    for element in top_level_elements {
        let namespace = element.namespace_url();

        if unique_namespaces.contains(&namespace) {
            let message = format!(
                "XML namespace '{namespace}' found in multiple top-level elements of <annotation>."
            );
            issues.push(SbmlIssue::new("10402", &element, message));
        } else {
            unique_namespaces.insert(namespace);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::Sbml;
    use std::collections::BTreeSet;

    /// The rule ids of a report, so an assertion names the rule it is about.
    fn rules_of(document: &str) -> BTreeSet<String> {
        Sbml::read_str(document)
            .expect("the document is well-formed XML")
            .validate()
            .expect("validation cannot be cancelled")
            .into_iter()
            .map(|issue| issue.rule().to_string())
            .collect()
    }

    /// ### Rule 10301
    /// All the identifiers of the model must be unique across the model, for the object classes the
    /// rule names.
    ///
    /// ### Rule 10302
    /// The identifier of a `UnitDefinition` must be unique within the model, and a `UnitDefinition`
    /// is *not* in the class list of 10301 (it has its own rule), so two unit definitions that share
    /// an identifier are a 10302 and never a 10301.
    #[test]
    fn two_unit_definitions_with_one_identifier_are_10302_and_not_10301() {
        let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model>
    <listOfUnitDefinitions>
      <unitDefinition id="u"><listOfUnits><unit kind="second"/></listOfUnits></unitDefinition>
      <unitDefinition id="u"><listOfUnits><unit kind="second"/></listOfUnits></unitDefinition>
    </listOfUnitDefinitions>
  </model>
</sbml>"#;
        let rules = rules_of(document);
        assert!(rules.contains("10302"), "expected 10302 in {rules:?}");
        assert!(
            !rules.contains("10301"),
            "10301 must not cover a UnitDefinition (rule 10302 owns it): {rules:?}"
        );
    }

    /// ### Rule 10301, the version difference
    /// The Level 3 Version 1 text of the rule names nine classes and the Version 2 text a longer
    /// list, so a conflict on a class only Version 2 names (here an `AssignmentRule`) is a 10301 in
    /// a Version 2 document and *not* a 10301 in a Version 1 one. Both documents are otherwise
    /// identical, so the version is the only difference.
    #[test]
    fn the_class_list_of_10301_follows_the_document_version() {
        let rules_of_version = |version: &str| {
            let document = format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version{version}/core" level="3" version="{version}">
  <model>
    <listOfParameters><parameter id="p" constant="true"/></listOfParameters>
    <listOfRules>
      <assignmentRule id="r" variable="p"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci>p</ci></math></assignmentRule>
      <assignmentRule id="r" variable="p"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci>p</ci></math></assignmentRule>
    </listOfRules>
  </model>
</sbml>"#
            );
            rules_of(&document)
        };
        assert!(
            rules_of_version("2").contains("10301"),
            "L3V2 10301 names AssignmentRule"
        );
        assert!(
            !rules_of_version("1").contains("10301"),
            "L3V1 10301 does not name AssignmentRule"
        );
    }

    /// Two compartments that share an identifier are a 10301: `Compartment` is one of the classes
    /// the rule names, so the report has to be there.
    #[test]
    fn two_compartments_with_one_identifier_are_10301() {
        let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model>
    <listOfCompartments>
      <compartment id="c" constant="true"/>
      <compartment id="c" constant="true"/>
    </listOfCompartments>
  </model>
</sbml>"#;
        let rules = rules_of(document);
        assert!(rules.contains("10301"), "expected 10301 in {rules:?}");
    }
    /// A `name` attribute may hold any character XML admits, and the library reports nothing for it.
    ///
    /// The regression this pins: rule `10312` tested the *escaped* spelling of the value against a
    /// pattern that forbade `&`, `'` and `"`, but the XML layer unescapes an attribute value before
    /// the library reads it, so a model named `A & B` (written `name="A &amp; B"`) was reported as a
    /// violation of a rule it cannot violate (`xs:string` admits every character sequence). The rule
    /// is disabled and has no check; these are the three shapes a real model name takes.
    #[test]
    fn a_name_that_xml_admits_is_not_reported() {
        for value in ["A &amp; B", "O&apos;Brien", "&quot;quoted&quot;", "plain"] {
            let document = format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m" name="{value}">
    <listOfCompartments>
      <compartment id="c" size="1" constant="true"/>
    </listOfCompartments>
  </model>
</sbml>"#
            );
            let rules = rules_of(&document);
            assert!(
                rules.is_empty(),
                "`name=\"{value}\"` is a legal name and must report nothing, got {rules:?}"
            );
        }
    }

    /// The three lexical checks that remain still report what they always reported.
    ///
    /// Removing the `string` check must not take the others with it: an `SId`, a `metaid` and a
    /// `UnitSId` are real syntaxes with real violations.
    #[test]
    fn the_remaining_lexical_checks_still_report() {
        let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
    <listOfUnitDefinitions>
      <unitDefinition id="1bad">
        <listOfUnits><unit kind="litre" exponent="1" scale="0" multiplier="1"/></listOfUnits>
      </unitDefinition>
    </listOfUnitDefinitions>
    <listOfCompartments>
      <compartment id="c" size="1" constant="true" metaid="1bad" units="1bad"/>
    </listOfCompartments>
  </model>
</sbml>"#;
        let rules = rules_of(document);
        // The `id` of the unit definition and of the compartment: rule 10310.
        assert!(
            rules.contains("10310"),
            "a bad `id` reports 10310: {rules:?}"
        );
        // The `metaid` of the compartment: rule 10309.
        assert!(
            rules.contains("10309"),
            "a bad `metaid` reports 10309: {rules:?}"
        );
        // The `units` of the compartment: rule 10311 (a `UnitSId`).
        assert!(
            rules.contains("10311"),
            "bad `units` reports 10311: {rules:?}"
        );
        // And no `10312` can appear for any of them.
        assert!(!rules.contains("10312"), "10312 has no check: {rules:?}");
    }
}
