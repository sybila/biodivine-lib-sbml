use crate::constants::namespaces::{is_core_namespace, NS_DISTRIB};
use crate::core::sbase::SbmlUtils;
use crate::distrib::DistribInput;
use crate::xml::{OptionalSbmlChild, XmlElement, XmlList, XmlWrapper};
use sbml_macros::{SBase, XmlWrapper};

/// The `<distrib:drawFromDistribution>` element: the mathematics of a function definition, replaced
/// by a distribution that is drawn from at simulation time.
///
/// The element belongs to the *schema draft* of the package (the RelaxNG schema of the
/// checkout, `RelaxNG/sbml-distrib/sbml-distrib.rng`, "Distrib Spec Version 0.14 XX March 2015"),
/// which makes it an optional child of `<functionDefinition>`; [`FunctionDefinition`](crate::core::FunctionDefinition) (core) reads it
/// through [`FunctionDefinition::draw_from_distribution`](crate::core::FunctionDefinition::draw_from_distribution).
/// The released package specification replaces this mechanism with an uncertainty attached to any
/// `SBase` object; see [`crate::distrib`] for the two generations.
///
/// The content of the element is the distribution itself, in the vocabulary of UncertML (the
/// namespace the crate's `URL_UNCERTML` constant names), plus the inputs the distribution is
/// parameterised by. Neither is typed:
///
///  * the inputs are [`DistribInput`] objects of the package, under the optional
///    [`distrib_inputs`](DrawFromDistribution::distrib_inputs) list;
///  * the distribution payload is a foreign vocabulary the schema leaves open, so it is preserved as
///    raw XML and reachable through [`payload`](DrawFromDistribution::payload) or through the
///    element itself. Typing it would mean implementing a second specification, and the package's
///    rules say nothing about its content.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "drawFromDistribution", namespace = NS_DISTRIB)]
pub struct DrawFromDistribution(XmlElement);

impl DrawFromDistribution {
    /// Creates a new `<distrib:drawFromDistribution>` element with no inputs and no payload.
    pub fn new(document: crate::xml::Document) -> DrawFromDistribution {
        DrawFromDistribution::new_empty(document)
    }

    /// The `distrib:listOfDistribInputs` child, as a list of [`DistribInput`].
    ///
    /// The list is optional, and the schema requires it to hold at least one input when it is
    /// present, so `None` and an empty list mean different things (`None` is a distribution with no
    /// inputs). The accessor does not create the list; use `get_or_create()` on the result.
    pub fn distrib_inputs(&self) -> OptionalSbmlChild<'_, XmlList<DistribInput>> {
        self.optional_package_child("listOfDistribInputs", NS_DISTRIB, false)
    }

    /// The UncertML payload of this element: the child elements in a namespace that is neither the
    /// SBML core namespace nor the Distributions namespace.
    ///
    /// The vector is empty for an element that carries no payload, and it holds the payload root
    /// (`<UncertML>`, or the distribution element directly) otherwise. The elements are raw XML: the
    /// crate does not interpret them.
    pub fn payload(&self) -> Vec<XmlElement> {
        self.xml_element()
            .child_elements()
            .into_iter()
            .filter(|child| {
                let url = child.namespace_url();
                !is_core_namespace(url.as_str())
                    && crate::constants::namespaces::canonical_package_url(url.as_str())
                        != NS_DISTRIB.1
            })
            .collect()
    }
}
