//! Defines [`Document`], [`XmlElement`], [`XmlWrapper`], [`XmlProperty`], [`XmlChild`] and other
//! utility types or traits that can be used to safely manipulate the underlying XML document.
//!
//! ## Overview
//!
//! The object model is a set of thin wrappers around the elements of an XML document, and this module is
//! what makes such a wrapper convenient: an element handle with explicit accessors, one accessor surface
//! for an attribute and for a child, a typed list for a container, and a checked conversion between a
//! supertype and the subtype an element turns out to be. The *classes* of the specification are not
//! described here (they are in [`crate::core`] and in the package modules), but the SBML package
//! machinery is: the package-aware accessors of this module are the ones the object model builds its
//! accessors from, and the document model itself (parsing, serialization, node editing, namespace
//! handling) lives in [biodivine_lib_xml_dom] and is not duplicated here.
//!
//! ## Example
//!
//! ```rust
//! use biodivine_lib_sbml::xml::{OptionalXmlChild, RequiredXmlProperty, XmlWrapper};
//! use biodivine_lib_sbml::Sbml;
//!
//! let document = Sbml::read_str(r#"
//! <sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
//!   <model id="example">
//!     <listOfCompartments><compartment id="cell" constant="true"/></listOfCompartments>
//!   </model>
//! </sbml>"#).unwrap();
//! # assert!(document.validate().unwrap().is_empty());
//!
//! let model = document.model().get().unwrap();
//! let element = model.xml_element();
//! assert_eq!(element.get_attribute("id").as_deref(), Some("example"));
//! assert_eq!(element.child_elements()[0].tag_name(), "listOfCompartments");
//!
//! // A typed edit changes the underlying XML.
//! let cell = model.compartments().get().unwrap().get(0);
//! cell.constant().set(&false);
//! assert_eq!(cell.xml_element().get_attribute("constant").as_deref(), Some("false"));
//! ```
//!
//! ## Gaps
//!
//!  * **An `XmlElement` is not a `Deref` of the DOM element.** The wrapping is explicit on purpose: an
//!    accessor of this crate always names the attribute or the child it reads, so a typo is a compile
//!    error and not a `None` at run time.
//!  * **Nothing here validates.** A wrapper reads what the document says, including a value that breaks
//!    a rule; the rules are the validation layer's, and their report is what says a document is wrong.
//!
//! ## Where to read next
//!
//! Read [`XmlWrapper`] first: it is the trait every SBML object implements, and
//! [`XmlWrapper::xml_element`] is the canonical surface of element
//! data. Then [`XmlProperty`] and [`XmlChild`] for the two
//! accessor families, and [`XmlSubtype`] for the checked conversions between
//! related object types. [`object_types()`] is the public registry of every wrapper type —
//! their declared identities and subtype relations as data — and [`most_specific_type()`]
//! dispatches an element to the most specific type that accepts it. [`crate::core::SBase`]
//! is the first typed object to read, and [`crate::extension`] is what an SBML package
//! written outside this crate builds with these types.
//!
//! ## Outside this crate
//!
//! The book's tour of the object model is `biodivine-book/src/sbml/the-object-model.md`, and
//! `biodivine-book/src/sbml/what-is-sbml.md` is the first reading of a document.
//!
/// Implementation of the [XmlElement] struct.
mod xml_element;

/// Declaration of the [XmlWrapper] and [XmlDefault] traits.
mod xml_wrapper;

/// Implementation of the [SbmlObject] trait: the declared XML identity of an SBML object type.
mod xml_object;

/// The public metadata of the object model: every wrapper type, as data, and dispatch to the
/// most specific type of an element.
mod object_types;

/// Declaration of the [XmlPropertyType] trait.
mod xml_property_type;

/// Declaration of the [XmlProperty] trait.
mod xml_property;

/// Declaration of the [XmlChild] and [XmlChildDefault] traits.
mod xml_child;

/// Implementation of the [XmlList] struct.
mod xml_list;

/// Implementation of the [Property] and [DynamicProperty] structs,
/// including required/optional variants.
mod impl_xml_property;

/// Implementation of the [Child] and [DynamicChild] structs,
/// including required/optional variants.
mod impl_xml_child;

/// Implementation of the SBML-package-aware child abstraction.
mod impl_sbml_child;

/// Declaration of the SBML packages used by a document: which prefix a package is declared with,
/// and how a declaration is introduced when the object model writes into a package the document
/// does not declare yet.
mod impl_sbml_package;

/// Some primitive [XmlPropertyType] implementations, as declared in SBML
/// specification Section 3.1.
mod impl_xml_property_type;

/// Defines [XmlSubtype] and [XmlSupertype] which are helpful for declaring inheritance
/// hierarchies of [XmlWrapper] types.
mod xml_inheritance;

/// Defines SBML properties which adhere to SBML package prefix resolution rules, which are
/// somewhat more specific than normal XML namespaces.
mod impl_sbml_property;

pub(crate) use crate::xml::impl_sbml_child::find_sbml_child;
pub use crate::xml::impl_sbml_child::{OptionalSbmlChild, RequiredSbmlChild, SbmlChild};
pub use crate::xml::impl_sbml_property::{
    OptionalSbmlProperty, RequiredSbmlProperty, SbmlProperty,
};
pub use crate::xml::impl_xml_child::{
    Child, DynamicChild, OptionalChild, OptionalDynamicChild, RequiredChild, RequiredDynamicChild,
};
pub use crate::xml::impl_xml_property::{
    DynamicProperty, OptionalDynamicProperty, OptionalProperty, Property, RequiredDynamicProperty,
    RequiredProperty,
};
pub use crate::xml::object_types::{
    matching_types, most_specific_type, object_type, object_type_by_path, object_types,
    ObjectTypeInfo,
};
pub use crate::xml::xml_child::{OptionalXmlChild, RequiredXmlChild, XmlChild, XmlChildDefault};
pub use crate::xml::xml_element::XmlElement;
pub use crate::xml::xml_inheritance::{XmlNamedSubtype, XmlSubtype, XmlSupertype};
pub use crate::xml::xml_list::{XmlList, XmlListError};
pub use crate::xml::xml_object::{set_xsi_type, SbmlObject};
pub use crate::xml::xml_property::{OptionalXmlProperty, RequiredXmlProperty, XmlProperty};
pub use crate::xml::xml_property_type::XmlPropertyType;
pub use crate::xml::xml_wrapper::{XmlDefault, XmlWrapper};

/// A namespace as this crate names it: the conventional prefix a new declaration is written with,
/// and the URL that identifies the namespace itself.
///
/// Names are compared by URL, so the prefix only decides how the crate *writes* a name; a document
/// that binds the URL under another prefix is read the same way. The type is a pair rather than a
/// struct so that a namespace constant is a `const` value (see
/// [`SbmlObject::ELEMENT_NAMESPACE`]).
pub use crate::constants::namespaces::Namespace;

/// The XML document type used by the SBML object model.
///
/// This is a re-export of [biodivine_lib_xml_dom::Document]; a document is a cheap, cloneable,
/// thread-safe handle, so it can be passed around freely (for example to the constructors of
/// new SBML objects).
pub use biodivine_lib_xml_dom::Document;
