//! The module-level surface: namespaces, the package predicates and the published namespace sets.
//!
//! The library publishes data an SBML extension needs (the namespace prefixes and URLs, the
//! published namespace sets of each package) and a handful of free functions over them. This module
//! binds that surface, and it is where a Python caller finds the answers to "which URL does the FBC
//! package use?" and "is this namespace a version of Layout?".

use biodivine_lib_sbml::xml::{
    matching_types as rust_matching_types, most_specific_type as rust_most_specific_type,
    object_type as rust_object_type, object_type_by_path as rust_object_type_by_path,
    object_types as rust_object_types, ObjectTypeInfo, XmlElement,
};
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

/// One row of the public type registry: the declared identity of one wrapper type, as data.
///
/// The row is built from the type's `SbmlObject` declaration in Rust, so the values here are
/// the values the type itself matches on. `object_types()` lists every row; `most_specific_type`
/// and `matching_types` answer for one element.
#[pyclass(
    name = "ObjectTypeInfo",
    module = "biodivine_sys.sbml",
    frozen,
    from_py_object
)]
#[derive(Debug, Clone)]
pub struct PyObjectTypeInfo {
    pub(crate) inner: ObjectTypeInfo,
}

#[pymethods]
impl PyObjectTypeInfo {
    /// The simple name of the wrapper type, for example `"Species"`.
    #[getter]
    fn type_name(&self) -> &'static str {
        self.inner.type_name()
    }

    /// The crate-qualified path of the wrapper type.
    #[getter]
    fn path(&self) -> &'static str {
        self.inner.path()
    }

    /// The library module the type is declared in (empty for the crate-root `Sbml`).
    #[getter]
    fn module(&self) -> &'static str {
        self.inner.module()
    }

    /// The SBML package the type belongs to.
    #[getter]
    fn package(&self) -> &'static str {
        self.inner.package()
    }

    /// The primary local name of the element this type stands for.
    #[getter]
    fn element_name(&self) -> &'static str {
        self.inner.element_name()
    }

    /// Every local name this type recognizes, primary first.
    #[getter]
    fn element_names(&self) -> Vec<&'static str> {
        self.inner.element_names().to_vec()
    }

    /// The namespace the element of this type lives in, as a `(prefix, url)` pair.
    #[getter]
    fn namespace(&self) -> (&'static str, &'static str) {
        self.inner.namespace()
    }

    /// The `xsi:type` value that tells this type apart from its siblings, or `None`.
    #[getter]
    fn xsi_type(&self) -> Option<&'static str> {
        self.inner.xsi_type()
    }

    /// The simple name of the supertype this type is a subtype of, or `None`.
    #[getter]
    fn supertype(&self) -> Option<&'static str> {
        self.inner.supertype()
    }

    /// The subtype depth of this type: 0 for a root type.
    #[getter]
    fn depth(&self) -> usize {
        self.inner.depth()
    }

    /// Whether this type is a package view over its supertype's element.
    #[getter]
    fn is_package_view(&self) -> bool {
        self.inner.is_package_view()
    }

    /// Whether this type has a constructor.
    #[getter]
    fn has_constructor(&self) -> bool {
        self.inner.has_constructor()
    }

    /// Whether `element` is an element of this type.
    fn matches(&self, element: &PyElement) -> bool {
        self.inner
            .matches(&XmlElement::new(element.rust_element().clone()))
    }

    fn __repr__(&self) -> String {
        format!("ObjectTypeInfo({:?})", self.inner.type_name())
    }
}

/// Every wrapper type of the crate, in registry order.
#[pyfunction]
fn object_types() -> Vec<PyObjectTypeInfo> {
    rust_object_types()
        .iter()
        .map(|it| PyObjectTypeInfo { inner: it.clone() })
        .collect()
}

/// The row of the wrapper type named `type_name`, or `None`.
#[pyfunction]
fn object_type(type_name: &str) -> Option<PyObjectTypeInfo> {
    rust_object_type(type_name).map(|it| PyObjectTypeInfo { inner: it.clone() })
}

/// The row of the wrapper type at crate-qualified `path`, or `None`.
#[pyfunction]
fn object_type_by_path(path: &str) -> Option<PyObjectTypeInfo> {
    rust_object_type_by_path(path).map(|it| PyObjectTypeInfo { inner: it.clone() })
}

/// Every type that accepts `element`, most specific first.
#[pyfunction]
fn matching_types(element: &PyElement) -> Vec<PyObjectTypeInfo> {
    rust_matching_types(&XmlElement::new(element.rust_element().clone()))
        .into_iter()
        .map(|it| PyObjectTypeInfo { inner: it.clone() })
        .collect()
}

/// The most specific type of `element`, or `None` when no type accepts it.
#[pyfunction]
fn most_specific_type(element: &PyElement) -> Option<PyObjectTypeInfo> {
    rust_most_specific_type(&XmlElement::new(element.rust_element().clone()))
        .map(|it| PyObjectTypeInfo { inner: it.clone() })
}

/// Adds the module-level names: the namespace data and the package predicates.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<PyObjectTypeInfo>()?;
    module.add_function(wrap_pyfunction!(object_types, module)?)?;
    module.add_function(wrap_pyfunction!(object_type, module)?)?;
    module.add_function(wrap_pyfunction!(object_type_by_path, module)?)?;
    module.add_function(wrap_pyfunction!(matching_types, module)?)?;
    module.add_function(wrap_pyfunction!(most_specific_type, module)?)?;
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
