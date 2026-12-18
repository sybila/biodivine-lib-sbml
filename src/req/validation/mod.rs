//! The rules of the Required Elements package, as one pass over the document.
//!
//! The package adds a child to `SBase` rather than a child to one class, so its two elements are
//! reachable only through an accessor that *any* object may answer: the typed walk visits the objects
//! a parent's accessor hands out, and no parent hands out a `listOfChangedMaths`. The rules about the
//! two elements therefore cannot be steps of that walk, and this pass is what consults their rows -
//! the permitted attributes (through the `tag_to_*_rule_id` maps of the crate), the required
//! attributes, the allowed children and the non-empty container. It is called once per document from
//! [`crate::validation::validate_package_rules`], next to the comp and groups passes, and it walks the
//! document itself.
//!
//! ## The one rule that goes the other way
//!
//! `req-20101` ("Any object derived from the `SBase` class may contain at most one instance of a
//! `ListOfChangedMaths` subobject") is about the *parent*: the child hangs off an object the walk
//! reaches, the unique-children table names it on every `SBase` row, and the parent's own type check
//! reports it. This pass does not apply the unique-children check, so a document with two lists is
//! reported once rather than twice; see [`crate::req`] for the table of which mechanism reports which
//! id.
//!
//! ## Which elements the pass visits
//!
//! Two: the `listOfChangedMaths` container and the `changedMath` statement. Everything else the
//! package says is about the `<sbml>` container (`req-10103`, whose value rule the document-wide pass
//! applies to every element of the document anyway) or about the values the package types, which the
//! same pass reports through [`crate::constants::package_value_rules`]. The one rule that is a
//! statement about the whole model is `req-10201`, the package's half of the core identifier
//! union: it extends the core rule to the `req:id` of the `changedMath` statements, and the shared
//! walk ([`crate::validation::identifier_union_conflicts`]) is what collects the collisions.
//!
//! ## `req-20205`, which needs the root
//!
//! "The value of the `req:changedBy` attribute on a `ChangedMath` object may not reference the URI of
//! an SBML Level 3 Version 1 package namespace if the value of that package's `required` attribute is
//! `false`". That is a statement about the document's root, and it is the rule that gives the
//! attribute its meaning: a package that is declared optional cannot change the mathematics of a
//! model, so a `changedBy` that names one is wrong about the model. The pass reads the root's
//! namespace declarations once and compares each statement's `changedBy` against them.

use std::collections::BTreeMap;

use crate::cancellation::CancellationCheck;
use crate::constants::element::REQUIRED_ATTRIBUTES;
use crate::constants::namespaces::{separate_prefix_name, NS_REQ};
use crate::core::validation::type_check::{
    validate_allowed_attributes_of, validate_allowed_children, validate_required_children,
};
use crate::validation::{identifier_union_conflicts, is_package_element, IdentifierUnion};
use crate::xml::XmlElement;
use crate::SbmlIssue;
use crate::SbmlResult;

/// The rule of the class whose required attributes this pass checks.
///
/// A literal per class rather than a table: the emitted-id check of this crate reads the emitted ids
/// statically, and a table of tuples is not a shape it follows (the comp pass has the same note).
const REQUIRED_ATTRIBUTES_RULE: &str = "req-20203";

/// The rule about a `changedBy` that names an optional package.
const OPTIONAL_PACKAGE_RULE: &str = "req-20205";

/// Reports the rules of the Required Elements package that a per-element row cannot express alone.
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of the
/// current thread has fired; the pass accounts for one step per element it visits.
pub(crate) fn validate_req(
    root: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    // The declarations of the root, by URL, with the value of the package's `required` attribute:
    // what `req-20205` compares a statement against. A document that binds no package has an empty
    // map, and the pass is then one walk that reports nothing.
    let declarations = root_declarations(root);
    check_rules(root, &declarations, issues, check)?;
    // The identifier union of the package, which is a statement about every identifier of the
    // model and therefore the shared walk's.
    for conflict in identifier_union_conflicts(root, &REQ_IDENTIFIERS, check)? {
        issues.push(SbmlIssue::new(
            REQ_10201,
            &conflict.element,
            conflict.message,
        ));
    }
    Ok(())
}

/// ### Rule req-10201
/// "(Extends validation rule \#10301 in the SBML Level 3 Version 1 Core specification.) Within a
/// `Model` object, the values of the attributes `id` and `req:id` on every instance of the
/// following classes of objects must be unique across the set of all `id` and `req:id` attribute
/// values of all such objects in a model: the `Model` itself, plus all contained
/// `FunctionDefinition`, `Compartment`, `Species`, `Reaction`, `SpeciesReference`,
/// `ModifierSpeciesReference`, `Event`, and `Parameter` objects, plus any `ChangedMath` objects
/// defined by the Required Elements package, plus any objects defined by any other package with
/// `package:id` attributes defined as falling in the `SId` namespace."
/// (`apdx-validation.tex` of the package's specification, rule `req-10201`.)
///
/// The first half of that union is the core rule's, and the core walk reports it (`10301`, on the
/// classes its own version names - the class list is a property of the document's version, which
/// is why the shared walk resolves it the same way the core walk does). This pass is the second
/// half: it collects the `req:id` of the `ChangedMath` objects the rule names, reports the
/// package's rule on the later element of every colliding pair in which at least one side is a
/// Required Elements object, and reports nothing for a collision of two core identifiers, which
/// the core walk already owns. Neither rule can fire on the other's identifiers: the core walk's
/// class lists name core classes only, and this pass reads no `id` a Required Elements object
/// carries outside `req:id`.
///
/// The last clause - the `package:id` of any other package - is each package's own rule's to
/// collect: `comp-10301`, `fbc-10301`, `layout-10301`, `qual-10301`, `groups-10301`,
/// `multi-10301` and `distrib-10301` each extend the core uniqueness to the identifiers their own
/// appendix puts in the `SId` namespace, and each of those walks draws the same boundary this one
/// does, collecting the core identifiers and its own package's. A collision between the
/// `package:id` of two other packages is therefore reported by neither this rule nor theirs; the
/// corpus has no document that states the report, and inventing one here would report a fault
/// under a rule the document's packages do not ask about. A package this crate does not model
/// joins the union nowhere, and the crate reports nothing about an identifier it cannot read
/// (the crate's rule that an unknown fact is reported nowhere).
const REQ_10201: &str = "req-10201";

/// The data of [`validate_req`]'s walk: the one class the rule names, in the namespace the package
/// resolves through [`NS_REQ`].
const REQ_IDENTIFIERS: IdentifierUnion = IdentifierUnion {
    prefix: NS_REQ.0,
    classes: &["changedMath"],
    package: "Required Elements",
};

/// The namespace declarations of the root, by URL, with the value of the `required` attribute each
/// declared prefix carries.
///
/// The attribute is read in the namespace of its own declaration, so a document that spells a package
/// with a prefix of its own is read the same way. A declaration without the attribute maps to `None`.
fn root_declarations(root: &XmlElement) -> BTreeMap<String, Option<String>> {
    let mut result = BTreeMap::new();
    for (_prefix, binding) in root.element().namespace_declarations() {
        let Some(binding) = binding else {
            continue;
        };
        let url = binding.uri().to_string();
        // The attribute of a declaration lives in the namespace it declares, whatever prefix the
        // document bound it to.
        let required = root
            .attributes()
            .into_iter()
            .find_map(|(attribute, value)| {
                (attribute.local_name_str() == "required"
                    && attribute
                        .namespace()
                        .is_some_and(|namespace| namespace.uri() == url.as_str()))
                .then(|| value.as_str().to_string())
            });
        result.insert(url, required);
    }
    result
}

/// Walks the document and applies the rules of this module to `element` and its descendants.
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of the
/// current thread has fired.
fn check_rules(
    element: &XmlElement,
    declarations: &BTreeMap<String, Option<String>>,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    if is_req_element(element) {
        // The permitted attributes, through the rule map of the crate, so the report names the rule
        // the class states (`req-20103` for the container, `req-20201` for the statement).
        validate_allowed_attributes_of(element, issues);
        validate_allowed_children(element, issues);
        validate_required_children(element, issues);
        check_required_attributes(element, issues);
        check_changed_by(element, declarations, issues);
    }
    for child in element.child_elements() {
        // The content of an `annotation` or a `notes` is not model content, so a `req:` element
        // written there is not a required-elements object of the document.
        if child.is_free_form_payload() {
            continue;
        }
        check_rules(&child, declarations, issues, check)?;
    }
    Ok(())
}

/// Whether `element` is one of the two elements of the package.
///
/// Narrower than [`is_package_element`], which is the question of whether an element belongs to the
/// package at all: the package defines exactly two element types, so an element somebody wrote in
/// its namespace under another name is not a required-elements object and this pass has nothing to
/// check on it (the generic checks report the unknown element by its own namespace).
fn is_req_element(element: &XmlElement) -> bool {
    matches!(
        element.tag_name().as_str(),
        "listOfChangedMaths" | "changedMath"
    ) && is_package_element(element, NS_REQ.0)
}

/// Reports a required attribute of a `changedMath` that has no value, under rule `req-20203`.
///
/// The requirement is the row of [`REQUIRED_ATTRIBUTES`], which is the table the core type check reads
/// as well, so the two cannot disagree about what the class requires; only the package's own entries
/// are checked here, because the core ones belong to the core rules.
fn check_required_attributes(element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let tag = element.tag_name();
    let Some(required) = REQUIRED_ATTRIBUTES.get(tag.as_str()) else {
        return;
    };
    let Some((_prefix, local)) = required
        .iter()
        .map(|attribute| separate_prefix_name(attribute))
        .find(|(prefix, local)| *prefix == NS_REQ.0 && req_attribute(element, local).is_none())
    else {
        return;
    };
    let message = format!(
        "The <{tag}> object must have a value for the required attribute 'req:{local}'. (Rule \
         {REQUIRED_ATTRIBUTES_RULE}.)"
    );
    issues.push(SbmlIssue::new(REQUIRED_ATTRIBUTES_RULE, element, message));
}

/// ### Rule req-20205
/// "The value of the `req:changedBy` attribute on a `ChangedMath` object may not reference the URI of
/// an SBML Level 3 Version 1 package namespace if the value of that package's `required` attribute is
/// `false`."
///
/// A `changedBy` that names a package the document declares as optional is a statement about a change
/// that cannot have happened: the package says of itself that the model is interpretable without it.
/// A `changedBy` the root does not declare is left alone, because the rule is about the declaration
/// the document makes.
///
/// Only the two literals that are a boolean *false* report: the rule's condition is "if the value of
/// that package's `required` attribute is `false`", so a value that is not a boolean at all says
/// nothing about the package and is left to whichever rule states the package's data type - for a
/// package this crate models, its own `required` value rule; for one it does not, no rule of this
/// crate at all. That is the same partition the crate's `groups:required` value rules make.
fn check_changed_by(
    element: &XmlElement,
    declarations: &BTreeMap<String, Option<String>>,
    issues: &mut Vec<SbmlIssue>,
) {
    if element.tag_name().as_str() != "changedMath" {
        return;
    }
    let Some(changed_by) = req_attribute(element, "changedBy") else {
        return;
    };
    let Some(Some(required)) = declarations.get(&changed_by) else {
        return;
    };
    // XML Schema's `boolean` has four literals, and only the two that are `false` satisfy the rule's
    // condition. A value that is not a boolean at all (or is one of the two `true` literals) is not
    // this rule's business; see the doc comment above.
    if !matches!(required.as_str(), "false" | "0") {
        return;
    }
    let message = format!(
        "The 'req:changedBy' value '{changed_by}' names a package this document declares with \
         'required=\"{required}\"'. A package that is not required cannot change the mathematics of a \
         model, so the statement is about a change that cannot happen. (Rule {OPTIONAL_PACKAGE_RULE}.)"
    );
    issues.push(SbmlIssue::new(OPTIONAL_PACKAGE_RULE, element, message));
}

/// The value of the req-namespaced attribute `name` of `element`, if it has one.
fn req_attribute(element: &XmlElement, name: &str) -> Option<String> {
    crate::constants::package_identity::package_attribute(element, NS_REQ.0, name)
}

#[cfg(test)]
mod tests;
