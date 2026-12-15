use crate::constants::namespaces::NS_COMP;
use crate::core::{Model, SBase, SId};
use crate::xml::{Document, OptionalXmlProperty, XmlElement, XmlNamedSubtype};
use sbml_macros::{SBase, XmlWrapper};

/// The `<modelDefinition>` element of the Comp (Hierarchical Model Composition) package
/// specification: a complete model, defined so that other models can instantiate it.
///
/// The element is a core [`Model`] in a different place. The package lets the `<sbml>` container
/// hold a list of model definitions beside its one `<model>`, and each definition has the content
/// model of a model - which is why this type adds **no accessors of its own**. The model it wraps is
/// reached through the supertype view:
///
/// ```rust
/// use biodivine_lib_sbml::comp::ModelDefinition;
/// use biodivine_lib_sbml::core::{Model, SBase, SId};
/// use biodivine_lib_sbml::xml::{OptionalXmlProperty, XmlSubtype, XmlWrapper};
/// use biodivine_lib_sbml::Sbml;
///
/// let document = Sbml::default();
/// let id = SId::try_from("enzyme").unwrap();
/// let definition = ModelDefinition::new(document.xml_element().document(), id.clone());
/// let model: Model = definition.upcast();
/// assert_eq!(model.id().get(), Some(id));
/// model.name().set_some(&"Enzyme model".to_string());
/// assert_eq!(definition.name().get().as_deref(), Some("Enzyme model"));
/// ```
///
/// The distinction the package rests on is the one between this element and
/// [`Submodel`](crate::comp::Submodel): a definition is a model that exists before it is used, and a
/// submodel is that model used inside another one (`Comp Package, Section 3.1.2`, "Model definitions
/// and submodels"). A definition may itself contain submodels, which is how a model is composed
/// layer by layer.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "modelDefinition", namespace = NS_COMP)]
pub struct ModelDefinition(XmlElement);

impl XmlNamedSubtype<Model> for ModelDefinition {}

impl ModelDefinition {
    /// Creates a new, empty `<modelDefinition>` element with the identifier `id`.
    ///
    /// The identifier is the *core* `id` of the model the element wraps, not a `comp:id`: a
    /// `modelDefinition` carries the attributes of a model. The content of the model is added
    /// through the `Model` view of the element, for example
    /// `definition.upcast().species().get_or_create()`.
    pub fn new(document: Document, id: SId) -> ModelDefinition {
        let definition = ModelDefinition::new_empty(document);
        definition.id().set_some(&id);
        definition
    }
}
