use crate::constants::namespaces::NS_QUAL;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::qual::qual_input::QualInput;
use crate::qual::qual_output::QualOutput;
use crate::qual::terms::AbstractTerm;
use crate::xml::{
    Document, OptionalSbmlChild, OptionalSbmlProperty, OptionalXmlChild, RequiredSbmlChild,
    XmlChild, XmlElement, XmlList,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `<transition>` element of the Qual (Qualitative Models) package specification.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "transition", namespace = NS_QUAL)]
pub struct Transition(XmlElement);

impl Transition {
    /// Try to find an instance of a [Transition] element that is a parent of the given child element.
    ///
    /// The child can be any SBML tag, as long as one of its transitive parents is a [Transition]
    /// element of the Qual namespace the document binds. If this is not satisfied, the method
    /// returns `None`.
    pub fn for_child_element(child: &XmlElement) -> Option<Self> {
        Self::search_in_parents_matching(child, "transition", |url| {
            crate::constants::namespaces::is_package_namespace_of(url, NS_QUAL.0)
        })
    }

    /// Creates a new `<transition>` element with the given `function_terms`.
    pub fn new(document: Document, function_terms: XmlList<AbstractTerm>) -> Transition {
        let obj = Transition::new_empty(document);
        obj.function_terms().set_raw(function_terms.into());
        obj
    }
    /// The `id` attribute this `<transition>` element carries in the Qual namespace.
    ///
    /// This is `qual:id`: the Qual package declares the identifier a transition is referenced by
    /// inside its own namespace, and a transition usually has no core identifier at all.
    /// [`SBase::id`](crate::core::SBase::id) reads the same attribute on a package object, so the two
    /// accessors agree; this one is the name the transition's own API uses.
    pub fn qual_id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("id", NS_QUAL, NS_QUAL)
    }

    /// The `name` attribute this `<transition>` element carries in the Qual namespace, which
    /// [`SBase::name`](crate::core::SBase::name) reads as well.
    pub fn qual_name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_QUAL, NS_QUAL)
    }

    /// The `listOfInputs` child of this `<transition>` element, as a list of [`QualInput`].
    pub fn inputs(&self) -> OptionalSbmlChild<'_, XmlList<QualInput>> {
        self.optional_package_child("listOfInputs", NS_QUAL, true)
    }

    /// The `listOfOutputs` child of this `<transition>` element, as a list of [`QualOutput`].
    pub fn outputs(&self) -> OptionalSbmlChild<'_, XmlList<QualOutput>> {
        self.optional_package_child("listOfOutputs", NS_QUAL, true)
    }

    /// The `listOfFunctionTerms` child of this `<transition>` element, as a list of [`AbstractTerm`].
    pub fn function_terms(&self) -> RequiredSbmlChild<'_, XmlList<AbstractTerm>> {
        self.required_package_child("listOfFunctionTerms", NS_QUAL, true)
    }
}

/// The outputs of a transition, in document order.
///
/// A transition without a `listOfOutputs` has no outputs, which is why the caller gets an empty
/// vector rather than an `Option`.
pub fn get_outputs_from_transition(transition: Transition) -> Vec<QualOutput> {
    // `XmlList::get` walks the child list from its start for every index, so a loop over the
    // indexes (`for i in 0..len { get(i) }`) is quadratic in the number of outputs: one second
    // for the 4000 outputs of a single transition, against 0.2 ms for the one-walk collection
    // below (both measured on the same document). `as_vec` collects the same children in a
    // single pass.
    transition
        .outputs()
        .get()
        .map(|list| list.as_vec())
        .unwrap_or_default()
}
