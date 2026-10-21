//! The **Multistate, Multicomponent and Multicompartment Species** package (`multi`): a species as a
//! structure with states.
//!
//! The core specification treats a species as an amount of one substance in one compartment. A model of
//! a signalling network cannot work that way: an EGF receptor with two phosphorylated sites and one free
//! binding site is a different quantity from the same receptor with no phosphate, and listing every
//! combination as its own species means enumerating them by hand. This package makes the *structure* part
//! of the species: a species names a [`SpeciesType`](crate::multi::SpeciesType), the type declares the
//! components it is made of and the states each of them can take, and the species states the actual
//! states through [`SpeciesFeature`](crate::multi::SpeciesFeature) objects. A species is still a species:
//! the package adds attributes and children to the core element rather than replacing it, and it states
//! that its semantics are required (rule `multi-20103`), so a document declares `multi:required="true"`.
//!
//! This page adapts the *SBML Level 3 Package Specification: Multistate, Multicomponent and
//! Multicompartment Species*, Version 1 Release 1.1.2 (April 2020), by its listed contributors, among
//! them Bastian R. Angermann, Frank Bergmann, Michael L. Blinov and Andreas Dräger; the text is reused
//! with the permission of the SBML Editors, whose attribution is on the [crate root](crate).
//!
//! ## Example
//!
//! ```
//! use biodivine_lib_sbml::core::{SBase, Species};
//! use biodivine_lib_sbml::multi::{MultiSpeciesType, SpeciesFeature};
//! use biodivine_lib_sbml::xml::{
//!     OptionalXmlChild, OptionalXmlProperty, RequiredXmlProperty, XmlSubtype, XmlSupertype,
//! };
//! use biodivine_lib_sbml::Sbml;
//!
//! // A receptor with two binding sites, one unphosphorylated and one phosphorylated.
//! let document = Sbml::read_path("test-inputs/multi/composed-species.sbml").expect("readable");
//! let model = document.model().get().expect("a model");
//! let receptor: Species = model.species().get().expect("species").as_vec().into_iter()
//!     .find(|it| it.id().get().as_str() == "receptor_U_P").expect("the receptor");
//!
//! // The states it states: one feature per component, with the value it is set to.
//! let stated: Vec<SpeciesFeature> = receptor.species_features().get().expect("features").as_vec()
//!     .into_iter().filter_map(|it| it.try_downcast()).collect();
//! assert_eq!(stated.len(), 2);
//! assert_eq!(stated[0].species_feature_type().get().as_str(), "phospho");
//!
//! // Its type is a structure: two instances of one binding site type.
//! let type_id = receptor.species_type().get().expect("a type");
//! let types = model.species_types().get().expect("types").as_vec();
//! let found = types.into_iter().find(|it| it.id().get() == type_id).expect("the type");
//! let composed: MultiSpeciesType = found.downcast();
//! let components = composed.upcast().species_type_instances().get().expect("components");
//! assert_eq!(components.len(), 2);
//! ```
//!
//! ## Rule coverage
//!
//! Which of the package's rules this crate reports, and which it does not, is [the package's row on the
//! coverage page](crate::documentation::package_coverage#package-multi). The row counts more rules than
//! the appendix of the released specification states, because the generator behind it cannot see the
//! comment and strike-out markup the appendix marks rules with; the reference section says which ids
//! those are.
//!
//! ## Gaps
//!
//!  * **Identifiers are not resolved.** Every reference of the package (a component, a feature type, a
//!    binding site, a compartment) is read as an identifier, and the validation layer resolves it only
//!    where the specification states a rule about the target.
//!  * **States are not computed.** [`SpeciesFeature`](crate::multi::SpeciesFeature) says what is set; the
//!    "don't care" reading of a feature type with no matching feature is a property of the package's
//!    semantics that no accessor produces.
//!  * **Four rules of the appendix are not reported**, and eleven ids it no longer states are not rules
//!    at all; the reference section lists both groups by id.
//!
//! ## Where to read next
//!
//! Read [`SpeciesType`](crate::multi::SpeciesType) first: it declares the components, and
//! [`SpeciesFeatureType`](crate::multi::SpeciesFeatureType) declares their states. Then
//! [`SpeciesFeature`](crate::multi::SpeciesFeature) for what one species states, and `is_instance` to tell
//! the two element names of a species type apart. [`crate::core::Species`] is the object it extends, and
//! `examples/multi_example.rs` walks one document and writes a state back.
//!
//! ## Outside this crate
//!
//! The book chapter on the packages of SBML is `biodivine-book/src/sbml/levels-and-packages.md`.
//!
//! ## The rules this module reports
//!
//! ### How the rules are checked
//!
//! Two rules are each half checked by a table and half by the document pass: `multi-21203` and
//! `multi-21405`.
//!
//! describes none of them. `spec-coverage/coverage.md` prints 156 for this package because its
//! generator does not strip comment lines and cannot see the `\st{}` wrapper the struck rules use;
//! the module documentation and the rule-list test use the 151 the appendix states.
//!
//! | what the rules are about | how they are checked |
//! | --- | --- |
//! | the attributes a class permits, and the attributes it requires | the element tables (`ALLOWED_ATTRIBUTES`, `REQUIRED_ATTRIBUTES`) with the rule id in `tag_to_attribute_rule_id`, plus one row of `constants::package_rules` per class for the attributes of the multi namespace it permits (29 rows over 28 rule ids, because `multi-21701` has one row per species reference class) |
//! | the only children a class or a container permits | `ALLOWED_CHILDREN`, with the rule id in `tag_to_allowed_child_rule_id` |
//!
//! | the declaration of the package on the `<sbml>` container | `REQUIRED_ATTRIBUTES` for the root, and the value rows for its two rules |
//! | a rule that needs a view of the whole model | the package's document pass (`crate::multi::validation`), which is the next batch of this module |
//!
//! ### The rules this crate does not report, per id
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
//! semantics that no accessor can produce (Multi Package, Version 1 Release 1.1.2, Section 3.15).\n//!\n### The ids the appendix no longer states\n//!\n//! These eleven ids are struck out or commented out in the appendix of the released specification, so
//! they are not rules of the package and this crate describes none of them. They are listed because
//! the coverage matrix counts some of them, and a reader who compares the two lists should know why.
//!
//! | rule |
//! | --- |
//! | `multi-20804` |
//! | `multi-20905` |
//! | `multi-20906` |
//! | `multi-20908` |
//! | `multi-20909` |
//! | `multi-20910` |
//! | `multi-20911` |
//! | `multi-21001` |
//! | `multi-21002` |
//! | `multi-21003` |
//! | `multi-21004` |
//!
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
