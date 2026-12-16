use crate::constants::namespaces::NS_DISTRIB;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::xml::{Document, OptionalSbmlProperty, OptionalXmlProperty, XmlElement};
use sbml_macros::{SBase, XmlWrapper};

/// The `<distrib:distribInput>` element: one input of a distribution drawn from a function
/// definition.
///
/// The element belongs to the *schema draft* of the package (the RelaxNG schema of the
/// checkout, `RelaxNG/sbml-distrib/sbml-distrib.rng`, "Distrib Spec Version 0.14 XX March 2015"),
/// where a `<drawFromDistribution>` replaces the mathematics of a function definition with a draw
/// from an UncertML distribution and names one input per parameter of that function. See
/// [`crate::distrib`] for the two generations and for why both are typed.
///
/// An input has a required [`index`](DistribInput::index), the position of the function parameter it
/// supplies, and an optional [`id`](DistribInput::id) that the UncertML payload refers to by
/// `varId`, which is how the payload says "this input is the mean".
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "distribInput", namespace = NS_DISTRIB)]
pub struct DistribInput(XmlElement);

impl DistribInput {
    /// Creates a new `<distrib:distribInput>` element for the function parameter at `index`.
    pub fn new(document: Document, index: u32) -> DistribInput {
        let input = DistribInput::new_empty(document);
        input.index().set_some(&index);
        input
    }

    /// The `distrib:id` attribute: the identifier the UncertML payload of the enclosing
    /// `<distrib:drawFromDistribution>` refers to.
    ///
    /// It is a `distrib:id`, so it lives in the package's identifier space: the document pass checks
    /// it for uniqueness against the identifiers of the model, under rule `distrib-10301` — a rule
    /// whose text names the release's classes, but the draft schema types this attribute as the same
    /// `SId` in the same identifier space. The syntax is not checked: the `distrib-10302` row of the
    /// value-rule table lists the release's classes only.
    pub fn id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("id", NS_DISTRIB, NS_DISTRIB)
    }

    /// The `distrib:name` attribute: a human-readable label, with no uniqueness restriction
    /// (rule `distrib-10303`).
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_DISTRIB, NS_DISTRIB)
    }

    /// The `distrib:index` attribute: the zero-based position of the function parameter this input
    /// supplies. The attribute is required by the schema and its type is a non-negative integer, so a
    /// `distribInput` without it (or with a value no `u32` reads) is reported under the library's
    /// `SANITY_CHECK` lint — no rule of the release's appendix names the draft's classes.
    pub fn index(&self) -> OptionalSbmlProperty<'_, u32> {
        self.optional_package_property("index", NS_DISTRIB, NS_DISTRIB)
    }
}
