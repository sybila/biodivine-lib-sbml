use crate::constants::namespaces::NS_ARRAYS;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::math::{Math, MathNode};
use crate::xml::{
    Document, OptionalChild, OptionalSbmlProperty, OptionalXmlChild, OptionalXmlProperty,
    XmlElement,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `<arrays:index>` element: which element of an arrayed object one of that object's references
/// names.
///
/// An object that is an array can be referenced as a whole, but a reference to *one element* of it
/// says so with a list of indices ([`SBase::indices`](crate::core::SBase::indices)): one index per
/// axis of the referenced object, each carrying the formula that computes the position along that axis
/// ([`math`](Index::math)).
///
/// Every index is about **one attribute** of the object that carries it
/// ([`referenced_attribute`](Index::referenced_attribute)), which is what makes several indices on one
/// object readable: a species that is placed in an arrayed compartment and is itself an array carries
/// two sets of indices, one for `compartment` and one for its own value. Rules `arrays-20303` and
/// `arrays-20305` are what tie the attribute to the reference and the axis to the referenced object's
/// own dimension.
///
/// ```
/// use biodivine_lib_sbml::arrays::Index;
/// use biodivine_lib_sbml::core::{SBase, SId};
/// use biodivine_lib_sbml::xml::{OptionalXmlChild, OptionalXmlProperty, XmlList};
/// use biodivine_lib_sbml::Sbml;
///
/// let document = Sbml::read_path("test-inputs/arrays/arrays-example1.xml")
///     .expect("The example is a readable document.");
/// let model = document.model().get().expect("The example has a model");
/// let reaction = model.reactions().get().expect("The example has a reaction").get(0);
/// let reference = reaction
///     .reactants()
///     .get()
///     .expect("The reaction has reactants")
///     .get(0);
/// let indices = reference
///     .indices()
///     .get()
///     .expect("The reference names one element of the array");
/// let index: Index = indices.get(0);
/// assert_eq!(
///     index
///         .referenced_attribute()
///         .get()
///         .expect("The index says which attribute it indexes"),
///     "species"
/// );
/// assert_eq!(index.array_dimension().get(), Some(0));
/// ```
#[derive(Clone, Debug, XmlWrapper, SBase)]
#[sbml_object(name = "index", namespace = NS_ARRAYS)]
pub struct Index(XmlElement);

impl Index {
    /// Creates a new `<arrays:index>` element with neither required attribute and no formula.
    ///
    /// The result violates rules `arrays-20302` and `arrays-20306` until the two attributes and the
    /// `math` child are set, which is why [`Index::new_for`] exists; this one is for a caller that
    /// writes them itself.
    pub fn new(document: Document) -> Index {
        Index::new_empty(document)
    }

    /// Creates a new `<arrays:index>` element for the attribute `referenced_attribute` along the axis
    /// `array_dimension`.
    ///
    /// The two attributes are what rule `arrays-20302` requires. The element still has no `math` child,
    /// which rule `arrays-20306` requires, so a caller writes one with
    /// [`math`](Index::math) before the document is valid.
    pub fn new_for(document: Document, referenced_attribute: &str, array_dimension: u32) -> Index {
        let index = Index::new(document);
        index
            .referenced_attribute()
            .set(Some(&referenced_attribute.to_string()));
        index.array_dimension().set(Some(&array_dimension));
        index
    }

    /// The `arrays:id` attribute: an optional identifier for the index itself (rule `arrays-20302`).
    pub fn id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("id", NS_ARRAYS, NS_ARRAYS)
    }

    /// The `arrays:name` attribute: a human-readable label for the index (rule `arrays-20302`).
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_ARRAYS, NS_ARRAYS)
    }

    /// The `arrays:arrayDimension` attribute: which axis of the **referenced** object this index
    /// selects.
    ///
    /// The attribute is required (rule `arrays-20302`) and its value is a non-negative integer (rule
    /// `arrays-20304`). Rule `arrays-20305` requires the referenced object to have a dimension with
    /// this number.
    pub fn array_dimension(&self) -> OptionalSbmlProperty<'_, u32> {
        self.optional_package_property("arrayDimension", NS_ARRAYS, NS_ARRAYS)
    }

    /// The `arrays:referencedAttribute` attribute: the attribute of the carrying object that this index
    /// selects an element for.
    ///
    /// The attribute is required (rule `arrays-20302`), and its value is the *name* of an attribute of
    /// the object that carries the index, not a value: `species` on a `<speciesReference>`, `variable`
    /// on a rule, `compartment` on a `<species>`. Rule `arrays-20303` requires the named attribute to
    /// exist and to be an `SIdRef` whose value names an object of the model.
    pub fn referenced_attribute(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("referencedAttribute", NS_ARRAYS, NS_ARRAYS)
    }

    /// The `math` child: the formula that computes the position along this axis.
    ///
    /// The child is required and unique (rule `arrays-20306`), and the formula must be statically
    /// computable (rule `arrays-20307`): every identifier in the value positions of it is either a
    /// `dimension` `id` or a constant. Rule `arrays-20308` is the bound on the value the formula
    /// computes, and the crate does not report it because that needs an evaluator.
    ///
    /// The accessor answers `None` rather than panicking, like every other `math` accessor of the
    /// crate ([`InitialAssignment::math`](crate::core::InitialAssignment::math)): a document without the
    /// child is a document rule `arrays-20306` reports, not a document that cannot be read.
    pub fn math(&self) -> OptionalChild<'_, Math> {
        self.optional_math_child("math")
    }

    /// The formula of this index as a typed node, or `None` when it has no `math` child.
    pub fn math_node(&self) -> Option<MathNode> {
        self.math().get().map(|it| it.node())
    }
}
