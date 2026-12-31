//! The document pass behind the package's identifier rule.
//!
//! The rules a reader of one element answers are the checks of the other files of this module and
//! the element tables the type check applies; the one rule that needs the whole model is here, and
//! the walk itself is the pass the two packages with an identifier-union rule share
//! ([`identifier_union_conflicts`]). This file holds the package's half of the contract:
//! the rule text, the data the walk needs, and the two places where the released text and the
//! test suite's reading of it disagree about which classes the union holds.

use crate::cancellation::CancellationCheck;
use crate::constants::namespaces::{
    canonical_package_url, document_package_namespace_for, is_package_namespace_of,
    uses_modelled_package_version, NS_FBC, URL_PACKAGE_FBC_V3,
};
use crate::core::validation::type_check::{
    report_missing_required_package_attributes, validate_allowed_attributes_of,
};
use crate::validation::{identifier_union_conflicts, IdentifierUnion};
use crate::xml::{XmlElement, XmlPropertyType};
use crate::{SbmlIssue, SbmlResult};
use std::collections::BTreeSet;

/// ### Rule fbc-10301
/// "(Extends validation rule \#10301 in the Level 3 Version 1 Core specification.) Within a
/// `Model` the values of the attributes `id` and `fbc:id` on every instance of the following
/// classes of objects must be unique across the set of all `id` and `fbc:id` attribute values of
/// all such objects in a model: the `Model` itself, plus all contained `FunctionDefinition`,
/// `Compartment`, `Species`, `Reaction`, `SpeciesReference`, `ModifierSpeciesReference`, `Event`,
/// and `Parameter` objects, plus the `GeneProduct`, `Objective`, `FluxObjective`,
/// `GeneProductAssociation`, `UserDefinedConstraint` and `UserDefinedConstraintComponent` objects
/// defined by the FBC package." (`apdx-validation.tex` of the package's specification, rule
/// `fbc-10301`; the appendix in the specification checkout belongs to the Version 3 sources.)
///
/// The first half of that union is the core rule's, and the core walk reports it (`10301`, on the
/// classes its own version names - the class list is a property of the document's version, which
/// is why this pass resolves it the same way the core walk does). This pass is the second half:
/// it collects the `fbc:id` of the classes the rule names, reports the package's rule on the later
/// element of every colliding pair in which at least one side is an FBC object, and reports
/// nothing for a collision of two core identifiers, which the core walk already owns. Neither
/// rule can fire on the other's identifiers: the core walk's class lists name core classes only,
/// and this pass reads no `id` an FBC object carries outside `fbc:id`.
///
/// Two classes of the union need a decision the quoted text alone does not settle:
///
///  * **`fluxBound` is collected.** The appendix in the checkout spells the class list with
///    `\FluxBound` commented out - a leftover of the edit that removed the bound constructs from
///    the specification's text, visible in the repository's own history - but the reference
///    implementation the test suite's expectations come from reads the earlier text, which names
///    the class: five of the nine corpus documents that expect this rule collide a flux bound's
///    `fbc:id` with another identifier, and the Version 1 documents that carry flux bounds are
///    the ones the suite measures. The pass follows the corpus, because a rule the suite's own
///    documents expect is the rule as published, whatever the edit to the text left behind.
///  * **`geneProductAssociation` is not collected.** The released text names the class, but the
///    reference implementation does not take its identifier into the union: the two corpus
///    documents of rule `fbc-20701` carry two `geneProductAssociation` objects of one reaction
///    with the same `fbc:id`, and their expectation files list the `fbc-20701` report only.
///    Collecting the class would report those two documents under this rule, which no
///    expectation lists; the crate follows the corpus, and a pass that wants the class back has
///    to adjudicate those two documents first.
///  * **The Version 3 classes are not collected.** `UserDefinedConstraint` and
///    `UserDefinedConstraintComponent` exist in the Version 3 sources only, which this crate does
///    not model ([`crate::constraint`] states the boundary), so a document that uses them is
///    readable through the XML layer and its identifiers are not in the union: the pass would
///    report a collision it cannot see a class of. No corpus document collides one.
///
/// Called once per document from [`crate::validation::validate_package_rules`], next to the other
/// packages' document passes.
pub(crate) fn validate_fbc(
    root: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    // The walk finds the collisions; this module reports them, because the rule id - and the
    // severity the crate's rule table attaches to it - are the package's to register, next to
    // the rule text above.
    for conflict in identifier_union_conflicts(root, &FBC_IDENTIFIERS, check)? {
        issues.push(SbmlIssue::new(
            FBC_10301,
            &conflict.element,
            conflict.message,
        ));
    }
    report_package_declaration(root, issues);
    if let Some(model) = root.core_child("model") {
        report_repeated_flux_bounds_container(&model, issues);
        report_duplicate_gene_product_labels(&model, issues);
        // The Version 2 type check reports this requirement for its own namespace. Version 3
        // imposes the same requirement even though the library does not use its typed tables.
        if canonical_package_url(document_package_namespace_for(root.element(), NS_FBC).1)
            == URL_PACKAGE_FBC_V3
            && fbc_attribute(&model, "strict").is_none()
        {
            issues.push(SbmlIssue::new(
                "fbc-20209",
                &model,
                "The <model> must have the required attribute [fbc:strict].",
            ));
        }
    }
    // The class attribute-set rules of the versions whose content model this crate does not
    // describe are reported by the walk below, and only for those versions: a document that binds
    // the modelled version reaches its classes through the typed walk, which asks the same two
    // questions for every element it type-checks.
    let modelled_version = uses_modelled_package_version(root, NS_FBC);
    // The two reference rules of the walk (`fbc-20208`, `fbc-20606`) resolve their attribute
    // against the model's identifiers; the targets are collected once per document, before the
    // walk that reads them.
    let references = ReferenceTargets::of(root);
    validate_fbc_elements(
        root,
        strict_of_the_model(root),
        modelled_version,
        references.as_ref(),
        issues,
        check,
    )
}

/// ### Rule fbc-20101
/// "In all SBML documents using the FBC Package, the `SBML` object must have the `fbc:required`
/// attribute." (`apdx-validation.tex`, rule `fbc-20101`.)
///
/// The check cannot live in the walk over fbc elements, because the element it is about is the
/// core `<sbml>` root, and it reads the attribute in the namespace the *document* binds, so a
/// document that spells the package with a prefix of its own is checked just the same. The
/// sentence is the same in every published version of the package - the Version 3 appendix states
/// it without a withdrawal - and the corpus's documents for it bind all three versions and expect
/// the report in all three, so the check is version-independent. The two rules about the value of
/// the attribute (`fbc-20102`, `fbc-20103`) are rows of the value-rule table; this one is about
/// the attribute being there at all, which a row cannot answer.
///
/// The gate is the declaration of a published namespace of the package, the same one the package's
/// document pass opens with ([`crate::validation::declares_package_namespace`]): a document that
/// declares no version of the package has no content this crate reads as the package's, and a
/// document that declares one and omits the attribute is exactly the case the rule exists for.
fn report_package_declaration(root: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    if !crate::validation::declares_package_namespace(root, NS_FBC.0)
        || fbc_attribute(root, "required").is_some()
    {
        return;
    }
    issues.push(SbmlIssue::new(
        FBC_20101,
        root,
        "The document uses the Flux Balance Constraints package but the <sbml> object has no \
         value for the attribute 'fbc:required'. (Rule fbc-20101.)",
    ));
}

/// The id of the rule [`report_package_declaration`] reports: the constructor of an issue
/// resolves it against the crate's rule table, so the id is written where the rule is.
const FBC_20101: &str = "fbc-20101";

/// The value of the `fbc:strict` attribute of the document's `<model>`, which the strict rules of
/// the package are conditioned on.
///
/// Both SBML boolean spellings of true arm these rules. An unreadable value is handled by the
/// attribute's own requirement or syntax rule.
fn strict_of_the_model(root: &XmlElement) -> bool {
    root.core_child("model")
        .and_then(|model| fbc_attribute(&model, "strict"))
        .and_then(|value| bool::try_get(Some(value.trim())).ok().flatten())
        == Some(true)
}

/// The value of the attribute `name` of `element` in a published namespace of the package, as the
/// document writes it.
///
/// The read is by local name and namespace URL rather than by a property accessor, because the
/// elements this pass reports have no typed class in every version of the package: the pass reads
/// what the document wrote, in whichever version of the package namespace it wrote it. An attribute
/// of another namespace that spells the name the same way is not the package's, so it is not read.
fn fbc_attribute(element: &XmlElement, name: &str) -> Option<String> {
    crate::constants::package_identity::package_attribute(element, NS_FBC.0, name)
}

/// The per-element rules of the package that no check of a typed class reaches: the Core-namespace
/// half of the flux-bounds container's attribute set (`fbc-20205`), a strictly bounded flux
/// objective's coefficient (`fbc-20608`), and the two references the package resolves against the
/// model (`fbc-20208`, `fbc-20606`).
///
/// The walk is this pass's own recursion and not the one `crate::validation::validate_package_rules`
/// runs, because the pass receives only the document root and the per-element walk belongs to the
/// caller: a second traversal of the document is what lets a rule (and its text) live in the package
/// that states it, and it costs one pass over the elements beside the identifier pass this function
/// already shares a call with.
///
/// ### Rule fbc-20205, the Core-namespace half
///
/// "A `<listOfFluxBounds>` object may have the optional attributes 'metaid' and 'sboTerm' defined by
/// SBML Level 3 Core. No other attributes from the SBML Level 3 Core namespace or the Flux Balance
/// Constraints namespace are permitted on a `<listOfFluxBounds>` object."
///
/// The sentence covers both namespaces, and the crate splits the two halves the way it splits them
/// for every class: the Core-namespace half is the element's row of
/// [`ALLOWED_ATTRIBUTES`](crate::constants::element::ALLOWED_ATTRIBUTES) read by
/// `validate_allowed_attributes`, and the Flux Balance Constraints half is the element's row of
/// [`PACKAGE_ATTRIBUTE_RULES`](crate::constants::element::PACKAGE_ATTRIBUTE_RULES), applied by the document-wide pass.
/// Every other class gets the first half from the type check, which visits each typed element once;
/// this element has no typed class in this crate (Version 1's flux-bound construct is read as raw
/// XML - see [`crate::constraint`]), so the walk of the type check never reaches it and the call is
/// made here instead. The report is the same one the type check produces, under the element's rule
/// id (`tag_to_attribute_rule_id` answers `fbc-20205` for `listOfFluxBounds`), so the rule has one
/// evaluator that two walks reach rather than two implementations.
///
/// Flux Balance Constraints Version 3 retired the rule together with the construct, so its version's
/// documents are not checked: the withdrawal table
/// ([`crate::constants::packages::is_withdrawn_for_element`]) is what says so.
///
/// ### Rule fbc-20608
///
/// "When the value of the `Model`\'s `fbc:strict` attribute is `true`, the value of the attribute
/// `fbc:coefficient` of a `FluxObjective` object must not be set to `NaN`, `-INF` or `INF`."
/// (`apdx-validation.tex`, rule `fbc-20608`.)
///
/// The rule reads one attribute of a flux objective, so it is a *value* rule and reaches the
/// documents of every published version of the package, like the rules of
/// [`crate::constants::package_value_rules`]. It is stated here rather than as a row of that table
/// because a row reads one attribute of one element and this rule also asks the model's
/// `fbc:strict` - and it is stated here rather than in the check of the element itself because a
/// walk over the object model reaches a flux objective only through its container: the corpus has
/// two documents whose `<objective>` spells the container of Version 1
/// (`<fbc:listOfFluxes>` where every version from 2 writes `<fbc:listOfFluxObjectives>`), which the
/// element's own check reports as the objective's content rule (`fbc-20506`, an adjudicated report
/// that keeps the document's objectives out of the typed walk), and the coefficient of the flux
/// objectives they hold goes unchecked. This pass reads the elements rather than the object model,
/// so it reaches them either way.
///
/// A value that is not a number at all is not reported here: the syntax of `fbc:coefficient` is
/// rule `fbc-20607`, which the type check reports, and one mistake is reported once. The rule is
/// armed by the boolean `fbc:strict` value of the document's `<model>`
/// ([`strict_of_the_model`]).
fn validate_fbc_elements(
    element: &XmlElement,
    strict: bool,
    modelled_version: bool,
    references: Option<&ReferenceTargets>,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    let is_fbc = is_package_namespace_of(element.namespace_url().as_str(), NS_FBC.0);
    if is_fbc
        && element.tag_name() == "listOfFluxBounds"
        && !crate::constants::packages::is_withdrawn_for_element(element, NS_FBC, FBC_20205)
    {
        validate_allowed_attributes_of(element, issues);
    }
    if is_fbc && !modelled_version && FBC_CLASSES.contains(&element.tag_name().as_str()) {
        validate_allowed_attributes_of(element, issues);
        report_missing_required_package_attributes(element, issues);
    }
    // The two reference rules of the package: each reads one attribute of one object and asks
    // whether the model holds the object it names. They are the walk's because the corpus's
    // documents for them bind all three published versions of the package, and the typed walk
    // hands out no typed view of a class of a version this crate does not model.
    if let Some(references) = references {
        if is_fbc && element.tag_name() == "listOfObjectives" {
            if let Some(active) = fbc_attribute(element, "activeObjective") {
                if !references.objectives.contains(&active) {
                    issues.push(SbmlIssue::new(
                        FBC_20208,
                        element,
                        "The value of the attribute 'fbc:activeObjective' of the \
                         <listOfObjectives> object is not the identifier of an existing \
                         <objective> of the model.",
                    ));
                }
            }
        }
        if is_fbc && element.tag_name() == "fluxObjective" {
            if let Some(reaction) = fbc_attribute(element, "reaction") {
                if !references.reactions.contains(&reaction) {
                    issues.push(SbmlIssue::new(
                        FBC_20606,
                        element,
                        "The value of the attribute 'fbc:reaction' of the <fluxObjective> object \
                         is not the identifier of an existing <reaction> of the enclosing \
                         <model>.",
                    ));
                }
            }
        }
    }
    // Rule fbc-20650: "If the `fbc:reaction2` attribute of a `FluxObjective` object is defined,
    // its `fbc:variableType` attribute must have the value `quadratic`." (`apdx-validation.tex`,
    // rule `fbc-20650`; the entry cites the Version 2 sources.)
    //
    // The rule reads two attributes of one element and no object of the model, so a row of the
    // value-rule table - one attribute per row - cannot state it, and it sits beside `fbc-20608`,
    // the other rule that asks more than one attribute. A `fbc:variableType` the document does not
    // write is left to the rules that state the attribute's presence and syntax (`fbc-20603`,
    // `fbc-20609`): one mistake, one report. The version the reference implementation admits the
    // two attributes in is Version 3 alone - it reports Version 1 and Version 2 documents that
    // write either as `fbc-20603` - but the crate's `fbc-20603` row permits both in every version
    // (the union the row documents), so the rule applies wherever a document writes the two
    // attributes, and the suite has no document for it.
    if is_fbc
        && element.tag_name() == "fluxObjective"
        && fbc_attribute(element, "reaction2").is_some()
        && fbc_attribute(element, "variableType")
            .is_some_and(|variable_type| !variable_type.trim().eq_ignore_ascii_case("quadratic"))
    {
        issues.push(SbmlIssue::new(
            FBC_20650,
            element,
            "The <fluxObjective> object defines the attribute 'fbc:reaction2', so \
             its 'fbc:variableType' attribute must have the value 'quadratic'.",
        ));
    }
    if strict && is_fbc && element.tag_name() == "fluxObjective" {
        // The same conversion the `f64` property makes, which is what rule `fbc-20607` types.
        if let Some(coefficient) = fbc_attribute(element, "coefficient")
            .and_then(|value| f64::try_get(Some(value.trim())).ok().flatten())
        {
            if !coefficient.is_finite() {
                let message = "When attribute [strict] on the element of <model> is set to true the [coefficient] can not be NaN, -INF or INF".to_string();
                issues.push(SbmlIssue::new(FBC_20608, element, message))
            }
        }
    }
    for child in element.child_elements() {
        // An `annotation` or a `notes` holds XML of some other vocabulary, not model content, so
        // no FBC rule speaks about anything inside one.
        if child.is_free_form_payload() {
            continue;
        }
        validate_fbc_elements(&child, strict, modelled_version, references, issues, check)?;
    }
    Ok(())
}

/// ### Rules fbc-20208 and fbc-20606, the two references the package's own walk resolves
///
/// "The value of attribute `fbc:activeObjective` on the `ListOfObjectives` object must be the
/// identifier of an existing `Objective`." and "The value of the attribute `fbc:reaction` of a
/// `FluxObjective` object must be the identifier of an existing `Reaction` object defined in the
/// enclosing `Model` object." (`apdx-validation.tex`, rules `fbc-20208` and `fbc-20606`.)
///
/// The targets are collected once per document ([`ReferenceTargets::of`]) and the two checks read
/// them where the walk meets the two elements, in every published version of the package: the
/// sentences are the same in all three, and the corpus's documents for both rules bind all three
/// versions (the `fbc-20207` and `fbc-20605` documents, which break the syntax rules, expect the
/// reference rule beside them - a value that is not an identifier names no object either, so the
/// raw value is what the rules resolve, the reading the package's `fbc-20908` already states).
///
/// An attribute the document does not write is not this rule's business: its absence is what
/// `fbc-20206` and `fbc-20603` report (the attribute-set rules of the two elements), and the
/// reference rule stays silent (task brief 3.4). A document without a `<model>` holds no target at
/// all, and the walk asks no reference question of it.
#[derive(Default)]
struct ReferenceTargets {
    /// The `id` of every `<reaction>` of the model, in the core namespace.
    reactions: BTreeSet<String>,
    /// The `fbc:id` of every `<objective>` of the model, in any published namespace of the
    /// package, read the way the package's own reads do ([`fbc_attribute`]).
    objectives: BTreeSet<String>,
}

impl ReferenceTargets {
    /// The identifiers of one model, read once from the document.
    fn of(root: &XmlElement) -> Option<ReferenceTargets> {
        let model = root.core_child("model")?;
        let mut targets = ReferenceTargets::default();
        for container in model.child_elements() {
            if container.tag_name() == "listOfReactions" && is_core_element(&container) {
                for reaction in container.child_elements() {
                    if reaction.tag_name() == "reaction" && is_core_element(&reaction) {
                        if let Some(id) = core_attribute(&reaction, "id") {
                            targets.reactions.insert(id);
                        }
                    }
                }
            } else if container.tag_name() == "listOfObjectives"
                && is_package_namespace_of(container.namespace_url().as_str(), NS_FBC.0)
            {
                for objective in container.child_elements() {
                    if objective.tag_name() == "objective"
                        && is_package_namespace_of(objective.namespace_url().as_str(), NS_FBC.0)
                    {
                        if let Some(id) = fbc_attribute(&objective, "id") {
                            targets.objectives.insert(id);
                        }
                    }
                }
            }
        }
        Some(targets)
    }
}

/// Whether `element` is in one of the SBML core namespaces, the question [`XmlElement::core_child`]
/// asks of a child and this walk asks of the containers of a model.
fn is_core_element(element: &XmlElement) -> bool {
    element
        .element()
        .namespace()
        .is_some_and(|namespace| crate::constants::namespaces::is_core_namespace(namespace.uri()))
}

/// The value of the core attribute `name` of `element`, as the document writes it: a core attribute
/// lives in no namespace, so one that does is another namespace's.
fn core_attribute(element: &XmlElement, name: &str) -> Option<String> {
    element
        .attributes()
        .into_iter()
        .find_map(|(attribute, value)| {
            (attribute.local_name_str() == name && attribute.namespace().is_none())
                .then(|| value.as_str().to_string())
        })
}

/// The id of the rule [`validate_fbc_elements`] reports for an `fbc:activeObjective` that names no
/// objective: the constructor of an issue resolves it against the crate's rule table, so the id is
/// written where the rule is.
const FBC_20208: &str = "fbc-20208";

/// The id of the rule [`validate_fbc_elements`] reports for an `fbc:reaction` that names no
/// reaction: the constructor of an issue resolves it against the crate's rule table, so the id is
/// written where the rule is.
const FBC_20606: &str = "fbc-20606";

/// The id of the rule [`validate_fbc_elements`] reports for a `fbc:variableType` that is not
/// `quadratic` under an `fbc:reaction2`: the constructor of an issue resolves it against the
/// crate's rule table, so the id is written where the rule is.
const FBC_20650: &str = "fbc-20650";

/// ### Rule fbc-20201, the flux-bounds half
///
/// "A `Model` object may contain one and only one instance of each of the `ListOfObjectives`,
/// `ListOfGeneProducts` and `ListOfUserDefinedConstraints` elements." (`apdx-validation.tex`, rule
/// `fbc-20201`; the checkout's appendix is the Version 3 one.) The versions that still have the
/// flux-bounds construct state the same cardinality for it - the corpus's `fbc-20201-fail-01-01`
/// and `-01-02` are the two documents with two `<fbc:listOfFluxBounds>` children, one Version 1
/// and one Version 2 - and **their** list is missing from the `model` rows of the child tables: the
/// container has no typed class here, so `element::ALLOWED_CHILDREN` has no row for it and its item
/// `fluxBound` has no element table at all, which means the uniqueness half of the content model
/// (`type_check::validate_unique_children`) has no name to count. The count is therefore made here,
/// where the container's attribute set is checked for the same reason.
///
/// The rule is the version's, so the count is made only for a version that still has the construct:
/// Flux Balance Constraints Version 3 retired it together with `fbc-20205`, which
/// [`crate::constants::packages::is_withdrawn_for_element`] is what says. The two other containers
/// the rule names are the type check's, because their classes are typed in every version this crate
/// describes.
fn report_repeated_flux_bounds_container(model: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    if crate::constants::packages::is_withdrawn_for_element(model, NS_FBC, FBC_20205) {
        return;
    }
    let containers: Vec<XmlElement> = model
        .child_elements()
        .into_iter()
        .filter(|child| {
            child.tag_name() == "listOfFluxBounds"
                && is_package_namespace_of(child.namespace_url().as_str(), NS_FBC.0)
        })
        .collect();
    if containers.len() > 1 {
        let message = "Multiple instances of the child <listOfFluxBounds> found in the element \
                       <model>: rule fbc-20201 permits one."
            .to_string();
        issues.push(SbmlIssue::new(FBC_20201, model, message));
    }
}

/// The id of the rule [`report_repeated_flux_bounds_container`] reports: the constructor of an
/// issue resolves it against the crate's rule table, so the id is written where the rule is.
const FBC_20201: &str = "fbc-20201";

/// ### Rule fbc-21205
///
/// "The attribute `fbc:label` on a `GeneProduct` must be unique among the set of all
/// `GeneProduct` elements defined in the `Model`." (`apdx-validation.tex`, rule `fbc-21205`.)
///
/// The rule is about the whole model, so it is a pass of this module and not of the walk: the
/// labels are collected once, in document order, and every `<geneProduct>` that writes a label an
/// earlier one already wrote is reported - the later element of each colliding pair, the shape the
/// corpus's one document for the rule states (two gene products of one label, one report, on the
/// second; a label the document does not write is not a label that can collide, and `fbc-21203`
/// owns its absence). The sentence is the same in every published version of the package, the
/// construct exists in all three, and the check reads the elements in whichever version the
/// document binds them.
fn report_duplicate_gene_product_labels(model: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut duplicates: Vec<XmlElement> = Vec::new();
    for container in model.child_elements() {
        if container.tag_name() == "listOfGeneProducts"
            && is_package_namespace_of(container.namespace_url().as_str(), NS_FBC.0)
        {
            for gene_product in container.child_elements() {
                if gene_product.tag_name() == "geneProduct"
                    && is_package_namespace_of(gene_product.namespace_url().as_str(), NS_FBC.0)
                {
                    if let Some(label) = fbc_attribute(&gene_product, "label") {
                        if !seen.insert(label) {
                            duplicates.push(gene_product);
                        }
                    }
                }
            }
        }
    }
    for element in duplicates {
        issues.push(SbmlIssue::new(
            FBC_21205,
            &element,
            "The attribute 'fbc:label' of the <geneProduct> object is not unique among the \
             <geneProduct> elements of the <model>.",
        ));
    }
}

/// The id of the rule [`report_duplicate_gene_product_labels`] reports: the constructor of an
/// issue resolves it against the crate's rule table, so the id is written where the rule is.
const FBC_21205: &str = "fbc-21205";

/// The classes whose attribute-set rules [`validate_fbc_elements`] reports for a version of the
/// package whose content model and requirements this crate does not hold.
///
/// Each of them states its attribute set in the same sentence in every published version of the
/// package - `fbc-20503` is "an `<Objective>` object must have the required attributes `fbc:id` and
/// `fbc:type`, and may have the optional attribute `fbc:name`. No other attributes from the SBML
/// Level 3 Flux Balance Constraints namespaces are permitted on an `<Objective>` object" - so the
/// crate's rows describe Version 1 and Version 3 as well as the Version 2 they were written for,
/// and the *report* is what was missing rather than the table: the typed walk hands out no typed
/// view of a class of a version it does not model ([`crate::xml::SbmlObject::matches_element`]
/// compares the package namespace URL), so the element-local checks of the type check never ran on
/// it.
///
/// A class whose *requirement* a version changes is not in this list and must not be added without
/// a per-version row: Flux Balance Constraints Version 3 requires `fbc:variableType` of a
/// `fluxObjective` where Version 1 and Version 2 do not, and `REQUIRED_ATTRIBUTES` holds the
/// Version 1 and Version 2 set (which is why the report the crate prints for `fbc-20603` names the
/// Version 3 addition in its message). A Version 3 document that omits it is therefore not
/// reported, exactly as it was not before this walk existed.
///
/// The three classes the gene-product association family states its Core half in -
/// `fbc-20801` for the association, `fbc-21001` for a `GeneAnd` and `fbc-21101` for a `GeneOr` -
/// joined the list when those rules landed: their sentences are the same in every version, and
/// none of the three has a required attribute in any version, so the requirement half of the walk
/// has no row to read for them and stays silent.
///
/// One *container* is in the list as well: `listOfFluxObjectives` (`fbc-20509`, the same sentence
/// in every version, no required attribute). The typed walk reaches it only through an
/// `<objective>` whose namespace is the modelled one - the container is a child slot of the
/// objective's view - so a Version 1 or Version 3 objective keeps its container out of the walk
/// altogether, and the package half of the sentence (a row of `PACKAGE_ATTRIBUTE_RULES`) was the
/// only half that fired there. The other two containers of the package are top-level slots of the
/// model's walk, which reports a container in every version before filtering its items, so they
/// need no entry here - adding one would report them twice.
const FBC_CLASSES: &[&str] = &[
    "objective",
    "fluxObjective",
    "geneProductRef",
    "geneProduct",
    "geneProductAssociation",
    "and",
    "or",
    "listOfFluxObjectives",
];

/// The id of the rule [`validate_fbc_elements`] reports for a `<listOfFluxBounds>`: the constructor
/// of an issue resolves it against the crate's rule table, so the id is written where the rule is.
const FBC_20205: &str = "fbc-20205";

/// The id of the rule [`validate_fbc_elements`] reports for a flux objective whose coefficient is
/// not finite: the constructor of an issue resolves it against the crate's rule table, so the id is
/// written where the rule is.
const FBC_20608: &str = "fbc-20608";

/// The id of the rule this pass reports: the constructor of an issue resolves it against the
/// crate's rule table, so the id is written where the rule is.
const FBC_10301: &str = "fbc-10301";

/// The data of [`validate_fbc`]: the classes the rule names, plus the `fluxBound` the released
/// text struck out and the suite still expects, minus the `geneProductAssociation` the text names
/// and the suite demonstrably does not check (see the rule documentation above), in the namespace
/// the package resolves through [`NS_FBC`].
const FBC_IDENTIFIERS: IdentifierUnion = IdentifierUnion {
    prefix: NS_FBC.0,
    classes: &["fluxBound", "geneProduct", "objective", "fluxObjective"],
    package: "Flux Balance Constraints",
};
