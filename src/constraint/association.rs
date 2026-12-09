use crate::constants::namespaces::NS_FBC;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::xml::{
    Document, OptionalSbmlProperty, RequiredSbmlProperty, RequiredXmlProperty, XmlElement, XmlList,
    XmlNamedSubtype, XmlSupertype, XmlWrapper,
};
use sbml_macros::{SBase, XmlWrapper};

/// An operand of a gene product association: a `geneProductRef`, an `and` or an `or`.
///
/// The first of the three names belongs to the concrete [`GeneProductRef`], so the identity-derived
/// constructor is suppressed: `new_empty(document)` here would build a `<geneProductRef>`, which is
/// what [`GeneProductRef::new_empty`] is for. A nested expression is built from [`And`]/[`Or`] and
/// read back through this supertype with `try_cast_from_super`.
#[derive(Clone, Debug, XmlWrapper, SBase)]
#[sbml_object(names = ["geneProductRef", "and", "or"], namespace = NS_FBC, constructor = false)]
pub struct Association(XmlElement);

impl XmlSupertype for Association {}

/// The `<geneProductRef>` element of the FBC (Flux Balance Constraints) package specification.
#[derive(Clone, Debug, XmlWrapper, SBase)]
#[sbml_object(name = "geneProductRef", namespace = NS_FBC)]
pub struct GeneProductRef(XmlElement);

impl XmlNamedSubtype<Association> for GeneProductRef {}

impl GeneProductRef {
    /// Creates a new `<geneProductRef>` element with the given `gene_product`.
    pub fn new(document: Document, gene_product: SId) -> Self {
        let obj = GeneProductRef::new_empty(document);
        obj.gene_product().set(&gene_product);
        obj
    }
    /// The `id` attribute of this `<geneProductRef>` element.
    pub fn id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("id", NS_FBC, NS_FBC)
    }
    /// The `name` attribute of this `<geneProductRef>` element.
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_FBC, NS_FBC)
    }
    /// The `geneProduct` attribute of this `<geneProductRef>` element.
    pub fn gene_product(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("geneProduct", NS_FBC, NS_FBC)
    }
}

/// The `<and>` element of the FBC (Flux Balance Constraints) package specification.
#[derive(Clone, Debug, XmlWrapper, SBase)]
#[sbml_object(name = "and", namespace = NS_FBC)]
pub struct And(XmlElement);

impl XmlNamedSubtype<Association> for And {}

impl And {
    /// The operands of this `<and>` element, as a list of [`Association`].
    ///
    /// An `<and>` relates two or more associations (rule `fbc-21003`), and the specification writes
    /// them as its direct child elements, whatever their kind: a list over the `<and>` itself is
    /// the whole content model, the same view the three operand accessors of
    /// [`GeneProductAssociation`](crate::constraint::GeneProductAssociation) hand out for the
    /// association's single operand. Each item is one operand, and `try_cast_from_super` on it says
    /// which of the three kinds it is; the operands of a nested operator are reached the same way
    /// from that item's cast.
    pub fn associations(&self) -> XmlList<Association> {
        XmlList::from(self.xml_element().clone())
    }
}

/// The `<or>` element of the FBC (Flux Balance Constraints) package specification.
#[derive(Clone, Debug, XmlWrapper, SBase)]
#[sbml_object(name = "or", namespace = NS_FBC)]
pub struct Or(XmlElement);

impl XmlNamedSubtype<Association> for Or {}

impl Or {
    /// The operands of this `<or>` element, as a list of [`Association`].
    ///
    /// An `<or>` relates two or more associations (rule `fbc-21103`), and the specification writes
    /// them as its direct child elements, whatever their kind: a list over the `<or>` itself is
    /// the whole content model, the same view the three operand accessors of
    /// [`GeneProductAssociation`](crate::constraint::GeneProductAssociation) hand out for the
    /// association's single operand. Each item is one operand, and `try_cast_from_super` on it says
    /// which of the three kinds it is; the operands of a nested operator are reached the same way
    /// from that item's cast.
    pub fn associations(&self) -> XmlList<Association> {
        XmlList::from(self.xml_element().clone())
    }
}
