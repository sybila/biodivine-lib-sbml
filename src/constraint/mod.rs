//! The **Flux Balance Constraints** package (`fbc`, module `constraint`): the gene products and
//! objectives of a constraint-based model, and the flux bounds of its reactions.
//!
//! A metabolic model is often read as a linear program: a steady state in which some objective is
//! maximized or minimized. The package adds what such a model states beyond the reactions themselves:
//! [`GeneProduct`](crate::constraint::GeneProduct)s and the [`GeneProductAssociation`](crate::constraint::GeneProductAssociation) that says which reactions a gene enables, the
//! [`Objective`](crate::constraint::Objective)s and their [`FluxObjective`](crate::constraint::FluxObjective)s, the `fbc:lowerFluxBound` and `fbc:upperFluxBound`
//! attributes a reaction carries, and the `fbc:charge` and `fbc:chemicalFormula` of a species. The
//! last two are the reason [`FbcReaction`](crate::constraint::FbcReaction) and [`FbcSpecies`](crate::constraint::FbcSpecies) exist: they are views of a core
//! [`Reaction`](crate::core::Reaction) and [`Species`](crate::core::Species), reached through a cast.
//!
//! This page adapts the *SBML Level 3 Package Specification: Flux Balance Constraints (`fbc')*,
//! Version 3 Release 1, by Brett G. Olivier, Frank T. Bergmann, Sarah Keating and Matthias König. The
//! objects here are the **Version 2** element set, which is the schema the crate writes with; the text
//! is reused with the permission of the SBML Editors, whose full attribution is on the [crate root](crate).
//!
//! ## Example
//!
//! ```
//! use biodivine_lib_sbml::constraint::{FbcReaction, FbcType, GeneProduct, Objective};
//! use biodivine_lib_sbml::core::Reaction;
//! use biodivine_lib_sbml::xml::{
//!     OptionalXmlChild, OptionalXmlProperty, RequiredXmlChild, RequiredXmlProperty, XmlSupertype,
//! };
//! use biodivine_lib_sbml::Sbml;
//!
//! // The package's own example: a genome-scale model with genes, bounds and two objectives.
//! let document = Sbml::read_path("test-inputs/test-fbc/example_fbc.xml")
//!     .expect("The example is a readable document.");
//! let model = document.model().get().expect("The example has a model");
//!
//! // An objective says whether it is maximized, and which reaction coefficients it sums.
//! let objective: Objective = model.objectives().get().expect("objectives").get(0);
//! assert_eq!(objective.bound_type().get(), FbcType::Maximize);
//! assert!(objective.flux_objectives().get().len() > 0);
//!
//! // A gene product carries the gene's label; a reaction's flux is bounded by two parameters.
//! let gene: GeneProduct = model.gene_products().get().expect("gene products").get(0);
//! assert_eq!(gene.label().get(), "b3670");
//! let reaction: Reaction = model.reactions().get().expect("reactions").get(0);
//! let bounded: FbcReaction = reaction.try_downcast().expect("a reaction of an FBC model");
//! assert!(bounded.lower_flux_bound().get().is_some());
//! ```
//!
//! ## Rule coverage
//!
//! Which of the package's rules this crate reports, and which it does not, is [the package's row on
//! the coverage page](crate::documentation::package_coverage#package-fbc). One thing about that row is
//! worth knowing before reading it: the rule appendix in the specification checkout belongs to the
//! Version 3 sources, and the three versions share their rule ids, so a count of reported ids mixes
//! versions. Version 3 itself is [a row of its own](crate::documentation::package_coverage#package-fbc-version-3).
//!
//! ## Gaps
//!
//!  * **Version 1's flux bounds are not typed.** A Version 1 document states `fbc:fluxBound` objects in
//!    a `listOfFluxBounds`; this module has no type for them, so they are read as raw
//!    [`XmlElement`]s while the rest of a Version 1 document is read as it is. The rules of the
//!    construct are still checked: the attribute set of the container (`fbc-20205`) is reported by
//!    the package's document pass (`src/constraint/validation`), which is also what reaches a
//!    container the type check cannot, and the identifier-union rule `fbc-10301` collects a flux
//!    bound's `fbc:id` (`src/constraint/validation/document.rs` states why).
//!  * **Version 3 is not typed at all.** Its user-defined constraints are described in prose only, and
//!    the specification checkout has no schema for them, so a document that uses them is readable
//!    through the XML layer and has no typed objects here. They are also the elements whose
//!    attribute sets this crate does not police: `listOfUserDefinedConstraints` (`fbc-20214`),
//!    `userDefinedConstraint` (`fbc-21403`), `userDefinedConstraintComponent` (`fbc-21303`),
//!    `listOfUserDefinedConstraintComponents` (`fbc-21409`), `listOfKeyValuePairs` (two rules,
//!    `fbc-201508` requiring `fbc:xmlns` and `fbc-21509` stating the core half) and `keyValuePair`
//!    (`fbc-21503`) have no element-table row, and the package-attribute table states a class's
//!    *package* half only next to an element table that states its core half. `fbc:fluxBound`
//!    (`fbc-20403` in Version 1 and Version 2, retired in Version 3) is in the same position: the
//!    corpus's four documents for it stay missed until the element has a table row and a check for
//!    the half the type check cannot reach.
//!  * **The data type of `fbc:charge` depends on the package version.** Flux Balance Constraints
//!    Version 1 and Version 2 state an integer (`fbc-20302`) and Version 3 a `double` (`fbc-20304`,
//!    whose appendix retires 20302), so the check the crate reports is the Version 3 one, on the
//!    documents that bind Version 3; the Version 1 and Version 2 integer rule is not checked (the
//!    value-rule table of `constants::package_value_rules` states the reach a row has).
//!
//! ## Where to read next
//!
//! Read [`Objective`](crate::constraint::Objective) first, then [`GeneProductAssociation`](crate::constraint::GeneProductAssociation): they are the two things a constraint-based
//! model says beyond its reactions. [`FbcReaction`](crate::constraint::FbcReaction) and [`FbcSpecies`](crate::constraint::FbcSpecies) are the casts of the core
//! objects, and [`crate::extension`] is how a package outside this crate declares such a view.
//! [`crate::layout`] is the package that draws what the model computes, and [`crate::core`] is the
//! object model every package extends.
//!
//! ## Outside this crate
//!
//! The book chapter on the packages of SBML is `biodivine-book/src/sbml/levels-versions-and-packages.md`, and
//! reading a validation report is `biodivine-book/src/sbml/validation.md`.

mod association;
mod fbc_reaction;
mod fbc_species;
mod flux_objective;
mod gene_product;
mod gene_product_association;
mod objective;
pub(crate) mod validation;

pub use association::{And, Association, GeneProductRef, Or};
pub use fbc_reaction::FbcReaction;
pub use fbc_species::FbcSpecies;
pub use flux_objective::FluxObjective;
pub use gene_product::GeneProduct;
pub use gene_product_association::GeneProductAssociation;
pub use objective::FbcType;
pub use objective::Objective;

#[cfg(test)]
mod tests {
    use crate::constraint::association::GeneProductRef;
    use crate::constraint::FbcReaction;
    use crate::core::SId;
    use crate::validation::RuleKind;
    use crate::xml::{OptionalXmlChild, RequiredXmlProperty, XmlSupertype};
    use crate::Sbml;

    #[test]
    fn basic_test() {
        let doc = Sbml::read_path("test-inputs/test-fbc/example_fbc.xml");
        // The example also binds the Hierarchical Model Composition package, which this crate does
        // not type, so it reports the `unmodelled-package` library lint. This test is about the FBC
        // object model, so it asks for the specification rules and nothing else.
        assert!(!doc
            .as_ref()
            .unwrap()
            .validate()
            .unwrap()
            .iter()
            .any(|issue| issue.kind() == RuleKind::SpecRule));

        let reactions = doc
            .unwrap()
            .model()
            .get()
            .unwrap()
            .reactions()
            .get()
            .unwrap();

        let r1: FbcReaction = reactions.get(0).try_downcast().unwrap();
        let r2: FbcReaction = reactions.get(1).try_downcast().unwrap();

        let gene_product_ref1 = r1
            .gene_product_association()
            .get()
            .unwrap()
            .gene_product_ref()
            .get()
            .unwrap();
        let and2 = r2
            .gene_product_association()
            .get()
            .unwrap()
            .and()
            .get()
            .unwrap();

        assert_eq!(
            gene_product_ref1.gene_product().get(),
            SId::try_from("g1").unwrap()
        );

        let gene_product2_1: GeneProductRef = and2.get(0).try_downcast().unwrap();
        let gene_product2_2: GeneProductRef = and2.get(1).try_downcast().unwrap();

        assert_eq!(
            gene_product2_1.gene_product().get(),
            SId::try_from("g1").unwrap()
        );
        assert_eq!(
            gene_product2_2.gene_product().get(),
            SId::try_from("g4").unwrap()
        );
    }
}
