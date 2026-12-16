//! Defines [`Model`], [`Species`], [`Compartment`], [`FunctionDefinition`] and other data objects
//! prescribed by the SBML core specification.
//!
//! ## Overview
//!
//! The objects of this module are the ones every SBML document has in common. Each element type here
//! derives from [`SBase`], which is where the attributes and children all of them share live: an `id`
//! and a `name`, a `metaid`, an `sboTerm`, and the `notes` and `annotation` children. A Level 3 package
//! adds objects of its own on top of these, so this module is also the starting point for reading one.
//!
//! This page adapts *The Systems Biology Markup Language (SBML): Language Specification for Level 3
//! Version 2 Core*, Release 2 (29 March 2019), by Michael Hucka (Chair) and the other SBML Editors; the
//! text is reused with the permission of the SBML Editors, whose full attribution is on the
//! [crate root](crate).
//!
//! ## Example
//!
//! Follow a species to its compartment and inspect the reaction that consumes it.
//!
//! ```rust
//! use biodivine_lib_sbml::core::{SBase, SimpleSpeciesReference, Species};
//! use biodivine_lib_sbml::xml::{OptionalXmlChild, OptionalXmlProperty, RequiredXmlProperty};
//! use biodivine_lib_sbml::Sbml;
//!
//! let document = Sbml::read_str(r#"
//! <sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
//!   <model id="metabolism">
//!     <listOfCompartments>
//!       <compartment id="cell" constant="true"/>
//!       <compartment id="medium" constant="true"/>
//!     </listOfCompartments>
//!     <listOfSpecies>
//!       <species id="glucose" compartment="cell" initialAmount="5" constant="false"
//!                hasOnlySubstanceUnits="true" boundaryCondition="false"/>
//!     </listOfSpecies>
//!     <listOfReactions>
//!       <reaction id="consumption" reversible="false">
//!         <listOfReactants><speciesReference species="glucose" constant="true"/></listOfReactants>
//!         <kineticLaw>
//!           <math xmlns="http://www.w3.org/1998/Math/MathML"><ci>glucose</ci></math>
//!         </kineticLaw>
//!       </reaction>
//!     </listOfReactions>
//!   </model>
//! </sbml>"#).unwrap();
//! # assert!(document.validate().unwrap().is_empty());
//! let model = document.model().get().expect("The document has a model");
//! assert_eq!(model.id().get().unwrap().as_str(), "metabolism");
//!
//! // A species refers to its compartment by identifier.
//! let species: Species = model.species().get().expect("species").get(0);
//! assert_eq!(species.compartment().get().as_str(), "cell");
//! assert_eq!(model.compartments().get().unwrap().len(), 2);
//!
//! // A reaction names its reactants, its products and the formula that governs it.
//! let reaction = model.reactions().get().expect("reactions").get(0);
//! let reactant = reaction.reactants().get().unwrap().get(0);
//! assert_eq!(reactant.species().get(), species.id().get());
//! assert!(reaction.kinetic_law().get().is_some());
//! ```
//!
//! ## Where this page sits
//!
//! [The specification page](crate::documentation::specification) maps the standard onto this crate and
//! says which module implements which part of it. The rules this crate reports for the core are on
//! [the rule coverage page](crate::documentation::rule_coverage) by rule id. The Level 2 and Level 3
//! Version 1 documents the crate reads are the same model with the deltas those versions define,
//! rather than a second object model; [the design page](crate::documentation::design) explains why.
//!
//! ## The class diagrams
//!
//! Nine pages of this documentation show a class diagram: [`SBase`], the seven core classes that have
//! one (`Model`, `FunctionDefinition`, `UnitDefinition`, `AbstractRule`, `Constraint`, `Reaction` and
//! `Event`) and the document element ([`Sbml`]). Each figure is the specification's own, reproduced from
//! its source - the container figure is the one that is redrawn rather than copied, from the TikZ source
//! the specification draws it with - so each shows *the specification's* model rather than this crate's
//! API. Three differences between the two are systematic, and none of them is visible in a figure:
//!
//!  * **A `ListOfX` class is not a type here.** `listOfSpecies`, for instance, is the
//!    [`XmlList`](crate::xml::XmlList) that [`Model::species`] returns, so there is no object of its
//!    own between a parent and its children.
//!  * **`{ use = "required" }` is not a property of the type.** An attribute the figure marks
//!    required is read by a [`RequiredSbmlProperty`](crate::xml::RequiredSbmlProperty) accessor, and
//!    whether it is required follows the document's level and version: the base sets are
//!    `REQUIRED_ATTRIBUTES` (`src/constants/element.rs`), each version's difference from them is the
//!    row of `REQUIRED_ATTRIBUTE_DELTAS` that `required_attributes()` (`src/constants/deltas.rs`)
//!    applies, and the validation walk reports a missing required attribute before any typed read of
//!    the element happens, while a level that makes the attribute optional answers with the
//!    specification's default.
//!  * **`Notes`, `Annotation` and `Message` are not classes here.** They are opaque children, as the
//!    *Gaps* section below says of `notes`, `annotation` and `message`.
//!
//! ## Gaps
//!
//!  * **Level 1 is not modelled.** A Level 1 document is read, and named by the `unmodelled-level`
//!    lint: it has no object model here and no rule set, because the standard ships no
//!    machine-readable rule list for it.
//!  * **`notes`, `annotation` and `message` are opaque.** They are handed out as raw
//!    [`XmlElement`]s, because their content is XHTML, RDF or another tool's
//!    format, which is not the SBML object model. The figures draw them as the classes `Notes`,
//!    `Annotation` and `Message`.
//!
//! ## Resolving references
//!
//! The SBML specification types a reference attribute as `SIdRef` (or `UnitSIdRef`): its value is
//! the identifier of another object of the same model, such as the compartment of a species or the
//! species of a species reference. This crate reads such an attribute as an `SId`, which is the
//! value, and two methods of the property turn the value into the object:
//!
//! * `resolve::<T>()` returns the object of type `T` that the reference names. The caller states
//!   the type, because the accessor alone does not always know it: `Rule::variable` may name a
//!   compartment, a species, a parameter or a species reference, and `layout:reference` may name
//!   almost anything. Asking for the type also selects the identifier space, so
//!   `parameter.units().resolve::<UnitDefinition>()` finds a unit definition even where a species
//!   carries the same identifier (`UnitSId` and `SId` are separate namespaces).
//! * `resolve_element()` returns the element the reference names, whatever its type, in the `SId`
//!   namespace of the model. It is the answer for a reference whose target class is not fixed; the
//!   caller then asks the element what it is (for example with
//!   `SbmlObject::matches_element`).
//!
//! Both are defined on [`OptionalSbmlProperty`](crate::xml::OptionalSbmlProperty) and
//! [`RequiredSbmlProperty`](crate::xml::RequiredSbmlProperty) of `SId`, the type every reference
//! accessor of the crate returns. Both answer `None` for an attribute that is not
//! set, and for a reference that names nothing, which is what a validation rule reports.
//!
//! ### Scope
//!
//! A reference is resolved in the model that contains the attribute: the nearest enclosing core
//! `<model>`, or `<comp:modelDefinition>` for an object of a model definition. The `SId` namespace
//! is per model, so two models of one document (the main model and a definition, or two
//! definitions) may use one identifier for different objects, and a reference of one of them never
//! resolves to the other. That holds even for a document that writes a model definition inside
//! the main `<model>` rather than in the `<sbml>` container: the search does not enter a nested
//! model. An attribute outside every model resolves nothing.
//!
//! Within the model, [`resolve_element`](crate::xml::OptionalSbmlProperty::resolve_element) skips
//! the objects whose identifiers belong to a namespace of their own: unit definitions (`UnitSId`),
//! local parameters (scoped to their kinetic law, and never the target of a reference attribute)
//! and Hierarchical Model Composition ports (`PortSId`). It is therefore not the lookup for a unit
//! reference, which `resolve::<UnitDefinition>()` answers. `resolve::<T>()` searches the identifier
//! space of `T`, so it finds a unit definition or a port when asked for one; it never returns a
//! local parameter, because two kinetic laws of a model may use the same local identifier and a
//! model-wide search has no single answer. Notes, annotations and other free-form content are
//! never searched.
//!
//! ### What this does not resolve
//!
//! References whose target is not an object of the same model are out of scope, and resolving
//! them answers `None` or an object of the wrong model: the `modelRef` of a `comp:submodel` and a
//! `comp:externalModelDefinition` (a model definition of the document, or of another file), the
//! `idRef`, `portRef` and `metaIdRef` chain of a `comp:sBaseRef` (resolved against a submodel's
//! model), and identifiers that the Multi package scopes to a species type. A `metaIdRef` names a
//! `metaid` rather than an `id`, so it is not an `SId` property either.
//!
//! ## Where to read next
//!
//! Read [`SBase`] first: it is where the shared attributes and children are documented, and every other
//! type of this module adds only what the specification adds. Then read [`Model`] for the lists a
//! document is made of, and [`Species`] or
//! [`Reaction`] for the objects themselves. A formula is read through
//! [`MathNode`](crate::math::MathNode) and the XML layer is [`crate::xml`]; a package written outside
//! this crate builds on these objects through [`crate::extension`].

// The names the documentation above links to without a path, imported for the documentation build
// alone (see the comment on the `#[cfg(doc)]` imports of `src/lib.rs`).
#[cfg(doc)]
use crate::{xml::XmlElement, Sbml};

mod compartment;
mod constraint;
mod event;
mod function_definition;
mod initial_assignment;
mod model;
mod parameter;
mod reaction;
pub(crate) mod reference;
mod rule;
pub(crate) mod sbase;
mod species;
mod unit;
mod unit_definition;
pub(crate) mod validation;

pub use compartment::Compartment;
pub use constraint::Constraint;
pub use event::{Delay, Event, EventAssignment, Priority, Trigger};
pub use function_definition::FunctionDefinition;
pub use initial_assignment::InitialAssignment;
pub use model::Model;
pub use parameter::Parameter;
pub use reaction::{
    KineticLaw, LocalParameter, ModifierSpeciesReference, Reaction, SimpleSpeciesReference,
    SpeciesReference,
};
pub use rule::{AbstractRule, AlgebraicRule, AssignmentRule, RateRule, Rule, RuleTypes};
pub use sbase::MetaId;
pub use sbase::SBase;
pub use sbase::SId;
pub use sbase::SboTerm;
pub use species::Species;
pub use unit::{BaseUnit, Unit};
pub use unit_definition::UnitDefinition;
