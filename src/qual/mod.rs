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
//! The identifiers of the package are one namespace with the core identifiers of the model: rule
//! `qual-10301` extends the core rule 10301 to the `qual:id` of a qualitative species, a
//! transition, an input and an output. The crate reports a collision from a document pass
//! (`src/qual/validation`), which walks the model's elements in document order and compares every
//! identifier against every other at once - a check one element cannot run, because the object a
//! `qual:id` collides with is never the element the check stands on. The pass reports the later
//! element of the pair, the same choice the core walk makes, and reports nothing for a collision
//! of two core identifiers, which the core walk already owns.
//!
//! Every container of the package states its attribute set in one sentence that names both the Core
//! and the Qualitative Models namespaces (`qual-20205` and `qual-20206` for the two lists of a
//! model, `qual-20410` to `qual-20412` for the three of a transition): each "may have the optional
//! attributes `metaid` and `sboTerm`" and permits nothing else from either namespace. The element
//! tables state the Core half — the containers' rows permit those two core attributes alone, so a
//! stray core `id` or `name` is reported under the container's own rule — and the package half is
//! stated by one row of the package-attribute table per container and per class: no attribute of
//! the package at all on a container, and the class's own list (`qual:id`, `qual:name`, …) on a
//! `<qualitativeSpecies>`, a `<transition>`, an `<input>`, an `<output>`, a `<defaultTerm>` and a
//! `<functionTerm>` (`qual-20303`, `-20403`, `-20503`, `-20603`, `-20703`, `-20803`).
//!
//! A *class* states its set in two rules rather than one - "A `QualitativeSpecies` object may have
//! the optional SBML Level 3 Core attributes `metaid` and `sboTerm`. No other attributes from the
//! SBML Level 3 Core namespaces are permitted on a `QualitativeSpecies`" (`qual-20301`) and the
//! Qualitative Models half above (`qual-20303`) - and both are reported, for all six classes. The
//! Core half is the class's `ALLOWED_ATTRIBUTES` row, which names `metaid` and `sboTerm` and
//! nothing else of the Core: a class of this package carries a `qual:id` and no Core `id`, so the
//! row is written out by hand rather than built from `extended_sbase_attributes!` (whose four names
//! include the Core `id` and `name`), and the whitelist check is what reports those two under the
//! Core-half rule. The package half is the class's row of the package-attribute table, under the
//! package-half rule. Every container rule and all twelve class rules are compared, which is what
//! `type_check::tag_to_attribute_rule_id` answering per (element, attribute) - the way the Layout and
//! Multi rows do - bought: a stray Core attribute was answered under the package-half id before.
//!
//! The measurements behind the facts of the rule coverage section are the corpus parity
//! snapshots of `scripts/full-corpus-baseline/`, which `scripts/full_corpus_parity.sh` re-derives,
//! and the per-rule table of `scripts/corpus_census.py --baseline --by-rule` summarizes.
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
pub(crate) mod validation;

pub use qual_input::{QualInput, Sign, TransitionInputEffect};
pub use qual_output::{QualOutput, TransitionOutputEffect};
pub use qualitative_species::QualitativeSpecies;
pub use terms::{AbstractTerm, DefaultTerm, FunctionTerm};
pub use transition::{get_outputs_from_transition, Transition};
