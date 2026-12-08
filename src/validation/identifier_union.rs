//! The document pass behind a package's identifier-union rule, the `10301` rule that every
//! package with an identifier of its own states.
//!
//! Core rule `10301` keeps the `id` values of the model's core classes apart, and a package that
//! gives its own classes an identifier (`qual:id`, `fbc:id`) extends the same rule to them: the
//! package's identifiers and the core identifiers of the model are **one namespace**, so a
//! `qual:id` that names a compartment collides with it. That is a statement about the whole
//! model, which no check of one element can answer: the check of an element cannot see the
//! identifier of an element it does not stand on, and a per-element walk that compared against a
//! shared accumulator would blame the collision on whichever element it reached second, which is
//! the core rule's report even when the first spelling was a `qual:id` the core rule does not
//! cover. The rule is therefore this pass: one walk of the model's elements, in document order.
//!
//! Two packages state the rule - Qualitative Models and Flux Balance Constraints - and the two
//! statements differ in their *data* only: which namespace the identifiers are written in, which
//! classes carry one, and how the package is named in a report. This module is the walk both
//! share, and each package's `validation` module holds its data next to its rule text and reports
//! the collisions the walk returns under the package's own rule id. The packages whose identifier
//! rules ask more than a union keep a pass of their own: Groups also collects what a member may
//! name, and Multi's identifier rules are scoped to a species type, so neither is a special case
//! of this walk.
//!
//! ## What the pass finds, and what it leaves to the core walk
//!
//! The pass returns the **later** element of every colliding pair in which at least one side is a
//! package object: the element the report names is the one that introduced the second spelling of
//! the value, which is the same choice the core walk makes for the core rule. A collision of two
//! *core* identifiers is the core walk's report and this pass adds none - reporting it a second
//! time would name a rule the element does not violate - and the core walk cannot report a
//! package identifier either, because its class lists name the core classes only and a package
//! element is none of them. No collision is therefore reported twice, whichever side of the union
//! its two spellings come from.
//!
//! An element that repeats a value several earlier objects already used is returned **once**, not
//! once per earlier holder: the suite's own report of a duplicated identifier names each
//! repeating element once, and a rule report the expectation file counts once must not arrive
//! twice.
//!
//! ## What the pass reads, and what it does not
//!
//!  * the core half of the union is collected under the *same* class lists the core rule uses,
//!    resolved the same way from the document's level and version
//!    ([`RULES_10301_CLASSES_L3V1`] for a Level 3 Version 1 document,
//!    [`RULES_10301_CLASSES`] for every other), so the core rule and
//!    the package's extension cannot disagree about which core classes they name;
//!  * the core half is collected from the elements of a **core** namespace and the package half
//!    from the elements of a published namespace of the package: an element of a third namespace
//!    that spells a class name the same way is not an object of either rule, and a document's
//!    stray `<other:species>` does not join the union;
//!  * the pass runs only for a document that declares a published namespace of the package on
//!    its `<sbml>` root, the same gate every document pass of a package uses: a document that
//!    binds the namespace anywhere else has no package content the crate reads as such;
//!  * the walk starts at the `<model>` element itself, which the rule names, and covers its
//!    whole subtree in document order; the identifiers of elements outside the model are not in
//!    the union, because the rule is stated over the model;
//!  * the classes the package's rule does not name are not collected at all - a package element
//!    of an unnamed class cannot collide *under this rule*, the same boundary the core rule
//!    draws around the classes it lists.

use std::collections::BTreeMap;

use crate::cancellation::CancellationCheck;
use crate::constants::namespaces::{is_core_namespace, is_package_namespace_of};
use crate::core::validation::{
    is_level_3_version_1, RULES_10301_CLASSES, RULES_10301_CLASSES_L3V1,
};
use crate::xml::XmlElement;
use crate::SbmlResult;

/// The data of one package's identifier-union rule: everything the shared walk needs to know
/// about the package, in one place next to the rule that states it.
pub(crate) struct IdentifierUnion {
    /// The conventional prefix of the package, as [`is_package_namespace_of`] resolves its
    /// namespaces: the namespace a `<prefix>:id` of the package is written in.
    pub(crate) prefix: &'static str,
    /// The local names of the package's classes whose `<prefix>:id` the rule takes into the
    /// union, as the package's own appendix states them.
    pub(crate) classes: &'static [&'static str],
    /// The name of the package as the report message writes it ("the Qualitative Models
    /// package").
    pub(crate) package: &'static str,
}

/// One collision of the union, as the walk found it.
///
/// The package's `validation` module turns each into an issue under its own rule id, which is why
/// the walk returns them rather than reporting itself: the id, and the severity that goes with
/// it, belong to the module that holds the rule text.
pub(crate) struct IdentifierConflict {
    /// The element that spelled the value second: the one the report names.
    pub(crate) element: XmlElement,
    /// The message of the report, which states the collision in the terms of the rule.
    pub(crate) message: String,
}

/// Finds the collisions of the identifier-union rule of one package: every value the model's core
/// classes and the package's classes spell more than once, on the later element of each pair in
/// which at least one side is a package object.
///
/// The entry point of the pass for one package; the package's `validation` module calls it with
/// its [`IdentifierUnion`] data, from [`crate::validation::validate_package_rules`] next to the
/// other document passes, and reports what it returns under the package's rule id.
///
/// A document that declares no published namespace of the package on its root returns nothing:
/// it has no package content the crate reads as such. A document without a `<model>` returns
/// nothing as well, because the rule is stated over the model.
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of the
/// current thread has fired; the pass accounts for one step per element it visits.
pub(crate) fn identifier_union_conflicts(
    root: &XmlElement,
    package: &IdentifierUnion,
    check: &mut CancellationCheck,
) -> SbmlResult<Vec<IdentifierConflict>> {
    if !declares_package(root, package.prefix) {
        return Ok(Vec::new());
    }
    // `core_child` skips a stray `model` of another namespace, which would hide the real one.
    let Some(model) = root.core_child("model") else {
        return Ok(Vec::new());
    };
    let mut conflicts = Vec::new();
    let mut seen: BTreeMap<String, bool> = BTreeMap::new();
    // Resolved once for the whole walk: the class list is a property of the document's version,
    // and asking per element would re-read the root for every one of them.
    let core_classes = core_identifier_classes(&model);
    walk_identifier_union(
        &model,
        core_classes,
        package,
        &mut seen,
        &mut conflicts,
        check,
    )?;
    Ok(conflicts)
}

/// Whether the document declares a published namespace of the package on its `<sbml>` element.
///
/// The question is asked of the root's namespace declarations rather than of
/// [`Sbml::declared_package_prefix`](crate::Sbml::declared_package_prefix): that method also
/// needs the package's `required` attribute, so a document that declares the package and omits
/// the attribute would answer "not declared" - and a document without the declaration has no
/// package content the crate reads as such, whatever its `<model>` contains.
fn declares_package(root: &XmlElement, prefix: &str) -> bool {
    root.element()
        .namespace_declarations()
        .into_values()
        .flatten()
        .any(|binding| is_package_namespace_of(binding.uri(), prefix))
}

/// The core classes whose `id` the union holds, as the document's own version of the core rule
/// names them.
///
/// Resolved the way the core rule resolves it, so the two rules cannot disagree about the core
/// half of the union: a class only the Level 3 Version 2 rule names is not in the union of a
/// Version 1 document.
fn core_identifier_classes(element: &XmlElement) -> &'static [&'static str] {
    if is_level_3_version_1(element) {
        RULES_10301_CLASSES_L3V1
    } else {
        RULES_10301_CLASSES
    }
}

/// Visits one element and its descendants in document order, collecting every identifier the
/// element repeats.
///
/// `seen` maps every identifier collected so far to whether one of its holders was a package
/// object, which is the half of the decision the core walk cannot make.
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of the
/// current thread has fired.
fn walk_identifier_union(
    element: &XmlElement,
    core_classes: &'static [&'static str],
    package: &IdentifierUnion,
    seen: &mut BTreeMap<String, bool>,
    conflicts: &mut Vec<IdentifierConflict>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    let tag = element.tag_name();
    let namespace = element.element().namespace();
    let is_package = namespace
        .as_ref()
        .is_some_and(|it| is_package_namespace_of(it.uri(), package.prefix))
        && package.classes.contains(&tag.as_str());
    // A package namespace is never a core one, so the two flags cannot both hold; making that
    // explicit keeps a class list that happens to share a spelling with the other side from
    // being read as an overlap.
    let is_core = !is_package
        && namespace
            .as_ref()
            .is_some_and(|it| is_core_namespace(it.uri()))
        && core_classes.contains(&tag.as_str());
    let id = if is_package {
        package_id(element, package.prefix)
    } else if is_core {
        // A core attribute is in no namespace: an unprefixed attribute never inherits the
        // document's default one, which is why the test is `is_none` and not a core-namespace
        // comparison.
        element.attributes().into_iter().find_map(|(key, value)| {
            (key.local_name_str() == "id" && key.namespace().is_none())
                .then(|| value.as_str().to_string())
        })
    } else {
        None
    };
    if let Some(id) = id {
        if let Some(earlier_was_package) = seen.get(id.as_str()).copied() {
            // The later element of the pair is this one, whichever side it is: a collision of
            // two core identifiers is the core walk's report and this pass adds none, but a
            // collision a package object takes part in is this rule's, on whichever element
            // spelled the value second.
            if is_package || earlier_was_package {
                let message = if is_package {
                    format!(
                        "The '{}:id' value '{id}' of this <{tag}> is already the identifier of \
                         an object of the model. The identifiers of the {} package are one \
                         namespace with the core identifiers of the model.",
                        package.prefix, package.package
                    )
                } else {
                    format!(
                        "The 'id' value '{id}' of this <{tag}> is already the identifier of an \
                         object of the {} package: the package's identifiers are one namespace \
                         with the core identifiers of the model.",
                        package.package
                    )
                };
                conflicts.push(IdentifierConflict {
                    element: element.clone(),
                    message,
                });
            }
        }
        let held_by_package = seen.entry(id).or_insert(false);
        *held_by_package |= is_package;
    }
    for child in element.child_elements() {
        // The content of an `annotation` or a `notes` is not model content, so an `id` written
        // there is not part of the identifier namespace of the model and neither collides with one
        // (rule `qual-10301`/`fbc-10301`) nor contributes to one.
        if child.is_free_form_payload() {
            continue;
        }
        walk_identifier_union(&child, core_classes, package, seen, conflicts, check)?;
    }
    Ok(())
}

/// The `<prefix>:id` of `element`, if it carries one in a published namespace of the package.
fn package_id(element: &XmlElement, prefix: &str) -> Option<String> {
    element.attributes().into_iter().find_map(|(key, value)| {
        (key.local_name_str() == "id"
            && key
                .namespace()
                .is_some_and(|it| is_package_namespace_of(it.uri(), prefix)))
        .then(|| value.as_str().to_string())
    })
}
