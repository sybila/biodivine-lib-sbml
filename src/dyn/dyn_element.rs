use crate::constants::namespaces::NS_DYN;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::xml::{Document, OptionalSbmlProperty, OptionalXmlProperty, XmlElement};
use sbml_macros::{SBase, XmlWrapper};

/// The `<dyn:dynElement>` element: one object an event applies to, or one object whose behaviour it
/// changes.
///
/// A Dynamic Structures event may say that it affects a set of objects instead of every object of
/// the model, and the members of that set are written as `dynElement` children of the event's
/// [`listOfDynElements`](crate::core::Event::dyn_elements). The element carries no content of its
/// own: it is a reference, plus the two attributes every class of the package may carry.
///
/// ## The two references, and why exactly one is required
///
/// An element names its target in one of two ways (rule `dyn-20302`, "must have a value for one (and
/// exactly one) of the attributes `dyn:idRef` or `dyn:metaIdRef`"):
///
///  * [`id_ref`](DynElement::id_ref) names the `id` of an object of the model, which is the usual
///    form and the one the specification's examples use;
///  * [`meta_id_ref`](DynElement::meta_id_ref) names a `metaid`, which is how a document refers to an
///    object that has no `id`, or to an annotation resource.
///
/// The two are alternatives rather than a pair: a document that writes both, or neither, violates
/// the rule, and the package's document pass reports it. The crate does not decide the choice for a
/// caller; [`DynElement::new_for_id`] and [`DynElement::new_for_meta_id`] write one of the two.
///
/// ## What the element does not carry
///
/// The appendix states the core half of the content model ("may have the optional ... subobjects for
/// notes and annotation. No other elements from the SBML Level 3 Core namespace are permitted",
/// rule `dyn-20303`) and no package half: no rule says which elements of the package a `dynElement`
/// may contain, so the crate accepts none and reports a `dyn:` child under core rule 10102 rather
/// than under a rule whose text does not state the prohibition
/// ([`crate::dyn`](crate::dyn#where-a-wrong-namespace-attribute-or-child-is-reported) has the table).
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "dynElement", namespace = NS_DYN)]
pub struct DynElement(XmlElement);

impl DynElement {
    /// Creates a new `<dyn:dynElement>` element with neither reference.
    ///
    /// The result violates rule `dyn-20302` until one of the two is set, which is why the two
    /// constructors below exist; this one is for a caller that builds the reference itself.
    pub fn new(document: Document) -> DynElement {
        DynElement::new_empty(document)
    }

    /// Creates a new `<dyn:dynElement>` element whose [`id_ref`](DynElement::id_ref) names `id`.
    pub fn new_for_id(document: Document, id: &SId) -> DynElement {
        let element = DynElement::new(document);
        element.id_ref().set_some(id);
        element
    }

    /// Creates a new `<dyn:dynElement>` element whose [`meta_id_ref`](DynElement::meta_id_ref) names
    /// `meta_id`.
    pub fn new_for_meta_id(document: Document, meta_id: &crate::core::MetaId) -> DynElement {
        let element = DynElement::new(document);
        element.meta_id_ref().set_some(meta_id);
        element
    }

    /// The `dyn:id` attribute: an optional identifier for the reference itself.
    ///
    /// It is not the identifier of the referenced object (that is [`id_ref`](DynElement::id_ref)):
    /// it names this `dynElement`, and the appendix states no rule that makes it unique, because a
    /// `dynElement` is not an object of the model. Rule `dyn-20302` permits it beside `dyn:name`.
    pub fn id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("id", NS_DYN, NS_DYN)
    }

    /// The `dyn:name` attribute: a human-readable label for the reference, with no uniqueness
    /// restriction (rule `dyn-20302`).
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_DYN, NS_DYN)
    }

    /// The `dyn:idRef` attribute: the `id` of the object of the model this reference names.
    ///
    /// The syntax is an `SIdRef` (rule `dyn-20304`), and the value must be the identifier of an
    /// existing object in the model (`dyn-20306`). It is an alternative to
    /// [`meta_id_ref`](DynElement::meta_id_ref), not a companion of it.
    pub fn id_ref(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("idRef", NS_DYN, NS_DYN)
    }

    /// The `dyn:metaIdRef` attribute: the `metaid` of the object or annotation resource this
    /// reference names.
    ///
    /// The syntax is an XML `IDREF` (rule `dyn-20305`), and the value must be the `metaid` of an
    /// existing object of the model (`dyn-20307`). It is an alternative to
    /// [`id_ref`](DynElement::id_ref), not a companion of it.
    pub fn meta_id_ref(&self) -> OptionalSbmlProperty<'_, crate::core::MetaId> {
        self.optional_package_property("metaIdRef", NS_DYN, NS_DYN)
    }
}
