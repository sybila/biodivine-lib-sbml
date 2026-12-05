//! The core object model of SBML Level 3 Version 2: the [`Model`] of a document, and the compartments,
//! species, parameters, reactions, rules, events and function definitions it contains.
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
//! ```
//! use biodivine_lib_sbml::core::{SBase, Species};
//! use biodivine_lib_sbml::xml::{OptionalXmlChild, OptionalXmlProperty, RequiredXmlProperty};
//! use biodivine_lib_sbml::Sbml;
//!
//! // A biochemical model: one model, its compartments, species and reactions.
//! let document = Sbml::read_path("test-inputs/cholesterol_metabolism_and_atherosclerosis.xml")
//!     .expect("The model is a readable document.");
//! let model = document.model().get().expect("The document has a model");
//! assert!(model.id().get().is_some());
//!
//! // A species names the compartment it is in; every one of these is an `SBase` object.
//! let species: Species = model.species().get().expect("species").get(0);
//! let compartment = species.compartment().get().to_string();
//! assert!(model.compartments().get().expect("compartments").len() > 1);
//!
//! // A reaction names its reactants, its products and the formula that governs it.
//! let reaction = model.reactions().get().expect("reactions").get(0);
//! assert!(reaction.kinetic_law().get().is_some());
//! println!("the first species of {} lives in {compartment}", model.id().get().unwrap());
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
//! ## Gaps
//!
//!  * **Level 1 is not modelled.** A Level 1 document is read, and named by the `unmodelled-level`
//!    lint: it has no object model here and no rule set, because the standard ships no
//!    machine-readable rule list for it.
//!  * **`notes` and `annotation` are opaque.** They are handed out as raw
//!    [`XmlElement`]s, because their content is XHTML, RDF or another tool's
//!    format, which is not the SBML object model.
//!
//! ## Where to read next
//!
//! Read [`SBase`] first: it is where the shared attributes and children are documented, and every other
//! type of this module adds only what the specification adds. Then read [`Model`] for the lists a
//! document is made of, and [`Species`](crate::core::Species) or
//! [`Reaction`](crate::core::Reaction) for the objects themselves. A formula is read through
//! [`MathNode`](crate::math::MathNode) and the XML layer is [`crate::xml`]; a package written outside
//! this crate builds on these objects through [`crate::extension`].
//!
//! ## Outside this crate
//!
//! The book's tour of the object model is `biodivine-book/src/sbml/the-object-model.md`, the first reading
//! of a document is `biodivine-book/src/sbml/what-is-sbml.md`, and the formulas are
//! `biodivine-book/src/sbml/formulas.md`.

mod compartment;
mod constraint;
mod event;
mod function_definition;
mod initial_assignment;
mod model;
mod parameter;
mod reaction;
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
