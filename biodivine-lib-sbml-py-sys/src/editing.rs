//! Conversions for the formula and reference APIs. Python wraps these records as public values.

use biodivine_lib_sbml::annotations;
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
// `namespace` sits next to `attribute`, as in the Rust `RenameSite` and in the
// `Reference` tuple above: the attribute's name and its namespace belong together.
// The library is new enough that this one-time positional shift of the later
// fields is the price of keeping the two site tuples shaped the same way.
type Renamed = (
    PyElement,
    Option<String>,
    Option<String>,
    &'static str,
    String,
    String,
    bool,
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
        site.namespace,
        kind,
        site.old,
        site.new,
        site.rewritten,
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

/// Whether `value` conforms to the SId syntax.
#[pyfunction]
fn is_sid(value: &str) -> bool {
    references::is_sid(value)
}

/// Whether `value` conforms to the UnitSId syntax.
#[pyfunction]
fn is_unit_sid(value: &str) -> bool {
    references::is_unit_sid(value)
}

/// Whether `value` conforms to the XML 1.0 ID (SBML `ID`) syntax.
#[pyfunction]
fn is_xml_id(value: &str) -> bool {
    references::is_xml_id(value)
}

/// Whether `value` conforms to the SBO term syntax.
#[pyfunction]
fn is_sbo_term(value: &str) -> bool {
    references::is_sbo_term(value)
}

/// Whether `value` is a syntactically valid SBO term held by the bundled ontology.
#[pyfunction]
fn is_known_sbo_term(value: &str) -> bool {
    references::is_known_sbo_term(value)
}

/// Whether `sid` is free in the model scope of `element`.
#[pyfunction]
fn is_sid_free(element: &PyElement, sid: &str) -> PyResult<bool> {
    Ok(references::is_sid_free(&model_scope(element)?, sid))
}

/// Whether `unit_sid` is free in the unit space of the model scope of `element`.
#[pyfunction]
fn is_unit_sid_free(element: &PyElement, unit_sid: &str) -> PyResult<bool> {
    Ok(references::is_unit_sid_free(
        &model_scope(element)?,
        unit_sid,
    ))
}

/// Whether `metaid` is free in the document of the model scope of `element`.
#[pyfunction]
fn is_metaid_free(element: &PyElement, metaid: &str) -> PyResult<bool> {
    Ok(references::is_metaid_free(&model_scope(element)?, metaid))
}

/// Proposes a free SId derived from `base` in the model scope of `element`.
#[pyfunction]
fn suggest_free_sid(element: &PyElement, base: &str) -> PyResult<String> {
    Ok(references::suggest_free_sid(&model_scope(element)?, base).to_string())
}

/// Proposes a free unit identifier derived from `base` in the model scope of `element`.
#[pyfunction]
fn suggest_free_unit_sid(element: &PyElement, base: &str) -> PyResult<String> {
    Ok(references::suggest_free_unit_sid(&model_scope(element)?, base).to_string())
}

/// One qualifier statement: `(namespace URL, qualifier, resources)`.
type QualifierStatement = (String, String, Vec<String>);

fn element_of(element: &PyElement) -> XmlElement {
    XmlElement::new(element.rust_element().clone())
}

/// The MIRIAM / RDF qualifier statements of an element, as `(namespace, qualifier, resources)`
/// tuples in first-appearance order.
#[pyfunction]
fn qualifier_statements(element: &PyElement) -> Vec<QualifierStatement> {
    annotations::qualifier_statements(&element_of(element))
        .into_iter()
        .map(|statement| {
            (
                statement.namespace,
                statement.qualifier,
                statement.resources,
            )
        })
        .collect()
}

/// The static `(prefix, url)` pair of a known qualifier namespace, for a write.
///
/// The library's `Namespace` is a `&'static str` pair, so a Python caller can only
/// name a namespace the library knows - the same restriction `activate_package`
/// applies to packages. The known qualifier namespaces are the ones
/// `annotations::qualifier_namespace` maps: `bqbiol`, `bqmodel` and `dc`. The RDF
/// namespace is the structure of an annotation, not a qualifier vocabulary, so it
/// is not one of them.
fn known_qualifier_namespace(
    namespace: (String, String),
) -> PyResult<biodivine_lib_sbml::xml::Namespace> {
    match (namespace.0.as_str(), namespace.1.as_str()) {
        ("bqbiol", biodivine_lib_sbml::URL_BQBIOL) => Ok(biodivine_lib_sbml::NS_BQBIOL),
        ("bqmodel", biodivine_lib_sbml::URL_BQMODEL) => Ok(biodivine_lib_sbml::NS_BQMODEL),
        ("dc", biodivine_lib_sbml::URL_DUBLIN_CORE) => Ok(biodivine_lib_sbml::NS_DUBLIN_CORE),
        (prefix, url) => Err(value_err(format!(
            "unknown qualifier namespace {prefix:?} -> {url:?}"
        ))),
    }
}

/// Adds one resource to one qualifier statement of an element. `namespace` is a `(prefix, url)`
/// pair, as for `activate_package`, and must be one of the known qualifier namespaces
/// (`NS_BQBIOL`, `NS_BQMODEL`, `NS_DUBLIN_CORE`). A refused add raises `ValueError`.
#[pyfunction]
fn add_qualifier_statement(
    element: &PyElement,
    namespace: (String, String),
    qualifier: &str,
    resource: &str,
) -> PyResult<()> {
    annotations::add_qualifier_statement(
        &element_of(element),
        known_qualifier_namespace(namespace)?,
        qualifier,
        resource,
    )
    .map_err(|error| value_err(error.to_string()))
}

/// Removes one resource from one qualifier statement of an element; `True` when one was removed.
/// Matching is by namespace URL only.
#[pyfunction]
fn remove_qualifier_statement(
    element: &PyElement,
    namespace_url: &str,
    qualifier: &str,
    resource: &str,
) -> bool {
    annotations::remove_qualifier_statement(
        &element_of(element),
        namespace_url,
        qualifier,
        resource,
    )
}

/// Removes every resource of one qualifier statement of an element; `True` when one was removed.
/// Matching is by namespace URL only.
#[pyfunction]
fn remove_qualifier(element: &PyElement, namespace_url: &str, qualifier: &str) -> bool {
    annotations::remove_qualifier(&element_of(element), namespace_url, qualifier)
}

/// The `identifiers.org` URL of a resource, or `None` when it is in no mapped form.
#[pyfunction]
fn identifiers_org_url(resource: &str) -> Option<String> {
    annotations::identifiers_org_url(resource)
}

/// The `(prefix, url)` pair this library writes with for a known qualifier namespace URL.
#[pyfunction]
fn qualifier_namespace(namespace_url: &str) -> Option<(String, String)> {
    annotations::qualifier_namespace(namespace_url)
        .map(|(prefix, url)| (prefix.to_string(), url.to_string()))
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
    module.add_function(wrap_pyfunction!(is_sid, module)?)?;
    module.add_function(wrap_pyfunction!(is_unit_sid, module)?)?;
    module.add_function(wrap_pyfunction!(is_xml_id, module)?)?;
    module.add_function(wrap_pyfunction!(is_sbo_term, module)?)?;
    module.add_function(wrap_pyfunction!(is_known_sbo_term, module)?)?;
    module.add_function(wrap_pyfunction!(is_sid_free, module)?)?;
    module.add_function(wrap_pyfunction!(is_unit_sid_free, module)?)?;
    module.add_function(wrap_pyfunction!(is_metaid_free, module)?)?;
    module.add_function(wrap_pyfunction!(suggest_free_sid, module)?)?;
    module.add_function(wrap_pyfunction!(suggest_free_unit_sid, module)?)?;
    module.add_function(wrap_pyfunction!(qualifier_statements, module)?)?;
    module.add_function(wrap_pyfunction!(add_qualifier_statement, module)?)?;
    module.add_function(wrap_pyfunction!(remove_qualifier_statement, module)?)?;
    module.add_function(wrap_pyfunction!(remove_qualifier, module)?)?;
    module.add_function(wrap_pyfunction!(identifiers_org_url, module)?)?;
    module.add_function(wrap_pyfunction!(qualifier_namespace, module)?)?;
    Ok(())
}
