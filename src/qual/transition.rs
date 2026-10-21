use crate::constants::namespaces::NS_QUAL;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::qual::qual_input::QualInput;
use crate::qual::qual_output::QualOutput;
use crate::qual::terms::AbstractTerm;
use crate::xml::{
    Document, OptionalSbmlChild, OptionalSbmlProperty, OptionalXmlChild, RequiredSbmlChild,
    RequiredXmlChild, XmlElement, XmlList,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `<transition>` element of the Qual (Qualitative Models) package specification.
#[derive(Clone, Debug, XmlWrapper, SBase)]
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
        obj.function_terms().set(function_terms);
        obj
    }
    /// The `id` attribute this `<transition>` element carries in the Qual namespace.
    ///
    /// This is `qual:id`, not the core `id` of [`SBase`](crate::core::SBase): the Qual package
    /// declares the identifier a transition is referenced by inside its own namespace, and a
    /// transition usually has no core identifier at all.
    pub fn qual_id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("id", NS_QUAL, NS_QUAL)
    }

    /// The `name` attribute this `<transition>` element carries in the Qual namespace.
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
    let mut lst = Vec::new();

    if !transition.outputs().is_set() {
        return lst;
    }

    for i in 0..transition.outputs().get().unwrap().len() {
        lst.push(transition.outputs().get().unwrap().get(i));
    }

    lst
}
