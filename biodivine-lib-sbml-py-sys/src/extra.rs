//! The module-level surface: namespaces, the package predicates and the published namespace sets.
//!
//! The library publishes data an SBML extension needs (the namespace prefixes and URLs, the
//! published namespace sets of each package) and a handful of free functions over them. This module
//! binds that surface, and it is where a Python caller finds the answers to "which URL does the FBC
//! package use?" and "is this namespace a version of Layout?".

use biodivine_lib_sbml::xml::XmlElement;
use biodivine_lib_sbml::{
    is_package_namespace_of as rust_is_package_namespace_of,
    package_of_namespace_url as rust_package_of_namespace_url,
    package_urls_of as rust_package_urls_of, written_url_of as rust_written_url_of,
    ARRAYS_NAMESPACE_URLS, COMP_NAMESPACE_URLS, DISTRIB_NAMESPACE_URLS, DYN_NAMESPACE_URLS,
    FBC_NAMESPACE_URLS, GROUPS_NAMESPACE_URLS, LAYOUT_NAMESPACE_URLS, MULTI_NAMESPACE_URLS,
    NS_ARRAYS, NS_BQBIOL, NS_BQMODEL, NS_COMP, NS_DISTRIB, NS_DUBLIN_CORE, NS_DYN, NS_EMPTY,
    NS_FBC, NS_GROUPS, NS_HTML, NS_LAYOUT, NS_MATHML, NS_MULTI, NS_QUAL, NS_RDF, NS_REQ,
    NS_SBML_CORE, NS_XSI, QUAL_NAMESPACE_URLS, REQ_NAMESPACE_URLS, SBML_ROOT_NAMESPACES,
};
use pyo3::prelude::*;

use crate::element::PyElement;

/// Whether `url` is an accepted namespace URL of the package whose conventional prefix is `prefix`.
#[pyfunction]
fn is_package_namespace_of(url: &str, prefix: &str) -> bool {
    rust_is_package_namespace_of(url, prefix)
}

/// The conventional prefix of the package that publishes `url`, or `None`.
#[pyfunction]
fn package_of_namespace_url(url: &str) -> Option<&'static str> {
    rust_package_of_namespace_url(url)
}

/// Every namespace URL of the package whose conventional prefix is `prefix`, or `None`.
#[pyfunction]
fn package_urls_of(prefix: &str) -> Option<Vec<&'static str>> {
    rust_package_urls_of(prefix).map(|urls| urls.to_vec())
}

/// The URL this library writes with the namespace whose conventional prefix is `prefix`, or `None`.
#[pyfunction]
fn written_url_of(prefix: &str) -> Option<&'static str> {
    rust_written_url_of(prefix)
}

/// Writes the `xsi:type` attribute of an element, declaring the XML Schema instance namespace on it
/// when necessary.
///
/// This is the write half of the `xsi:type` support: an SBML extension whose types are told apart by
/// `xsi:type` rather than by their local name calls it, and the declaration is introduced for it.
#[pyfunction]
fn set_xsi_type(element: &PyElement, value: &str) {
    biodivine_lib_sbml::set_xsi_type(&XmlElement::new(element.rust_element().clone()), value);
}

/// Adds the module-level names: the namespace data and the package predicates.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    // The namespaces, as `(prefix, url)` pairs.
    module.add("NS_SBML_CORE", NS_SBML_CORE)?;
    module.add("NS_MATHML", NS_MATHML)?;
    module.add("NS_XSI", NS_XSI)?;
    module.add("NS_HTML", NS_HTML)?;
    module.add("NS_EMPTY", NS_EMPTY)?;
    module.add("NS_FBC", NS_FBC)?;
    module.add("NS_LAYOUT", NS_LAYOUT)?;
    module.add("NS_QUAL", NS_QUAL)?;
    module.add("NS_COMP", NS_COMP)?;
    module.add("NS_GROUPS", NS_GROUPS)?;
    module.add("NS_REQ", NS_REQ)?;
    module.add("NS_MULTI", NS_MULTI)?;
    module.add("NS_DISTRIB", NS_DISTRIB)?;
    module.add("NS_DYN", NS_DYN)?;
    module.add("NS_ARRAYS", NS_ARRAYS)?;
    module.add("NS_RDF", NS_RDF)?;
    module.add("NS_BQBIOL", NS_BQBIOL)?;
    module.add("NS_BQMODEL", NS_BQMODEL)?;
    module.add("NS_DUBLIN_CORE", NS_DUBLIN_CORE)?;

    // The published namespace sets.
    module.add("SBML_ROOT_NAMESPACES", SBML_ROOT_NAMESPACES.to_vec())?;
    module.add("FBC_NAMESPACE_URLS", FBC_NAMESPACE_URLS.to_vec())?;
    module.add("LAYOUT_NAMESPACE_URLS", LAYOUT_NAMESPACE_URLS.to_vec())?;
    module.add("QUAL_NAMESPACE_URLS", QUAL_NAMESPACE_URLS.to_vec())?;
    module.add("COMP_NAMESPACE_URLS", COMP_NAMESPACE_URLS.to_vec())?;
    module.add("GROUPS_NAMESPACE_URLS", GROUPS_NAMESPACE_URLS.to_vec())?;
    module.add("REQ_NAMESPACE_URLS", REQ_NAMESPACE_URLS.to_vec())?;
    module.add("MULTI_NAMESPACE_URLS", MULTI_NAMESPACE_URLS.to_vec())?;
    module.add("DISTRIB_NAMESPACE_URLS", DISTRIB_NAMESPACE_URLS.to_vec())?;
    module.add("DYN_NAMESPACE_URLS", DYN_NAMESPACE_URLS.to_vec())?;
    module.add("ARRAYS_NAMESPACE_URLS", ARRAYS_NAMESPACE_URLS.to_vec())?;

    module.add_function(wrap_pyfunction!(is_package_namespace_of, module)?)?;
    module.add_function(wrap_pyfunction!(package_of_namespace_url, module)?)?;
    module.add_function(wrap_pyfunction!(package_urls_of, module)?)?;
    module.add_function(wrap_pyfunction!(written_url_of, module)?)?;
    module.add_function(wrap_pyfunction!(set_xsi_type, module)?)?;
    Ok(())
}
