//! The document-wide pass that reports the value rules of the packages.
//!
//! The rules themselves are rows in [`crate::constants::package_rules`] (the attributes an element
//! permits, and the syntax of `fbc:chemicalFormula`) and in
//! [`crate::constants::package_value_rules`] (the values a package's data types allow); this module
//! is the walk that applies all three. Both tables reach the documents of every published version of
//! their package, and the walk leaves out a rule the document's own version's appendix withdraws
//! ([`crate::constants::packages::is_withdrawn`]) - so the pass asks the same question of the same
//! table wherever a rule's reach depends on a version.
//!
//! It is a pass over every element of the document rather than a step of the type check, because a
//! type check of one element runs once per accessor that reaches it (twice for a `species` of the
//! corpus and six times for a `qualitativeSpecies`, both measured) - which is invisible while the
//! report is the library's own lint and a duplicate-report problem the moment it is a specification
//! rule. A document has one of each element, so a pass over the document reports each rule once.
//!
//! # What the walk does not read
//!
//! The content of an `annotation` and of a `notes` is free-form XML - an `Annotation` holds XML of
//! any vocabulary, a `Notes` holds XHTML - so nothing inside one is an object of the model. The walk
//! validates the payload element itself (a package attribute on the `annotation` element is reported
//! like any other misplaced attribute) and does not descend into it
//! ([`XmlElement::is_free_form_payload`]); the document-wide passes of the packages make the same
//! call, which is what keeps a `comp:submodel` or a `distrib:uncertainty` written inside an
//! annotation from being validated as an object of the document.

use crate::cancellation::CancellationCheck;
use crate::constants::package_rules::{validate_chemical_formula, validate_package_attributes};
use crate::constants::package_value_rules::value_violations;
use crate::xml::XmlElement;
use crate::{SbmlIssue, SbmlResult};

/// Report every package rule violation of the document: the attributes an element does not permit,
/// the `chemicalFormula` values that are not formulas, and the values a package's data types reject.
pub(crate) fn validate_package_rules(
    root: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    walk_and_report(root, issues, check)?;
    // The document-wide rules of the packages are passes of the same kind, and they are applied from
    // here so that the callers see one entry point: see `crate::comp::validation`,
    // `crate::groups::validation` and `crate::req::validation`. Each of them reports only the rules
    // that a per-element table cannot express.
    crate::arrays::validation::validate_arrays(root, issues, check)?;
    crate::comp::validation::validate_comp(root, issues, check)?;
    crate::constraint::validation::validate_fbc(root, issues, check)?;
    crate::distrib::validation::validate_distrib(root, issues, check)?;
    crate::r#dyn::validation::validate_dyn(root, issues, check)?;
    crate::groups::validation::validate_groups(root, issues, check)?;
    crate::multi::validation::validate_multi(root, issues, check)?;
    crate::qual::validation::validate_qual(root, issues, check)?;
    crate::req::validation::validate_req(root, issues, check)?;
    Ok(())
}

fn walk_and_report(
    element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    validate_package_attributes(element, issues);
    validate_chemical_formula(element, issues);
    value_violations(element, issues);
    for child in element.child_elements() {
        walk_and_report(&child, issues, check)?;
    }
    Ok(())
}
