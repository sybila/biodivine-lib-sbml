//! The **Qualitative Models** package (`qual`): species whose level is one of a few discrete values,
//! the transitions that assign those levels, and the terms that decide which value applies.
//!
//! A core SBML model states a concentration for a [`Species`](crate::core::Species); a qualitative
//! model states only that a species is at level 0, 1, ... up to its `maxLevel`, and that a
//! transition raises or lowers its outputs from the levels of its inputs. The package extends
//! [`Model`] with a list of [`QualitativeSpecies`](crate::qual::QualitativeSpecies) and a list of
//! [`Transition`](crate::qual::Transition); a transition carries the
//! [`QualInput`](crate::qual::QualInput)s that influence it, the
//! [`QualOutput`](crate::qual::QualOutput)s whose level it assigns, and the `listOfFunctionTerms`
//! that decide the assigned level: one [`DefaultTerm`](crate::qual::DefaultTerm) with a `resultLevel`
//! and [`FunctionTerm`](crate::qual::FunctionTerm)s whose formula selects which level applies.
//!
//! This page adapts the *SBML Level 3 Package Specification: Qualitative Models*, Version 1 Release
//! 1 (17 May 2013), by Claudine Chaouiya, Sarah M. Keating, Duncan Berenguier, Aurélien Naldi, Denis
//! Thieffry, Martijn P. van Iersel and Tomáš Helikar; the text is reused with the permission of the
//! SBML Editors, whose full attribution is on the [crate root](crate).
//!
//! ## Example
//!
//! ```
//! use biodivine_lib_sbml::qual::{QualInput, QualitativeSpecies, Transition};
//! use biodivine_lib_sbml::xml::{OptionalXmlChild, OptionalXmlProperty, RequiredXmlProperty};
//! use biodivine_lib_sbml::Sbml;
//!
//! // A variant of the specification's phage lambda example.
//! let document = Sbml::read_path("test-inputs/test-qual/basic_example.xml")
//!     .expect("The specification's example is a readable document.");
//! let model = document.model().get().expect("The example has a model");
//!
//! // A qualitative species names its compartment and the level range it may take.
//! let species: QualitativeSpecies = model.qual_species().get().expect("species").get(0);
//! assert_eq!(species.id().get().to_string(), "s_Cl");
//! assert_eq!(species.max_level().get(), Some(2));
//!
//! // The first transition is influenced by two species and assigns the level of one.
//! let transition: Transition = model.transitions().get().expect("transitions").get(0);
//! let input: QualInput = transition.inputs().get().expect("inputs").get(0);
//! assert_eq!(input.qualitative_species().get().to_string(), "s_Cro");
//! assert_eq!(transition.outputs().get().expect("outputs").len(), 1);
//! ```
//!
//! ## Rule coverage
//!
//! Which of the package's rules this crate reports, and which it does not, is [the package's row on
//! the coverage page](crate::documentation::package_coverage#package-qual).
//!
//! The formula of a function term is checked by the same core formula rules as every other formula: the
//! term hands its `math` child to the validation walk, so identifier resolution and arity apply to it.
//!
//! Core rule `10215` admits two identifier classes of this package. One is the `id` of a qualitative
//! species, visible throughout the model. The other is the `id` of an input of the transition that
//! contains the formula, visible only inside that transition: the specification's section on the
//! Input class says "The `id` of the `Input` represents this value and can be used in the `math`
//! element of a `FunctionTerm`".
//!
//! ## Gaps
//!
//!  * **A `qual:id` that collides with another identifier of the model is not reported.** The
//!    specification's own rule for that (`qual-10301`, "General rules about identifiers") has no
//!    implementation: a qualitative species whose `qual:id` is the `id` of a compartment is
//!    reported by no rule of the crate. The core rule 10301 keeps the core identifiers apart;
//!    the package's extension has to compare the `qual:id` of every Qual object against the
//!    identifiers of the whole model at once, which is a document pass of its own (the shape
//!    [`crate::multi`]'s identifier rule takes) rather than a check one element can run.
//!
//! The measurements behind the two facts of the rule coverage section are recorded in
//! `agents/S15/work/census-r8/`, in the workspace this crate is developed in.
//!
//! ## Where to read next
//!
//! Read [`QualitativeSpecies`](crate::qual::QualitativeSpecies) first, then
//! [`Transition`](crate::qual::Transition): everything else hangs off those two objects, and a
//! function term's formula is read as a [`MathNode`](crate::math::MathNode) like any other formula.
//! [`crate::distrib`] is another package that reaches into the MathML layer, and [`crate::req`]
//! states, about an object, that another package changed its mathematics.
//!
//! ## Outside this crate
//!
//! The book chapter on levels and packages is `biodivine-book/src/sbml/levels-versions-and-packages.md`,
//! reading a report is `biodivine-book/src/sbml/validation.md`, formulas are
//! `biodivine-book/src/sbml/formulas.md`.

mod qual_input;
mod qual_output;
mod qualitative_species;
mod terms;
mod transition;
mod validation;

pub use qual_input::{QualInput, Sign, TransitionInputEffect};
pub use qual_output::{QualOutput, TransitionOutputEffect};
pub use qualitative_species::QualitativeSpecies;
pub use terms::{AbstractTerm, DefaultTerm, FunctionTerm};
pub use transition::{get_outputs_from_transition, Transition};
