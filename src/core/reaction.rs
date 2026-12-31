use crate::constants::namespaces::{NS_MULTI, NS_SBML_CORE};
use crate::core::sbase::SbmlUtils;
use crate::core::{SBase, SId};
use crate::math::{Math, MathNode};
use crate::multi::SpeciesTypeComponentMapInProduct;
use crate::xml::{
    Document, OptionalChild, OptionalSbmlChild, OptionalSbmlProperty, OptionalXmlChild,
    RequiredSbmlProperty, RequiredXmlProperty, XmlDefault, XmlElement, XmlList, XmlSupertype,
    XmlWrapper,
};
use embed_doc_image::embed_doc_image;
use sbml_macros::{SBase, XmlWrapper};

/// The `<reaction>` element of the SBML core specification.
///
/// <!-- The specification's figure, sized as on every page that shows one: never wider than the page
///      and never upscaled. The selector matches the data URI `embed_doc_image` substitutes. -->
/// <style>
/// img[src^="data:image/svg+xml"] {
///     max-width: 100%;
///     height: auto;
///     display: block;
///     margin: 1rem auto;
/// }
/// </style>
///
/// ![UML class diagram from the SBML specification: `Reaction`, with its species references, modifiers and kinetic law][sbml-reaction]
#[embed_doc_image("sbml-reaction", "docs-images/uml-reaction.svg")]
// A Multi `intraSpeciesReaction` is a reaction under an element name of its own (its class derives
// from `Reaction`), and the core `listOfReactions` holds it.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(
    name = "reaction",
    namespace = NS_SBML_CORE,
    list_subtypes = [crate::multi::IntraSpeciesReaction]
)]
pub struct Reaction(XmlElement);

impl XmlSupertype for Reaction {}
impl Reaction {
    /// Creates a new `<reaction>` element with the given `id`, `reversible`.
    pub fn new(document: Document, id: &SId, reversible: bool) -> Self {
        let obj = Reaction::new_empty(document);
        obj.id().set(id);
        obj.reversible().set(&reversible);
        obj
    }

    /// The `id` attribute of this `<reaction>` element.
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_sbml_property("id")
    }

    /// The `reversible` attribute of this `<reaction>` element.
    pub fn reversible(&self) -> RequiredSbmlProperty<'_, bool> {
        self.required_sbml_property("reversible")
    }

    /// The `compartment` attribute of this `<reaction>` element.
    pub fn compartment(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_sbml_property("compartment")
    }

    /// The `isIntraSpeciesReaction` attribute of this `<reaction>` element: whether the
    /// reaction happens between the components of one species rather than between species.
    ///
    /// The attribute is optional, and it is the *core* reaction's way of saying what the
    /// [`IntraSpeciesReaction`](crate::multi::IntraSpeciesReaction) element says by its name: a
    /// reaction that takes place inside a single composed species.
    pub fn is_intra_species_reaction(&self) -> OptionalSbmlProperty<'_, bool> {
        self.optional_package_property("isIntraSpeciesReaction", NS_MULTI, NS_MULTI)
    }

    /// The `listOfReactants` child of this `<reaction>` element, as a list of [`SpeciesReference`].
    pub fn reactants(&self) -> OptionalSbmlChild<'_, XmlList<SpeciesReference>> {
        self.optional_sbml_child("listOfReactants")
    }

    /// The `listOfProducts` child of this `<reaction>` element, as a list of [`SpeciesReference`].
    pub fn products(&self) -> OptionalSbmlChild<'_, XmlList<SpeciesReference>> {
        self.optional_sbml_child("listOfProducts")
    }

    /// The `listOfModifiers` child of this `<reaction>` element, as a list of [`ModifierSpeciesReference`].
    pub fn modifiers(&self) -> OptionalSbmlChild<'_, XmlList<ModifierSpeciesReference>> {
        self.optional_sbml_child("listOfModifiers")
    }

    /// The `kineticLaw` child of this `<reaction>` element.
    pub fn kinetic_law(&self) -> OptionalSbmlChild<'_, KineticLaw> {
        self.optional_sbml_child("kineticLaw")
    }
}

/// A species reference that has a `species` attribute: the supertype of
/// [`SpeciesReference`] and [`ModifierSpeciesReference`].
pub trait SimpleSpeciesReference: SBase {
    /// The `species` attribute of this species reference: the species it names.
    fn species(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_sbml_property("species")
    }

    /// The `compartmentReference` attribute of this `<reaction>` element: the identifier of the
    /// [`CompartmentReference`](crate::multi::CompartmentReference) that says in *which* occurrence
    /// of a compartment the referenced species takes part.
    ///
    /// The attribute is optional, and it is what makes a reaction between two instances of one
    /// species in two occurrences of one compartment expressible: the specification's own example
    /// (`sbml-level-3/version-1/multi/spec/latex_src/examples/code_014_reactionMappings.xml`) has a
    /// reaction whose two reactants are the same species, told apart by two compartment references.
    /// Rule `multi-21702` requires the identifier to name a compartment reference of the model.
    fn compartment_reference(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("compartmentReference", NS_MULTI, NS_MULTI)
    }
}

/// The `<speciesReference>` element of the SBML core specification.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "speciesReference", namespace = NS_SBML_CORE)]
pub struct SpeciesReference(XmlElement);

impl SimpleSpeciesReference for SpeciesReference {}

impl SpeciesReference {
    /// Creates a new `<speciesReference>` element with the given `species`, `constant`.
    pub fn new(document: Document, species: &SId, constant: bool) -> Self {
        let obj = SpeciesReference::new_empty(document);
        obj.species().set(species);
        obj.constant().set(&constant);
        obj
    }

    /// The `stoichiometry` attribute of this `<speciesReference>` element.
    pub fn stoichiometry(&self) -> OptionalSbmlProperty<'_, f64> {
        self.optional_sbml_property("stoichiometry")
    }

    /// The `constant` attribute of this `<speciesReference>` element.
    pub fn constant(&self) -> RequiredSbmlProperty<'_, bool> {
        self.required_sbml_property("constant")
    }

    /// The `listOfSpeciesTypeComponentMapsInProduct` child of this `<speciesReference>`
    /// element, as a list of [`SpeciesTypeComponentMapInProduct`]: which component of which
    /// reactant becomes which component of this product.
    ///
    /// The list hangs off the *product* species reference, and each map names the reactant species
    /// reference it comes from, so a reader walks the products of a reaction and follows the maps
    /// back.
    pub fn species_type_component_maps(
        &self,
    ) -> OptionalSbmlChild<'_, XmlList<SpeciesTypeComponentMapInProduct>> {
        self.optional_package_child("listOfSpeciesTypeComponentMapsInProduct", NS_MULTI, false)
    }
}

/// The `<modifierSpeciesReference>` element of the SBML core specification.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "modifierSpeciesReference", namespace = NS_SBML_CORE)]
pub struct ModifierSpeciesReference(XmlElement);

impl SimpleSpeciesReference for ModifierSpeciesReference {}

impl ModifierSpeciesReference {
    /// Creates a new `<modifierSpeciesReference>` element with the given `species`.
    pub fn new(document: Document, species: &SId) -> Self {
        let obj = ModifierSpeciesReference::new_empty(document);
        obj.species().set(species);
        obj
    }
}

/// The `<kineticLaw>` element of the SBML core specification.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "kineticLaw", namespace = NS_SBML_CORE)]
pub struct KineticLaw(XmlElement);

impl XmlDefault for KineticLaw {
    fn default(document: Document) -> Self {
        KineticLaw::new_empty(document)
    }
}

impl KineticLaw {
    /// Try to find an instance of a [KineticLaw] element that is a parent of the given
    /// child element.
    ///
    /// The child can be any SBML tag, as long as one of its transitive parents is a
    /// [KineticLaw] element. If this is not satisfied, the method returns `None`.
    pub fn for_child_element(child: &XmlElement) -> Option<Self> {
        Self::search_in_parents(child, "kineticLaw")
    }

    /// The `math` child of this `<kineticLaw>` element.
    pub fn math(&self) -> OptionalChild<'_, Math> {
        self.optional_math_child("math")
    }

    /// The MathML formula of this object as a typed node, or `None` when it has no `math` child.
    ///
    /// [`math`](Self::math) gives the raw element instead; attaching a new formula to a site is
    /// `self.math().set(Math::new(document, node))`.
    pub fn math_node(&self) -> Option<MathNode> {
        self.math().get().map(|it| it.node())
    }

    /// Replace the `math` child of this element with a new formula holding `expression`.
    ///
    /// The formula is built in this element's document, so the MathML namespace declaration
    /// lands on the new `<math>` element; a `math` child already present is replaced in
    /// place, and one that is absent is appended.
    pub fn set_math(&self, expression: MathNode) {
        crate::math::set_math_child(&self.math(), expression);
    }

    /// Replace the `math` child of this element with the formula `text` denotes, in the
    /// libSBML Level 3 infix syntax.
    ///
    /// On a parse error the element keeps the formula it had.
    ///
    /// # Errors
    ///
    /// Returns every error the parse found when `text` is not a formula of the subset.
    pub fn set_math_infix(&self, text: &str) -> Result<(), Vec<crate::math::infix::InfixError>> {
        crate::math::set_math_child_infix(&self.math(), text)
    }

    /// The `listOfLocalParameters` child of this `<kineticLaw>` element, as a list of [`LocalParameter`].
    pub fn local_parameters(&self) -> OptionalSbmlChild<'_, XmlList<LocalParameter>> {
        self.optional_sbml_child("listOfLocalParameters")
    }

    /// The local parameters of this kinetic law, as the elements that carry them, at every level.
    ///
    /// Level 3 states them as `<localParameter>` children of `<listOfLocalParameters>`; Level 2
    /// states them as `<parameter>` children of `<listOfParameters>` (the child-name delta of
    /// `crate::constants::deltas`), and the typed [`local_parameters`](Self::local_parameters)
    /// view - bound to the Level 3 tag - hands out none of them. The checks and the object index
    /// that read the local parameters of a kinetic law go through this, so they see the
    /// parameters at both levels; the typed view stays the Level 3 view its documentation names.
    pub(crate) fn local_parameter_elements(&self) -> Vec<XmlElement> {
        let version = crate::constants::version::document_level_version_or_base(self.xml_element());
        let item_name = if version.level() == 2 {
            "parameter"
        } else {
            "localParameter"
        };
        match self.local_parameter_list_element() {
            Some(list) => list
                .child_elements()
                .into_iter()
                .filter(|child| {
                    child.tag_name() == item_name
                        && crate::constants::namespaces::is_core_namespace(&child.namespace_url())
                })
                .collect(),
            None => Vec::new(),
        }
    }

    /// The container element of the kinetic law's local parameters, at every level:
    /// `<listOfLocalParameters>` at Level 3, `<listOfParameters>` at Level 2 (the child-name
    /// delta of `crate::constants::deltas`).
    pub(crate) fn local_parameter_list_element(&self) -> Option<XmlElement> {
        let version = crate::constants::version::document_level_version_or_base(self.xml_element());
        let list_name = if version.level() == 2 {
            "listOfParameters"
        } else {
            "listOfLocalParameters"
        };
        self.xml_element()
            .child_elements()
            .into_iter()
            .find(|child| {
                child.tag_name() == list_name
                    && crate::constants::namespaces::is_core_namespace(&child.namespace_url())
            })
    }

    pub(crate) fn local_parameter_identifiers(&self) -> Vec<SId> {
        self.local_parameter_elements()
            .into_iter()
            .filter_map(|element| {
                element
                    .get_attribute("id")
                    .and_then(|value| SId::try_from(value.as_str()).ok())
            })
            .collect()
    }
}

/// The `<localParameter>` element of the SBML core specification.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "localParameter", namespace = NS_SBML_CORE)]
pub struct LocalParameter(XmlElement);

impl LocalParameter {
    /// Creates a new `<localParameter>` element with the given `id`.
    pub fn new(document: Document, id: &SId) -> Self {
        let obj = LocalParameter::new_empty(document);
        obj.id().set(id);
        obj
    }

    /// The `id` attribute of this `<localParameter>` element.
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_sbml_property("id")
    }

    /// The `value` attribute of this `<localParameter>` element.
    pub fn value(&self) -> OptionalSbmlProperty<'_, f64> {
        self.optional_sbml_property("value")
    }

    /// The `units` attribute of this `<localParameter>` element.
    pub fn units(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_sbml_property("units")
    }
}
