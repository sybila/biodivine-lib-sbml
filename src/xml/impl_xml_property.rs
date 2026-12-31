use crate::xml::xml_property::RequiredXmlProperty;
use crate::xml::{XmlElement, XmlProperty, XmlPropertyType};
use std::marker::PhantomData;

use super::xml_property::OptionalXmlProperty;

/// [DynamicProperty] is an implementation of [XmlProperty] that uses an attribute name given
/// at runtime. It is less efficient (and idiomatic) than using a special type for
/// individual properties, but it is useful if the attribute name is dynamic or otherwise
/// not known at compile time.
///
/// **This property is always in no namespace** (an unprefixed attribute): an extension that
/// reads arbitrary attributes uses it, and an attribute of an SBML package needs the
/// package-aware [crate::xml::SbmlProperty] instead.
pub struct DynamicProperty<'a, T: XmlPropertyType> {
    element: &'a XmlElement,
    name: String,
    _marker: PhantomData<T>,
}

/// [Property] is an implementation of [XmlProperty] that uses an attribute name known
/// at compile time. As such, it is faster than [DynamicProperty], but less flexible.
///
/// **This property is always in no namespace** (an unprefixed attribute): the SBML core
/// attributes are unprefixed, and an attribute of an SBML package needs the package-aware
/// [crate::xml::SbmlProperty] instead.
pub struct Property<'a, T: XmlPropertyType> {
    element: &'a XmlElement,
    name: &'static str,
    _marker: PhantomData<T>,
}

/// An extension of [DynamicProperty] that implements [OptionalXmlProperty].
pub struct OptionalDynamicProperty<'a, T: XmlPropertyType>(DynamicProperty<'a, T>);
/// An extension of [DynamicProperty] that implements [RequiredXmlProperty].
pub struct RequiredDynamicProperty<'a, T: XmlPropertyType>(DynamicProperty<'a, T>);

/// An extension of [Property] that implements [OptionalXmlProperty].
pub struct OptionalProperty<'a, T: XmlPropertyType>(Property<'a, T>);
/// An extension of [Property] that implements [RequiredXmlProperty].
pub struct RequiredProperty<'a, T: XmlPropertyType>(Property<'a, T>);

impl<'a, T: XmlPropertyType> DynamicProperty<'a, T> {
    /// Create a new instance of a [DynamicProperty] for the given `element` and `name`.
    pub fn new(element: &'a XmlElement, name: &str) -> DynamicProperty<'a, T> {
        DynamicProperty {
            element,
            name: name.to_string(),
            _marker: PhantomData,
        }
    }
}

/// The accessors of a property of an element: see [`Property`].
impl<'a, T: XmlPropertyType> Property<'a, T> {
    /// Creates an accessor for the attribute `name` of `element`.
    pub fn new(element: &'a XmlElement, name: &'static str) -> Property<'a, T> {
        Property {
            element,
            name,
            _marker: PhantomData,
        }
    }
}

impl<'a, T: XmlPropertyType> OptionalProperty<'a, T> {
    /// Creates an accessor for an attribute that may be absent.
    pub fn new(element: &'a XmlElement, name: &'static str) -> OptionalProperty<'a, T> {
        OptionalProperty(Property::new(element, name))
    }
}

impl<'a, T: XmlPropertyType> RequiredProperty<'a, T> {
    /// Creates an accessor for an attribute the specification requires.
    pub fn new(element: &'a XmlElement, name: &'static str) -> RequiredProperty<'a, T> {
        RequiredProperty(Property::new(element, name))
    }
}

impl<'a, T: XmlPropertyType> OptionalDynamicProperty<'a, T> {
    /// Creates an accessor for an attribute a package defines (an unprefixed name).
    pub fn new(element: &'a XmlElement, name: &str) -> OptionalDynamicProperty<'a, T> {
        OptionalDynamicProperty(DynamicProperty::new(element, name))
    }
}

impl<'a, T: XmlPropertyType> RequiredDynamicProperty<'a, T> {
    /// Creates an accessor for an attribute a package defines and requires.
    pub fn new(element: &'a XmlElement, name: &str) -> RequiredDynamicProperty<'a, T> {
        RequiredDynamicProperty(DynamicProperty::new(element, name))
    }
}

impl<T: XmlPropertyType> XmlProperty<T> for DynamicProperty<'_, T> {
    fn element(&self) -> &XmlElement {
        self.element
    }

    fn simple_name(&self) -> &str {
        self.name.as_str()
    }
}

impl<T: XmlPropertyType> XmlProperty<T> for Property<'_, T> {
    fn element(&self) -> &XmlElement {
        self.element
    }

    fn simple_name(&self) -> &str {
        self.name
    }
}

impl<T: XmlPropertyType> XmlProperty<T> for OptionalDynamicProperty<'_, T> {
    fn element(&self) -> &XmlElement {
        self.0.element
    }

    fn simple_name(&self) -> &str {
        self.0.name.as_str()
    }
}

impl<T: XmlPropertyType> XmlProperty<T> for RequiredDynamicProperty<'_, T> {
    fn element(&self) -> &XmlElement {
        self.0.element
    }

    fn simple_name(&self) -> &str {
        self.0.name.as_str()
    }
}

impl<T: XmlPropertyType> XmlProperty<T> for OptionalProperty<'_, T> {
    fn element(&self) -> &XmlElement {
        self.0.element
    }

    fn simple_name(&self) -> &str {
        self.0.name
    }
}

impl<T: XmlPropertyType> XmlProperty<T> for RequiredProperty<'_, T> {
    fn element(&self) -> &XmlElement {
        self.0.element
    }

    fn simple_name(&self) -> &str {
        self.0.name
    }
}

impl<T: XmlPropertyType> RequiredXmlProperty<T> for RequiredDynamicProperty<'_, T> {}
impl<T: XmlPropertyType> RequiredXmlProperty<T> for RequiredProperty<'_, T> {}
impl<T: XmlPropertyType> OptionalXmlProperty<T> for OptionalDynamicProperty<'_, T> {}
impl<T: XmlPropertyType> OptionalXmlProperty<T> for OptionalProperty<'_, T> {}

/// Writes the attribute name and the tag of the element it belongs to.
///
/// The value is deliberately not read: reading a property can fail (a malformed value), and a
/// `Debug` implementation has to be infallible. The type holds no namespace of its own - an
/// accessor in no namespace is the point of it - so the `..` that ends the output stands for the
/// value that was not read.
///
/// The implementation is hand-written rather than derived: a derived one would require
/// `T: Debug`, and `T` is the *value* type of the attribute, which has nothing to do with whether
/// the accessor can be printed.
impl<T: XmlPropertyType> std::fmt::Debug for DynamicProperty<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DynamicProperty")
            .field("element", &self.element.tag_name())
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

/// Writes the attribute name and the tag of the element it belongs to.
///
/// See [`DynamicProperty`]'s implementation for why these are hand-written.
impl<T: XmlPropertyType> std::fmt::Debug for Property<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Property")
            .field("element", &self.element.tag_name())
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

/// Writes the name of the wrapper and the property view it holds.
///
/// See [`DynamicProperty`]'s implementation for why these are hand-written.
impl<T: XmlPropertyType> std::fmt::Debug for OptionalDynamicProperty<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("OptionalDynamicProperty")
            .field(&self.0)
            .finish()
    }
}

/// Writes the name of the wrapper and the property view it holds.
///
/// See [`DynamicProperty`]'s implementation for why these are hand-written.
impl<T: XmlPropertyType> std::fmt::Debug for RequiredDynamicProperty<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("RequiredDynamicProperty")
            .field(&self.0)
            .finish()
    }
}

/// Writes the name of the wrapper and the property view it holds.
///
/// See [`DynamicProperty`]'s implementation for why these are hand-written.
impl<T: XmlPropertyType> std::fmt::Debug for OptionalProperty<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("OptionalProperty").field(&self.0).finish()
    }
}

/// Writes the name of the wrapper and the property view it holds.
///
/// See [`DynamicProperty`]'s implementation for why these are hand-written.
impl<T: XmlPropertyType> std::fmt::Debug for RequiredProperty<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("RequiredProperty").field(&self.0).finish()
    }
}

#[cfg(test)]
mod tests {
    use crate::core::SId;
    use crate::xml::{
        OptionalXmlChild, RequiredDynamicProperty, RequiredProperty, RequiredXmlProperty,
        XmlProperty, XmlWrapper,
    };
    use crate::Sbml;

    /// A required property of a name decided at run time writes, reads and clears its attribute:
    /// the dynamic form of [`RequiredProperty`](crate::xml::RequiredProperty), which a caller
    /// outside the object model needs when the attribute is not one the object model types.
    #[test]
    fn a_required_dynamic_property_writes_clears_and_reads_its_attribute() {
        let doc = Sbml::read_path("test-inputs/model.sbml").unwrap();
        let model = doc.model().get().unwrap();

        let property: RequiredDynamicProperty<'_, String> =
            RequiredDynamicProperty::new(model.xml_element(), "required_property");
        assert!(
            !property.is_set(),
            "the attribute is not in the document yet"
        );
        assert_eq!(property.simple_name(), "required_property");
        assert_eq!(
            property.element().xml_element().element(),
            model.xml_element().element(),
            "the attribute lives on the model element"
        );

        property.set(&"REQ_12345".to_string());
        assert_eq!(property.get(), "REQ_12345");
        assert_eq!(property.get_raw(), Some("REQ_12345".to_string()));

        // Clearing removes the attribute, and writing the raw text puts it back.
        property.clear().unwrap();
        assert!(!property.is_set());
        property.set_raw("new_req_value".to_string()).unwrap();
        assert_eq!(property.get(), "new_req_value");

        // The documented `Debug` shape: the view says where the attribute lives and prints no
        // value, and the `..` marks the value it deliberately does not read.
        assert_eq!(
            format!("{property:?}"),
            "RequiredDynamicProperty(DynamicProperty { element: \"model\", name: \"required_property\", .. })"
        );
    }

    /// The generic required read distinguishes a present-but-malformed identifier from an
    /// absent one, the same way the SBML property does: `SId` reads `1bad` as absent, but
    /// the raw attribute is there.
    #[test]
    #[should_panic(expected = "Malformed value '1bad' for attribute `id`")]
    fn a_required_property_with_a_malformed_identifier_panics_as_malformed() {
        let doc = Sbml::read_str(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
                 <model id="1bad"/>
               </sbml>"#,
        )
        .unwrap();
        let model = doc.model().get().unwrap();
        let property: RequiredProperty<'_, SId> = RequiredProperty::new(model.xml_element(), "id");
        let _ = property.get();
    }

    /// The generic required read of an absent attribute panics as missing.
    #[test]
    #[should_panic(expected = "Missing value for attribute `id`.")]
    fn a_required_property_without_a_value_panics_as_missing() {
        let doc = Sbml::read_str(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
                 <model/>
               </sbml>"#,
        )
        .unwrap();
        let model = doc.model().get().unwrap();
        let property: RequiredProperty<'_, SId> = RequiredProperty::new(model.xml_element(), "id");
        let _ = property.get();
    }

    /// The generic required read of an unparsable value panics with the conversion error.
    #[test]
    #[should_panic(expected = "Invalid value for attribute `flag`")]
    fn a_required_property_with_an_unparsable_value_panics_with_the_error() {
        let doc = Sbml::read_str(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
                 <model id="m" flag="yes"/>
               </sbml>"#,
        )
        .unwrap();
        let model = doc.model().get().unwrap();
        let property: RequiredProperty<'_, bool> =
            RequiredProperty::new(model.xml_element(), "flag");
        let _ = property.get();
    }
}
