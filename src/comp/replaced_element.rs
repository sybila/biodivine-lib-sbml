use crate::comp::SBaseRef;
use crate::constants::namespaces::NS_COMP;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::xml::{
    Document, OptionalSbmlProperty, OptionalXmlProperty, RequiredSbmlProperty, RequiredXmlProperty,
    XmlElement, XmlNamedSubtype, XmlSubtype,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `<replacedElement>` element of the Comp (Hierarchical Model Composition) package
/// specification: a statement that the object holding it replaces a component of a submodel.
///
/// The holding object is the one *doing* the replacing, and the element names what is being
/// replaced: a component of the submodel named by `submodelRef`, identified through the inherited
/// [`SBaseRef`] machinery, or a [`Deletion`](crate::comp::Deletion) of that submodel through the
/// `deletion` attribute (`Comp Package, Section 3.4.2`, "The `ReplacedElement` class").
///
/// A replacement redirects references: everything that referred to the replaced object - the
/// `SIdRef` and `UnitSIdRef` attributes, the `<cn>` elements of formulas, the `IDREF` attributes of
/// annotations - is taken to refer to the replacement instead. That is also why a replacement has to
/// be of the same class as the replaced object, and why the `conversionFactor` attribute may only be
/// used where a number can be rescaled.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "replacedElement", namespace = NS_COMP)]
pub struct ReplacedElement(XmlElement);

impl XmlNamedSubtype<SBaseRef> for ReplacedElement {}

impl ReplacedElement {
    /// Creates a new `<replacedElement>` element that replaces the component `id_ref` of the
    /// submodel `submodel_ref`.
    pub fn new(document: Document, submodel_ref: SId, id_ref: SId) -> ReplacedElement {
        let element = ReplacedElement::new_empty(document);
        element.submodel_ref().set(&submodel_ref);
        element.upcast().id_ref().set_some(&id_ref);
        element
    }

    /// The `submodelRef` attribute of this `<replacedElement>` element: the identifier of the
    /// [`Submodel`](crate::comp::Submodel) whose content is being replaced.
    ///
    /// That submodel establishes the namespaces the inherited reference attributes are resolved in:
    /// only objects of the model it instantiates may be named by `portRef`, `idRef`, `unitRef` or
    /// `metaIdRef`.
    pub fn submodel_ref(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("submodelRef", NS_COMP, NS_COMP)
    }

    /// The `deletion` attribute of this `<replacedElement>` element: the identifier of the
    /// [`Deletion`](crate::comp::Deletion) that the replacement replaces.
    ///
    /// Setting it means the replaced element is one the model *deleted* from the submodel. The
    /// attribute replaces the inherited reference rather than complementing it: rule `comp-21002`
    /// permits exactly one of `portRef`, `idRef`, `unitRef`, `metaIdRef` and `deletion`, and rule
    /// `comp-21005` requires the value to be the identifier of a
    /// [`Deletion`](crate::comp::Deletion) of the parent model. A replacement of a deletion has no
    /// effect on the composition; it records a decision, which is what makes it useful for
    /// visualization and annotation.
    pub fn deletion(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("deletion", NS_COMP, NS_COMP)
    }

    /// The `conversionFactor` attribute of this `<replacedElement>` element: the identifier of the
    /// [`Parameter`](crate::core::Parameter) that rescales the replaced object's value.
    ///
    /// One unit of the replaced element multiplied by this factor is one unit of the replacement.
    /// Rule `comp-21006` requires the value to be the identifier of a
    /// [`Parameter`](crate::core::Parameter) of the parent model, and rule `comp-21011` forbids
    /// combining the attribute with `deletion`: a deleted object has no references left to rescale.
    pub fn conversion_factor(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("conversionFactor", NS_COMP, NS_COMP)
    }
}
