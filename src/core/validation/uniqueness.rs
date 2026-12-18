//! The uniqueness family of the core rules: two objects of a model may not determine the same
//! quantity in two ways at once, and one identifier may not carry two definitions of the same
//! kind. The rules differ in the scope they state, and the check takes the scope strictly from
//! the text of the rule it implements:
//!
//!  * rule `20610` - the whole model: a species that a `<speciesReference>` of any reaction names
//!    may not also be the variable of a rule of the model;
//!  * rule `20611` - every reaction of the model: a reference of any reaction may not name a
//!    constant, non-boundary species (the report sits on the reference, as the suite's documents
//!    state it);
//!  * rule `20802` - the whole model: one `<initialAssignment>` per identifier;
//!  * rule `20803` - the whole model: an `<initialAssignment>` and an `<assignmentRule>` may not
//!    define the same identifier (the report sits on the rule, as the suite's documents state it);
//!  * rule `21121` - one reaction: a species the kinetic law's formula names must be declared by
//!    the reaction's own references (the report sits on the reaction, as the suite's documents
//!    state it);
//!  * rule `21173` - one reaction: a local parameter's identifier must not collide with a
//!    species reference of the same reaction (Level 3 Version 2 only).
//!
//! The four model-wide rules read the typed lists of the model and aggregate in one pass, the
//! shape rules `10304` to `10306` use; the two reaction rules read the reaction's own lists and,
//! for `21121`, the index of the model the walk registered.
//!
//! # The boolean attributes of a species
//!
//! Rules `20610` and `20611` ask about the `boundaryCondition` and `constant` attributes of a
//! species. In Level 3 both are required, so the walk only reaches a species that writes both
//! (the type check reports and blocks a species that does not); in Level 2 both are optional
//! with the default `false`, and a check reads the default as the value the rule asks about -
//! the attribute is absent, the species is not constant and not a boundary species. A value
//! that is not a boolean at all reads as nothing: the species' own type check owns it, and the
//! check stays silent (task brief 3.4).
//!
//! # Levels
//!
//! The five rules `20610`, `20611`, `20802`, `20803` and `21121` are stated from Level 2
//! Version 2 on and in both Level 3 versions; a Level 2 Version 1 document states none of them,
//! so the check skips one. Rule `21173` is stated by Level 3 Version 2 alone.

use crate::constants::version::{document_level_version, LevelVersion};
use crate::core::sbase::SId;
use crate::core::{Model, Reaction, RuleTypes, SimpleSpeciesReference, Species};
use crate::validation::{ModelIndex, ObjectClass};
use crate::xml::{
    OptionalXmlChild, RequiredSbmlProperty, XmlElement, XmlList, XmlProperty, XmlWrapper,
};
use crate::SbmlIssue;
use std::collections::{HashMap, HashSet};

/// Whether the document of `element` is read as a Level 2 Version 1 document: the uniqueness
/// family is stated from Version 2 on, so a Version 1 document gets none of these checks.
fn is_level_2_version_1(element: &XmlElement) -> bool {
    document_level_version(element) == Some(LevelVersion::L2V1)
}

/// The two boolean attributes the uniqueness rules ask about, in the reading the module
/// documentation states: the written value, the Level 2 default `false` where the attribute is
/// absent, and nothing where the value is not a boolean.
#[derive(Copy, Clone)]
struct SpeciesFlags {
    boundary_condition: Option<bool>,
    constant: Option<bool>,
}

fn written_bool(property: &RequiredSbmlProperty<bool>) -> Option<bool> {
    match property.get_checked() {
        Ok(Some(value)) => Some(value),
        Ok(None) => Some(false),
        Err(_) => None,
    }
}

fn species_flags(species: &Species) -> SpeciesFlags {
    SpeciesFlags {
        boundary_condition: written_bool(&species.boundary_condition()),
        constant: written_bool(&species.constant()),
    }
}

/// The flags of every species of a model by identifier; a duplicated identifier keeps the first
/// object, as the model index and rule `10301` document.
fn species_flag_map(model: &Model) -> HashMap<SId, SpeciesFlags> {
    let mut flags = HashMap::new();
    if let Some(species) = model.species().get() {
        for species in species.as_vec() {
            if let Some(id) = XmlProperty::get_checked(&species.id()).ok().flatten() {
                flags.entry(id).or_insert_with(|| species_flags(&species));
            }
        }
    }
    flags
}

/// ### Rule 20610
/// The quantity of a [Species] object in a model cannot be determined
/// simultaneously by both reactions and rules: a species with `boundaryCondition=false` and
/// `constant=false` that a [SpeciesReference](crate::core::SpeciesReference) of any reaction
/// names may not also be the variable of an assignment or a rate rule of the model. The report
/// sits on the species, as the suite's documents state it; a species that collides reports once,
/// however many references or rules name it. A modifier reference names a different class, and
/// the rule text says "referenced by a SpeciesReference object".
pub(crate) fn apply_rule_20610(model: &Model, issues: &mut Vec<SbmlIssue>) {
    // The species a species reference of the model names: the reactants and the products of the
    // model's own reactions.
    let mut referenced: HashSet<SId> = HashSet::new();
    if let Some(reactions) = model.reactions().get() {
        for reaction in reactions.as_vec() {
            for list in [reaction.reactants().get(), reaction.products().get()]
                .into_iter()
                .flatten()
            {
                collect_species_of(&list, &mut referenced);
            }
        }
    }
    // The variables the model's assignment and rate rules determine.
    let mut ruled: HashSet<SId> = HashSet::new();
    if let Some(rules) = model.rules().get() {
        for rule in rules.as_vec() {
            let variable = match rule.clone().cast() {
                RuleTypes::Assignment(rule) => XmlProperty::get_checked(&rule.variable()),
                RuleTypes::Rate(rule) => XmlProperty::get_checked(&rule.variable()),
                _ => continue,
            };
            if let Ok(Some(variable)) = variable {
                ruled.insert(variable);
            }
        }
    }
    if let Some(species) = model.species().get() {
        for species in species.as_vec() {
            let Some(id) = XmlProperty::get_checked(&species.id()).ok().flatten() else {
                continue;
            };
            if !referenced.contains(&id) || !ruled.contains(&id) {
                continue;
            }
            let flags = species_flags(&species);
            if flags.boundary_condition == Some(false) && flags.constant == Some(false) {
                let message = format!(
                    "The species ('{id}') is the variable of a rule and is referenced by a \
                     <speciesReference> of a reaction: a rule and a reaction cannot determine \
                     its quantity at the same time."
                );
                issues.push(SbmlIssue::new("20610", species.xml_element(), message));
            }
        }
    }
}

/// ### Rule 20611
/// A [Species] with `boundaryCondition=false` may not appear as a
/// reactant or a product of any reaction while it has `constant=true`. Every reference of every
/// reaction of the model is checked, and the report sits on the reference, as the suite's
/// documents state it. A reference to an identifier no species carries is rule `21111`'s report
/// and stays silent here (task brief 3.5).
pub(crate) fn apply_rule_20611(model: &Model, issues: &mut Vec<SbmlIssue>) {
    let Some(reactions) = model.reactions().get() else {
        return;
    };
    let flags = species_flag_map(model);
    for reaction in reactions.as_vec() {
        for list in [reaction.reactants().get(), reaction.products().get()] {
            let Some(list) = list else { continue };
            for reference in list.as_vec() {
                let Some(id) = XmlProperty::get_checked(&reference.species())
                    .ok()
                    .flatten()
                else {
                    continue;
                };
                match flags.get(&id) {
                    Some(flags)
                        if flags.boundary_condition == Some(false)
                            && flags.constant == Some(true) => {}
                    _ => continue,
                }
                let message = format!(
                    "The species ('{id}') is constant and not a boundary species, so it \
                     cannot be a reactant or a product of the reaction."
                );
                issues.push(SbmlIssue::new("20611", reference.xml_element(), message));
            }
        }
    }
}

/// ### Rule 20802
/// A given identifier cannot appear as the value of more than one
/// [InitialAssignment](crate::core::InitialAssignment) object's `symbol` attribute across the
/// set of all initial assignments of a model. The report sits on the later assignment of every
/// collision, as the suite's documents state it.
pub(crate) fn apply_rule_20802(model: &Model, issues: &mut Vec<SbmlIssue>) {
    if is_level_2_version_1(model.xml_element()) {
        return;
    }
    let Some(assignments) = model.initial_assignments().get() else {
        return;
    };
    let mut symbols: HashSet<SId> = HashSet::new();
    for assignment in assignments.as_vec() {
        // A missing or unparsable symbol is the type check's report.
        let Some(symbol) = XmlProperty::get_checked(&assignment.symbol())
            .ok()
            .flatten()
        else {
            continue;
        };
        if symbols.contains(&symbol) {
            let message = format!(
                "The symbol ('{symbol}') of <initialAssignment> is already the symbol of an \
                 earlier <initialAssignment>."
            );
            issues.push(SbmlIssue::new("20802", assignment.xml_element(), message));
        } else {
            symbols.insert(symbol);
        }
    }
}

/// ### Rule 20803
/// The identifier given as the value of the `symbol` attribute of any
/// [InitialAssignment](crate::core::InitialAssignment) may not also appear as the value of the
/// `variable` attribute of an [AssignmentRule](crate::core::rule::AssignmentRule): a model
/// cannot define both an initial assignment and an assignment rule for the same object. The
/// report sits on the rule, as the suite's documents state it; a rate rule is a different
/// definition, and the rule text names assignment rules only.
pub(crate) fn apply_rule_20803(model: &Model, issues: &mut Vec<SbmlIssue>) {
    if is_level_2_version_1(model.xml_element()) {
        return;
    }
    let mut symbols: HashSet<SId> = HashSet::new();
    if let Some(assignments) = model.initial_assignments().get() {
        for assignment in assignments.as_vec() {
            if let Some(symbol) = XmlProperty::get_checked(&assignment.symbol())
                .ok()
                .flatten()
            {
                symbols.insert(symbol);
            }
        }
    }
    let Some(rules) = model.rules().get() else {
        return;
    };
    for rule in rules.as_vec() {
        let RuleTypes::Assignment(rule) = rule.clone().cast() else {
            continue;
        };
        let Ok(Some(variable)) = XmlProperty::get_checked(&rule.variable()) else {
            continue;
        };
        if symbols.contains(&variable) {
            let message = format!(
                "The variable ('{variable}') of <assignmentRule> is already the symbol of an \
                 <initialAssignment>: the two definitions compete for the same object."
            );
            issues.push(SbmlIssue::new("20803", rule.xml_element(), message));
        }
    }
}

/// ### Rule 21121
/// All species referenced in the MathML math element of a [KineticLaw](crate::core::KineticLaw)
/// of a reaction must first be declared using [SpeciesReference](crate::core::SpeciesReference)
/// or [ModifierSpeciesReference](crate::core::ModifierSpeciesReference) objects of that same
/// reaction. The check reads the `ci` elements of the kinetic law's formula (the content of an
/// `annotation` or a `notes` is not formula and is not read), asks the model index whether each
/// names a species, and reports every species the reaction's own three lists do not declare, on
/// the reaction, as the suite's documents state it. An identifier the index does not carry is
/// not a species the model declares, and the rule does not apply to it.
///
/// An identifier that the kinetic law's own [LocalParameter](crate::core::LocalParameter) list
/// carries is not read as a species: within the formula the local parameter shadows any identical
/// identifier of the model's namespace (Level 3 Version 2 states the shadowing, and the Level 3
/// Version 1 scoping of rule `10216` gives it the same reach), so the `ci` names the local
/// parameter and the rule has nothing to ask. The suite's pass document
/// `21121-pass-00-11-sev1-l3v2` is exactly that case - a species `k1` shadowed by a local
/// parameter `k1` of the reaction's kinetic law.
pub(crate) fn apply_rule_21121(
    reaction: &Reaction,
    index: &ModelIndex,
    issues: &mut Vec<SbmlIssue>,
) {
    // The identifiers the reaction declares: its own reactants, products and modifiers.
    let mut declared: HashSet<String> = HashSet::new();
    for list in [reaction.reactants().get(), reaction.products().get()]
        .into_iter()
        .flatten()
    {
        collect_species_names(&list, &mut declared);
    }
    if let Some(list) = reaction.modifiers().get() {
        collect_species_names(&list, &mut declared);
    }
    let Some(kinetic_law) = reaction.kinetic_law().get() else {
        return;
    };
    // The identifiers the kinetic law's own local parameters shadow, at every level (Level 2
    // states them as `<parameter>` children of `<listOfParameters>`).
    let shadowed: HashSet<String> = kinetic_law
        .local_parameter_identifiers()
        .into_iter()
        .map(|id| id.as_str().to_string())
        .collect();
    let Some(math) = kinetic_law.math().get() else {
        return;
    };
    for element in math
        .xml_element()
        .recursive_child_elements_outside_payload()
    {
        if element.tag_name() != "ci" {
            continue;
        }
        let name = element.interpreted_text();
        if name.is_empty() || declared.contains(&name) || shadowed.contains(&name) {
            continue;
        }
        if !index.has_class(&name, ObjectClass::Species) {
            continue;
        }
        let message = format!(
            "The species ('{name}') named by a <ci> of the kinetic law is not declared by a \
             <speciesReference> or a <modifierSpeciesReference> of the reaction."
        );
        issues.push(SbmlIssue::new("21121", reaction.xml_element(), message));
    }
}

/// ### Rule 21131
/// All species referenced in the StoichiometryMath formula of a given reaction must first be
/// declared using [SpeciesReference](crate::core::SpeciesReference) or
/// [ModifierSpeciesReference](crate::core::ModifierSpeciesReference) objects of that same
/// reaction: if a species identifier appears in a `ci` element of a reaction's
/// stoichiometryMath formula, the same identifier must also appear in at least one of the
/// reaction's two reference classes. The rule is stated by Level 2 at every version (the suite
/// has a fail document at each of the five, and the Version 1 document carries the bracketed
/// note that the Version 1 text does not define the shape as an error - the severity the
/// exception table states for Version 1); Level 3 states no rule of this number, its content
/// model carries no stoichiometryMath child at all, and the check is silent there.
///
/// The check is the kinetic-law rule `21121`'s with the formula moved to the stoichiometryMath
/// children of the reaction's species references (the content model places the child there at
/// Level 2; a reaction carries no stoichiometryMath child of its own): the same declaration set
/// (the reaction's own reactants, products and modifiers), the same question of the model index
/// (an identifier the index does not carry as a species is not a species the model declares,
/// and an identifier that is no identifier at all is rule `10311`'s document), and the same
/// per-occurrence count (the reference implementation reports a species named twice in one
/// formula twice; the suite's documents carry one undeclared species each).
///
/// The local parameters of the kinetic law do not shadow here, as they do in `21121`: the
/// scoping the Level 3 Version 2 text and rule `10216` give a local parameter reaches the
/// kinetic law's own formula, not a species reference's. The report sits on the `ci` element.
pub(crate) fn apply_rule_21131(
    reaction: &Reaction,
    index: &ModelIndex,
    issues: &mut Vec<SbmlIssue>,
) {
    use crate::constants::version::document_level_version;
    let Some(version) = document_level_version(reaction.xml_element()) else {
        return;
    };
    if version.level() != 2 {
        return;
    }
    // The identifiers the reaction declares: its own reactants, products and modifiers.
    let mut declared: HashSet<String> = HashSet::new();
    for list in [reaction.reactants().get(), reaction.products().get()]
        .into_iter()
        .flatten()
    {
        collect_species_names(&list, &mut declared);
    }
    if let Some(list) = reaction.modifiers().get() {
        collect_species_names(&list, &mut declared);
    }
    for list in [reaction.reactants().get(), reaction.products().get()]
        .into_iter()
        .flatten()
    {
        for reference in list.as_vec() {
            let Some(stoichiometry_math) = reference.xml_element().core_child("stoichiometryMath")
            else {
                continue;
            };
            // The math child is a MathML element: a document gives it the MathML namespace or
            // lets it inherit the core namespace, and both count (as in the order rule 21122).
            let Some(math) = stoichiometry_math
                .child_elements()
                .into_iter()
                .find(|child| {
                    child.tag_name().as_str() == "math"
                        && (crate::constants::namespaces::is_core_namespace(&child.namespace_url())
                            || child.namespace_url() == crate::constants::namespaces::URL_MATHML)
                })
            else {
                continue;
            };
            for element in math
                .recursive_child_elements_outside_payload()
                .into_iter()
                .filter(|child| child.tag_name() == "ci")
            {
                let name = element.interpreted_text();
                if name.is_empty() || declared.contains(&name) {
                    continue;
                }
                if !index.has_class(&name, ObjectClass::Species) {
                    continue;
                }
                let message = format!(
                    "The species ('{name}') named by a <ci> of a <stoichiometryMath> of the \
                     reaction is not declared by a <speciesReference> or a \
                     <modifierSpeciesReference> of the reaction."
                );
                issues.push(SbmlIssue::new("21131", &element, &message));
            }
        }
    }
}

/// ### Rule 21173
/// The `id` of a local parameter of a reaction may not be the same as the `species` attribute of
/// any [SpeciesReference](crate::core::SpeciesReference) of the same reaction: the local
/// scoping would make the reference name a local parameter, which is not a species. A Level 3
/// Version 2 rule; the Level 2 and Level 3 Version 1 texts state nothing of it.
///
/// The rule text names the `SpeciesReference` objects of the reaction, and the check reads the
/// reactants and the products only. The suite also expects the rule of a collision with a
/// modifier reference (`21173-fail-01-03-sev2-l3v2`), but a `ModifierSpeciesReference` is a
/// class of its own in the specification's object model - the specification states the two class
/// names side by side wherever both are meant (rules `21121` and `21111` are the examples) - so
/// the text decides and the modifier document is a recorded known difference (task document
/// section 5).
pub(crate) fn apply_rule_21173(reaction: &Reaction, issues: &mut Vec<SbmlIssue>) {
    if document_level_version(reaction.xml_element()) != Some(LevelVersion::L3V2) {
        return;
    }
    let mut referenced: HashSet<SId> = HashSet::new();
    for list in [reaction.reactants().get(), reaction.products().get()]
        .into_iter()
        .flatten()
    {
        collect_species_of(&list, &mut referenced);
    }
    if referenced.is_empty() {
        return;
    }
    let Some(kinetic_law) = reaction.kinetic_law().get() else {
        return;
    };
    for element in kinetic_law.local_parameter_elements() {
        let Some(id) = element
            .get_attribute("id")
            .and_then(|value| SId::try_from(value.as_str()).ok())
        else {
            continue;
        };
        if referenced.contains(&id) {
            let message = format!(
                "The local parameter ('{id}') has the identifier of a <speciesReference> of the \
                 same reaction: inside the kinetic law the local parameter would shadow the \
                 species."
            );
            issues.push(SbmlIssue::new("21173", &element, message));
        }
    }
}

/// Adds the `species` attribute of every reference of a species-reference list to `into`.
///
/// A reference whose attribute is missing or unparsable is the type check's report and stays
/// out (task brief 3.4); reactants, products and modifiers all hold references of the shared
/// [`SimpleSpeciesReference`] shape, so one function serves all four sets.
fn collect_species_of<T: SimpleSpeciesReference + XmlWrapper>(
    list: &XmlList<T>,
    into: &mut HashSet<SId>,
) {
    for item in list.as_vec() {
        if let Ok(Some(id)) = XmlProperty::get_checked(&item.species()) {
            into.insert(id);
        }
    }
}

/// The same collection for the string set of rule `21121`, which compares the formula's `ci`
/// text as written.
fn collect_species_names<T: SimpleSpeciesReference + XmlWrapper>(
    list: &XmlList<T>,
    into: &mut HashSet<String>,
) {
    for item in list.as_vec() {
        if let Ok(Some(id)) = XmlProperty::get_checked(&item.species()) {
            into.insert(id.as_str().to_string());
        }
    }
}
#[cfg(test)]
mod tests {
    use crate::test_support::rules_of;

    const MATH: &str = "http://www.w3.org/1998/Math/MathML";

    /// A Level 3 document of the given version whose `<model>` carries `body`.
    ///
    /// The core namespace is the Version 1 one and the `level`/`version` attributes carry the
    /// version: that is the shape the test-suite harness gives its `l3v2` documents, and the
    /// attributes are what the version predicates of this crate read.
    fn document(version: &str, body: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="{version}">
  <model>{body}</model>
</sbml>"#
        )
    }

    const COMPARTMENTS: &str = r#"<listOfCompartments>
      <compartment id="c" constant="true"/>
    </listOfCompartments>"#;

    fn species(id: &str, constant: &str) -> String {
        format!(
            r#"<species id="{id}" compartment="c" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="{constant}"/>"#
        )
    }

    fn reaction(reactant: &str, kinetic_law: Option<&str>) -> String {
        let law = kinetic_law.unwrap_or("");
        format!(
            r#"<listOfReactions>
      <reaction id="r" reversible="true" fast="false">
        <listOfReactants><speciesReference species="{reactant}" stoichiometry="1" constant="true"/></listOfReactants>
        {law}
      </reaction>
    </listOfReactions>"#
        )
    }

    /// Rule 20610: a species the reaction references and a rule determines at once is the fault;
    /// a rule over a species the reaction does not reference is not.
    #[test]
    fn a_species_is_not_determined_by_both_a_reaction_and_a_rule() {
        let breaking = document(
            "1",
            &format!(
                "{COMPARTMENTS}
    <listOfSpecies>{}</listOfSpecies>
    {}
    <listOfRules>
      <assignmentRule variable=\"s\"><math xmlns=\"{MATH}\"><cn>1</cn></math></assignmentRule>
    </listOfRules>",
                species("s", "false"),
                reaction("s", None)
            ),
        );
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("20610"),
            "the document breaks 20610: {rules:?}"
        );

        // The similar document: the rule names a second species the reaction does not reference.
        let fine = document(
            "1",
            &format!(
                "{COMPARTMENTS}
    <listOfSpecies>{}{}</listOfSpecies>
    {}
    <listOfRules>
      <assignmentRule variable=\"x\"><math xmlns=\"{MATH}\"><cn>1</cn></math></assignmentRule>
    </listOfRules>",
                species("s", "false"),
                species("x", "false"),
                reaction("s", None)
            ),
        );
        let rules = rules_of(&fine);
        assert!(
            !rules.contains("20610"),
            "the similar document is fine: {rules:?}"
        );

        // A rate rule collides the same way, and a boundary or constant species does not.
        for (constant, expected) in [("false", true), ("true", false)] {
            let doc = document(
                "1",
                &format!(
                    "{COMPARTMENTS}
    <listOfSpecies>{}</listOfSpecies>
    {}
    <listOfRules>
      <rateRule variable=\"s\"><math xmlns=\"{MATH}\"><cn>1</cn></math></rateRule>
    </listOfRules>",
                    species("s", constant),
                    reaction("s", None)
                ),
            );
            let rules = rules_of(&doc);
            assert_eq!(
                rules.contains("20610"),
                expected,
                "constant={constant}: {rules:?}"
            );
        }
    }

    /// Rule 20611: a reactant or product reference to a constant, non-boundary species is the
    /// fault; the same reference to a species that is not constant, or to a boundary species, is
    /// not. The report sits on the reference.
    #[test]
    fn a_constant_non_boundary_species_is_not_a_reactant_or_a_product() {
        let breaking = document(
            "1",
            &format!(
                "{COMPARTMENTS}
    <listOfSpecies>{}</listOfSpecies>
    {}",
                species("s", "true"),
                reaction("s", None)
            ),
        );
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("20611"),
            "the document breaks 20611: {rules:?}"
        );

        let fine = document(
            "1",
            &format!(
                "{COMPARTMENTS}
    <listOfSpecies>{}</listOfSpecies>
    {}",
                species("s", "false"),
                reaction("s", None)
            ),
        );
        let rules = rules_of(&fine);
        assert!(
            !rules.contains("20611"),
            "the similar document is fine: {rules:?}"
        );

        // A boundary species is constant in the sense the rule does not mean.
        let boundary = document(
            "1",
            &format!(
                r#"{COMPARTMENTS}
    <listOfSpecies>
      <species id="s" compartment="c" hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true"/>
    </listOfSpecies>
    {}"#,
                reaction("s", None)
            ),
        );
        let rules = rules_of(&boundary);
        assert!(
            !rules.contains("20611"),
            "the boundary document is fine: {rules:?}"
        );
    }

    /// Rule 20802: two initial assignments over one identifier are the fault; one assignment per
    /// identifier is not.
    #[test]
    fn one_initial_assignment_per_identifier() {
        let assignments = |symbols: [&str; 2]| {
            symbols
                .iter()
                .map(|symbol| {
                    format!(
                        r#"<initialAssignment symbol="{symbol}"><math xmlns="{MATH}"><cn>1</cn></math></initialAssignment>"#
                    )
                })
                .collect::<String>()
        };
        let parameters = r#"<listOfParameters>
      <parameter id="p" constant="false"/>
      <parameter id="q" constant="false"/>
    </listOfParameters>"#;
        let breaking = document(
            "1",
            &format!(
                "{COMPARTMENTS}{parameters}
    <listOfInitialAssignments>{}</listOfInitialAssignments>",
                assignments(["p", "p"])
            ),
        );
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("20802"),
            "the document breaks 20802: {rules:?}"
        );

        let fine = document(
            "1",
            &format!(
                "{COMPARTMENTS}{parameters}
    <listOfInitialAssignments>{}</listOfInitialAssignments>",
                assignments(["p", "q"])
            ),
        );
        let rules = rules_of(&fine);
        assert!(
            !rules.contains("20802"),
            "the similar document is fine: {rules:?}"
        );
    }

    /// Rule 20803: an initial assignment and an assignment rule over one identifier are the
    /// fault; a rate rule over the same identifier is not (the text names assignment rules), and
    /// neither is an assignment rule over a second identifier.
    #[test]
    fn an_initial_assignment_does_not_compete_with_an_assignment_rule() {
        let parameters = r#"<listOfParameters>
      <parameter id="p" constant="false"/>
      <parameter id="q" constant="false"/>
    </listOfParameters>"#;
        let initial = r#"<listOfInitialAssignments>
      <initialAssignment symbol="p"><math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math></initialAssignment>
    </listOfInitialAssignments>"#;
        let rule = |tag: &str, variable: &str| {
            format!(
                r#"<listOfRules>
      <{tag} variable="{variable}"><math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math></{tag}>
    </listOfRules>"#
            )
        };
        let breaking = document(
            "1",
            &format!(
                "{COMPARTMENTS}{parameters}{initial}{}",
                rule("assignmentRule", "p")
            ),
        );
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("20803"),
            "the document breaks 20803: {rules:?}"
        );

        let fine = document(
            "1",
            &format!(
                "{COMPARTMENTS}{parameters}{initial}{}",
                rule("rateRule", "p")
            ),
        );
        let rules = rules_of(&fine);
        assert!(
            !rules.contains("20803"),
            "a rate rule is not the fault: {rules:?}"
        );

        let fine = document(
            "1",
            &format!(
                "{COMPARTMENTS}{parameters}{initial}{}",
                rule("assignmentRule", "q")
            ),
        );
        let rules = rules_of(&fine);
        assert!(
            !rules.contains("20803"),
            "a second identifier is fine: {rules:?}"
        );
    }

    /// Rule 21121: the kinetic law names a species the reaction does not declare is the fault; a
    /// species it declares, or an identifier that is not a species, is not.
    #[test]
    fn a_kinetic_law_names_only_species_the_reaction_declares() {
        let species = |id: &str| species(id, "false");
        let two_species = format!(
            "<listOfSpecies>{}{}</listOfSpecies>",
            species("s"),
            species("x")
        );
        let parameters = r#"<listOfParameters>
      <parameter id="p" constant="false"/>
    </listOfParameters>"#;
        let law = |formula: &str| {
            format!(r#"<kineticLaw><math xmlns="{MATH}">{formula}</math></kineticLaw>"#)
        };
        let breaking = document(
            "1",
            &format!(
                "{COMPARTMENTS}{two_species}{parameters}{}",
                reaction("s", Some(&law("<ci>x</ci>")))
            ),
        );
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("21121"),
            "the document breaks 21121: {rules:?}"
        );

        let declared = document(
            "1",
            &format!(
                "{COMPARTMENTS}{two_species}{parameters}{}",
                reaction("s", Some(&law("<ci>s</ci>")))
            ),
        );
        let rules = rules_of(&declared);
        assert!(
            !rules.contains("21121"),
            "a declared species is fine: {rules:?}"
        );

        let not_a_species = document(
            "1",
            &format!(
                "{COMPARTMENTS}{two_species}{parameters}{}",
                reaction("s", Some(&law("<ci>p</ci>")))
            ),
        );
        let rules = rules_of(&not_a_species);
        assert!(
            !rules.contains("21121"),
            "a parameter is not a species: {rules:?}"
        );

        // A modifier reference declares a species the formula may name.
        let modifier = document(
            "1",
            &format!(
                r#"{COMPARTMENTS}{two_species}{parameters}
    <listOfReactions>
      <reaction id="r" reversible="true" fast="false">
        <listOfReactants><speciesReference species="s" stoichiometry="1" constant="true"/></listOfReactants>
        <listOfModifiers><modifierSpeciesReference species="x"/></listOfModifiers>
        {}
      </reaction>
    </listOfReactions>"#,
                law("<ci>x</ci>")
            ),
        );
        let rules = rules_of(&modifier);
        assert!(
            !rules.contains("21121"),
            "a modifier declares the species: {rules:?}"
        );

        // A local parameter of the kinetic law shadows a species of the same identifier: the
        // formula's ci names the local parameter (the suite's document
        // 21121-pass-00-11-sev1-l3v2 is exactly this case, at Level 3 Version 2).
        for version in ["1", "2"] {
            let shadowed = document(
                version,
                &format!(
                    "{COMPARTMENTS}{two_species}{parameters}
    <listOfReactions>
      <reaction id=\"r\" reversible=\"true\" fast=\"false\">
        <listOfReactants><speciesReference species=\"s\" stoichiometry=\"1\" constant=\"true\"/></listOfReactants>
        <kineticLaw>
          <math xmlns=\"{MATH}\"><ci>x</ci></math>
          <listOfLocalParameters><localParameter id=\"x\"/></listOfLocalParameters>
        </kineticLaw>
      </reaction>
    </listOfReactions>"
                ),
            );
            let rules = rules_of(&shadowed);
            assert!(
                !rules.contains("21121"),
                "version {version}: the local parameter shadows the species: {rules:?}"
            );
        }
    }

    /// Rule 21173 (Level 3 Version 2 only): a local parameter whose identifier is a species
    /// reference of the same reaction is the fault; another identifier is not, and a Level 3
    /// Version 1 document states no such rule.
    #[test]
    fn a_local_parameter_does_not_shadow_a_species_reference() {
        let kinetic_law = |id: &str| {
            format!(
                r#"<kineticLaw><listOfLocalParameters><localParameter id="{id}" value="1"/></listOfLocalParameters></kineticLaw>"#
            )
        };
        let body = |law: &str| {
            format!(
                "{COMPARTMENTS}<listOfSpecies>{}</listOfSpecies>{}",
                species("s", "false"),
                reaction("s", Some(law))
            )
        };
        let breaking = document("2", &body(&kinetic_law("s")));
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("21173"),
            "the document breaks 21173: {rules:?}"
        );

        let fine = document("2", &body(&kinetic_law("k")));
        let rules = rules_of(&fine);
        assert!(
            !rules.contains("21173"),
            "another identifier is fine: {rules:?}"
        );

        // The same collision in a Version 1 document: the rule is Version 2's.
        let v1 = document("1", &body(&kinetic_law("s")));
        let rules = rules_of(&v1);
        assert!(
            !rules.contains("21173"),
            "Version 1 states no such rule: {rules:?}"
        );
    }
}
