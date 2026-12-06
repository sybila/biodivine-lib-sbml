use crate::constants::namespaces::NS_ARRAYS;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::xml::{Document, OptionalSbmlProperty, OptionalXmlProperty, XmlElement};
use sbml_macros::{SBase, XmlWrapper};

/// The `<arrays:dimension>` element: one axis of an arrayed object, and the parameter that says how
/// long it is.
///
/// An object becomes an array by carrying a list of dimensions
/// ([`SBase::dimensions`](crate::core::SBase::dimensions)), one entry per axis. Each entry says which
/// axis it is ([`array_dimension`](Dimension::array_dimension)) and how long that axis is, through the
/// identifier of a parameter of the model ([`size`](Dimension::size), rule `arrays-20204`). The
/// parameter must be a non-negative scalar constant integer (rule `arrays-20205`, which the document pass
/// reports), because the length of an axis is a property of the model and not of a simulation.
///
/// The optional [`id`](Dimension::id) is what makes an axis usable in a formula: a `selector` or an
/// `index` names the axis it iterates over, and rule `arrays-20307` permits exactly that identifier to
/// stand for a non-constant value in an index's formula.
///
/// ```
/// use biodivine_lib_sbml::arrays::Dimension;
/// use biodivine_lib_sbml::core::{SBase, SId};
/// use biodivine_lib_sbml::xml::{OptionalXmlChild, OptionalXmlProperty, XmlList};
/// use biodivine_lib_sbml::Sbml;
///
/// let document = Sbml::read_path("test-inputs/arrays/arrays-example1.xml")
///     .expect("The example is a readable document.");
/// let model = document.model().get().expect("The example has a model");
/// let species = model.species().get().expect("The example has species").get(0);
/// let dimensions = species
///     .dimensions()
///     .get()
///     .expect("The first species is arrayed");
/// let axis: Dimension = dimensions.get(0);
/// assert_eq!(axis.array_dimension().get(), Some(0));
/// assert_eq!(
///     axis.size().get().expect("The axis names its size").to_string(),
///     "n"
/// );
/// ```
#[derive(Clone, Debug, XmlWrapper, SBase)]
#[sbml_object(name = "dimension", namespace = NS_ARRAYS)]
pub struct Dimension(XmlElement);

impl Dimension {
    /// Creates a new `<arrays:dimension>` element with neither required attribute.
    ///
    /// The result violates rule `arrays-20202` until [`size`](Dimension::size) and
    /// [`array_dimension`](Dimension::array_dimension) are set, which is why
    /// [`Dimension::new_axis`] exists; this one is for a caller that writes the two itself.
    pub fn new(document: Document) -> Dimension {
        Dimension::new_empty(document)
    }

    /// Creates a new `<arrays:dimension>` element whose length is the parameter `size` and whose axis
    /// number is `array_dimension`.
    ///
    /// This is the constructor that writes what rule `arrays-20202` requires. Which number an axis
    /// takes is rule `arrays-20103`: the dimensions of one object are numbered `0` to `n-1`.
    pub fn new_axis(document: Document, size: &SId, array_dimension: u32) -> Dimension {
        let dimension = Dimension::new(document);
        dimension.size().set(Some(size));
        dimension.array_dimension().set(Some(&array_dimension));
        dimension
    }

    /// The `arrays:id` attribute: an optional identifier for the axis, usable in a formula.
    ///
    /// Rule `arrays-20202` permits it, and rule `arrays-20307` is what lets an index's formula name it:
    /// "any identifier that appears in the math element, other than a Dimension `id` for the object
    /// with this Index, must be a constant".
    pub fn id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("id", NS_ARRAYS, NS_ARRAYS)
    }

    /// The `arrays:name` attribute: a human-readable label for the axis (rule `arrays-20202`).
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_ARRAYS, NS_ARRAYS)
    }

    /// The `arrays:size` attribute: the identifier of the parameter whose value is the length of this
    /// axis.
    ///
    /// The attribute is required (rule `arrays-20202`), its value is an `SIdRef` to a parameter of the
    /// model (rule `arrays-20204`), and that parameter must be a non-negative scalar constant integer
    /// (rule `arrays-20205`). Reading the parameter itself is
    /// [`Model::parameters`](crate::core::Model::parameters).
    pub fn size(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("size", NS_ARRAYS, NS_ARRAYS)
    }

    /// The `arrays:arrayDimension` attribute: which axis of the object this dimension is.
    ///
    /// The attribute is required (rule `arrays-20202`) and its value is a non-negative integer (rule
    /// `arrays-20203`). The numbers of one object are `0` to `n-1` with no gaps and no repeats, which
    /// are rules `arrays-20103` and `arrays-20104`.
    ///
    /// The value is a number rather than an enumeration: the rules above are about the *set* of numbers
    /// an object uses, not about one number. The draft once restricted objects to at most three
    /// dimensions: `apdx-validation.tex` keeps a rule that allows only the values `0`, `1` and `2`
    /// commented out, and `syntax.tex`'s sentence "Currently, SBML objects are restricted to at most
    /// three dimensions" is commented out as well. The active text permits any non-negative integer,
    /// and so does this crate.
    pub fn array_dimension(&self) -> OptionalSbmlProperty<'_, u32> {
        self.optional_package_property("arrayDimension", NS_ARRAYS, NS_ARRAYS)
    }
}
