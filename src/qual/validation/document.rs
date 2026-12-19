//! The document pass of the Qualitative Models package: the rules that need the whole document or
//! the whole model, which no check of one element can answer.
//!
//! The rules a reader of one element answers are the checks of the other files of this module and
//! the element tables the type check applies. What is left lives here: the identifier union
//! ([`validate_qual`], the walk the two packages with an identifier-union rule share
//! ([`identifier_union_conflicts`])), the two root-attribute rules about `qual:required` (the rule
//! that the attribute must be there at all, and the rule that it must be true when the model has a
//! transition), and the rule that one species is assigned once. This file holds the package's half
//! of each contract: the rule text, and the data the checks need.

use std::collections::BTreeMap;

use crate::cancellation::CancellationCheck;
use crate::constants::namespaces::{is_package_namespace_of, NS_QUAL};
use crate::constants::package_identity::package_attribute;
use crate::validation::{declares_package_namespace, identifier_union_conflicts, IdentifierUnion};
use crate::xml::{XmlElement, XmlPropertyType};
use crate::{SbmlIssue, SbmlResult};

/// ### Rule qual-10301
/// "(Extends validation rule \#10301 in the SBML Level 3 Version 1 Core specification.) Within a
/// `Model` the values of the attributes `id` and `qual:id` on every instance of the following
/// classes of objects must be unique across the set of all `id` and `qual:id` attribute values of
/// all such objects in a model: the `Model` itself, plus all contained `FunctionDefinition`,
/// `Compartment`, `Species`, `Reaction`, `SpeciesReference`, `ModifierSpeciesReference`, `Event`,
/// and `Parameter` objects, plus the `QualitativeSpecies`, `Transition`, `Input` and `Output`
/// objects defined by the Qualitative Models package." (`apdx-validation.tex` of the package's
/// specification, rule `qual-10301`.)
///
/// The first half of that union is the core rule's, and the core walk reports it (`10301`, on the
/// nine classes its own version names - the class list is a property of the document's version,
/// which is why this pass resolves it the same way the core walk does). This pass is the second
/// half: it collects the `qual:id` of the four classes the rule names, reports the package's rule
/// on the later element of every colliding pair in which at least one side is a Qual object, and
/// reports nothing for a collision of two core identifiers, which the core walk already owns.
/// Neither rule can fire on the other's identifiers: the core walk's class lists name core
/// classes only, and this pass reads no `id` a Qual object carries outside `qual:id`.
///
/// Called once per document from [`crate::validation::validate_package_rules`], next to the other
/// packages' document passes.
pub(crate) fn validate_qual(
    root: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    // The walk finds the collisions; this module reports them, because the rule id - and the
    // severity the crate's rule table attaches to it - are the package's to register, next to the
    // rule text above.
    for conflict in identifier_union_conflicts(root, &QUAL_IDENTIFIERS, check)? {
        issues.push(SbmlIssue::new(
            QUAL_10301,
            &conflict.element,
            conflict.message,
        ));
    }
    // The three rules below are stated over "documents using the Qualitative Models package", and
    // the declaration of a published namespace of the package is the gate every document pass of a
    // package uses: a document that binds the namespace anywhere else has no qual content the
    // crate reads as qual content either.
    if !declares_package_namespace(root, NS_QUAL.0) {
        return Ok(());
    }
    let Some(model) = root.core_child("model") else {
        return Ok(());
    };
    check_root_declaration(root, issues);
    check_required_with_transitions(root, &model, issues);
    check_assignments(&model, issues, check)?;
    Ok(())
}

/// The id of the rule [`validate_qual`]'s walk reports: the constructor of an issue resolves it
/// against the crate's rule table, so the id is written where the rule is.
const QUAL_10301: &str = "qual-10301";

/// The data of [`validate_qual`]: the four classes the rule names, in the namespace the package
/// resolves through [`NS_QUAL`].
const QUAL_IDENTIFIERS: IdentifierUnion = IdentifierUnion {
    prefix: NS_QUAL.0,
    classes: &["qualitativeSpecies", "transition", "input", "output"],
    package: "Qualitative Models",
};

/// ### Rule qual-20101
/// "In all SBML documents using the Qualitative Models package, the SBML object must include a
/// value for the attribute `qual:required` attribute." (`apdx-validation.tex`, rule `qual-20101`.)
///
/// The check cannot live in the walk over qual elements, because the element it is about is the
/// core `<sbml>` root, and it reads the attribute in the namespace the *document* binds, so a
/// document that spells the package with a prefix of its own is checked just the same. The two
/// rules about the value of the attribute are the value-rule row of `qual-20102` (the data type)
/// and [`check_required_with_transitions`] (`qual-20103`, the value the model asks for); this one
/// is about the attribute being there at all, which a row cannot answer.
fn check_root_declaration(root: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    if package_attribute(root, NS_QUAL.0, "required").is_some() {
        return;
    }
    issues.push(SbmlIssue::new(
        "qual-20101",
        root,
        "The document uses the Qualitative Models package but the <sbml> object has no value for \
         the attribute 'qual:required'. (Rule qual-20101.)",
    ));
}

/// ### Rule qual-20103
/// "The value of attribute `qual:required` on the SBML object must be set to `true` if the model
/// contains any `Transition` objects." (`apdx-validation.tex`, rule `qual-20103`.)
///
/// A model with a transition declares the package's mathematics to be essential, so the package
/// cannot be optional: the attribute has to say `true`. The rule is stated over the value the
/// model asks for, and it answers only a value the document writes and that reads as a boolean:
/// an attribute that is absent is `qual-20101`'s report, and one that is not a boolean is
/// `qual-20102`'s, so this check stays silent on both and reports only the value that is there,
/// readable, and not true.
///
/// The corpus has no document for this rule (the package's own suite documents predate it), so
/// the unit tests of this module carry the partition and the comparison with libSBML is recorded
/// in their place: libSBML 5.22 reports nothing for a document this rule refuses - it does not
/// implement the rule - and the specification text decides (the brief's authority order: the text
/// first, then the suite, then libSBML).
fn check_required_with_transitions(
    root: &XmlElement,
    model: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
) {
    let Some(required) = package_attribute(root, NS_QUAL.0, "required") else {
        return;
    };
    // An unreadable value belongs to the data-type rule; this one asks only about a readable one.
    let Some(is_true) = bool::try_get(Some(required.trim())).ok().flatten() else {
        return;
    };
    if is_true {
        return;
    }
    let has_transition = model
        .recursive_child_elements_outside_payload()
        .iter()
        .any(|element| {
            element.tag_name().as_str() == "transition"
                && element
                    .element()
                    .namespace()
                    .is_some_and(|it| is_package_namespace_of(it.uri(), NS_QUAL.0))
        });
    if !has_transition {
        return;
    }
    issues.push(SbmlIssue::new(
        "qual-20103",
        root,
        "The document uses the Qualitative Models package and its model contains a Transition, \
         but the <sbml> object does not set the attribute 'qual:required' to true. (Rule \
         qual-20103.)",
    ));
}

/// ### Rule qual-20311
/// "A QualitativeSpecies that is referenced by an Output with the `qual:transitionEffect` attribute
/// set to `assignmentLevel` cannot be referenced by any other Output with the same
/// `transitionEffect` throughout the set of transitions for the containing model."
/// (`apdx-validation.tex`, rule `qual-20311`.)
///
/// An assignment gives the species a value the next transition reads; two assignments of one
/// species overwrite each other, and which one wins is a question the model does not answer, so
/// the package recommends one. The scope the rule names is the containing model: every transition
/// of the model, not the transitions of one submodel or one group of them, and a species an output
/// of one transition assigns is assigned once for all of them.
///
/// The check reads the attributes as the document writes them: an output whose `transitionEffect`
/// is absent or is any other value is not an assignment (the default is the package's business,
/// and this rule is about the spelling the document made), and an output whose
/// `qual:qualitativeSpecies` names no species is `qual-20607`'s report, which is why a reference
/// that two species share (`qual-10301` owns that document) is left out rather than resolved to
/// one of them. The reference is resolved by identifier *and* class here, through the species the
/// walk collected, and not through the shared reference lookup that answers by identifier alone.
///
/// One report per species the model assigns more than once, on the second of its outputs in
/// document order - the output that introduced the second assignment. The rule is stated per
/// species ("a QualitativeSpecies ... cannot be referenced by any other Output"), so two species
/// that are each assigned twice carry two faults and earn two reports; libSBML 5.22 reports one
/// for the whole document in that case, which the corpus has no document to adjudicate, and the
/// text decides.
fn check_assignments(
    model: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    // The species of the model, by their identifiers, counted: a reference that names one is a
    // lookup, and one that names two objects is a document `qual-10301` owns.
    let mut species_counts: BTreeMap<String, usize> = BTreeMap::new();
    for element in model.recursive_child_elements_outside_payload() {
        check.tick()?;
        if element.tag_name().as_str() == "qualitativeSpecies"
            && element
                .element()
                .namespace()
                .is_some_and(|it| is_package_namespace_of(it.uri(), NS_QUAL.0))
        {
            if let Some(id) = package_attribute(&element, NS_QUAL.0, "id") {
                *species_counts.entry(id).or_insert(0) += 1;
            }
        }
    }
    // The assignments, by the species they assign, in the document order of their outputs.
    let mut assignments: BTreeMap<String, Vec<XmlElement>> = BTreeMap::new();
    for element in model.recursive_child_elements_outside_payload() {
        check.tick()?;
        if element.tag_name().as_str() != "output"
            || !element
                .element()
                .namespace()
                .is_some_and(|it| is_package_namespace_of(it.uri(), NS_QUAL.0))
        {
            continue;
        }
        let Some(effect) = package_attribute(&element, NS_QUAL.0, "transitionEffect") else {
            continue;
        };
        if !effect.eq_ignore_ascii_case("assignmentLevel") {
            continue;
        }
        let Some(species) = package_attribute(&element, NS_QUAL.0, "qualitativeSpecies") else {
            continue;
        };
        if species_counts.get(&species).copied() != Some(1) {
            continue;
        }
        assignments.entry(species).or_default().push(element);
    }
    for (species, outputs) in assignments {
        let Some(second) = outputs.get(1) else {
            continue;
        };
        let message = format!(
            "This <output> assigns the QualitativeSpecies '{species}' a second time: the model \
             already has an output that assigns it with 'qual:transitionEffect' set to \
             'assignmentLevel', and two assignments of one species overwrite each other. (Rule \
             qual-20311.)"
        );
        issues.push(SbmlIssue::new(QUAL_20311, second, message));
    }
    Ok(())
}

/// The id of the rule [`check_assignments`] reports, written where the rule is.
const QUAL_20311: &str = "qual-20311";
