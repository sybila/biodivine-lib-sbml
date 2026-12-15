use crate::constants::namespaces::NS_DISTRIB;
use crate::xml::{XmlElement, XmlSupertype};
use sbml_macros::XmlWrapper;

/// A child of a `distrib:uncertainty`: an [`UncertParameter`](crate::distrib::UncertParameter) or an
/// [`UncertSpan`](crate::distrib::UncertSpan).
///
/// The package's specification states the inheritance the two share ("the `UncertSpan` class
/// inherits from `UncertParameter`", Distributions Version 1 Release 1, "The `UncertSpan` class"),
/// and an
/// element of either class may appear wherever the abstract class does: the direct children of
/// `<distrib:uncertainty>` and the items of a `<distrib:listOfUncertParameters>` are both written
/// with the class name of the object (`uncertParameter` or `uncertSpan`).
///
/// This type is the crate's reading type for that abstract class, the same way
/// [`AbstractRule`](crate::core::AbstractRule) is the reading type for the three rule elements: it
/// accepts both element names, and `try_downcast` says which one an element is. The constructor is
/// suppressed because the first of the two names belongs to
/// [`UncertParameter`](crate::distrib::UncertParameter): build a parameter with
/// [`UncertParameter::new`](crate::distrib::UncertParameter::new) and a span with
/// [`UncertSpan::new`](crate::distrib::UncertSpan::new).
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper)]
#[sbml_object(
    names = ["uncertParameter", "uncertSpan"],
    namespace = NS_DISTRIB,
    constructor = false
)]
pub struct UncertStatistic(XmlElement);

impl XmlSupertype for UncertStatistic {}
