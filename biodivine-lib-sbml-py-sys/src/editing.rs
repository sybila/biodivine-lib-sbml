//! Conversions for the formula and reference APIs. Python wraps these records as public values.

use biodivine_lib_sbml::comp::ModelDefinition;
use biodivine_lib_sbml::core::Model;
use biodivine_lib_sbml::math::infix;
use biodivine_lib_sbml::references::{
    self, ReferenceBasis, ReferenceEntry, ReferenceKind, ReferenceSiteKind, RenameError,
    RenameSite, RenameSiteKind,
};
use biodivine_lib_sbml::xml::{SbmlObject, XmlElement};
use biodivine_lib_xml_dom_sys::{PyDocument, PyElement};
use pyo3::prelude::*;

use crate::error::value_err;
use crate::math::PyMathNode;

type Diagnostic = (usize, usize, String);
type Reference = (
    PyElement,
    Option<String>,
    Option<String>,
    Option<&'static str>,
    String,
);
// `namespace` comes last, after the fields the tuple carried before it: appending it
// keeps every existing position of the tuple, so a consumer indexing the first six
// fields reads the same values as before. (The Rust `RenameSite` keeps `namespace`
// next to `attribute`, matching `ReferenceSite`; only this wire tuple appends it.)
type Renamed = (
    PyElement,
    Option<String>,
    &'static str,
    String,
    String,
    bool,
    Option<String>,
);
type RenameFailure = (&'static str, String, String);
type RenameResult = (Vec<Renamed>, Option<RenameFailure>);
type Entry = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    Option<Vec<&'static str>>,
    &'static str,
    &'static str,
    bool,
    &'static str,
    Vec<&'static str>,
);

/// Parses text into a MathML node or returns syntax diagnostics with UTF-8 byte ranges.
#[pyfunction]
fn parse_infix(document: &PyDocument, text: &str) -> (Option<PyMathNode>, Vec<Diagnostic>) {
    match infix::parse(document.rust_document(), text) {
        Ok(node) => (Some(node.into()), Vec::new()),
        Err(errors) => (
            None,
            errors
                .into_iter()
                .map(|error| (error.start(), error.end(), error.message().to_owned()))
                .collect(),
        ),
    }
}

/// Returns the formula text and whether it can be edited losslessly.
#[pyfunction]
fn print_infix(node: &PyMathNode) -> (String, bool) {
    let formula = infix::print(&node.inner);
    (formula.text().to_owned(), formula.is_losslessly_editable())
}

fn model_scope(element: &PyElement) -> PyResult<Model> {
    let element = XmlElement::new(element.rust_element().clone());
    if Model::matches_element(&element) || ModelDefinition::matches_element(&element) {
        Ok(Model::from(element))
    } else {
        Err(value_err(
            "Expected a model or comp:modelDefinition element.".to_owned(),
        ))
    }
}

fn reference_kind(kind: ReferenceKind) -> &'static str {
    match kind {
        ReferenceKind::SId => "sid",
        ReferenceKind::MetaId => "metaid",
        ReferenceKind::UnitSId => "unit_sid",
    }
}

fn reference_site(site: references::ReferenceSite) -> Reference {
    let kind = match site.kind {
        ReferenceSiteKind::Attribute(kind) => Some(reference_kind(kind)),
        ReferenceSiteKind::MathIdentifier => None,
    };
    (
        site.element.element().clone().into(),
        site.attribute,
        site.namespace,
        kind,
        site.value,
    )
}

/// Finds references to an identifier in a model scope.
#[pyfunction]
fn references_to(element: &PyElement, sid: &str) -> PyResult<Vec<Reference>> {
    Ok(references::references_to(&model_scope(element)?, sid)
        .into_iter()
        .map(reference_site)
        .collect())
}

/// Finds references to a meta identifier across a document.
#[pyfunction]
fn references_to_metaid(element: &PyElement, metaid: &str) -> PyResult<Vec<Reference>> {
    Ok(
        references::references_to_metaid(&model_scope(element)?, metaid)
            .into_iter()
            .map(reference_site)
            .collect(),
    )
}

fn rename_site(site: RenameSite) -> Renamed {
    let kind = match site.kind {
        RenameSiteKind::Declaration => "declaration",
        RenameSiteKind::Attribute => "attribute",
        RenameSiteKind::MathIdentifier => "math_identifier",
    };
    (
        site.element.element().clone().into(),
        site.attribute,
        kind,
        site.old,
        site.new,
        site.rewritten,
        site.namespace,
    )
}

fn rename_result(result: Result<Vec<RenameSite>, RenameError>) -> RenameResult {
    match result {
        Ok(sites) => (sites.into_iter().map(rename_site).collect(), None),
        Err(error) => {
            let message = error.to_string();
            let (kind, value) = match error {
                RenameError::InvalidNewId { value, .. } => ("invalid_new_id", value),
                RenameError::AlreadyTaken { value } => ("already_taken", value),
                RenameError::Unknown { value } => ("unknown", value),
            };
            (Vec::new(), Some((kind, value, message)))
        }
    }
}

/// Renames an identifier in a model scope and reports the sites.
#[pyfunction]
fn rename_sid(element: &PyElement, old: &str, new: &str) -> PyResult<RenameResult> {
    Ok(rename_result(references::rename_sid(
        &model_scope(element)?,
        old,
        new,
    )))
}

/// Renames a meta identifier across the document and reports the sites.
#[pyfunction]
fn rename_metaid(element: &PyElement, old: &str, new: &str) -> PyResult<RenameResult> {
    Ok(rename_result(references::rename_metaid(
        &model_scope(element)?,
        old,
        new,
    )))
}

fn reference_entry(entry: &ReferenceEntry) -> Entry {
    let (basis, evidence) = match entry.basis {
        ReferenceBasis::Checked(rules) => ("checked", rules.to_vec()),
        ReferenceBasis::SpecRule(rule) => ("spec_rule", vec![rule]),
        ReferenceBasis::SpecRequirement(text) => ("spec_requirement", vec![text]),
    };
    (
        entry.class,
        entry.class_package,
        entry.attribute,
        entry.attribute_package,
        entry.targets.map(<[_]>::to_vec),
        entry.target_package,
        reference_kind(entry.kind),
        entry.rewritten,
        basis,
        evidence,
    )
}

/// Looks up the reference table by the element and attribute local names.
#[pyfunction]
fn find_entry(class_name: &str, attribute: &str) -> Option<Entry> {
    references::find_entry(class_name, attribute).map(reference_entry)
}

pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add("OPAQUE_MARKER", infix::OPAQUE_MARKER)?;
    module.add(
        "REFERENCE_TABLE",
        references::REFERENCE_TABLE
            .iter()
            .map(reference_entry)
            .collect::<Vec<_>>(),
    )?;
    module.add_function(wrap_pyfunction!(parse_infix, module)?)?;
    module.add_function(wrap_pyfunction!(print_infix, module)?)?;
    module.add_function(wrap_pyfunction!(references_to, module)?)?;
    module.add_function(wrap_pyfunction!(references_to_metaid, module)?)?;
    module.add_function(wrap_pyfunction!(rename_sid, module)?)?;
    module.add_function(wrap_pyfunction!(rename_metaid, module)?)?;
    module.add_function(wrap_pyfunction!(find_entry, module)?)?;
    Ok(())
}
