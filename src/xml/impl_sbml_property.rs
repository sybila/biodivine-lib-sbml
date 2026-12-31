use crate::constants::namespaces::{qualified_name, Namespace, URL_SBML_CORE};
use crate::xml::{XmlElement, XmlProperty, XmlPropertyType};
use crate::Sbml;
use biodivine_lib_xml_dom::QualifiedName;
use std::marker::PhantomData;

/// A variant of [crate::xml::Property] which adheres to SBML package prefix resolution rules.
///
/// The rules are the following:
///  - An SBML property must be declared with a namespace URL (either the core namespace, or
///    an SBML package namespace).
///  - If the property is in the core namespace, it *must* be defined without any prefix, even
///    if the core namespace itself is defined with a prefix. In XML terms, an SBML core
///    attribute lives in *no* namespace, because attributes never take the default namespace.
///  - If the property is in a package namespace, the behavior depends on whether the element
///    is in the same package or not (in the core specification, this only applies to the core
///    package, but it makes sense for all instances where one package extends another):
///     * For elements from different packages (or core), the property *must* be used
///       with the namespace prefix.
///     * For same package elements, the property *can* be used with the namespace prefix, or
///       without a prefix (either is fine). If both (or none) are declared, the one *with*
///       the namespace prefix is preferred. This last preference is a convention of this crate;
///       the SBML specification does not mandate it.
///
/// Reading is namespace-aware, so the prefix that a document binds to the package URL does not
/// matter; writing always uses the conventional prefix of the package, which the declaration
/// machinery of this module introduces on the `<sbml>` element.
pub struct SbmlProperty<'a, T: XmlPropertyType> {
    element: &'a XmlElement,
    name: &'static str,
    property_namespace: Namespace,
    element_namespace: Namespace,
    _marker: PhantomData<T>,
}

/// A variant of [SbmlProperty] where the value of the property can be `None` (i.e. unset).
pub struct OptionalSbmlProperty<'a, T: XmlPropertyType>(SbmlProperty<'a, T>);
/// A variant of [SbmlProperty] where it is invalid for the value of the property to be missing.
pub struct RequiredSbmlProperty<'a, T: XmlPropertyType>(SbmlProperty<'a, T>);

impl<'a, T: XmlPropertyType> SbmlProperty<'a, T> {
    /// Creates a package-aware accessor for the attribute `name` of `element`.
    ///
    /// The `property_namespace` is the namespace the specification declares the attribute in, and
    /// the `element_namespace` is the namespace of the element that carries it; whether the two
    /// are the same package decides the unprefixed fallback of the name resolution (see the
    /// struct documentation).
    pub fn new(
        element: &'a XmlElement,
        name: &'static str,
        property_namespace: Namespace,
        element_namespace: Namespace,
    ) -> SbmlProperty<'a, T> {
        SbmlProperty {
            element,
            name,
            property_namespace,
            element_namespace,
            _marker: PhantomData,
        }
    }

    /// Check if this property belongs to the SBML core namespace.
    pub fn is_sbml_core(&self) -> bool {
        self.property_namespace.1 == URL_SBML_CORE
    }

    /// Check if the (self-reported) element of this property is in the same SBML package as the
    /// property itself.
    pub fn is_the_same_package_as_element(&self) -> bool {
        self.property_namespace == self.element_namespace
    }
}

impl<'a, T: XmlPropertyType> OptionalSbmlProperty<'a, T> {
    /// Creates a package-aware accessor for an attribute that may be absent.
    pub fn new(
        element: &'a XmlElement,
        name: &'static str,
        property_namespace: Namespace,
        element_namespace: Namespace,
    ) -> OptionalSbmlProperty<'a, T> {
        OptionalSbmlProperty(SbmlProperty::new(
            element,
            name,
            property_namespace,
            element_namespace,
        ))
    }
}

impl<'a, T: XmlPropertyType> RequiredSbmlProperty<'a, T> {
    /// Creates a package-aware accessor for an attribute the specification requires.
    pub fn new(
        element: &'a XmlElement,
        name: &'static str,
        property_namespace: Namespace,
        element_namespace: Namespace,
    ) -> RequiredSbmlProperty<'a, T> {
        RequiredSbmlProperty(SbmlProperty::new(
            element,
            name,
            property_namespace,
            element_namespace,
        ))
    }
}

impl<T: XmlPropertyType> crate::xml::XmlProperty<T> for SbmlProperty<'_, T> {
    fn element(&self) -> &XmlElement {
        self.element
    }

    fn namespace(&self) -> crate::xml::Namespace {
        self.property_namespace
    }

    fn qualified_name(&self, write_doc: bool) -> Result<QualifiedName, String> {
        if self.is_sbml_core() {
            // A core attribute is unprefixed and lives in no namespace, so it needs no
            // namespace resolution at all.
            return crate::xml::xml_property::resolve_attribute_name(self.element, self.name);
        }

        // A property whose name is already written as `prefix:local` (for example `xsi:type`)
        // is resolved directly against the namespace declarations that are in scope.
        if self
            .name
            .split_once(':')
            .is_some_and(|(prefix, _)| !prefix.is_empty())
        {
            return crate::xml::xml_property::resolve_attribute_name(self.element, self.name);
        }

        let Some(sbml_root) = Sbml::try_for_child_element(self.element) else {
            return Err(format!(
                "SBML property `{}` used outside of an SBML document.",
                self.name
            ));
        };

        if write_doc {
            // A written name has to be usable: its prefix must be in scope for the whole document,
            // which is what declaring the package on the `<sbml>` element achieves. Reading needs
            // no declaration, because the lookup below compares namespaces, not prefixes.
            sbml_root.activate_package(self.property_namespace)?;
        }

        // A read follows the *document's* version of the package: the accessors are written against
        // the URL this crate writes with, and a Version 1 or Version 3 FBC document keeps the same
        // attribute in a different URL, so a lookup in the written URL would find nothing and
        // report a present attribute as missing. A write keeps the crate's own URL (the property
        // namespace), because a written document is this crate's output - or the document's alias
        // of that same URL, when the document binds one (`written_namespace_for`).
        let resolved = if write_doc {
            crate::constants::namespaces::written_namespace_for(
                self.element.element(),
                self.property_namespace,
            )
        } else {
            crate::constants::namespaces::document_package_namespace_for(
                self.element.element(),
                self.property_namespace,
            )
        };
        let prefixed = qualified_name(resolved, self.name)?;

        if !self.is_the_same_package_as_element() {
            // In an element from a different package (or core), a package property must
            // always be declared using a prefix.
            Ok(prefixed)
        } else {
            // In the same package element, a package property can be defined using a prefix,
            // but it can also be defined without a prefix. The preferred option is to use the
            // prefix, but only if the attribute without a prefix does not already exist.
            //
            // The exception is a *new* `id` or `name` in a Level 3 Version 2 document, where the
            // package's identity attributes are the core ones on `SBase`, and libSBML writes them
            // unprefixed (`crate::constants::package_identity`). An attribute the element already
            // carries keeps the spelling it has, so an edit never changes the form of a document.
            let unprefixed =
                QualifiedName::without_namespace(self.name).map_err(|it| it.to_string())?;
            let exists = self.element.element().attribute(&unprefixed).is_some();
            let new_core_spelling = write_doc
                && self.element.element().attribute(&prefixed).is_none()
                && crate::constants::package_identity::core_spelling_package(
                    self.element,
                    self.name,
                ) == Some(self.property_namespace.0);
            if exists || new_core_spelling {
                Ok(unprefixed)
            } else {
                Ok(prefixed)
            }
        }
    }

    fn simple_name(&self) -> &str {
        self.name
    }
}

impl<T: XmlPropertyType> crate::xml::XmlProperty<T> for OptionalSbmlProperty<'_, T> {
    fn element(&self) -> &XmlElement {
        self.0.element
    }

    fn namespace(&self) -> crate::xml::Namespace {
        self.0.namespace()
    }

    fn qualified_name(&self, write_doc: bool) -> Result<QualifiedName, String> {
        self.0.qualified_name(write_doc)
    }

    fn simple_name(&self) -> &str {
        self.0.simple_name()
    }
}

impl<T: XmlPropertyType> crate::xml::XmlProperty<T> for RequiredSbmlProperty<'_, T> {
    fn element(&self) -> &XmlElement {
        self.0.element
    }

    fn namespace(&self) -> crate::xml::Namespace {
        self.0.namespace()
    }

    fn qualified_name(&self, write_doc: bool) -> Result<QualifiedName, String> {
        self.0.qualified_name(write_doc)
    }

    fn simple_name(&self) -> &str {
        self.0.simple_name()
    }
}

impl<T: XmlPropertyType> crate::xml::OptionalXmlProperty<T> for OptionalSbmlProperty<'_, T> {}
impl<T: XmlPropertyType> crate::xml::RequiredXmlProperty<T> for RequiredSbmlProperty<'_, T> {
    /// Reads the value, falling back to the *default* the document's version gives the attribute.
    ///
    /// The crate's typed views are shared between the levels, and the levels disagree about which
    /// attributes are required: `species@constant` is required by Level 3 and optional with the
    /// default `false` in Level 2. A read of a required property therefore cannot be a plain
    /// "the attribute is missing" panic - that would make a *valid* Level 2 document unusable for
    /// every caller that follows the documented read. When the document's level and version give
    /// the attribute a default (`constants::deltas::ATTRIBUTE_DEFAULTS`, one entry per schema
    /// declaration), the read answers with it; when they do not, the documented panic stands,
    /// because then the attribute really is missing for the version the document declares.
    fn get(&self) -> T {
        match self.get_checked() {
            Ok(Some(value)) => return value,
            Err(error) => {
                let name = self.simple_name();
                panic!("Invalid value for attribute `{name}`: {error}")
            }
            Ok(None) => {}
        }
        // A present-but-unreadable value (an identifier type reads a malformed value as
        // absent) is malformed, not missing, and a version default applies only to an
        // attribute that is truly absent.
        if self.get_raw().is_some() {
            self.panic_missing_or_malformed();
        }
        let element = self.element().tag_name();
        let name = self.simple_name();
        let version = crate::constants::version::document_level_version_or_base(self.element());
        if let Some(default) = crate::constants::deltas::attribute_default(&element, name, version)
        {
            if let Ok(Some(value)) = T::try_get(Some(default)) {
                return value;
            }
        }
        self.panic_missing_or_malformed()
    }
}

/// Writes the attribute name and the tag of the element it belongs to.
///
/// The value is deliberately not read: reading a property can fail (a malformed value, a prefix that
/// is not in scope, a package the document does not declare), and a `Debug` implementation has to be
/// infallible. The namespace pair is not printed either - it is fixed by the accessor's declaration,
/// while the name and the element identify the attribute - so the output ends with `..`.
///
/// The implementation is hand-written rather than derived: a derived one would require
/// `T: Debug`, and `T` is the *value* type of the attribute, which has nothing to do with whether
/// the accessor can be printed.
impl<T: XmlPropertyType> std::fmt::Debug for SbmlProperty<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SbmlProperty")
            .field("element", &self.element.tag_name())
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

/// Writes the name of the wrapper and the property view it holds.
///
/// See [`SbmlProperty`]'s implementation for why these are hand-written.
impl<T: XmlPropertyType> std::fmt::Debug for OptionalSbmlProperty<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("OptionalSbmlProperty")
            .field(&self.0)
            .finish()
    }
}

/// Writes the name of the wrapper and the property view it holds.
///
/// See [`SbmlProperty`]'s implementation for why these are hand-written.
impl<T: XmlPropertyType> std::fmt::Debug for RequiredSbmlProperty<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("RequiredSbmlProperty")
            .field(&self.0)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use crate::constants::namespaces::{NS_EMPTY, NS_FBC, NS_SBML_CORE};
    use crate::core::{sbase::sid, SBase};
    use crate::xml::{
        OptionalXmlChild, OptionalXmlProperty, Property, RequiredXmlProperty, XmlProperty,
        XmlWrapper,
    };
    use crate::Sbml;

    /// A Level 3 Version 1 document whose FBC content is bound to `fbc_url` under `prefix`, with
    /// one objective whose `type` is written unprefixed when `unprefixed_type` is set.
    fn fbc_document(fbc_url: &str, prefix: &str, unprefixed_type: bool) -> String {
        let type_attribute = if unprefixed_type {
            r#"type="maximize""#.to_string()
        } else {
            format!(r#"{prefix}:type="maximize""#)
        };
        format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" xmlns:{prefix}="{fbc_url}"
                    {prefix}:required="false" level="3" version="1">
                 <model id="m" {prefix}:strict="false">
                   <{prefix}:listOfObjectives {prefix}:activeObjective="obj">
                     <{prefix}:objective {prefix}:id="obj" {type_attribute}/>
                   </{prefix}:listOfObjectives>
                 </model>
               </sbml>"#
        )
    }

    const FBC_V1: &str = "http://www.sbml.org/sbml/level3/version1/fbc/version1";
    const FBC_V2: &str = "http://www.sbml.org/sbml/level3/version1/fbc/version2";

    /// The opening `<sbml ...>` tag of a serialised document: where a namespace declaration lands.
    fn root_tag(document: &Sbml) -> String {
        let xml = document.to_xml_string().expect("serialises");
        let start = xml.find("<sbml").expect("an sbml element");
        let end = start + xml[start..].find('>').expect("the tag closes");
        xml[start..=end].to_string()
    }

    /// A clear removes the attribute a read sees, in the package version and under the prefix the
    /// document binds, and declares nothing: on an FBC Version 1 document the attribute is under
    /// the Version 1 URL, which the crate does not write with.
    #[test]
    fn a_clear_removes_the_attribute_of_the_bound_package_version() {
        for (url, prefix) in [(FBC_V1, "fbc"), (FBC_V1, "flux"), (FBC_V2, "fbc")] {
            let document =
                Sbml::read_str(&fbc_document(url, prefix, false)).expect("well-formed document");
            let model = document.model().get().expect("a model");
            let root = root_tag(&document);
            assert!(model.strict().is_set(), "{url} under {prefix}");

            model.strict().clear().expect("the clear succeeds");
            assert!(!model.strict().is_set(), "{url} under {prefix}");
            let xml = document.to_xml_string().expect("serialises");
            assert!(!xml.contains(":strict="), "{url} under {prefix}: {xml}");
            assert_eq!(
                root_tag(&document),
                root,
                "{url} under {prefix}: nothing declared"
            );
        }
    }

    /// The unprefixed spelling an FBC element may use for its own attribute is the one cleared.
    #[test]
    fn a_clear_removes_the_unprefixed_spelling_of_a_package_attribute() {
        let document =
            Sbml::read_str(&fbc_document(FBC_V1, "fbc", true)).expect("well-formed document");
        let model = document.model().get().expect("a model");
        let objective = model.objectives().get().expect("the list").get(0);
        assert!(objective.bound_type().is_set());
        objective.bound_type().clear().expect("the clear succeeds");
        assert!(!objective.bound_type().is_set());
        let xml = document.to_xml_string().expect("serialises");
        assert!(!xml.contains("type="), "{xml}");
    }

    /// A clear of a package attribute on a document that does not bind the package has nothing to
    /// remove: it succeeds and leaves the document byte-identical (no declaration is added).
    #[test]
    fn a_clear_of_an_unbound_package_changes_nothing() {
        let document = Sbml::read_str(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1">
                 <model id="m"/>
               </sbml>"#,
        )
        .expect("well-formed document");
        let model = document.model().get().expect("a model");
        let before = document.to_xml_string().expect("serialises");
        model.strict().clear().expect("the clear succeeds");
        assert_eq!(document.to_xml_string().expect("serialises"), before);
    }

    /// An optional property reads, clears and rewrites the attribute behind it: `is_set`, `get`,
    /// `get_raw`, `set_some` and `set_raw` on one attribute of a real model.
    #[test]
    fn an_optional_property_reads_clears_and_rewrites_its_attribute() {
        let doc = Sbml::read_path("test-inputs/model.sbml").unwrap();
        let model = doc.model().get().unwrap();
        let property = model.id();

        assert!(property.is_set(), "the id of the model is set");
        assert_eq!(property.simple_name(), "id", "the name of the attribute");
        assert_eq!(
            property.element().xml_element().element(),
            model.xml_element().element(),
            "the attribute lives on the model element"
        );
        assert_eq!(property.get().unwrap().as_str(), "model_id");

        // Clearing the attribute removes it, and both readers agree that it is gone.
        property.clear().unwrap();
        assert!(!property.is_set());
        assert_eq!(property.get(), None);
        assert_eq!(property.get_raw(), None);

        // Writing the typed value and writing the raw text both put the attribute back.
        property.set_some(&sid("optional_model_id"));
        assert_eq!(property.get().unwrap().as_str(), "optional_model_id");
        property.set_raw("raw_model_id".to_string()).unwrap();
        assert_eq!(property.get().unwrap().as_str(), "raw_model_id");

        // The documented `Debug` shape: the view says where the attribute lives and prints no
        // value, and the `..` marks the value it deliberately does not read.
        assert_eq!(
            format!("{property:?}"),
            "OptionalSbmlProperty(SbmlProperty { element: \"model\", name: \"id\", .. })"
        );
    }

    /// A required `id` written with a malformed value panics as malformed, not as missing:
    /// the attribute is present, and the raw value is what the reader needs to see.
    #[test]
    #[should_panic(expected = "Malformed value '1bad' for attribute `id`")]
    fn a_required_property_with_a_malformed_value_panics_as_malformed() {
        let document = Sbml::read_str(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"><model>
               <listOfCompartments><compartment id="1bad" constant="true"/></listOfCompartments>
               </model></sbml>"#,
        )
        .unwrap();
        let compartment = document
            .model()
            .get()
            .unwrap()
            .compartments()
            .get()
            .unwrap()
            .get(0);
        let _ = compartment.id().get();
    }

    /// A required `id` that is absent still panics as missing.
    #[test]
    #[should_panic(expected = "Missing value for attribute `id`.")]
    fn a_required_property_without_a_value_panics_as_missing() {
        let document = Sbml::read_str(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"><model>
               <listOfCompartments><compartment constant="true"/></listOfCompartments>
               </model></sbml>"#,
        )
        .unwrap();
        let compartment = document
            .model()
            .get()
            .unwrap()
            .compartments()
            .get()
            .unwrap()
            .get(0);
        let _ = compartment.id().get();
    }

    /// A required property whose value does not parse panics with the conversion error,
    /// not with a missing-or-malformed message: only the identifier types that read a
    /// malformed value as absent reach that distinction.
    #[test]
    #[should_panic(expected = "Invalid value for attribute `constant`")]
    fn a_required_property_with_an_unparsable_value_panics_with_the_error() {
        let document = Sbml::read_str(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"><model>
               <listOfCompartments><compartment id="c" constant="yes"/></listOfCompartments>
               </model></sbml>"#,
        )
        .unwrap();
        let compartment = document
            .model()
            .get()
            .unwrap()
            .compartments()
            .get()
            .unwrap()
            .get(0);
        let _ = compartment.constant().get();
    }

    /// A required property of an attribute that Level 2 makes optional answers with the default of
    /// the specification, so reading a valid document does not panic.
    #[test]
    fn a_required_property_reads_the_level_2_default() {
        let document = Sbml::read_str(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level2/version4" level="2" version="4"><model>
               <listOfCompartments><compartment id="c"/></listOfCompartments>
               <listOfSpecies><species id="s" compartment="c"/></listOfSpecies>
               </model></sbml>"#,
        )
        .unwrap();
        let model = document.model().get().unwrap();
        let species = model.species().get().unwrap().get(0);
        assert_eq!(species.constant().get_checked(), Ok(None));
        assert!(!species.constant().get());
        assert!(model.compartments().get().unwrap().get(0).constant().get());
    }

    /// A property view carries the namespace its accessor was declared with, so the
    /// package an attribute belongs to is data of the view: the core `id`, the FBC
    /// `strict` attribute of a model, and a plain unprefixed property.
    #[test]
    fn a_property_view_carries_the_namespace_of_its_accessor() {
        let document = Sbml::read_str(&fbc_document(
            "http://www.sbml.org/sbml/level3/version1/fbc/version1",
            "fbc",
            false,
        ))
        .expect("well-formed document");
        let model = document.model().get().expect("a model");
        assert_eq!(model.id().namespace(), NS_SBML_CORE);
        assert_eq!(model.id().simple_name(), "id");
        assert_eq!(model.strict().namespace(), NS_FBC);
        assert_eq!(model.strict().simple_name(), "strict");

        let plain: Property<'_, String> = Property::new(model.xml_element(), "unprefixed");
        assert_eq!(plain.namespace(), NS_EMPTY);
    }
}
