//! [`PySbml`]: the handle to one SBML document.
//!
//! The doc comments on `#[pymethods]` become Python docstrings, so they are written for Python
//! readers: plain text plus a `Raises:` section, without rustdoc links.

use biodivine_lib_sbml::comp::ReplacedBy;
use biodivine_lib_sbml::core::{MetaId, SBase, SId, SboTerm};
use biodivine_lib_sbml::distrib::Uncertainty;
use biodivine_lib_sbml::xml::{
    OptionalXmlChild, SbmlObject, XmlChild, XmlElement, XmlList, XmlProperty,
};
use biodivine_lib_sbml::Sbml;
use biodivine_lib_sbml::{
    xml::Namespace, NS_ARRAYS, NS_COMP, NS_DISTRIB, NS_DYN, NS_EMPTY, NS_FBC, NS_GROUPS, NS_HTML,
    NS_LAYOUT, NS_MATHML, NS_MULTI, NS_QUAL, NS_REQ, NS_SBML_CORE, NS_XSI,
};
use biodivine_lib_xml_dom_sys::PyElement;
use pyo3::prelude::*;
use std::path::{Path, PathBuf};

use crate::error::value_err;
use crate::generated::arrays::{PyDimension, PyIndex};
use crate::generated::comp::{
    PyExternalModelDefinition, PyModelDefinition, PyReplacedBy, PyReplacedElement,
};
use crate::generated::core::PyModel;
use crate::generated::distrib::PyUncertainty;
use crate::generated::req::PyChangedMath;
use crate::interrupt::run_interruptible;
use crate::list::PySbmlList;
use crate::validation::{PySbmlIssue, PyValidationProfile};
use biodivine_lib_sbml::core::Model;

/// An SBML document: the `<sbml>` container, its model and the validation report.
///
/// A document is a cheap, thread-safe handle (it is the XML DOM handle plus the `<sbml>` element),
/// so passing it to another thread or returning it from a function does not copy the tree.
///
/// Two things are worth knowing before using the classes below it:
///
/// * reading keeps the text of the document verbatim, so a read/edit/write cycle does not rewrite
///   `notes`, `annotation` or MathML content;
/// * the object model resolves for a document of a level and version this library models. A
///   document of another published level still parses, reports no model and says so with the
///   `unmodelled-level` lint, so "no issues" is never reported for a document nothing checked;
/// * the same holds for one part of a document: a package this library does not type is readable
///   and writable, and its content is reported as unchecked by the `unmodelled-package` lint.
#[pyclass(name = "Sbml", module = "biodivine_sys.sbml", from_py_object)]
#[derive(Debug, Clone)]
pub struct PySbml {
    pub(crate) inner: Sbml,
}

impl From<Sbml> for PySbml {
    fn from(inner: Sbml) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl PySbml {
    /// Parses a document from a string.
    ///
    /// Raises:
    ///     SbmlXmlError: if the string is not a well-formed XML 1.0 document with a single root
    ///         element, or if it declares an encoding other than UTF-8. The message reports what
    ///         was refused, not where: the XML layer surfaces no line or column.
    ///     BaseException: whatever a Python signal handler raises to interrupt a long parse.
    #[staticmethod]
    fn read_str(py: Python<'_>, source: &str) -> PyResult<PySbml> {
        let size = source.len();
        let source = source.to_string();
        let document = run_interruptible(py, size, move || Sbml::read_str(&source))?;
        Ok(document.into())
    }

    /// Reads and parses a document from a file.
    ///
    /// `path` is a path-like object: a `str`, a `bytes`, or anything `os.fspath` accepts (a
    /// `pathlib.Path` included). A path that is not valid UTF-8 is refused, because the Rust
    /// library reads file names as strings.
    ///
    /// Raises:
    ///     ValueError: if the path is not valid UTF-8.
    ///     SbmlXmlError: if the file is not a well-formed XML document. As for `read_str`, the
    ///         message reports what was refused, not where.
    ///     SbmlIoError: if the file cannot be read.
    #[staticmethod]
    fn read_path(py: Python<'_>, path: PathBuf) -> PyResult<PySbml> {
        let path = path_text(&path)?;
        // The size of the file is the measure of the work; a missing or unreadable file is
        // reported by the read itself, with the same error it would have produced anyway.
        let size = std::fs::metadata(&path)
            .map(|it| it.len() as usize)
            .unwrap_or(0);
        let document = run_interruptible(py, size, move || Sbml::read_path(&path))?;
        Ok(document.into())
    }

    /// Serializes the document into a file.
    ///
    /// `path` is a path-like object, as for `read_path`.
    ///
    /// Raises:
    ///     ValueError: if the path is not valid UTF-8.
    ///     SbmlIoError: if the file cannot be written.
    fn write_path(&self, py: Python<'_>, path: PathBuf) -> PyResult<()> {
        let path = path_text(&path)?;
        let document = self.inner.clone();
        run_interruptible(py, self.inner.root().document().node_count(), move || {
            document.write_path(&path)
        })
    }

    /// Serializes the document into a string.
    ///
    /// Raises:
    ///     SbmlXmlError: if the document cannot be serialized.
    fn to_xml_string(&self, py: Python<'_>) -> PyResult<String> {
        let document = self.inner.clone();
        run_interruptible(py, self.inner.root().document().node_count(), move || {
            document.to_xml_string()
        })
    }

    /// The `model` child of the container, or `None` when the document has none.
    #[getter]
    fn model(&self) -> Option<PyModel> {
        self.inner.model().get().map(PyModel::from)
    }

    /// Creates the `model` child if it does not exist and returns it.
    fn create_model(&self) -> PyModel {
        let view = self.inner.model();
        match OptionalXmlChild::get(&view) {
            Some(existing) => PyModel::from(existing),
            None => {
                let created = Model::new_empty(self.inner.root().document());
                OptionalXmlChild::set(&view, created.clone());
                PyModel::from(created)
            }
        }
    }

    /// The `listOfModelDefinitions` child, as a list of `ModelDefinition` objects, or `None`.
    ///
    /// The list belongs to the Hierarchical Model Composition package, which is the one package
    /// whose objects live outside the model: a composed document holds its model definitions beside
    /// its `<model>`. The definition a `Submodel.model_ref` names is looked up here.
    #[getter]
    fn model_definitions(&self) -> Option<PySbmlList> {
        XmlChild::get_raw(&self.inner.model_definitions())
            .map(|list| PySbmlList::new::<PyModelDefinition>(XmlList::from(list)))
    }

    /// Creates the `model_definitions` list if it does not exist and returns it.
    ///
    /// The list element is written with the namespace it needs, so creating it declares the comp
    /// package in the document.
    fn create_model_definitions(&self) -> PyResult<PySbmlList> {
        let view = self.inner.model_definitions();
        match XmlChild::get_raw(&view) {
            Some(existing) => Ok(PySbmlList::new::<PyModelDefinition>(XmlList::from(
                existing,
            ))),
            None => {
                let name = view.qualified_name(true).map_err(value_err)?;
                let element = self.inner.root().element().document().create_element(name);
                let created = XmlElement::new(element);
                XmlChild::set_raw(&view, created.clone());
                Ok(PySbmlList::new::<PyModelDefinition>(XmlList::from(created)))
            }
        }
    }

    /// The `listOfExternalModelDefinitions` child, as a list of `ExternalModelDefinition` objects.
    ///
    /// The items are definitions that live in another document: each carries the location of that
    /// document (`source`) and the identifier of the model inside it (`model_ref`), neither of which
    /// this library resolves.
    #[getter]
    fn external_model_definitions(&self) -> Option<PySbmlList> {
        XmlChild::get_raw(&self.inner.external_model_definitions())
            .map(|list| PySbmlList::new::<PyExternalModelDefinition>(XmlList::from(list)))
    }

    /// Creates the `external_model_definitions` list if it does not exist and returns it.
    fn create_external_model_definitions(&self) -> PyResult<PySbmlList> {
        let view = self.inner.external_model_definitions();
        match XmlChild::get_raw(&view) {
            Some(existing) => Ok(PySbmlList::new::<PyExternalModelDefinition>(XmlList::from(
                existing,
            ))),
            None => {
                let name = view.qualified_name(true).map_err(value_err)?;
                let element = self.inner.root().element().document().create_element(name);
                let created = XmlElement::new(element);
                XmlChild::set_raw(&view, created.clone());
                Ok(PySbmlList::new::<PyExternalModelDefinition>(XmlList::from(
                    created,
                )))
            }
        }
    }

    /// The `listOfReplacedElements` child, as a list of `ReplacedElement` objects, or `None`.
    ///
    /// The comp package extends `SBase`, so the child is permitted on every SBML object, the
    /// document container included; each item names a submodel component that this object replaces.
    #[getter]
    fn replaced_elements(&self) -> Option<PySbmlList> {
        XmlChild::get_raw(&SBase::replaced_elements(&self.inner))
            .map(|list| PySbmlList::new::<PyReplacedElement>(XmlList::from(list)))
    }

    /// Creates the `replaced_elements` list if it does not exist and returns it.
    fn create_replaced_elements(&self) -> PyResult<PySbmlList> {
        let view = SBase::replaced_elements(&self.inner);
        match XmlChild::get_raw(&view) {
            Some(existing) => Ok(PySbmlList::new::<PyReplacedElement>(XmlList::from(
                existing,
            ))),
            None => {
                let name = view.qualified_name(true).map_err(value_err)?;
                let element = self.inner.root().element().document().create_element(name);
                let created = XmlElement::new(element);
                XmlChild::set_raw(&view, created.clone());
                Ok(PySbmlList::new::<PyReplacedElement>(XmlList::from(created)))
            }
        }
    }

    /// The `listOfChangedMaths` child, as a list of `ChangedMath` objects, or `None`.
    ///
    /// The Required Elements package extends `SBase` as well, so the child is permitted on every SBML
    /// object including the document container; each item states that another package or a custom
    /// annotation changes the mathematics of this object.
    #[getter]
    fn changed_maths(&self) -> Option<PySbmlList> {
        XmlChild::get_raw(&SBase::changed_maths(&self.inner))
            .map(|list| PySbmlList::new::<PyChangedMath>(XmlList::from(list)))
    }

    /// Creates the `changed_maths` list if it does not exist and returns it.
    fn create_changed_maths(&self) -> PyResult<PySbmlList> {
        let view = SBase::changed_maths(&self.inner);
        match XmlChild::get_raw(&view) {
            Some(existing) => Ok(PySbmlList::new::<PyChangedMath>(XmlList::from(existing))),
            None => {
                let name = view.qualified_name(true).map_err(value_err)?;
                let element = self.inner.root().element().document().create_element(name);
                let created = XmlElement::new(element);
                XmlChild::set_raw(&view, created.clone());
                Ok(PySbmlList::new::<PyChangedMath>(XmlList::from(created)))
            }
        }
    }

    /// The `listOfUncertainties` child, as a list of `Uncertainty` objects, or `None`.
    ///
    /// The Distributions package extends `SBase`, so the child is permitted on every SBML object
    /// including the document container; each item is one set of statistical measures of the value
    /// of this object.
    #[getter]
    fn uncertainties(&self) -> Option<PySbmlList> {
        XmlChild::get_raw(&SBase::uncertainties(&self.inner))
            .map(|list| PySbmlList::new::<PyUncertainty>(XmlList::from(list)))
    }

    /// Creates the `uncertainties` list if it does not exist and returns it.
    fn create_uncertainties(&self) -> PyResult<PySbmlList> {
        let view = SBase::uncertainties(&self.inner);
        match XmlChild::get_raw(&view) {
            Some(existing) => Ok(PySbmlList::new::<PyUncertainty>(XmlList::from(existing))),
            None => {
                let name = view.qualified_name(true).map_err(value_err)?;
                let element = self.inner.root().element().document().create_element(name);
                let created = XmlElement::new(element);
                XmlChild::set_raw(&view, created.clone());
                Ok(PySbmlList::new::<PyUncertainty>(XmlList::from(created)))
            }
        }
    }

    /// The single `uncertainty` child of the schema generation of the package, or `None`.
    ///
    /// The same element is the item of `uncertainties` in the proposal generation; the two shapes
    /// belong to two drafts of the package, and `biodivine_lib_sbml::distrib` says which accessor a
    /// document of which draft uses.
    #[getter]
    fn uncertainty(&self) -> Option<PyUncertainty> {
        XmlChild::get_raw(&SBase::uncertainty(&self.inner))
            .map(|it| PyUncertainty::from(Uncertainty::from(it)))
    }

    /// Creates the `uncertainty` child element if it does not exist and returns it.
    fn create_uncertainty(&self) -> PyResult<PyUncertainty> {
        let view = SBase::uncertainty(&self.inner);
        match XmlChild::get_raw(&view) {
            Some(existing) => Ok(PyUncertainty::from(Uncertainty::from(existing))),
            None => {
                let created = Uncertainty::new_empty(self.inner.root().document());
                XmlChild::set_raw(&view, created.clone().into());
                Ok(PyUncertainty::from(created))
            }
        }
    }

    /// The `replacedBy` child object, or `None` when it is absent.
    ///
    /// It is the converse of `replaced_elements`: the object holding it is the one being replaced.
    #[getter]
    fn replaced_by(&self) -> Option<PyReplacedBy> {
        XmlChild::get_raw(&SBase::replaced_by(&self.inner))
            .map(|it| PyReplacedBy::from(ReplacedBy::from(it)))
    }

    /// Creates the `replacedBy` child element if it does not exist and returns it.
    fn create_replaced_by(&self) -> PyResult<PyReplacedBy> {
        let view = SBase::replaced_by(&self.inner);
        match XmlChild::get_raw(&view) {
            Some(existing) => Ok(PyReplacedBy::from(ReplacedBy::from(existing))),
            None => {
                let created = ReplacedBy::new_empty(self.inner.root().document());
                XmlChild::set_raw(&view, created.clone().into());
                Ok(PyReplacedBy::from(created))
            }
        }
    }

    /// The `level` attribute of the `<sbml>` container, or `None` if it is missing or malformed.
    #[getter]
    fn level(&self) -> PyResult<Option<u32>> {
        self.inner.level().get_checked().map_err(value_err)
    }

    /// The `version` attribute of the `<sbml>` container, or `None` if it is missing or malformed.
    #[getter]
    fn version(&self) -> PyResult<Option<u32>> {
        self.inner.version().get_checked().map_err(value_err)
    }

    /// The `<sbml>` element itself: the escape hatch to the XML tree.
    #[getter]
    fn element(&self) -> PyElement {
        PyElement::from(self.inner.root().element().clone())
    }

    /// The `id` attribute of the container, or `None` (the specification gives it no meaning).
    #[getter]
    fn id(&self) -> PyResult<Option<String>> {
        XmlProperty::get_checked(&<Sbml as SBase>::id(&self.inner))
            .map(|it| it.map(|it| it.as_str().to_string()))
            .map_err(value_err)
    }

    /// Sets the `id` attribute of the container.
    #[setter]
    fn set_id(&self, value: Option<&str>) -> PyResult<()> {
        let view = <Sbml as SBase>::id(&self.inner);
        match value {
            Some(value) => {
                let value = SId::try_from(value).map_err(value_err)?;
                XmlProperty::set_raw(&view, value.as_str().to_string()).map_err(value_err)?;
            }
            None => XmlProperty::clear(&view).map_err(value_err)?,
        }
        Ok(())
    }

    /// The `name` attribute of the container, or `None`.
    #[getter]
    fn name(&self) -> PyResult<Option<String>> {
        XmlProperty::get_checked(&<Sbml as SBase>::name(&self.inner)).map_err(value_err)
    }

    /// Sets the `name` attribute of the container.
    #[setter]
    fn set_name(&self, value: Option<&str>) -> PyResult<()> {
        let view = <Sbml as SBase>::name(&self.inner);
        match value {
            Some(value) => XmlProperty::set_raw(&view, value.to_string()).map_err(value_err)?,
            None => XmlProperty::clear(&view).map_err(value_err)?,
        }
        Ok(())
    }

    /// The `metaid` attribute of the container, or `None`.
    #[getter]
    fn meta_id(&self) -> PyResult<Option<String>> {
        XmlProperty::get_checked(&<Sbml as SBase>::meta_id(&self.inner))
            .map(|it| it.map(|it| it.as_str().to_string()))
            .map_err(value_err)
    }

    /// Sets the `metaid` attribute of the container.
    #[setter]
    fn set_meta_id(&self, value: Option<&str>) -> PyResult<()> {
        let view = <Sbml as SBase>::meta_id(&self.inner);
        match value {
            Some(value) => {
                let value = MetaId::try_from(value).map_err(value_err)?;
                XmlProperty::set_raw(&view, value.as_str().to_string()).map_err(value_err)?;
            }
            None => XmlProperty::clear(&view).map_err(value_err)?,
        }
        Ok(())
    }

    /// The `sboTerm` attribute of the container, or `None`.
    #[getter]
    fn sbo_term(&self) -> PyResult<Option<String>> {
        XmlProperty::get_checked(&<Sbml as SBase>::sbo_term(&self.inner))
            .map(|it| it.map(|it| it.as_str().to_string()))
            .map_err(value_err)
    }

    /// Sets the `sboTerm` attribute of the container.
    #[setter]
    fn set_sbo_term(&self, value: Option<&str>) -> PyResult<()> {
        let view = <Sbml as SBase>::sbo_term(&self.inner);
        match value {
            Some(value) => {
                let value = SboTerm::try_from(value).map_err(value_err)?;
                XmlProperty::set_raw(&view, value.as_str().to_string()).map_err(value_err)?;
            }
            None => XmlProperty::clear(&view).map_err(value_err)?,
        }
        Ok(())
    }

    /// The `dyn:cboTerm` attribute of the container, or `None`.
    ///
    /// The Dynamic Structures package extends `SBase`, so the attribute is permitted on every SBML
    /// object including the document container. Its value is a URI that names a term of the Cell
    /// Behavior Ontology, and the library reads it as the string the specification writes (the type
    /// follows `xs:anyURI`); which term is appropriate for which class is a consistency rule that
    /// the library does not report.
    #[getter]
    fn cbo_term(&self) -> PyResult<Option<String>> {
        XmlProperty::get_checked(&<Sbml as SBase>::cbo_term(&self.inner)).map_err(value_err)
    }

    /// Sets the `dyn:cboTerm` attribute of the container.
    #[setter]
    fn set_cbo_term(&self, value: Option<&str>) -> PyResult<()> {
        let view = <Sbml as SBase>::cbo_term(&self.inner);
        match value {
            Some(value) => XmlProperty::set_raw(&view, value.to_string()).map_err(value_err)?,
            None => XmlProperty::clear(&view).map_err(value_err)?,
        }
        Ok(())
    }

    /// The `listOfDimensions` child of the container, as a list of `Dimension` objects, or `None`.
    ///
    /// The Arrays package extends `SBase`, so the container is permitted on every SBML object,
    /// including the document root. Its items are the axes the container is an array over.
    #[getter]
    fn dimensions(&self) -> Option<PySbmlList> {
        XmlChild::get_raw(&<Sbml as SBase>::dimensions(&self.inner))
            .map(|list| PySbmlList::new::<PyDimension>(XmlList::from(list)))
    }

    /// Creates the `listOfDimensions` child if it does not exist and returns it as a list.
    ///
    /// The list element is written with the namespace it needs, so creating the first item declares
    /// the Arrays package in the document.
    fn create_dimensions(&self) -> PyResult<PySbmlList> {
        let view = <Sbml as SBase>::dimensions(&self.inner);
        match XmlChild::get_raw(&view) {
            Some(existing) => Ok(PySbmlList::new::<PyDimension>(XmlList::from(existing))),
            None => {
                let name = view.qualified_name(true).map_err(value_err)?;
                let element = self.inner.root().element().document().create_element(name);
                let created = XmlElement::new(element);
                XmlChild::set_raw(&view, created.clone());
                Ok(PySbmlList::new::<PyDimension>(XmlList::from(created)))
            }
        }
    }

    /// The `listOfIndices` child of the container, as a list of `Index` objects, or `None`.
    ///
    /// One index selects one element of one arrayed reference the container makes; the document root
    /// is not an object with `SIdRef` attributes, so a list here is a document the Arrays rules do not
    /// describe (rule `arrays-20114`), and the accessor is the same one every object has.
    #[getter]
    fn indices(&self) -> Option<PySbmlList> {
        XmlChild::get_raw(&<Sbml as SBase>::indices(&self.inner))
            .map(|list| PySbmlList::new::<PyIndex>(XmlList::from(list)))
    }

    /// Creates the `listOfIndices` child if it does not exist and returns it as a list.
    fn create_indices(&self) -> PyResult<PySbmlList> {
        let view = <Sbml as SBase>::indices(&self.inner);
        match XmlChild::get_raw(&view) {
            Some(existing) => Ok(PySbmlList::new::<PyIndex>(XmlList::from(existing))),
            None => {
                let name = view.qualified_name(true).map_err(value_err)?;
                let element = self.inner.root().element().document().create_element(name);
                let created = XmlElement::new(element);
                XmlChild::set_raw(&view, created.clone());
                Ok(PySbmlList::new::<PyIndex>(XmlList::from(created)))
            }
        }
    }

    /// The `notes` child element of the container, or `None`.
    #[getter]
    fn notes(&self) -> Option<PyElement> {
        XmlChild::get_raw(&<Sbml as SBase>::notes(&self.inner))
            .map(|it| PyElement::from(it.element().clone()))
    }

    /// The `annotation` child element of the container, or `None`.
    #[getter]
    fn annotation(&self) -> Option<PyElement> {
        XmlChild::get_raw(&<Sbml as SBase>::annotation(&self.inner))
            .map(|it| PyElement::from(it.element().clone()))
    }

    /// The container of this container, which is itself.
    #[getter]
    fn sbml_root(&self) -> PySbml {
        self.clone()
    }

    /// The local name of the element the container is: `sbml`.
    #[classattr]
    const ELEMENT_NAME: &'static str = <Sbml as SbmlObject>::ELEMENT_NAME;

    /// The namespace the container is written in, as a `(prefix, url)` pair.
    #[classattr]
    const ELEMENT_NAMESPACE: (&'static str, &'static str) = <Sbml as SbmlObject>::ELEMENT_NAMESPACE;

    /// The `xsi:type` value that tells the container apart from a sibling, or `None`.
    #[classattr]
    const XSI_TYPE: Option<&'static str> = <Sbml as SbmlObject>::XSI_TYPE;

    /// Every local name this type recognizes.
    #[staticmethod]
    fn element_names() -> Vec<&'static str> {
        <Sbml as SbmlObject>::element_names().to_vec()
    }

    /// Whether `element` is an `<sbml>` element of a published SBML namespace.
    #[staticmethod]
    fn matches_element(element: &PyElement) -> bool {
        <Sbml as SbmlObject>::matches_element(&XmlElement::new(element.rust_element().clone()))
    }

    /// Whether this container is a valid `<sbml>` element.
    fn is_element(&self) -> bool {
        <Sbml as SbmlObject>::is_element(&self.inner)
    }

    /// The container of `element`, or `None` when it is not an `<sbml>` element.
    #[staticmethod]
    fn try_from_element(element: &PyElement) -> Option<PySbml> {
        <Sbml as SbmlObject>::try_from_element(XmlElement::new(element.rust_element().clone()))
            .map(PySbml::from)
    }

    // The package methods extract owned strings because PyO3's Python 3.9 limited API cannot
    // extract borrowed strings inside a tuple.
    /// Declares an SBML package in this document, so that its elements and attributes can be used.
    ///
    /// The package is given as a `(prefix, url)` pair, which is exactly what the namespace
    /// constants of the module are: `document.activate_package(NS_FBC)`. Declaring a package that
    /// the document already declares does nothing.
    ///
    /// Raises:
    ///     ValueError: if the namespace is not one this library knows, or if it cannot be declared
    ///         in this document.
    fn activate_package(&self, namespace: (String, String)) -> PyResult<()> {
        let namespace = known_namespace((&namespace.0, &namespace.1))?;
        self.inner.activate_package(namespace).map_err(value_err)
    }

    /// The prefix with which the package `namespace` is declared in this document.
    ///
    /// `namespace` is a `(prefix, url)` pair, as for `activate_package`.
    ///
    /// Raises:
    ///     ValueError: if the namespace is not one this library knows, or if the document does not
    ///         declare it.
    fn declared_package_prefix(&self, namespace: (String, String)) -> PyResult<String> {
        let namespace = known_namespace((&namespace.0, &namespace.1))?;
        self.inner
            .declared_package_prefix(namespace)
            .map_err(value_err)
    }

    /// Whether this document declares the package `namespace` in a version this library models.
    ///
    /// `namespace` is a `(prefix, url)` pair, as for `activate_package`.
    ///
    /// This is the narrower of the two declaration questions: it answers `False` both for a document
    /// that does not use the package at all and for one that uses a published version of it that
    /// this library does not model (FBC Version 3, for example). Use `declares_package` to tell the
    /// two apart. An unknown namespace answers `False` rather than raising.
    fn declares_modelled_package(&self, namespace: (String, String)) -> bool {
        match known_namespace((&namespace.0, &namespace.1)) {
            Ok(namespace) => self.inner.declares_modelled_package(namespace),
            Err(_) => false,
        }
    }

    /// Whether this document declares the package `namespace`, in any published version and under
    /// any prefix.
    ///
    /// `namespace` is a `(prefix, url)` pair, as for `activate_package`.
    ///
    /// The namespace and its `required` attribute identify the package on the `<sbml>` element.
    /// `declares_modelled_package` checks the version this library models under its conventional
    /// prefix. An unknown namespace answers `False`.
    fn declares_package(&self, namespace: (String, String)) -> bool {
        match known_namespace((&namespace.0, &namespace.1)) {
            Ok(namespace) => self.inner.declares_package(namespace),
            Err(_) => false,
        }
    }

    /// Validates the document against the rules of the SBML specification and returns the issues
    /// the [recommended](ValidationProfile.recommended) profile holds: every rule the library
    /// checks except the undeclared-unit rules, whose reports would repeat "no unit declared" for
    /// most documents. `validate_profile` runs another profile.
    ///
    /// An empty list means the document is valid. An issue of a specification rule has the id the
    /// specification gives that rule; an issue of a library lint has an id of its own (such as
    /// `not-validated`) and means the document is valid SBML but the library has something to say
    /// about it.
    ///
    /// A document whose model could not be resolved (a foreign root namespace, or a published level
    /// this library does not model) is *not* silently valid: it reports `20101` or
    /// `unmodelled-level`. Neither is a document that uses a package this library does not type: its
    /// package content was not checked, and the `unmodelled-package` lint says which package that
    /// is.
    ///
    /// Raises:
    ///     SbmlCancelledError: if a cancellation trigger fires.
    ///     SbmlNestingDepthError: if the document nests deeper than the library validates, which is
    ///         refused because the recursive validation passes would overflow the stack.
    ///     BaseException: whatever a Python signal handler raises to interrupt the walk.
    fn validate(&self, py: Python<'_>) -> PyResult<Vec<PySbmlIssue>> {
        let document = self.inner.clone();
        let issues = run_interruptible(py, self.inner.root().document().node_count(), move || {
            document.validate()
        })?;
        Ok(issues
            .into_iter()
            .map(|inner| PySbmlIssue { inner })
            .collect())
    }

    /// Validates the document under `profile` and returns the issues the profile holds.
    ///
    /// This is `validate` with the rule selection as a parameter: the report holds exactly the
    /// issues of the rules `profile.includes` admits, in the order the checks produce them, and
    /// the profile also decides which analyses run at all. `ValidationProfile.complete()` is what
    /// the corpus tools run; `ValidationProfile.recommended()` (the default constructor, and what
    /// `validate` runs with) leaves out the undeclared-unit rules.
    ///
    /// The extensions a Rust run can inject are not bindable from Python (as for `validate`'s
    /// package checks): this method takes the profile alone.
    ///
    /// Raises:
    ///     SbmlCancelledError: if a cancellation trigger fires.
    ///     SbmlNestingDepthError: if the document nests deeper than the library validates.
    ///     BaseException: whatever a Python signal handler raises to interrupt the walk.
    fn validate_profile(
        &self,
        py: Python<'_>,
        profile: &PyValidationProfile,
    ) -> PyResult<Vec<PySbmlIssue>> {
        let document = self.inner.clone();
        let profile = profile.inner.clone();
        let issues = run_interruptible(py, self.inner.root().document().node_count(), move || {
            document.validate_profile(&profile, &[])
        })?;
        Ok(issues
            .into_iter()
            .map(|inner| PySbmlIssue { inner })
            .collect())
    }

    /// The document a child element belongs to, or `None` when `element` is not inside an
    /// `<sbml>` document.
    #[staticmethod]
    fn try_for_child_element(element: &PyElement) -> Option<PySbml> {
        let element = biodivine_lib_sbml::xml::XmlElement::new(element.rust_element().clone());
        Sbml::try_for_child_element(&element).map(PySbml::from)
    }

    fn __repr__(&self) -> String {
        // A `repr` must never raise: an unparseable `level` is shown as it reads, not as an error.
        let level = self
            .level()
            .map(|it| it.map_or_else(|| "?".to_string(), |it| it.to_string()))
            .unwrap_or_else(|_| "<invalid>".to_string());
        let version = self
            .version()
            .map(|it| it.map_or_else(|| "?".to_string(), |it| it.to_string()))
            .unwrap_or_else(|_| "<invalid>".to_string());
        let model = if self.inner.model().get().is_some() {
            "model"
        } else {
            "no model"
        };
        format!("Sbml(level={level}, version={version}, {model})")
    }
}

/// The namespaces this library writes with, as the `(prefix, url)` pairs the Python module
/// publishes. A namespace argument is looked up here, because the Rust API takes a
/// `(&'static str, &'static str)` pair and a Python string is not one.
const KNOWN_PREFIXES: [Namespace; 15] = [
    NS_SBML_CORE,
    NS_MATHML,
    NS_XSI,
    NS_HTML,
    NS_EMPTY,
    NS_FBC,
    NS_LAYOUT,
    NS_QUAL,
    NS_COMP,
    NS_GROUPS,
    NS_MULTI,
    NS_REQ,
    NS_DISTRIB,
    NS_DYN,
    NS_ARRAYS,
];

/// The namespace a `(prefix, url)` pair names.
///
/// Raises:
///     ValueError: if the pair is not a namespace this library writes with.
fn known_namespace(namespace: (&str, &str)) -> PyResult<Namespace> {
    let (prefix, url) = namespace;
    KNOWN_PREFIXES
        .iter()
        .copied()
        .find(|(known_prefix, known_url)| *known_prefix == prefix && *known_url == url)
        .ok_or_else(|| value_err(format!("unknown SBML namespace {prefix:?} -> {url:?}")))
}

/// The UTF-8 text of a Python path argument.
///
/// The argument is extracted as a `PathBuf`, so a `str`, a `bytes` and any `os.PathLike` (a
/// `pathlib.Path` included) are accepted; the Rust library takes `&str`, so a path that is not
/// valid UTF-8 is refused here rather than mangled.
fn path_text(path: &Path) -> PyResult<String> {
    path.to_str().map(str::to_string).ok_or_else(|| {
        value_err(format!(
            "the path {path:?} is not valid UTF-8; the SBML library reads file names as strings"
        ))
    })
}
