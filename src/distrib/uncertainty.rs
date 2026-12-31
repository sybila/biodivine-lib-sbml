use crate::constants::namespaces::NS_DISTRIB;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::distrib::UncertStatistic;
use crate::xml::{
    Document, OptionalSbmlChild, OptionalSbmlProperty, XmlDefault, XmlElement, XmlList, XmlWrapper,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `<distrib:uncertainty>` element: one set of statistical measures of the uncertainty of the
/// object it hangs off.
///
/// An uncertainty gathers the statistics of one source: a parameter whose value was measured five
/// times can carry one `uncertainty` with the mean and the standard deviation of those measurements,
/// and a second one for the values another laboratory reported. The object it belongs to is the
/// subject of the statistics, and the element itself only names and orders them.
///
/// The statistics of an uncertainty are written in one of two shapes, and both are legal:
///
///  * as direct children, a `<distrib:uncertParameter>` or a `<distrib:uncertSpan>` per measure. Every
///    example of the package specification uses this shape, and
///    [`uncert_statistics`](Uncertainty::uncert_statistics) reads it;
///  * inside a `<distrib:listOfUncertParameters>` container, which is what rule `distrib-20403` calls
///    the content of the class and what the release's nested distribution examples use;
///    [`uncert_parameters`](Uncertainty::uncert_parameters) reads that one.
///
/// A reader that wants the whole set has to read both, in document order, because a document may
/// write one shape, the other, or (in principle) both. The rule that makes the measures unique
/// (`distrib-20450`, `distrib-20451`) counts across both shapes.
///
/// The two shapes are the ones this crate found in the specification cost nothing to type together:
/// the direct children are the documented one, and the container is the one the rule text names.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "uncertainty", namespace = NS_DISTRIB)]
pub struct Uncertainty(XmlElement);

impl XmlDefault for Uncertainty {
    /// An uncertainty with no statistics: its only attributes (`distrib:id` and
    /// `distrib:name`) are optional, so an empty element needs no input.
    fn default(document: Document) -> Self {
        Uncertainty::new(document)
    }
}

impl Uncertainty {
    /// Creates a new `<distrib:uncertainty>` element with no statistics.
    pub fn new(document: Document) -> Uncertainty {
        Uncertainty::new_empty(document)
    }

    /// The `distrib:id` attribute: an identifier for this set of measures, in the identifier space of
    /// the package (rules `distrib-10301` and `distrib-10302`). The identifier has no mathematical
    /// meaning.
    pub fn id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("id", NS_DISTRIB, NS_DISTRIB)
    }

    /// The `distrib:name` attribute: a human-readable label, with no uniqueness restriction
    /// (rule `distrib-10303`).
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_DISTRIB, NS_DISTRIB)
    }

    /// The statistics written as direct children of this element, in document order.
    ///
    /// The vector holds the `<distrib:uncertParameter>` and `<distrib:uncertSpan>` children and
    /// nothing else, so `notes`, `annotation` and the container of the other shape are not in it.
    /// An item is an [`UncertParameter`](crate::distrib::UncertParameter) or an
    /// [`UncertSpan`](crate::distrib::UncertSpan); `try_downcast` says which, and
    /// `try_downcast::<UncertParameter>` is true for both, because a span is a parameter.
    pub fn uncert_statistics(&self) -> Vec<UncertStatistic> {
        self.xml_element()
            .child_elements()
            .into_iter()
            .filter(|child| {
                child.has_name("uncertParameter", NS_DISTRIB.1)
                    || child.has_name("uncertSpan", NS_DISTRIB.1)
            })
            .map(UncertStatistic::from)
            .collect()
    }

    /// Appends `value` to this element as its last child.
    ///
    /// The crate's other lists are edited through the list they return; this one has no container
    /// element of its own, so the append is a method. The element becomes the last child of the
    /// uncertainty, after any `notes` or `annotation` child the document already has.
    ///
    /// # Panics
    ///
    /// Panics if `value` belongs to another document than this element.
    pub fn push_uncert_statistic(&self, value: UncertStatistic) {
        let value: XmlElement = value.into();
        let parent = self.xml_element().element();
        parent.insert_child(parent.children().len(), value.into_element().node());
    }

    /// The `distrib:listOfUncertParameters` child, as a list of [`UncertStatistic`].
    ///
    /// This is the container shape of the statistics; see the type documentation for how it relates
    /// to [`uncert_statistics`](Uncertainty::uncert_statistics). The list is optional, and rule
    /// `distrib-20403` states that an uncertainty has at most one of it, which is the half of the
    /// rule the crate checks.
    pub fn uncert_parameters(&self) -> OptionalSbmlChild<'_, XmlList<UncertStatistic>> {
        self.optional_package_child("listOfUncertParameters", NS_DISTRIB, false)
    }
}
