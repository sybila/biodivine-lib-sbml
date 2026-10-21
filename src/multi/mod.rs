//! The **Multistate, Multicomponent and Multicompartment Species** package (`multi`): a species as
//! a structure with states.
//!
//! The core specification treats a species as an amount of one substance in one compartment. A
//! rule-based model of a signalling network cannot work that way: an EGF receptor with two
//! phosphorylated sites and one free binding site is a different quantity from the same receptor with
//! no phosphate, and a model that lists every combination as its own species has to enumerate them by
//! hand. This package makes the *structure* part of the species. A species names a
//! [`SpeciesType`](crate::multi::SpeciesType) ([`Species::species_type`](crate::core::Species::species_type)), the type declares which components it is made of
//! ([`SpeciesTypeInstance`](crate::multi::SpeciesTypeInstance)) and which states each component can be in
//! ([`SpeciesFeatureType`](crate::multi::SpeciesFeatureType)), and the species states the actual states with
//! [`SpeciesFeature`](crate::multi::SpeciesFeature) objects, each of which carries one or more [`SpeciesFeatureValue`](crate::multi::SpeciesFeatureValue) identifiers.
//!
//! Two consequences are worth stating before the object model, because they are what a reader of a
//! document has to know:
//!
//!  * **a species is still a species.** The package adds attributes and children to the core
//!    `species` element; it does not replace it. A tool that ignores the package reads a valid model,
//!    and the package states that its semantics are *required*: rule `multi-20103` requires the
//!    declaration `multi:required="true"` on the `<sbml>` element of every document that uses it.
//!  * **the package declares types, and a species instantiates them.** The type-level elements live
//!    under [`Model::species_types`], the instance-level ones under
//!    [`Species::species_features`](crate::core::Species::species_features). Reading the state of a species therefore means walking from the
//!    species to its type and back, which is what the [worked example](#reading-a-species-as-a-structure)
//!    below does.
//!
//! ## The object model
//!
//! | type | element | where it lives | what it is |
//! | --- | --- | --- | --- |
//! | [`SpeciesType`](crate::multi::SpeciesType) | `<multi:speciesType>` | `<multi:listOfSpeciesTypes>` of a model | the declaration of a species structure |
//! | [`BindingSiteSpeciesType`](crate::multi::BindingSiteSpeciesType) | `<multi:bindingSiteSpeciesType>` | the same list | a component that is a binding site of another component |
//! | [`SpeciesTypeInstance`](crate::multi::SpeciesTypeInstance) | `<multi:speciesTypeInstance>` | `<multi:listOfSpeciesTypeInstances>` of a species type | one component of that type |
//! | [`SpeciesTypeComponentIndex`](crate::multi::SpeciesTypeComponentIndex) | `<multi:speciesTypeComponentIndex>` | `<multi:listOfSpeciesTypeComponentIndexes>` of a species type | a name for one occurrence of a repeated component |
//! | [`SpeciesFeatureType`](crate::multi::SpeciesFeatureType) | `<multi:speciesFeatureType>` | `<multi:listOfSpeciesFeatureTypes>` of a species type | one kind of state a component can be in |
//! | [`PossibleSpeciesFeatureValue`](crate::multi::PossibleSpeciesFeatureValue) | `<multi:possibleSpeciesFeatureValue>` | `<multi:listOfPossibleSpeciesFeatureValues>` of a feature type | one permitted state |
//! | [`InSpeciesTypeBond`](crate::multi::InSpeciesTypeBond) | `<multi:inSpeciesTypeBond>` | `<multi:listOfInSpeciesTypeBonds>` of a species type | two binding sites bound to each other inside the type |
//! | [`SpeciesFeature`](crate::multi::SpeciesFeature) | `<multi:speciesFeature>` | `<multi:listOfSpeciesFeatures>` of a species | the actual state of one component |
//! | [`SpeciesFeatureValue`](crate::multi::SpeciesFeatureValue) | `<multi:speciesFeatureValue>` | `<multi:listOfSpeciesFeatureValues>` of a feature | one state that is set |
//! | [`SubListOfSpeciesFeatures`](crate::multi::SubListOfSpeciesFeatures) | `<multi:subListOfSpeciesFeatures>` | the same list as a feature | a group of features with a [`Relation`](crate::multi::Relation) |
//! | [`OutwardBindingSite`](crate::multi::OutwardBindingSite) | `<multi:outwardBindingSite>` | `<multi:listOfOutwardBindingSites>` of a species | a binding site the species offers to others |
//! | [`SpeciesTypeComponentMapInProduct`](crate::multi::SpeciesTypeComponentMapInProduct) | `<multi:speciesTypeComponentMapInProduct>` | `<multi:listOfSpeciesTypeComponentMapsInProduct>` of a product species reference | which reactant component becomes which product component |
//! | [`CompartmentReference`](crate::multi::CompartmentReference) | `<multi:compartmentReference>` | `<multi:listOfCompartmentReferences>` of a compartment | one occurrence of a compartment type |
//! | [`IntraSpeciesReaction`](crate::multi::IntraSpeciesReaction) | `<multi:intraSpeciesReaction>` | `<listOfReactions>` of a model | a reaction inside one species |
//!
//! Two element names of the RelaxNG schema have no type, and the reason is the specification's own
//! revision history: `speciesFeatureChange` and `listOfSpeciesFeatureChanges` were removed in Version
//! 1.0.7 (August 2016), where the release notes say that the relations they expressed "can be
//! inferred from the species type component map and the species of the mapped reactant and product"
//! (`sbml-level-3/version-1/multi/spec/latex_src/background.tex`, line 118). No document of the
//! syntactic corpus writes either name, and the released 1.1.2 specification does not define them.
//!
//! The eleven `listOf*` containers of the package are handed out as lists rather than as types of
//! their own, which is the crate's convention for every container: the list *is* its items, and an
//! accessor names the element that holds them. [`SubListOfSpeciesFeatures`](crate::multi::SubListOfSpeciesFeatures) is the exception that
//! proves the rule: it is a class, not a container, and its features are its own children.
//!
//! [`SpeciesType`](crate::multi::SpeciesType) and [`AbstractSpeciesFeature`](crate::multi::AbstractSpeciesFeature) are reading types over two element names each, and
//! their constructors are suppressed because the first of the two names belongs to a concrete
//! subtype. `try_downcast` answers which element a value is:
//!
//! ```
//! use biodivine_lib_sbml::multi::{BindingSiteSpeciesType, MultiSpeciesType, SpeciesType};
//! use biodivine_lib_sbml::xml::{OptionalXmlChild, XmlSupertype, XmlWrapper};
//! use biodivine_lib_sbml::Sbml;
//!
//! let document = Sbml::read_path("test-inputs/multi/composed-species.sbml")
//!     .expect("The document is readable.");
//! let model = document.model().get().expect("The document has a model.");
//! let species_types: Vec<SpeciesType> = model
//!     .species_types()
//!     .get()
//!     .expect("The document declares species types")
//!     .as_vec();
//! assert_eq!(species_types.len(), 2);
//! assert!(species_types[0].is_instance::<BindingSiteSpeciesType>());
//! assert!(species_types[1].is_instance::<MultiSpeciesType>());
//! ```
//!
//! ## The extensions to the core object model
//!
//! The package is invasive: it adds attributes and children to six core classes, and this crate adds
//! the matching accessors to the existing types rather than wrapping them.
//!
//! | core type | what the package adds | accessors |
//! | --- | --- | --- |
//! | [`Model`] | the list of species types | [`Model::species_types`] |
//! | [`Species`](crate::core::Species) | a reference to the species type, a list of outward binding sites and a list of features | [`Species::species_type`](crate::core::Species::species_type), [`Species::outward_binding_sites`](crate::core::Species::outward_binding_sites), [`Species::species_features`](crate::core::Species::species_features) |
//! | [`Compartment`](crate::core::Compartment) | the compartment type and instance relationship | [`Compartment::compartment_type`](crate::core::Compartment::compartment_type), [`Compartment::is_type`](crate::core::Compartment::is_type), [`Compartment::compartment_references`](crate::core::Compartment::compartment_references) |
//! | [`Reaction`](crate::core::Reaction) | whether the reaction happens inside a species | [`Reaction::is_intra_species_reaction`](crate::core::Reaction::is_intra_species_reaction) |
//! | [`SpeciesReference`](crate::core::SpeciesReference) | the compartment reference of the reference and the component maps of a product | [`SpeciesReference::compartment_reference`](crate::core::SimpleSpeciesReference::compartment_reference), [`SpeciesReference::species_type_component_maps`](crate::core::SpeciesReference::species_type_component_maps) |
//! | [`ModifierSpeciesReference`](crate::core::ModifierSpeciesReference) | the compartment reference of the reference | [`ModifierSpeciesReference::compartment_reference`](crate::core::SimpleSpeciesReference::compartment_reference) |
//! | [`Math`](crate::math::Math) | two attributes on a `ci` element | [`Ci::species_reference`](crate::math::Ci::species_reference), [`Ci::representation_type`](crate::math::Ci::representation_type) |
//!
//! ## Reading a species as a structure
//!
//! This is the operation the package exists for. The document is the one the crate's tests use,
//! `test-inputs/multi/composed-species.sbml`: a receptor with two binding sites of the same species
//! type, one of which is unphosphorylated and the other phosphorylated in the species below.
//!
//! ```
//! use biodivine_lib_sbml::core::{SBase, Species};
//! use biodivine_lib_sbml::multi::{
//!     MultiSpeciesType, SpeciesFeature, SpeciesType, SpeciesTypeInstance,
//! };
//! use biodivine_lib_sbml::xml::{
//!     OptionalXmlChild, OptionalXmlProperty, RequiredXmlProperty, XmlSubtype, XmlSupertype,
//!     XmlWrapper,
//! };
//! use biodivine_lib_sbml::Sbml;
//!
//! let document = Sbml::read_path("test-inputs/multi/composed-species.sbml")
//!     .expect("The document is readable.");
//! let model = document.model().get().expect("The document has a model.");
//!
//! // The species the example reads, and the type it declares.
//! let species = model.species().get().expect("The document has species");
//! let receptor: Species = species
//!     .as_vec()
//!     .into_iter()
//!     .find(|it| it.id().get().as_str() == "receptor_U_P")
//!     .expect("The document declares the receptor");
//! let type_id = receptor
//!     .species_type()
//!     .get()
//!     .expect("The species names its type");
//!
//! // The declaration of that type, among the species types of the model.
//! let receptor_type: SpeciesType = model
//!     .species_types()
//!     .get()
//!     .expect("The document declares species types")
//!     .as_vec()
//!     .into_iter()
//!     .find(|it| it.id().get() == type_id)
//!     .expect("The species names a type of the document");
//! assert!(receptor_type.is_instance::<MultiSpeciesType>());
//!
//! // The components of the type: two instances of the binding site species type.
//! let receptor_type: MultiSpeciesType = receptor_type.downcast();
//! let components: Vec<SpeciesTypeInstance> = receptor_type
//!     .upcast()
//!     .species_type_instances()
//!     .get()
//!     .expect("The receptor type is composed")
//!     .as_vec();
//! assert_eq!(components.len(), 2);
//! assert_eq!(
//!     components[0].species_type().get().as_str(),
//!     "site_type",
//!     "Both components are binding sites of the same type."
//! );
//!
//! // The states of the species, and the identifiers of the values they are set to.
//! let features: Vec<SpeciesFeature> = receptor
//!     .species_features()
//!     .get()
//!     .expect("The species states its states")
//!     .as_vec()
//!     .into_iter()
//!     .filter_map(|it| it.try_downcast::<SpeciesFeature>())
//!     .collect();
//! assert_eq!(features.len(), 2);
//!
//! let mut stated: Vec<(String, String)> = Vec::new();
//! for feature in features {
//!     let declared = feature.species_feature_type().get();
//!     let component = feature.component().get().expect("The example names the component");
//!     let values = feature.values().get().expect("The feature states a value");
//!     for value in values.as_vec() {
//!         stated.push((format!("{declared}/{component}"), value.value().get().to_string()));
//!     }
//! }
//! stated.sort();
//! assert_eq!(
//!     stated,
//!     vec![
//!         ("phospho/site1".to_string(), "U".to_string()),
//!         ("phospho/site2".to_string(), "P".to_string()),
//!     ]
//! );
//! ```
//!
//! The example above is the short form of a program, `examples/multi_example.rs`, which walks the
//! same document, writes a new state into one of the two features and prints the document back.
//! Run it with `cargo run --example multi_example`.
//!
//! ## Which of the package's rules are checked
//!
//! The appendix of the released specification (Version 1 Release 1.1.2, Section A) states **151**
//! rules. The crate reports **147** of them (two partially: `multi-21203` and `multi-21405` each have one half checked by a table and the other half by the document pass), and the other 4 are listed below with the reason. The
//! eleven ids the appendix no longer states are listed after them: they are struck out or commented
//! out in the LaTeX source, so they are not rules of the released specification and this crate
//! describes none of them. `spec-coverage/coverage.md` prints 156 for this package because its
//! generator does not strip comment lines and cannot see the `\st{}` wrapper the struck rules use;
//! the module documentation and the rule-list test use the 151 the appendix states.
//!
//! | what the rules are about | how they are checked |
//! | --- | --- |
//! | the attributes a class permits, and the attributes it requires | the element tables (`ALLOWED_ATTRIBUTES`, `REQUIRED_ATTRIBUTES`) with the rule id in `tag_to_attribute_rule_id`, plus one row of `constants::package_rules` per class for the attributes of the multi namespace it permits (29 rows over 28 rule ids, because `multi-21701` has one row per species reference class) |
//! | the only children a class or a container permits | `ALLOWED_CHILDREN`, with the rule id in `tag_to_allowed_child_rule_id` |
//! | a child a class may have at most once | `UNIQUE_CHILDREN`, with the rule id in `tag_to_unique_child_rule_id` |
//! | a container that must not be empty, and the one child a class requires | `REQUIRED_CHILDREN`, with the rule id in `tag_to_required_child_rule_id` |
//! | the value of a package attribute | the value-rule table in `constants::package_value_rules`, applied once per element by the document pass |
//! | the declaration of the package on the `<sbml>` container | `REQUIRED_ATTRIBUTES` for the root, and the value rows for its two rules |
//! | a rule that needs a view of the whole model | the package's document pass (`crate::multi::validation`), which is the next batch of this module |
//!
//! ### The 4 rules this crate does not report yet, per id
//!
//! | reason | rules |
//! | --- | --- |
//! | the rule is about the declaration of the namespace itself | `multi-10101`, `multi-10102`: the crate reports core rule 10102 for an element in a namespace no specification defines, which is the half it can answer |
//! | the value is `xs:string`, so no XML text violates it | `multi-10303`: it states that a name attribute "must always conform to the syntax of type `string`", and `xs:string` admits every character sequence a parsed document can hold, so no check of it can fail; the id is documented as disabled in `validated-rules.txt` for that reason |
//! | the appendix sentence and the suite's document state different conditions | `multi-21215`: the appendix requires `multi:relation="and"` only when some involved feature type occurs more than once, which would report `multi-10308-pass-00-01` and `multi-21407-pass-00-01`; the suite's `multi-21215-fail-01-01` instead requires the converse (a type that occurs more than once forces `and`), which is libSBML's behaviour. The crate follows the appendix and does not report the document |
//!
//! The rules of this group are the ones a *second* element is needed for, and the pass reports them:
//! the identifiers that have to be unique in the model or in a parent (`multi-10301`, `multi-10304`
//! to `multi-10310`), the references a class resolves (`multi-10202`, `multi-20404`, `multi-20704`,
//! `multi-20805`, `multi-20806`, `multi-20904`, `multi-20907`, `multi-21104` to `multi-21106`,
//! `multi-21202`, `multi-21305`, `multi-21306`, `multi-21406`, `multi-21504`, `multi-21702`,
//! `multi-21904` to `multi-21906`, `multi-22004`), the compartment type/instance split (`multi-20304`,
//! `multi-20305`, `multi-22005`, `multi-22006`) and the content of the two composite containers
//! (`multi-20202`, `multi-21212`, `multi-21213`, `multi-21214`, `multi-21216`).
//!
//! ## What this module does not do
//!
//! It does not resolve identifiers for you. Every reference the package defines (a component, a
//! feature type, a binding site, a compartment reference) is read as an identifier, and the object it
//! names is found by the caller in the model it already holds. The validation layer resolves them
//! where the specification states a rule about the target, and a caller that wants the object has to
//! search the lists this module returns.
//!
//! It does not compute states either: [`SpeciesFeature`](crate::multi::SpeciesFeature) says what is set, and the "don't care"
//! reading of a feature type without a matching feature is a property of the specification's
//! semantics that no accessor can produce (Multi Package, Version 1 Release 1.1.2, Section 3.15).
//!
//! ## Where to read next
//!
//! The package specification is *SBML Level 3 Package Specification: Multistate, Multicomponent and
//! Multicompartment Species, Version 1 Release 1.1.2* (April 2020). Section 3.8 introduces the
//! species type and its binding site variant, 3.9 the feature type, 3.11 the component instance,
//! 3.12 the component index, 3.14 the uniqueness rules, 3.18 the features, 3.20 the reaction and
//! 3.24 the component map in a product. Section 4 is a set of worked examples, and section A is the
//! rule appendix the validation of this crate is measured against.
//!
//! For the crate, the core types this package extends are documented in [`crate::core`]
//! ([`Model`], [`Species`](crate::core::Species), [`Compartment`](crate::core::Compartment), [`Reaction`](crate::core::Reaction), [`SpeciesReference`](crate::core::SpeciesReference)), every rule of the
//! package is reported through [`Sbml::validate`], and a report is an [`SbmlIssue`]: its `rule()`
//! says which rule failed and its `element()` which element it was found on.
//!
//! [`AbstractSpeciesFeature`](crate::multi::AbstractSpeciesFeature): crate::multi::AbstractSpeciesFeature
mod compartment_reference;
mod component_map;
mod in_species_type_bond;
mod intra_species_reaction;
mod math;
mod outward_binding_site;
mod species_feature;
mod species_feature_type;
mod species_type;
mod species_type_component_index;
mod species_type_instance;
pub(crate) mod validation;

pub use compartment_reference::CompartmentReference;
pub use component_map::SpeciesTypeComponentMapInProduct;
pub use in_species_type_bond::InSpeciesTypeBond;
pub use intra_species_reaction::IntraSpeciesReaction;
pub use math::RepresentationType;
pub use outward_binding_site::{BindingStatus, OutwardBindingSite};
pub use species_feature::{
    AbstractSpeciesFeature, Relation, SpeciesFeature, SpeciesFeatureValue, SubListOfSpeciesFeatures,
};
pub use species_feature_type::{PossibleSpeciesFeatureValue, SpeciesFeatureType};
pub use species_type::{BindingSiteSpeciesType, MultiSpeciesType, SpeciesType};
pub use species_type_component_index::SpeciesTypeComponentIndex;
pub use species_type_instance::SpeciesTypeInstance;

#[cfg(test)]
mod tests;
