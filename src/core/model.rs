use crate::comp::{Port, Submodel};
use crate::constants::namespaces::NS_SBML_CORE;
use crate::constants::namespaces::{NS_COMP, NS_FBC, NS_GROUPS, NS_LAYOUT, NS_MULTI, NS_QUAL};
use crate::constraint::{GeneProduct, Objective};
use crate::core::reference::is_model;
use crate::core::sbase::{SId, SbmlUtils};
use crate::core::{
    AbstractRule, AlgebraicRule, AssignmentRule, Compartment, Constraint, Event,
    FunctionDefinition, InitialAssignment, Parameter, Reaction, Rule, SBase, Species,
    UnitDefinition,
};
use crate::groups::Group;
use crate::layout::Layout;
use crate::multi::SpeciesType;
use crate::qual::{get_outputs_from_transition, QualOutput, QualitativeSpecies, Transition};
use crate::xml::{
    Document, OptionalSbmlChild, OptionalSbmlProperty, OptionalXmlChild, RequiredSbmlProperty,
    XmlDefault, XmlElement, XmlList, XmlProperty, XmlSupertype, XmlWrapper,
};
use embed_doc_image::embed_doc_image;
use sbml_macros::{SBase, XmlWrapper};

/// The SBML model object
/// (Section 4.2; [specification](https://raw.githubusercontent.com/combine-org/combine-specifications/main/specifications/files/sbml.level-3.version-2.core.release-2.pdf)).
///
/// ## 4.2 Model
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
/// ![UML class diagram from the SBML specification: `Model` and the lists of components it holds][sbml-model]
///
/// Only one instance of a [`Model`](crate::core::Model) object is allowed per instance of an SBML Level 3 Version 2
/// Core document or data stream, and it must be located inside the `<sbml> ... </sbml>` element
/// as described in Section 4.1.
///
/// Model serves as a container for components of classes
/// [`FunctionDefinition`], [`UnitDefinition`], [`Compartment`], [`Species`], [`Parameter`],
/// [`InitialAssignment`], [`Rule`], [`Constraint`], [`Reaction`] and [`Event`]. Instances of the
/// classes are placed inside instances of classes `ListOfFunctionDefinitions`,
/// `ListOfUnitDefinitions`, `ListOfCompartments`, `ListOfSpecies`, `ListOfParameters`,
/// `ListOfInitialAssignments`, `ListOfRules`, `ListOfConstraints`, `ListOfReactions`, and
/// `ListOfEvents` (here represented using [`XmlList`]). All the lists are optional, and,
/// if present, may be empty; this is semantically equivalent to omitting the list.
/// The resulting XML data object for a full model containing every possible list would have
/// the following form:
///
/// ```xml
/// <?xml version="1.0" encoding="UTF-8"?>
/// <sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
///     <model id="My Model">
///         <listOfFunctionDefinitions>
///             zero or more <functionDefinition> ... </functionDefinition> elements
///         </listOfFunctionDefinitions>
///         <listOfUnitDefinitions>
///             zero or more <unitDefinition> ... </unitDefinition> elements
///         </listOfUnitDefinitions>
///         <listOfCompartments>
///             zero or more <compartment> ... </compartment> elements
///         </listOfCompartments>
///         <listOfSpecies>
///             zero or more <species> ... </species> elements
///         </listOfSpecies>
///         <listOfParameters>
///             zero or more <parameter> ... </parameter> elements
///         </listOfParameters>
///         <listOfInitialAssignments>
///             zero or more <initialAssignment> ... </initialAssignment> elements
///         </listOfInitialAssignments>
///         <listOfRules>
///             zero or more elements of subclasses of Rule
///         </listOfRules>
///         <listOfConstraints>
///             zero or more <constraint> ... </constraint> elements
///         </listOfConstraints>
///         <listOfReactions>
///             zero or more <reaction> ... </reaction> elements
///         </listOfReactions>
///         <listOfEvents>
///             zero or more <event> ... </event> elements
///         </listOfEvents>
///     </model>
/// </sbml>
/// ```
///
/// Although the lists are optional, there are dependencies between SBML components such that
/// defining some components requires defining others. For example, defining a species requires
/// defining a compartment, and defining a species reference in a reaction requires defining a
/// species. Such dependencies are explained throughout specification.
///
/// ### 4.2.1 The `sboTerm` attribute
///
/// [`Model`](crate::core::Model) inherits an optional `sboTerm` attribute of type `SBOTerm` from its parent class [`SBase`] (see Section 3.1.12
/// and Section 5). When a value is given to this attribute in a [`Model`](crate::core::Model) instance, it should be
/// an SBO identifier belonging to the branch for type [`Model`](crate::core::Model) indicated in Table 6 on p. 98.
/// The relationship is of the form “the model definition is-a X”, where X is the SBO term.
/// The term chosen should be the most precise (narrow) one that captures the overall process or
/// phenomenon represented by the overall SBML model. As discussed in Section 5 on p. 91, SBO
/// labels are optional information on a model. Applications are free to ignore `sboTerm` values.
/// A model must be interpretable without the benefit of SBO labels.
///
/// ### 4.2.2 The `substanceUnits` attribute
///
/// The `substanceUnits` attribute is used to specify the unit of measurement associated with
/// substance quantities of [`Species`] objects that do not specify units explicitly. The
/// attribute’s value must be of type `UnitSIdRef` (Section 3.1.10 on p. 13). A list of recommended
/// units is given in Section 8.2.1 on p. 148. If a given [`Species`] object definition does not
/// specify its unit of substance quantity via the `substanceUnits` attribute on [`Species`]
/// (described in Section 4.6 on p. 49), then the species inherits the value of the [`Model`](crate::core::Model)
/// `substanceUnits` attribute. If the [`Model`](crate::core::Model) does not define a value for this attribute, then
/// there is no unit to inherit, and all species that do not specify individual `substanceUnits`
/// attribute values then have no declared units for their quantities. Section 4.6.4 provides more
/// information about the units of species quantities. Note that when the identifier of a species
/// appears in a model’s mathematical expressions, the unit of measurement associated with that
/// identifier is not solely determined by setting `substanceUnits` on [`Model`](crate::core::Model) or [`Species`].
/// Section 4.6.5 and Section 4.6.8 explain this point in more detail.
///
/// ### 4.2.3 The `timeUnits` attribute
///
/// The `timeUnits` attribute is used to specify the unit in which time is measured in the model.
/// The value of this attribute must be of type `UnitSIdRef` (Section 3.1.10 on p. 13). A list of
/// recommended units is given in Section 8.2.1 on p. 148.
///
/// This attribute on [`Model`](crate::core::Model) is the only way to specify a unit for time in a model. It is a
/// global attribute; time is measured in the model everywhere in the same way. This is
/// particularly relevant to [`Reaction`] and [`RateRule`] objects in a model: all [`Reaction`]
/// and [`RateRule`] objects in SBML define per-time values, and the unit of time is given by
/// the `timeUnits` attribute on the [`Model`](crate::core::Model) object instance. If the Model [`timeUnits`]
/// attribute has no value, it means that the unit of time is not defined for the model’s
/// reactions and rate rules. Leaving it unspecified in an SBML model does not result in an
/// invalid model; however, as a matter of best practice, we strongly recommend that all
/// models specify units of measurement for time.
///
/// ### 4.2.4 The `volumeUnits`, `areaUnits` and `lengthUnits` attributes
///
/// The attributes `volumeUnits`, `areaUnits` and `lengthUnits` together are used to set the units
/// of measurements for the sizes of [`Compartment`] objects in the model when those objects
/// do not otherwise specify units. The three attributes correspond to the most common cases
/// of compartment dimensions: `volumeUnits` for compartments having attribute value
/// `spatialDimensions=“3”`, `areaUnits` for compartments having `spatialDimensions=“2”`, and
/// `lengthUnits` for compartments having `spatialDimensions=“1”`. The values of these attributes
/// must be of type `UnitSIdRef` (Section 3.1.10 on p. 13). A list of recommended units is given
/// in Section 8.2.1 on p. 148. The attributes are not applicable to compartments whose
/// `spatialDimensions` attribute values are not one of `1`, `2` or `3`.
///
/// If a given [`Compartment`] object instance does not provide a value for its `units` attribute,
/// then the unit of measurement of that compartment’s size is inherited from the value specified
/// by the Model `volumeUnits`, `areaUnits` or `lengthUnits` attribute, as appropriate based on
/// the [`Compartment`] object’s `spatialDimensions` attribute value. If the [`Model`](crate::core::Model) object does
/// not define the relevant attribute, then there are no units to inherit, and all compartments
/// that do not set a value for their `units` attribute then have no units associated with their
/// compartment sizes. Section 4.5.4 provides more information about units of compartment sizes.
///
/// The use of three separate attributes is a carry-over from SBML Level 2. Note that it is
/// entirely possible for a model to define a value for two or more of the attributes `volumeUnits`,
/// `areaUnits` and `lengthUnits` simultaneously, because SBML models may contain compartments
/// with different numbers of dimensions.
///
/// ### 4.2.5 The `extentUnits` attribute
///
/// Reactions are processes that occur over time. These processes involve events of some sort,
/// where a single “reaction event” is one in which some set of entities (known as reactants,
/// products and modifiers in SBML) interact, once. The extent of a reaction is a measure of how
/// many times the reaction has occurred, while the time derivative of the extent gives the
/// instantaneous rate at which the reaction is occurring. Thus, what is colloquially referred
/// to as the “rate of the reaction” is in fact equal to the rate of change of reaction extent.
///
/// The combination of `extentUnits` and `timeUnits` defines the units of kinetic laws in SBML
/// and establishes how the numerical value of each KineticLaw’s mathematical formula
/// (Section 4.11.5 on p. 74) is meant to be interpreted in a model. The units of the kinetic laws
/// are taken to be `extentUnits` divided by `timeUnits`. A list of recommended units is given in
/// Section 8.2.1 on p. 148.
///
/// Note that this embodies an important principle in SBML models: all reactions in an SBML model
/// must have the same units for the rate of change of extent. In other words, the units of all
/// reaction rates in the model must be the same. There is only one global value for `extentUnits`
/// and one global value for `timeUnits`.
///
/// ### 4.2.6 The `conversionFactor` attribute
///
/// The attribute `conversionFactor` defines a global value inherited by all [`Species`] object
/// instances that do not define separate values for their `conversionFactor` attributes. The value
/// of this attribute must be of type `SIdRef` (Section 3.1.8 on p. 13) and refer to a
/// [`Parameter`] object instance defined in the model. The [`Parameter`] object in question must
/// be a constant; i.e., it must have its constant attribute value set to `true`.
///
/// If a given [`Species`] object definition does not specify a conversion factor via the
/// `conversionFactor` attribute on [`Species`] (described in Section 4.6 on p. 49), then the
/// species inherits the conversion factor specified by the [`Model`](crate::core::Model) `conversionFactor` attribute.
/// If the [`Model`](crate::core::Model) does not define a value for this attribute, then there is no conversion
/// factor to inherit. Section 4.11.7 on p. 77 describes how to interpret the effects of
/// reactions on species in that situation. More information about conversion factors in SBML
/// is provided in Section 4.6 on p. 49 and Section 4.11 on p. 68.
///
/// ### 4.2.7 The `ListOf` container classes
///
/// The various `ListOf___` classes are merely containers used for organizing the main components
/// of an SBML document. `ListOfFunctionDefinitions`, `ListOfUnitDefinitions`,
/// `ListOfCompartments`, `ListOfSpecies`, `ListOfParameters`, `ListOfInitialAssignments`,
/// `ListOfRules`, `ListOfConstraints`, `ListOfReactions`, and `ListOfEvents` are all derived
/// from the abstract class [`SBase`] (Section 3.2 on p. 14), and inherit `SBase`’s various
/// attributes and sub-elements. The `ListOf___` classes do not add any attributes of their own.
///
/// There are several motivations for grouping SBML components within XML elements with names of
/// the form `listOfClassNames` rather than placing all the components directly at the top level.
/// First, the fact that the container classes are derived from [`SBase`] means that software
/// tools can add information about the lists themselves into each list container’s [`Annotation`],
/// a feature that a number of today’s software tools exploit. Second, we believe the grouping
/// leads to a more modular structure that is helpful when working with elements from multiple
/// SBML Level 3 packages. Third, we believe that it makes visual reading of models in XML easier,
/// for situations when humans must inspect and edit SBML directly.
///
/// Lists are allowed to be empty for two reasons. First, this allows model writers to add
/// [`Annotation`] and [`Notes`] objects to a given list even when the list is empty in a model;
/// this can be useful, for instance, to let a modeler explain why the components are absent
/// from the model. Second, it enables SBML Level 3 package specifications to define new elements
/// to be children of these lists, and for these child elements to be used without the
/// requirement that at least one SBML Level 3 Core element always be present.
///
#[embed_doc_image("sbml-model", "docs-images/uml-model.svg")]
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "model", namespace = NS_SBML_CORE)]
pub struct Model(XmlElement);

/// A model is the supertype of the comp package's `<modelDefinition>`
/// ([`ModelDefinition`](crate::comp::ModelDefinition)), which has the content model of a model; the
/// definition reaches the accessors of this type through `upcast`.
impl XmlSupertype for Model {}

impl XmlDefault for Model {
    fn default(document: Document) -> Self {
        Model::new_empty(document)
    }
}

/// The SBML-defined components of the [`Model`] class.
impl Model {
    /// The `substanceUnits` attribute of this `<model>` element.
    pub fn substance_units(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_sbml_property("substanceUnits")
    }

    /// The `timeUnits` attribute of this `<model>` element.
    pub fn time_units(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_sbml_property("timeUnits")
    }

    /// The `volumeUnits` attribute of this `<model>` element.
    pub fn volume_units(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_sbml_property("volumeUnits")
    }

    /// The `areaUnits` attribute of this `<model>` element.
    pub fn area_units(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_sbml_property("areaUnits")
    }

    /// The `lengthUnits` attribute of this `<model>` element.
    pub fn length_units(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_sbml_property("lengthUnits")
    }

    /// The `extentUnits` attribute of this `<model>` element.
    pub fn extent_units(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_sbml_property("extentUnits")
    }

    /// The `conversionFactor` attribute of this `<model>` element.
    pub fn conversion_factor(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_sbml_property("conversionFactor")
    }

    /// The `strict` attribute of this `<model>` element.
    pub fn strict(&self) -> RequiredSbmlProperty<'_, bool> {
        self.required_package_property("strict", NS_FBC, NS_FBC)
    }

    /// The `listOfFunctionDefinitions` child of this `<model>` element, as a list of [`FunctionDefinition`].
    pub fn function_definitions(&self) -> OptionalSbmlChild<'_, XmlList<FunctionDefinition>> {
        self.optional_sbml_child("listOfFunctionDefinitions")
    }

    /// The `listOfUnitDefinitions` child of this `<model>` element, as a list of [`UnitDefinition`].
    pub fn unit_definitions(&self) -> OptionalSbmlChild<'_, XmlList<UnitDefinition>> {
        self.optional_sbml_child("listOfUnitDefinitions")
    }

    /// The `listOfCompartments` child of this `<model>` element, as a list of [`Compartment`].
    pub fn compartments(&self) -> OptionalSbmlChild<'_, XmlList<Compartment>> {
        self.optional_sbml_child("listOfCompartments")
    }

    /// The `listOfSpecies` child of this `<model>` element, as a list of [`Species`].
    pub fn species(&self) -> OptionalSbmlChild<'_, XmlList<Species>> {
        self.optional_sbml_child("listOfSpecies")
    }

    /// The `listOfParameters` child of this `<model>` element, as a list of [`Parameter`].
    pub fn parameters(&self) -> OptionalSbmlChild<'_, XmlList<Parameter>> {
        self.optional_sbml_child("listOfParameters")
    }

    /// The `listOfInitialAssignments` child of this `<model>` element, as a list of [`InitialAssignment`].
    pub fn initial_assignments(&self) -> OptionalSbmlChild<'_, XmlList<InitialAssignment>> {
        self.optional_sbml_child("listOfInitialAssignments")
    }

    /// The `listOfRules` child of this `<model>` element, as a list of [`AbstractRule`].
    pub fn rules(&self) -> OptionalSbmlChild<'_, XmlList<AbstractRule>> {
        self.optional_sbml_child("listOfRules")
    }

    /// The `listOfConstraints` child of this `<model>` element, as a list of [`Constraint`].
    pub fn constraints(&self) -> OptionalSbmlChild<'_, XmlList<Constraint>> {
        self.optional_sbml_child("listOfConstraints")
    }

    /// The `listOfReactions` child of this `<model>` element, as a list of [`Reaction`].
    pub fn reactions(&self) -> OptionalSbmlChild<'_, XmlList<Reaction>> {
        self.optional_sbml_child("listOfReactions")
    }

    /// The `listOfEvents` child of this `<model>` element, as a list of [`Event`].
    pub fn events(&self) -> OptionalSbmlChild<'_, XmlList<Event>> {
        self.optional_sbml_child("listOfEvents")
    }

    /// The `listOfLayouts` child of this `<model>` element, as a list of [`Layout`].
    pub fn layouts(&self) -> OptionalSbmlChild<'_, XmlList<Layout>> {
        self.optional_package_child("listOfLayouts", NS_LAYOUT, false)
    }

    /// The `listOfSpeciesTypes` child of this `<model>` element, as a list of
    /// [`SpeciesType`]: the declarations of the species structures the
    /// model uses.
    ///
    /// The list holds both element names of the species type hierarchy (`speciesType` and
    /// `bindingSiteSpeciesType`); `try_downcast` says which one an item is.
    pub fn species_types(&self) -> OptionalSbmlChild<'_, XmlList<SpeciesType>> {
        self.optional_package_child("listOfSpeciesTypes", NS_MULTI, false)
    }

    /// The `listOfGeneProducts` child of this `<model>` element, as a list of [`GeneProduct`].
    pub fn gene_products(&self) -> OptionalSbmlChild<'_, XmlList<GeneProduct>> {
        self.optional_package_child("listOfGeneProducts", NS_FBC, false)
    }

    /// The `listOfObjectives` child of this `<model>` element, as a list of [`Objective`].
    pub fn objectives(&self) -> OptionalSbmlChild<'_, XmlList<Objective>> {
        self.optional_package_child("listOfObjectives", NS_FBC, false)
    }

    /// The `listOfTransitions` child of this `<model>` element, as a list of [`Transition`].
    pub fn transitions(&self) -> OptionalSbmlChild<'_, XmlList<Transition>> {
        self.optional_package_child("listOfTransitions", NS_QUAL, true)
    }

    /// The `listOfSubmodels` child of this `<model>` element, as a list of [`Submodel`].
    ///
    /// A submodel is the use of a model definition inside this model. The definition it uses is
    /// named by [`Submodel::model_ref`] and is not resolved here; the list to look it up in is
    /// [`Sbml::model_definitions`](crate::Sbml::model_definitions).
    pub fn submodels(&self) -> OptionalSbmlChild<'_, XmlList<Submodel>> {
        self.optional_package_child("listOfSubmodels", NS_COMP, false)
    }

    /// The `listOfPorts` child of this `<model>` element, as a list of [`Port`].
    ///
    /// A port is the modeler's declaration of an interface to a component of this model, which the
    /// models that instantiate it can refer to through `comp:portRef`.
    pub fn ports(&self) -> OptionalSbmlChild<'_, XmlList<Port>> {
        self.optional_package_child("listOfPorts", NS_COMP, false)
    }

    /// The `listOfQualitativeSpecies` child of this `<model>` element, as a list of [`QualitativeSpecies`].
    pub fn qual_species(&self) -> OptionalSbmlChild<'_, XmlList<QualitativeSpecies>> {
        self.optional_package_child("listOfQualitativeSpecies", NS_QUAL, true)
    }

    /// The `listOfGroups` child of this `<model>` element, as a list of [`Group`].
    ///
    /// The Groups package puts the groups of a model in this one optional list, and a group says
    /// nothing about the model except which objects belong to it and how (see
    /// [`Group::kind`](crate::groups::Group::kind)). The members of a group are references, so
    /// reading the membership of a group means reading its members and finding the objects they
    /// name; [`crate::groups`] has a worked example.
    pub fn groups(&self) -> OptionalSbmlChild<'_, XmlList<Group>> {
        self.optional_package_child("listOfGroups", NS_GROUPS, false)
    }
}

/// Other methods for creating and manipulating SBML [`Model`].
impl Model {
    /// Try to find an instance of a [Model] element for the given child element.
    ///
    /// The child can be any SBML tag, as long as it appears in an SBML model (i.e. one of
    /// its transitive parents is a [Model] element). If this is not satisfied, the method
    /// returns `None`.
    ///
    /// A `<comp:modelDefinition>` is a model as well, with identifiers of its own, so for an element
    /// inside one this is the definition and not the `<model>` of the document.
    pub fn for_child_element(child: &XmlElement) -> Option<Self> {
        let mut current = Some(child.clone());
        while let Some(element) = current {
            if is_model(&element) {
                return Some(Self::from(element));
            }
            current = element.parent();
        }
        None
    }

    /// Returns a vector of [FunctionDefinition] identifiers (attribute **id**). Function definitions
    /// without IDs are not included in the output.
    pub(crate) fn function_definition_identifiers(&self) -> Vec<SId> {
        if let Some(function_definitions) = self.function_definitions().get() {
            function_definitions
                .iter()
                .filter_map(|def| XmlProperty::get_checked(&def.id()).ok().flatten())
                .collect()
        } else {
            Vec::new()
        }
    }

    /// Find a [FunctionDefinition] by its *id* and return a number of arguments this function expects.
    /// More precisely, find a number of **bvar** elements inside **lambda** inside **math** element of
    /// [FunctionDefinition]. If [FunctionDefinition] cannot be found or it is missing the appropriate
    /// math element, returns `None`.
    pub(crate) fn function_definition_arguments(&self, id: &str) -> Option<usize> {
        // Check that the list of a function definitions is present.
        let definitions = self.function_definitions().get()?;

        // And that we have found a function with the given id. A definition whose `id` is missing
        // or malformed is skipped: the type check reports it, and no call can name it.
        let function = definitions.iter().find(|function| {
            XmlProperty::get_checked(&function.id())
                .ok()
                .flatten()
                .is_some_and(|it| it.as_str() == id)
        })?;

        // And this function has its `math` element with a `lambda` child element specified.
        let math = function.math().get()?;
        let lambda = math
            .xml_element()
            .recursive_child_elements()
            .into_iter()
            .find(|it| it.tag_name() == "lambda")?;

        // We then return the number of `bvar` child nodes in the lambda element.
        let count = lambda
            .child_elements_filtered(|it| it.tag_name() == "bvar")
            .len();

        Some(count)
    }

    /// Returns a vector of [UnitDefinition] identifiers (attribute **id**). Unit definitions
    /// without IDs are not included in the output.
    pub(crate) fn unit_definition_identifiers(&self) -> Vec<SId> {
        if let Some(unit_definitions) = self.unit_definitions().get() {
            unit_definitions
                .iter()
                .filter_map(|unit| XmlProperty::get_checked(&unit.id()).ok().flatten())
                .collect()
        } else {
            Vec::new()
        }
    }

    /// Returns a vector of [LocalParameter](crate::core::LocalParameter) identifiers (attribute **id**).
    pub(crate) fn local_parameter_identifiers(&self) -> Vec<SId> {
        let mut identifiers: Vec<SId> = Vec::new();

        let Some(reactions) = self.reactions().get() else {
            return identifiers;
        };

        for reaction in reactions.iter() {
            let local_parameters = reaction
                .kinetic_law()
                .get()
                .and_then(|law| law.local_parameters().get());
            if let Some(local_parameters) = local_parameters {
                identifiers.extend(
                    local_parameters
                        .iter()
                        .filter_map(|param| XmlProperty::get_checked(&param.id()).ok().flatten()),
                );
            }
        }

        identifiers
    }

    // The identifier lists below are read by the math checks of *every* object of the model, so
    // they must not panic on an object whose required `id` is missing or malformed: such an object
    // is reported by the type check and skipped by the walk, and the math of the other objects is
    // still checked. An object without a readable identifier cannot be named by a formula, so it is
    // simply left out of the list.

    /// Returns a vector of [Species] identifiers (attribute **id**). Species without a readable
    /// identifier are not included in the output.
    pub(crate) fn species_identifiers(&self) -> Vec<SId> {
        if let Some(species) = self.species().get() {
            species
                .iter()
                .filter_map(|species| XmlProperty::get_checked(&species.id()).ok().flatten())
                .collect()
        } else {
            Vec::new()
        }
    }

    /// Returns a vector of [Compartment] identifiers (attribute **id**). Compartments without a
    /// readable identifier are not included in the output.
    pub(crate) fn compartment_identifiers(&self) -> Vec<SId> {
        if let Some(compartment) = self.compartments().get() {
            compartment
                .iter()
                .filter_map(|compartment| {
                    XmlProperty::get_checked(&compartment.id()).ok().flatten()
                })
                .collect()
        } else {
            Vec::new()
        }
    }

    /// Returns a vector of [Parameter] identifiers (attribute **id**). Parameters without a
    /// readable identifier are not included in the output.
    pub(crate) fn parameter_identifiers(&self) -> Vec<SId> {
        if let Some(parameters) = self.parameters().get() {
            parameters
                .iter()
                .filter_map(|param| XmlProperty::get_checked(&param.id()).ok().flatten())
                .collect()
        } else {
            vec![]
        }
    }

    /// Returns a vector of [SpeciesReference](crate::core::SpeciesReference) identifiers
    /// (attribute `id`). Species references without a readable identifier are not included in
    /// the output.
    pub(crate) fn species_reference_identifiers(&self) -> Vec<SId> {
        let mut identifiers: Vec<SId> = vec![];
        // If the list of reactions is present...
        if let Some(reactions) = self.reactions().get() {
            for reaction in reactions.as_vec() {
                // ...we extract identifiers of reactants and products.
                for list in &[reaction.reactants(), reaction.products()] {
                    if let Some(list) = list.get() {
                        identifiers
                            .extend(list.iter().filter_map(|it| {
                                XmlProperty::get_checked(&it.id()).ok().flatten()
                            }));
                    }
                }
            }
        }
        identifiers
    }

    /// Returns a vector of [Reaction] identifiers (attribute `id`). Reactions without a readable
    /// identifier are not included in the output; the `id` of a reaction is optional in the
    /// specification, so a reaction without one is skipped here (the attribute table of the
    /// element reports nothing for it).
    pub(crate) fn reaction_identifiers(&self) -> Vec<SId> {
        if let Some(reactions) = self.reactions().get() {
            reactions
                .iter()
                .filter_map(|reaction| XmlProperty::get_checked(&reaction.id()).ok().flatten())
                .collect::<Vec<SId>>()
        } else {
            Vec::new()
        }
    }

    /// Returns a vector of all *variables* appearing in all [AssignmentRule] objects.
    pub(crate) fn assignment_rule_variables(&self) -> Vec<SId> {
        if let Some(rules) = self.rules().get() {
            rules
                .iter()
                .filter_map(|rule| rule.try_downcast::<AssignmentRule>())
                .filter_map(|rule| XmlProperty::get_checked(&rule.variable()).ok().flatten())
                .collect::<Vec<SId>>()
        } else {
            Vec::new()
        }
    }

    /// Returns a vector of values from within the **ci** elements appearing in all [AlgebraicRule]
    /// objects in this model.
    ///
    /// Does not include instances when **ci** is used as an argument of the `rateOf` symbol, since
    /// this technically does not count as a "variable" (i.e. the expression determines the
    /// rate of the symbol, not the value of the symbol).  
    pub(crate) fn algebraic_rule_ci_variables(&self) -> Vec<SId> {
        if let Some(rules) = self.rules().get() {
            rules
                .iter()
                .filter_map(|rule| rule.try_downcast::<AlgebraicRule>())
                .filter_map(|algebraic_rule| algebraic_rule.math().get())
                .flat_map(|math| {
                    math.xml_element()
                        .recursive_child_elements()
                        .into_iter()
                        .filter(|child| {
                            if child.tag_name() == "ci" {
                                if let Some(parent) = child.parent() {
                                    let is_apply = parent.tag_name() == "apply";
                                    let is_rate_of = parent
                                        .get_child_at(0)
                                        .map(|it| {
                                            it.get_attribute("definitionURL").is_some_and(|url| {
                                                url == "http://www.sbml.org/sbml/symbols/rateOf"
                                            })
                                        })
                                        .unwrap_or(false);
                                    !(is_apply && is_rate_of)
                                } else {
                                    false
                                }
                            } else {
                                false
                            }
                        })
                        .map(|ci| ci.interpreted_text())
                        // The content of a `<ci>` must be an SBML identifier (Section 3.4.3), but
                        // this list is read by a math check of every object, so a `<ci>` that is
                        // not one is left out instead of aborting the validation. (Whether every
                        // `<ci>` holds a valid identifier is not checked as a rule of its own yet.)
                        .filter_map(|text| SId::try_from(text).ok())
                        .collect::<Vec<SId>>()
                })
                .collect::<Vec<SId>>()
        } else {
            Vec::new()
        }
    }

    /// Decides whether the target of a `rateOf` csymbol is a constant quantity, that is whether
    /// its `constant` attribute is `true`. The target is looked up among the compartments,
    /// parameters and species of the model and the reactants and products of its reactions.
    ///
    /// An element whose `id` is missing or malformed is skipped. A target that is not found is
    /// treated as constant, as is a target whose `constant` attribute is missing or malformed:
    /// an algebraic rule can only determine a quantity that is known to be variable, and the
    /// unreadable attribute is reported by the attribute checks of that element, so rule 10224
    /// does not report a second issue on top of it.
    pub(crate) fn is_rateof_target_constant(&self, target: &str) -> bool {
        fn find_target<T: SBase>(target: &str, list: &XmlList<T>) -> Option<T> {
            list.iter().find(|item| {
                XmlProperty::get_checked(&item.id())
                    .ok()
                    .flatten()
                    .is_some_and(|id| id.as_str() == target)
            })
        }

        // A missing or malformed `constant` counts as constant (see above).
        fn is_constant(constant: RequiredSbmlProperty<'_, bool>) -> bool {
            XmlProperty::get_checked(&constant)
                .ok()
                .flatten()
                .unwrap_or(true)
        }

        if let Some(compartment) = self
            .compartments()
            .get()
            .and_then(|list| find_target(target, &list))
        {
            return is_constant(compartment.constant());
        }
        if let Some(parameter) = self
            .parameters()
            .get()
            .and_then(|list| find_target(target, &list))
        {
            return is_constant(parameter.constant());
        }
        if let Some(species) = self
            .species()
            .get()
            .and_then(|list| find_target(target, &list))
        {
            return is_constant(species.constant());
        }

        if let Some(reactions) = self.reactions().get() {
            for reaction in reactions.iter() {
                let reactants = reaction.reactants().get();
                let products = reaction.products().get();
                if let Some(species_ref) = reactants.and_then(|list| find_target(target, &list)) {
                    return is_constant(species_ref.constant());
                }
                if let Some(species_ref) = products.and_then(|list| find_target(target, &list)) {
                    return is_constant(species_ref.constant());
                }
            }
        }
        true
    }

    /// Finds a species with the given *id*. If not found, returns `None`.
    pub(crate) fn find_species(&self, id: &str) -> Option<Species> {
        if let Some(species) = self.species().get() {
            species.iter().find(|species| {
                XmlProperty::get_checked(&species.id())
                    .ok()
                    .flatten()
                    .is_some_and(|it| it.as_str() == id)
            })
        } else {
            None
        }
    }

    /// Finds a compartment with the given *id*. If not found, returns `None`.
    pub(crate) fn find_compartment(&self, id: &str) -> Option<Compartment> {
        if let Some(compartments) = self.compartments().get() {
            compartments.iter().find(|compartment| {
                XmlProperty::get_checked(&compartment.id())
                    .ok()
                    .flatten()
                    .is_some_and(|it| it.as_str() == id)
            })
        } else {
            None
        }
    }

    /// The outputs of every transition of the model, in the order the transitions are read.
    ///
    /// The list is what rule `qual-20310` compares a qualitative species against, and it is read
    /// once for each species, so the transitions are walked through [`XmlList::iter`], which reads
    /// the children of the list once. A position-by-position walk
    /// (`for i in 0..len { list.get(i) }`) would re-read the whole list for every position and
    /// make the rule quadratic in the number of transitions.
    pub(crate) fn get_all_transition_outputs(&self) -> Vec<QualOutput> {
        let Some(transitions) = self.transitions().get() else {
            return Vec::new();
        };
        transitions
            .iter()
            .flat_map(get_outputs_from_transition)
            .collect()
    }
}
