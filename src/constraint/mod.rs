//! The **FBC** (Flux Balance Constraints) package: [`GeneProduct`], [`Objective`], the flux bounds
//! of a reaction and the gene-product association of FBC Version 2.
//!
//! ## Overview
//!
//! A metabolic model is often read as a linear program: a steady state in which some objective is
//! maximized or minimized. The package adds what such a model states beyond the reactions themselves:
//! [`GeneProduct`]s and the [`GeneProductAssociation`] that says which reactions a gene enables, the
//! [`Objective`]s and their [`FluxObjective`]s, the `fbc:lowerFluxBound` and `fbc:upperFluxBound`
//! attributes a reaction carries, and the `fbc:charge` and `fbc:chemicalFormula` of a species. The
//! last two are the reason [`FbcReaction`] and [`FbcSpecies`] exist: they are views of a core
//! [`Reaction`](crate::core::Reaction) and [`Species`](crate::core::Species), reached through a cast.
//!
//! This page adapts the *SBML Level 3 Package Specification: Flux Balance Constraints (`fbc')*,
//! Version 3 Release 1, by Brett G. Olivier, Frank T. Bergmann, Sarah Keating and Matthias König. The
//! objects here are the **Version 2** element set, which is the schema the crate writes with; the text
//! is reused with the permission of the SBML Editors, whose full attribution is on the [crate root](crate).
//!
//! ## Example
//!
//! Read the objective, a gene product and the lower bound on a reaction.
//! [Related SBML model](https://github.com/sybila/biodivine-lib-sbml/blob/main/test-inputs/test-fbc/example_fbc.xml)
//!
//! ```rust
//! use biodivine_lib_sbml::constraint::{FbcReaction, FbcType, GeneProduct, Objective};
//! use biodivine_lib_sbml::core::Reaction;
//! use biodivine_lib_sbml::xml::{
//!     OptionalXmlChild, OptionalXmlProperty, RequiredXmlChild, RequiredXmlProperty, XmlSupertype,
//! };
//! use biodivine_lib_sbml::Sbml;
//!
//! let document = Sbml::read_str(r#"
//! <sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"
//!       xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2" fbc:required="false">
//!   <model fbc:strict="false">
//!     <listOfCompartments><compartment id="cell" constant="true"/></listOfCompartments>
//!     <listOfSpecies>
//!       <species id="S" compartment="cell" constant="false"
//!                hasOnlySubstanceUnits="false" boundaryCondition="false"/>
//!     </listOfSpecies>
//!     <listOfParameters><parameter id="zero" constant="true" value="0"/></listOfParameters>
//!     <listOfReactions>
//!       <reaction id="uptake" reversible="false" fbc:lowerFluxBound="zero">
//!         <listOfProducts><speciesReference species="S" constant="true"/></listOfProducts>
//!       </reaction>
//!     </listOfReactions>
//!     <fbc:listOfObjectives fbc:activeObjective="growth">
//!       <fbc:objective fbc:id="growth" fbc:type="maximize">
//!         <fbc:listOfFluxObjectives>
//!           <fbc:fluxObjective fbc:reaction="uptake" fbc:coefficient="1"/>
//!         </fbc:listOfFluxObjectives>
//!       </fbc:objective>
//!     </fbc:listOfObjectives>
//!     <fbc:listOfGeneProducts>
//!       <fbc:geneProduct fbc:id="gene" fbc:label="abc"/>
//!     </fbc:listOfGeneProducts>
//!   </model>
//! </sbml>"#).unwrap();
//! # assert!(document.validate().unwrap().is_empty());
//! let model = document.model().get().expect("The example has a model");
//!
//! // An objective says whether it is maximized, and which reaction coefficients it sums.
//! let objective: Objective = model.objectives().get().expect("objectives").get(0);
//! assert_eq!(objective.bound_type().get(), FbcType::Maximize);
//! assert_eq!(objective.flux_objectives().get().len(), 1);
//!
//! // A gene product carries a label. A flux bound refers to a parameter.
//! let gene: GeneProduct = model.gene_products().get().expect("gene products").get(0);
//! assert_eq!(gene.label().get(), "abc");
//! let reaction: Reaction = model.reactions().get().expect("reactions").get(0);
//! let bounded: FbcReaction = reaction.try_downcast().expect("a reaction of an FBC model");
//! assert_eq!(bounded.lower_flux_bound().get().unwrap().as_str(), "zero");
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
//! Two kinds of check read a document of *any* published version of the package rather than only a
//! Version 2 one, and the split between them and the rest is the one
//! [`Sbml::declares_modelled_package`](crate::Sbml::declares_modelled_package) states:
//!
//!  * the **value rules** of the package's attributes (`crate::constants::package_value_rules`), and
//!    with them the two rules that read more than one attribute of an element - a flux objective's
//!    coefficient (`fbc-20608`) and the quadratic-objective rule (`fbc-20650`) - which the package's
//!    document pass reports for the same reason: a value rule is bound by the version the document's
//!    own appendix states it in, and no version of the package changes what a `double` is;
//!  * the **cross-element rules** of the object walk - a bound names a parameter that exists
//!    (`fbc-20705`, `fbc-20706`), the bounds of a strict model are set, constant, valued, finite and
//!    ordered (`fbc-20707` to `fbc-20713`), a strict model's species references are constant, finite
//!    and not initial-assignment targets (`fbc-20714` to `fbc-20716`), and a gene-product reference
//!    names a gene product that exists (`fbc-20908`). Each of them is one sentence in every published
//!    version, and each reads an attribute of one object and an object of another class;
//!  * the two reference rules of the **document walk** - an `fbc:activeObjective` names an existing
//!    `Objective` (`fbc-20208`) and a flux objective's `fbc:reaction` names an existing `Reaction`
//!    (`fbc-20606`) - for the same reason the attribute-set rules below are its: the documents of
//!    both rules bind all three published versions, and the typed walk hands out no typed view of a
//!    class of a version this crate does not model;
//!  * the **attribute-set rules of the classes** as the package's element walk states them, for
//!    the seven classes whose set is the same sentence in every version: a stray Core attribute on
//!    an `objective`, a `fluxObjective`, a `geneProductRef`, a `geneProduct`, a
//!    `geneProductAssociation`, a `GeneAnd` or a `GeneOr` is reported under the class's Core-half
//!    rule (`fbc-20501`, `-20601`, `-20901`, `-21201`, `-20801`, `-21001`, `-21101`), a missing
//!    required package attribute under its package-half rule (`fbc-20503`, `-20603`, `-20903`,
//!    `-21203` - the three association classes state no required attribute in any version), and
//!    both on the documents of every version. The Core half is the class's `ALLOWED_ATTRIBUTES`
//!    row, which names `metaid` and `sboTerm` and nothing else of the Core - these classes carry
//!    an `fbc:id` and no Core `id` - so the rows are written out by hand, and the whitelist check
//!    is what reports the Core `id` and `name` under the Core-half rule. The typed walk cannot ask
//!    the question of a class of a version it does not model - it hands out no typed view of one -
//!    so `constraint::validation`'s element walk asks it of the elements instead.
//!
//! The **content model and the requirements** are the other side of that split and stay with the
//! modelled version: a Version 1 or Version 3 document is not reported for a child or an attribute
//! that version does not have. The one requirement a version *changes* is Version 3's
//! `fbc:variableType` on a `fluxObjective`, which the crate's required row does not carry, so a
//! Version 3 document that omits it is not reported.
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
//! Read [`Objective`] first, then [`GeneProductAssociation`]: they are the two things a constraint-based
//! model says beyond its reactions. [`FbcReaction`] and [`FbcSpecies`] are the casts of the core
//! objects, and [`crate::extension`] is how a package outside this crate declares such a view.
//! [`crate::layout`] is the package that draws what the model computes, and [`crate::core`] is the
//! object model every package extends.
//!
//! ## Outside this crate
//!
//! The book chapter on the packages of SBML is `biodivine-book/src/sbml/levels-versions-and-packages.md`, and
//! reading a validation report is `biodivine-book/src/sbml/validation.md`.

// The names the documentation above links to without a path, imported for the documentation build
// alone (see the comment on the `#[cfg(doc)]` imports of `src/lib.rs`).
#[cfg(doc)]
use crate::xml::XmlElement;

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

    /// The FBC example document reports no specification rule, and its two gene product
    /// associations are readable through the typed view: a single `geneProductRef` and an `and` of
    /// two refs.
    ///
    /// A failure here means either that the example stopped being clean, so that the object-model
    /// walk below it is no longer exercised, or that the downcasts no longer reach the FBC classes.
    #[test]
    fn the_fbc_example_has_no_specification_issue_and_its_associations_are_readable() {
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
