use crate::constants::namespaces::NS_COMP;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::xml::{
    Document, OptionalSbmlProperty, RequiredSbmlProperty, RequiredXmlProperty, XmlElement,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `<externalModelDefinition>` element of the Comp (Hierarchical Model Composition) package
/// specification: a model definition that lives in another document.
///
/// The element is a *definition*, not a use of one: a
/// [`Submodel`](crate::comp::Submodel) instantiates it through the identifier this element carries.
/// The `source` attribute locates the document (a URL, a URN, or a relative or absolute file
/// location) and `modelRef` picks the model inside it; when `modelRef` is not set, the `<model>` of
/// the referenced document is the model meant (`Comp Package, Section 3.1.3`, "The
/// `ExternalModelDefinition` class").
///
/// This crate reads the attributes as the strings the document wrote: it neither fetches the
/// location nor follows the reference, which is the flattening step the specification describes
/// rather than a reader's job.
///
/// ## The `md5` attribute and the schema
///
/// Rule `comp-20303` lists the attributes of the element as the required `comp:id` and
/// `comp:source` "and ... the optional attributes `comp:name`, `comp:modelRef`, and `comp:md5`",
/// and rules `comp-20306` and `comp-20309` are about the checksum. The RelaxNG schema of the same
/// release (`RelaxNG/sbml-comp/sbml-comp.rng`, `externalModelDefinition.datatype`) declares `id`,
/// `source`, `modelRef` and `name` only, so the schema and the rules disagree. This crate follows
/// the rules and the prose: [`ExternalModelDefinition::md5`] reads the attribute, and
/// `ALLOWED_ATTRIBUTES` admits it.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "externalModelDefinition", namespace = NS_COMP)]
pub struct ExternalModelDefinition(XmlElement);

impl ExternalModelDefinition {
    /// Creates a new `<externalModelDefinition>` element with the given `id` and `source`.
    pub fn new(document: Document, id: SId, source: String) -> ExternalModelDefinition {
        let definition = ExternalModelDefinition::new_empty(document);
        definition.id().set(&id);
        definition.source().set(&source);
        definition
    }

    /// The `id` attribute of this `<externalModelDefinition>` element: the handle a
    /// [`Submodel`](crate::comp::Submodel) of this document refers to the definition by.
    ///
    /// It is the identifier of *this* object, not of the model it points at; that one is
    /// [`ExternalModelDefinition::model_ref`], and it lives in the namespace of the referenced
    /// document.
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("id", NS_COMP, NS_COMP)
    }

    /// The `name` attribute of this `<externalModelDefinition>` element: a human-readable name.
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_COMP, NS_COMP)
    }

    /// The `source` attribute of this `<externalModelDefinition>` element: the location of the
    /// document that contains the model definition.
    ///
    /// The value is an `anyURI` (rule `comp-20307`), and the document it denotes has to be an SBML
    /// Level 3 Version 1 document (rule `comp-20304`). The accessor reads the string: nothing in
    /// this crate dereferences it.
    pub fn source(&self) -> RequiredSbmlProperty<'_, String> {
        self.required_package_property("source", NS_COMP, NS_COMP)
    }

    /// The `modelRef` attribute of this `<externalModelDefinition>` element: the identifier of the
    /// model inside the referenced document.
    ///
    /// The value must be the `id` of a `<model>` of the referenced document or of a
    /// `<modelDefinition>` in its `<listOfModelDefinitions>` (rule `comp-20305`), and a chain of
    /// external definitions has to end in a model rather than in a loop (rule `comp-20310`). Both
    /// are checks of the package, and both need the referenced document, which this crate does not
    /// read.
    pub fn model_ref(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("modelRef", NS_COMP, NS_COMP)
    }

    /// The `md5` attribute of this `<externalModelDefinition>` element: the MD5 checksum of the
    /// document `source` points at.
    ///
    /// The attribute is a data integrity check, not a reference: a tool that reads the referenced
    /// document may compare the checksum it computes against this value and warn its user when they
    /// differ, because a change in the document may change the mathematics of the composed model.
    /// The procedure is the specification's table 3 (`Comp Package`, Section 3.1.3.4), and rule
    /// `comp-20306` states it as a consistency rule.
    ///
    /// See the type's documentation for why this accessor exists although the package's RelaxNG
    /// schema of the same release omits the attribute.
    pub fn md5(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("md5", NS_COMP, NS_COMP)
    }
}
