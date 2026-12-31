//! The repeated PyO3 wrapper members, written once.
//!
//! Every generated wrapper class carries the same block of members: the identity surface that
//! `SbmlObject` gives each wrapper type (its element name, namespace and `xsi:type`, and the
//! element-matching and element-conversion helpers), the `__repr__`, and - for the types that
//! implement `SBase` - the accessors `SBase` provides to every SBML object. Reproducing that block
//! per class is hundreds of near-identical lines whose only variation is the Rust type and the
//! Python class name.
//!
//! The `sbml_class!` macro below writes the block once. A generated class invokes it with its Rust
//! type, its Python name, its doc comment, whether it carries the `SBase` accessor group, and the
//! members that belong to that class alone. The expansion is the whole class: the struct, the
//! `PySbmlClass` and `From` implementations, and the entire `#[pymethods]` block, because PyO3
//! accepts a single `#[pymethods]` block per class and a macro invocation written inside one is not
//! expanded before the attribute runs.
//!
//! The members that vary per class - the `id`, `name` and `dimensions` accessors, which a number of
//! packages redeclare as inherent properties of their own, and every class-specific member - are
//! passed in as the invocation's trailing token tree and emitted unchanged.
//!
//! `scripts/gen_wrappers.py` is what invokes this macro. It re-renders every shared member the old
//! way and compares the text with the template below before it emits an invocation, so a class whose
//! shared members do not match this template does not use the macro for them; the two stay in step
//! by that check, not by review alone.

macro_rules! sbml_class {
    // An SBML object: the `SBase` accessor group is present.
    ($name:ident, $rust:path, $py_name:literal, $doc:literal, sbase: standard,
     $($own:tt)*) => {
        #[doc = $doc]
        #[pyclass(name = $py_name, module = "biodivine_sys.sbml", from_py_object)]
        #[derive(Debug, Clone)]
        pub struct $name {
            pub(crate) inner: $rust,
        }

        impl PySbmlClass for $name {
            type Rust = $rust;
            fn from_rust(item: Self::Rust) -> Self {
                Self { inner: item }
            }
            fn into_rust(self) -> Self::Rust {
                self.inner
            }
            fn extract_py(value: &Bound<'_, PyAny>) -> PyResult<Self> {
                value.extract::<Self>().map_err(|_| {
                    pyo3::exceptions::PyTypeError::new_err(concat!(
                        "expected an object of class '", $py_name, "'"
                    ))
                })
            }
        }

        impl From<$rust> for $name {
            fn from(inner: $rust) -> Self {
                Self { inner }
            }
        }

        #[pymethods]
        impl $name {
            // === sbml-identity-members:begin ===
            /// The local name of the element this type recognizes.
            #[classattr]
            const ELEMENT_NAME: &'static str = <$rust as SbmlObject>::ELEMENT_NAME;

            /// The namespace of the element this type recognizes, as a `(prefix, url)` pair.
            #[classattr]
            const ELEMENT_NAMESPACE: (&'static str, &'static str) =
                <$rust as SbmlObject>::ELEMENT_NAMESPACE;

            /// The `xsi:type` value that tells this type apart from a sibling, or `None`.
            #[classattr]
            const XSI_TYPE: Option<&'static str> = <$rust as SbmlObject>::XSI_TYPE;

            /// Every local name this type recognizes.
            #[staticmethod]
            fn element_names() -> Vec<&'static str> {
                <$rust as SbmlObject>::element_names().to_vec()
            }

            /// Whether `element` is an element of this type (name, namespace and `xsi:type`).
            #[staticmethod]
            fn matches_element(element: &PyElement) -> bool {
                <$rust as SbmlObject>::matches_element(&XmlElement::new(
                    element.rust_element().clone(),
                ))
            }

            /// Whether this object is a valid element of its declared type.
            fn is_element(&self) -> bool {
                SbmlObject::is_element(&self.inner)
            }

            /// This type's view of `element`, or `None` when the element is not of this type.
            ///
            /// This is the checked conversion: it is what turns a raw XML element (or the element of
            /// another object) into a typed object, and it answers `None` instead of guessing.
            #[staticmethod]
            fn try_from_element(element: &PyElement) -> Option<$name> {
                <$rust as SbmlObject>::try_from_element(XmlElement::new(
                    element.rust_element().clone(),
                ))
                .map($name::from)
            }

            /// The XML element of this object: the escape hatch to the raw document.
            #[getter]
            fn element(&self) -> PyElement {
                PyElement::from(XmlWrapper::xml_element(&self.inner).element().clone())
            }
            // === sbml-identity-members:end ===
            // === sbml-sbase-members:begin ===
            /// The `meta_id` attribute, or `None` when it is missing; a value that does not parse raises `ValueError`.
            #[getter]
            fn meta_id(&self) -> PyResult<Option<String>> {
                let value = XmlProperty::get_checked(&<$rust as biodivine_lib_sbml::core::SBase>::meta_id(&self.inner)).map_err(value_err)?;
                Ok(value.map(|value| value.as_str().to_string()))
            }

            /// Sets the `meta_id` attribute; `None` removes it.
            #[setter]
            fn set_meta_id(&self, value: Option<&str>) -> PyResult<()> {
                let view = <$rust as biodivine_lib_sbml::core::SBase>::meta_id(&self.inner);
                match value {
                    Some(value) => {
                        let value = MetaId::try_from(value).map_err(value_err)?;
                        match XmlPropertyType::set(&value) {
                            Some(text) => XmlProperty::set_raw(&view, text).map_err(value_err)?,
                            None => XmlProperty::clear(&view).map_err(value_err)?,
                        }
                    }
                    None => XmlProperty::clear(&view).map_err(value_err)?,
                }
                Ok(())
            }

            /// The `sbo_term` attribute, or `None` when it is missing; a value that does not parse raises `ValueError`.
            #[getter]
            fn sbo_term(&self) -> PyResult<Option<String>> {
                let value = XmlProperty::get_checked(&<$rust as biodivine_lib_sbml::core::SBase>::sbo_term(&self.inner)).map_err(value_err)?;
                Ok(value.map(|value| value.as_str().to_string()))
            }

            /// Sets the `sbo_term` attribute; `None` removes it.
            #[setter]
            fn set_sbo_term(&self, value: Option<&str>) -> PyResult<()> {
                let view = <$rust as biodivine_lib_sbml::core::SBase>::sbo_term(&self.inner);
                match value {
                    Some(value) => {
                        let value = SboTerm::try_from(value).map_err(value_err)?;
                        match XmlPropertyType::set(&value) {
                            Some(text) => XmlProperty::set_raw(&view, text).map_err(value_err)?,
                            None => XmlProperty::clear(&view).map_err(value_err)?,
                        }
                    }
                    None => XmlProperty::clear(&view).map_err(value_err)?,
                }
                Ok(())
            }

            /// The `notes` child element, or `None` when it is absent.
            ///
            /// The child is an arbitrary XML subtree, so it is returned as a raw element: the content of
            /// `notes` is not SBML.
            #[getter]
            fn notes(&self) -> Option<PyElement> {
                XmlChild::get_raw(&<$rust as biodivine_lib_sbml::core::SBase>::notes(&self.inner))
                    .map(|it| PyElement::from(it.element().clone()))
            }

            /// Creates the `notes` child element if it does not exist and returns it.
            fn create_notes(&self) -> PyResult<PyElement> {
                let view = <$rust as biodivine_lib_sbml::core::SBase>::notes(&self.inner);
                match XmlChild::get_raw(&view) {
                    Some(existing) => Ok(PyElement::from(existing.element().clone())),
                    None => {
                        let name = view.qualified_name(true).map_err(value_err)?;
                        let element = XmlWrapper::xml_element(&self.inner)
                            .element()
                            .document()
                            .create_element(name);
                        let created = XmlElement::new(element);
                        XmlChild::set_raw(&view, created.clone());
                        Ok(PyElement::from(created.element().clone()))
                    }
                }
            }

            /// The `annotation` child element, or `None` when it is absent.
            ///
            /// The child is an arbitrary XML subtree, so it is returned as a raw element: the content of
            /// `annotation` is not SBML.
            #[getter]
            fn annotation(&self) -> Option<PyElement> {
                XmlChild::get_raw(&<$rust as biodivine_lib_sbml::core::SBase>::annotation(&self.inner))
                    .map(|it| PyElement::from(it.element().clone()))
            }

            /// Creates the `annotation` child element if it does not exist and returns it.
            fn create_annotation(&self) -> PyResult<PyElement> {
                let view = <$rust as biodivine_lib_sbml::core::SBase>::annotation(&self.inner);
                match XmlChild::get_raw(&view) {
                    Some(existing) => Ok(PyElement::from(existing.element().clone())),
                    None => {
                        let name = view.qualified_name(true).map_err(value_err)?;
                        let element = XmlWrapper::xml_element(&self.inner)
                            .element()
                            .document()
                            .create_element(name);
                        let created = XmlElement::new(element);
                        XmlChild::set_raw(&view, created.clone());
                        Ok(PyElement::from(created.element().clone()))
                    }
                }
            }

            /// Replace the `notes` child with XHTML parsed from `source`, the content of a
            /// `<notes>` element (unprefixed element names are read in the XHTML namespace);
            /// a complete `<notes>` element is accepted too. Raises `ValueError` when the
            /// source is not well-formed XML, leaving the document unchanged.
            fn set_notes_from_xhtml(&self, source: String) -> PyResult<()> {
                <$rust as biodivine_lib_sbml::core::SBase>::set_notes_from_xhtml(&self.inner, &source).map_err(value_err)
            }

            /// Replace the `annotation` child with the `<annotation>` element parsed from
            /// `source` (a complete XML document whose root is `<annotation>`). Raises
            /// `ValueError` when the source is not well-formed XML or its root is not an
            /// `<annotation>` element, leaving the document unchanged.
            fn set_annotation_from_xml(&self, source: String) -> PyResult<()> {
                <$rust as biodivine_lib_sbml::core::SBase>::set_annotation_from_xml(&self.inner, &source).map_err(value_err)
            }

            /// The MIRIAM / RDF qualifier statements of this object, as `(namespace, qualifier,
            /// resources)` tuples in first-appearance order.
            fn qualifier_statements(&self) -> Vec<(String, String, Vec<String>)> {
                <$rust as biodivine_lib_sbml::core::SBase>::qualifier_statements(&self.inner)
                    .into_iter()
                    .map(|statement| (statement.namespace, statement.qualifier, statement.resources))
                    .collect()
            }

            /// Adds one resource to one qualifier statement of this object. `namespace` is a
            /// `(prefix, url)` pair, as for `activate_package`, and must be one of the known
            /// qualifier namespaces (`NS_BQBIOL`, `NS_BQMODEL`, `NS_DUBLIN_CORE`). Raises
            /// `ValueError` when the add is refused, leaving the document unchanged.
            fn add_qualifier_statement(
                &self,
                namespace: (String, String),
                qualifier: &str,
                resource: &str,
            ) -> PyResult<()> {
                <$rust as biodivine_lib_sbml::core::SBase>::add_qualifier_statement(&self.inner,
                crate::editing::known_qualifier_namespace(namespace)?,
                qualifier,
                resource,
            )
            .map_err(|error| value_err(error.to_string()))
            }

            /// Removes one resource from one qualifier statement of this object; `True` when
            /// one was removed. Matching is by namespace URL only.
            fn remove_qualifier_statement(
                &self,
                namespace_url: &str,
                qualifier: &str,
                resource: &str,
            ) -> bool {
                <$rust as biodivine_lib_sbml::core::SBase>::remove_qualifier_statement(&self.inner,
                namespace_url,
                qualifier,
                resource,
            )
            }

            /// Removes every resource of one qualifier statement of this object; `True` when
            /// one was removed. Matching is by namespace URL only.
            fn remove_qualifier(&self, namespace_url: &str, qualifier: &str) -> bool {
                <$rust as biodivine_lib_sbml::core::SBase>::remove_qualifier(&self.inner,
                namespace_url,
                qualifier,
            )
            }

            /// The `replaced_elements` child, as a list of [`ReplacedElement`](biodivine_lib_sbml::ReplacedElement) objects.
            ///
            /// The list is a view of the document: reading an item reads the element, and appending or
            /// removing an item edits the document.
            #[getter]
            fn replaced_elements(&self) -> Option<PySbmlList> {
                XmlChild::get_raw(&<$rust as biodivine_lib_sbml::core::SBase>::replaced_elements(&self.inner))
                    .map(|list| PySbmlList::new::<PyReplacedElement>(XmlList::from(list)))
            }

            /// Creates the `replaced_elements` child element if it does not exist and returns it as a list.
            ///
            /// The list element is written with the namespace it needs, so creating the first item of a
            /// package list declares that package in the document.
            fn create_replaced_elements(&self) -> PyResult<PySbmlList> {
                let view = <$rust as biodivine_lib_sbml::core::SBase>::replaced_elements(&self.inner);
                match XmlChild::get_raw(&view) {
                    Some(existing) => Ok(PySbmlList::new::<PyReplacedElement>(XmlList::from(existing))),
                    None => {
                        let name = view.qualified_name(true).map_err(value_err)?;
                        let element = XmlWrapper::xml_element(&self.inner)
                            .element()
                            .document()
                            .create_element(name);
                        let created = XmlElement::new(element);
                        XmlChild::set_raw(&view, created.clone());
                        Ok(PySbmlList::new::<PyReplacedElement>(XmlList::from(created)))
                    }
                }
            }

            /// The `replaced_by` child object, or `None` when it is absent.
            #[getter]
            fn replaced_by(&self) -> Option<PyReplacedBy> {
                XmlChild::get_raw(&<$rust as biodivine_lib_sbml::core::SBase>::replaced_by(&self.inner))
                    .map(|it| PyReplacedBy::from(<biodivine_lib_sbml::comp::ReplacedBy>::from(it)))
            }

            /// Creates the `replaced_by` child element if it does not exist and returns it.
            fn create_replaced_by(&self) -> PyResult<PyReplacedBy> {
                let view = <$rust as biodivine_lib_sbml::core::SBase>::replaced_by(&self.inner);
                match XmlChild::get_raw(&view) {
                    Some(existing) => Ok(PyReplacedBy::from(<biodivine_lib_sbml::comp::ReplacedBy>::from(existing))),
                    None => {
                        let created =
                            <biodivine_lib_sbml::comp::ReplacedBy>::new_empty(
                                XmlWrapper::xml_element(&self.inner).document(),
                            );
                        XmlChild::set_raw(&view, created.clone().into());
                        Ok(PyReplacedBy::from(created))
                    }
                }
            }

            /// The `changed_maths` child, as a list of [`ChangedMath`](biodivine_lib_sbml::ChangedMath) objects.
            ///
            /// The list is a view of the document: reading an item reads the element, and appending or
            /// removing an item edits the document.
            #[getter]
            fn changed_maths(&self) -> Option<PySbmlList> {
                XmlChild::get_raw(&<$rust as biodivine_lib_sbml::core::SBase>::changed_maths(&self.inner))
                    .map(|list| PySbmlList::new::<PyChangedMath>(XmlList::from(list)))
            }

            /// Creates the `changed_maths` child element if it does not exist and returns it as a list.
            ///
            /// The list element is written with the namespace it needs, so creating the first item of a
            /// package list declares that package in the document.
            fn create_changed_maths(&self) -> PyResult<PySbmlList> {
                let view = <$rust as biodivine_lib_sbml::core::SBase>::changed_maths(&self.inner);
                match XmlChild::get_raw(&view) {
                    Some(existing) => Ok(PySbmlList::new::<PyChangedMath>(XmlList::from(existing))),
                    None => {
                        let name = view.qualified_name(true).map_err(value_err)?;
                        let element = XmlWrapper::xml_element(&self.inner)
                            .element()
                            .document()
                            .create_element(name);
                        let created = XmlElement::new(element);
                        XmlChild::set_raw(&view, created.clone());
                        Ok(PySbmlList::new::<PyChangedMath>(XmlList::from(created)))
                    }
                }
            }

            /// The `uncertainties` child, as a list of [`Uncertainty`](biodivine_lib_sbml::Uncertainty) objects.
            ///
            /// The list is a view of the document: reading an item reads the element, and appending or
            /// removing an item edits the document.
            #[getter]
            fn uncertainties(&self) -> Option<PySbmlList> {
                XmlChild::get_raw(&<$rust as biodivine_lib_sbml::core::SBase>::uncertainties(&self.inner))
                    .map(|list| PySbmlList::new::<PyUncertainty>(XmlList::from(list)))
            }

            /// Creates the `uncertainties` child element if it does not exist and returns it as a list.
            ///
            /// The list element is written with the namespace it needs, so creating the first item of a
            /// package list declares that package in the document.
            fn create_uncertainties(&self) -> PyResult<PySbmlList> {
                let view = <$rust as biodivine_lib_sbml::core::SBase>::uncertainties(&self.inner);
                match XmlChild::get_raw(&view) {
                    Some(existing) => Ok(PySbmlList::new::<PyUncertainty>(XmlList::from(existing))),
                    None => {
                        let name = view.qualified_name(true).map_err(value_err)?;
                        let element = XmlWrapper::xml_element(&self.inner)
                            .element()
                            .document()
                            .create_element(name);
                        let created = XmlElement::new(element);
                        XmlChild::set_raw(&view, created.clone());
                        Ok(PySbmlList::new::<PyUncertainty>(XmlList::from(created)))
                    }
                }
            }

            /// The `uncertainty` child object, or `None` when it is absent.
            #[getter]
            fn uncertainty(&self) -> Option<PyUncertainty> {
                XmlChild::get_raw(&<$rust as biodivine_lib_sbml::core::SBase>::uncertainty(&self.inner))
                    .map(|it| PyUncertainty::from(<biodivine_lib_sbml::distrib::Uncertainty>::from(it)))
            }

            /// Creates the `uncertainty` child element if it does not exist and returns it.
            fn create_uncertainty(&self) -> PyResult<PyUncertainty> {
                let view = <$rust as biodivine_lib_sbml::core::SBase>::uncertainty(&self.inner);
                match XmlChild::get_raw(&view) {
                    Some(existing) => Ok(PyUncertainty::from(<biodivine_lib_sbml::distrib::Uncertainty>::from(existing))),
                    None => {
                        let created =
                            <biodivine_lib_sbml::distrib::Uncertainty>::new_empty(
                                XmlWrapper::xml_element(&self.inner).document(),
                            );
                        XmlChild::set_raw(&view, created.clone().into());
                        Ok(PyUncertainty::from(created))
                    }
                }
            }

            /// The `indices` child, as a list of [`Index`](biodivine_lib_sbml::Index) objects.
            ///
            /// The list is a view of the document: reading an item reads the element, and appending or
            /// removing an item edits the document.
            #[getter]
            fn indices(&self) -> Option<PySbmlList> {
                XmlChild::get_raw(&<$rust as biodivine_lib_sbml::core::SBase>::indices(&self.inner))
                    .map(|list| PySbmlList::new::<PyIndex>(XmlList::from(list)))
            }

            /// Creates the `indices` child element if it does not exist and returns it as a list.
            ///
            /// The list element is written with the namespace it needs, so creating the first item of a
            /// package list declares that package in the document.
            fn create_indices(&self) -> PyResult<PySbmlList> {
                let view = <$rust as biodivine_lib_sbml::core::SBase>::indices(&self.inner);
                match XmlChild::get_raw(&view) {
                    Some(existing) => Ok(PySbmlList::new::<PyIndex>(XmlList::from(existing))),
                    None => {
                        let name = view.qualified_name(true).map_err(value_err)?;
                        let element = XmlWrapper::xml_element(&self.inner)
                            .element()
                            .document()
                            .create_element(name);
                        let created = XmlElement::new(element);
                        XmlChild::set_raw(&view, created.clone());
                        Ok(PySbmlList::new::<PyIndex>(XmlList::from(created)))
                    }
                }
            }

            /// The `cbo_term` attribute, or `None` when it is missing; a value that does not parse raises `ValueError`.
            #[getter]
            fn cbo_term(&self) -> PyResult<Option<String>> {
                let value = XmlProperty::get_checked(&<$rust as biodivine_lib_sbml::core::SBase>::cbo_term(&self.inner)).map_err(value_err)?;
                Ok(value)
            }

            /// Sets the `cbo_term` attribute; `None` removes it.
            #[setter]
            fn set_cbo_term(&self, value: Option<&str>) -> PyResult<()> {
                let view = <$rust as biodivine_lib_sbml::core::SBase>::cbo_term(&self.inner);
                match value {
                    Some(value) => {
                        let value = value.to_string();
                        match XmlPropertyType::set(&value) {
                            Some(text) => XmlProperty::set_raw(&view, text).map_err(value_err)?,
                            None => XmlProperty::clear(&view).map_err(value_err)?,
                        }
                    }
                    None => XmlProperty::clear(&view).map_err(value_err)?,
                }
                Ok(())
            }

            /// The `<sbml>` container of the document this object belongs to.
            #[getter]
            fn sbml_root(&self) -> PySbml {
                PySbml::from(Sbml::try_for_child_element(XmlWrapper::xml_element(&self.inner))
                    .expect("an object of a document has a container"))
            }
            // === sbml-sbase-members:end ===
            $($own)*
            fn __repr__(&self) -> String {
                let id = XmlWrapper::xml_element(&self.inner).get_attribute("id");
                match id {
                    Some(id) => format!(concat!($py_name, "({id})"), id = id),
                    None => concat!($py_name, "()").to_string(),
                }
            }
        }
    };
    // An object that is not an SBML `SBase`: no accessor group, just the identity surface.
    ($name:ident, $rust:path, $py_name:literal, $doc:literal, sbase: none,
     $($own:tt)*) => {
        #[doc = $doc]
        #[pyclass(name = $py_name, module = "biodivine_sys.sbml", from_py_object)]
        #[derive(Debug, Clone)]
        pub struct $name {
            pub(crate) inner: $rust,
        }

        impl PySbmlClass for $name {
            type Rust = $rust;
            fn from_rust(item: Self::Rust) -> Self {
                Self { inner: item }
            }
            fn into_rust(self) -> Self::Rust {
                self.inner
            }
            fn extract_py(value: &Bound<'_, PyAny>) -> PyResult<Self> {
                value.extract::<Self>().map_err(|_| {
                    pyo3::exceptions::PyTypeError::new_err(concat!(
                        "expected an object of class '", $py_name, "'"
                    ))
                })
            }
        }

        impl From<$rust> for $name {
            fn from(inner: $rust) -> Self {
                Self { inner }
            }
        }

        #[pymethods]
        impl $name {
            // === sbml-identity-members:begin ===
            /// The local name of the element this type recognizes.
            #[classattr]
            const ELEMENT_NAME: &'static str = <$rust as SbmlObject>::ELEMENT_NAME;

            /// The namespace of the element this type recognizes, as a `(prefix, url)` pair.
            #[classattr]
            const ELEMENT_NAMESPACE: (&'static str, &'static str) =
                <$rust as SbmlObject>::ELEMENT_NAMESPACE;

            /// The `xsi:type` value that tells this type apart from a sibling, or `None`.
            #[classattr]
            const XSI_TYPE: Option<&'static str> = <$rust as SbmlObject>::XSI_TYPE;

            /// Every local name this type recognizes.
            #[staticmethod]
            fn element_names() -> Vec<&'static str> {
                <$rust as SbmlObject>::element_names().to_vec()
            }

            /// Whether `element` is an element of this type (name, namespace and `xsi:type`).
            #[staticmethod]
            fn matches_element(element: &PyElement) -> bool {
                <$rust as SbmlObject>::matches_element(&XmlElement::new(
                    element.rust_element().clone(),
                ))
            }

            /// Whether this object is a valid element of its declared type.
            fn is_element(&self) -> bool {
                SbmlObject::is_element(&self.inner)
            }

            /// This type's view of `element`, or `None` when the element is not of this type.
            ///
            /// This is the checked conversion: it is what turns a raw XML element (or the element of
            /// another object) into a typed object, and it answers `None` instead of guessing.
            #[staticmethod]
            fn try_from_element(element: &PyElement) -> Option<$name> {
                <$rust as SbmlObject>::try_from_element(XmlElement::new(
                    element.rust_element().clone(),
                ))
                .map($name::from)
            }

            /// The XML element of this object: the escape hatch to the raw document.
            #[getter]
            fn element(&self) -> PyElement {
                PyElement::from(XmlWrapper::xml_element(&self.inner).element().clone())
            }
            // === sbml-identity-members:end ===
            $($own)*
            fn __repr__(&self) -> String {
                let id = XmlWrapper::xml_element(&self.inner).get_attribute("id");
                match id {
                    Some(id) => format!(concat!($py_name, "({id})"), id = id),
                    None => concat!($py_name, "()").to_string(),
                }
            }
        }
    };
}
