use crate::xml::XmlElement;
use biodivine_lib_xml_dom::Document;

/// [XmlWrapper] is implemented by every type that provides a typed view of an [XmlElement]
/// (including [XmlElement] itself).
///
/// The wrapper is intentionally shallow: the only required method is [XmlWrapper::xml_element],
/// plus the two `From` conversions between the wrapper type and [XmlElement]. The trait is the
/// bound that makes the object model generic over SBML object types: typed children and lists, the
/// subtype/supertype casts, and the package-declaration helpers all work with any [XmlWrapper],
/// while the element API itself lives in exactly one place, on [XmlElement].
///
/// ## Example
///
/// A function that works with *any* object of the model takes the trait as its bound, and reads
/// the XML of the object through the element:
///
/// ```rust
/// use biodivine_lib_sbml::core::{Compartment, SId};
/// use biodivine_lib_sbml::xml::{RequiredXmlProperty, XmlWrapper};
/// use biodivine_lib_sbml::Sbml;
///
/// fn tag_name_of<T: XmlWrapper>(object: &T) -> String {
///     object.xml_element().tag_name()
/// }
///
/// let document = Sbml::default();
/// let compartment = Compartment::new(document.xml_element().document(), &SId::try_from("cell").unwrap(), true);
/// assert_eq!(tag_name_of(&compartment), "compartment");
///
/// // Both wrappers refer to the same XML element.
/// let other = Compartment::from(compartment.xml_element().clone());
/// other.constant().set(&false);
/// assert!(!compartment.constant().get());
/// ```
///
/// ## Equality
///
/// Every wrapper of this crate implements [`PartialEq`] and [`Eq`] by its element, and an
/// [XmlElement] is equal to another when both are the same node of the same document - not when
/// their contents are equal. So two wrappers of one element are equal however they were obtained,
/// and two equal-looking elements are not:
///
/// ```rust
/// use biodivine_lib_sbml::core::{Compartment, SId};
/// use biodivine_lib_sbml::xml::XmlWrapper;
/// use biodivine_lib_sbml::Sbml;
///
/// let document = Sbml::default();
/// let compartment = Compartment::new(document.xml_element().document(), &SId::try_from("cell").unwrap(), true);
/// let same = Compartment::from(compartment.xml_element().clone());
/// let twin = Compartment::new(document.xml_element().document(), &SId::try_from("cell").unwrap(), true);
/// assert_eq!(compartment, same);
/// assert_ne!(compartment, twin);
/// ```
///
/// The comparison is between two values of one type. Two wrappers of different types (a
/// [`SBase`](crate::core::SBase) supertype and its subtype, or a wrapper and a plain
/// [XmlElement]) compare through their elements: `a.xml_element() == b.xml_element()`. A wrapper
/// type declared outside the crate gets the same comparison from `#[derive(PartialEq, Eq)]` on its
/// single [XmlElement] field.
///
/// The type safety offered by a wrapper is checked when the properties or children of the element
/// are read or written; creating a wrapper does not by itself verify that the element has the
/// expected structure. Converting an arbitrary [XmlElement] into a wrapper `T` is a plain
/// `T::from(element)`; whether the result is a *valid* `T` is decided by the validation layer, not
/// by the conversion.
pub trait XmlWrapper: From<XmlElement> + Into<XmlElement> {
    /// Obtain a reference to the underlying [XmlElement].
    fn xml_element(&self) -> &XmlElement;

    /// Whether `element`, found among the children of a list, is an item of an
    /// [`XmlList`](crate::xml::XmlList) of this type.
    ///
    /// A list reads, counts, indexes and removes only the children this method accepts, so a
    /// child that is not an item is never handed out as one. An SBML list is an SBML object of its
    /// own, so beside its items it may carry the children every object may carry - `notes`,
    /// `annotation`, and the ones packages add to every object (a `comp:listOfReplacedElements`, a
    /// `req:listOfChangedMaths`, ...) - and those are not items of any list.
    ///
    /// The default accepts every child except those, which is the answer for a type that knows
    /// nothing more about its elements ([XmlElement] itself, the item type of the list of a package
    /// this crate does not model). A type with a declared identity (`#[sbml_object(..)]`) accepts
    /// exactly the elements of that identity, in any published version of its namespace
    /// ([`SbmlObject::matches_list_item`](crate::xml::SbmlObject::matches_list_item)), so an
    /// element of another class in its list - which validation reports - is not read as an item
    /// either.
    fn is_list_item(element: &XmlElement) -> bool {
        !crate::xml::xml_object::is_object_child(element)
    }
}

/// [XmlDefault] extends [XmlWrapper] with the ability to build a "default" value of `Self`
/// (an element in a detached state) within a given [Document].
///
/// The result should represent a reasonable starting point for the type, but it does not have
/// to be fully valid with respect to the global state of the document (for example, a newly
/// assigned identifier may not be unique).
///
/// ## When a type implements it
///
/// A type implements `XmlDefault` only when it has a valid default that needs no input from
/// the caller. This is the use the trait exists for: [`XmlChildDefault::ensure`](crate::xml::XmlChildDefault::ensure)
/// and `get_or_create` build a missing *optional single child* through `default(document)`, so a
/// default is only meaningful where the library can build a valid object on its own. A type
/// whose required attributes or children name something the caller has to supply — an `id`,
/// a reference target — has no such default, and the generated `new_empty` (or an id-taking
/// `new`) is the constructor for it instead. In particular, do not add an impl that returns a
/// bare `new_empty` element when the type requires an attribute the impl would have to invent.
///
/// The types that implement it today are those whose required content can be filled with a
/// fixed value: `Trigger`, `Priority`, `Delay`, `KineticLaw`, `Math`, `Model`,
/// `BoundingBox` (zero position and dimensions), `Point` (zero coordinates) and
/// `Uncertainty` (no required attributes), and `Event` (its required attribute set to
/// `false`), `Unit` (all four required attributes set to a valid dimensionless unit) and
/// `Constraint` and `AlgebraicRule` (no required attributes at all).
pub trait XmlDefault: XmlWrapper {
    /// Construct a "default" value of this type in the provided [Document].
    fn default(document: Document) -> Self;
}
