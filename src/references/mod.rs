//! Identifier references: the static table, the scan and the rename.
//!
//! SBML documents are built from identifiers: a species names its compartment, a reaction
//! references its species, a formula names the species it consumes, a glyph points at the object
//! it draws, and a composition names the objects a submodel replaces. This module is the crate's
//! statement about those references in one place:
//!
//!  * [`crate::references::table::REFERENCE_TABLE`] and [`crate::references::table::find_entry`] - the static table: one row per reference attribute
//!    of the typed object model, saying what the attribute may name and who says so. The table
//!    is derived from, and reconciled with, the validator's own reference checks: every row that
//!    the crate's validator resolves cites the rule ids it is resolved under, and the module's
//!    agreement test proves per row that a document breaking the reference is reported under the
//!    cited id and a document keeping it is not. The table is what the WASM binding layer's
//!    manifest reads for its `refTargets` (workbench task A4):
//!    [`crate::references::table::find_entry`] answers "what may `Species.compartment` name", and the
//!    answer's `targets` is the `refTargets` list.
//!  * [`crate::references::scan::references_to`] and [`crate::references::scan::references_to_metaid`] - the scan: every site of a model that
//!    refers to one identifier, including the `<ci>` occurrences in formulas that name the model's
//!    object (not the ones a `lambda` or a local parameter shadows) and the composition references
//!    of the `comp` package. The scan keeps to the model it is given - a `<comp:modelDefinition>`
//!    is a model of its own, with its own `SId` namespace, the same scope
//!    [`resolve`](crate::xml::OptionalSbmlProperty::resolve) uses - except for the `comp` chain
//!    references, which are listed wherever they sit, and the `metaid` scan, which is
//!    document-wide.
//!  * [`crate::references::rename::rename_sid`] and [`crate::references::rename::rename_metaid`] - the rename: change a declaration and every
//!    reference to it in one call, or none of them.
//!  * [`crate::references::identifiers`] - the identifier syntax and use: [`crate::references::is_sid`],
//!    [`crate::references::is_unit_sid`], [`crate::references::is_xml_id`] and
//!    [`crate::references::is_sbo_term`] (plus [`crate::references::is_known_sbo_term`]) for the
//!    syntax of a value, and [`crate::references::is_sid_free`], [`crate::references::is_unit_sid_free`]
//!    and [`crate::references::is_metaid_free`] for whether a value is already taken in a model
//!    (or a `comp` model definition), with [`crate::references::suggest_free_sid`] proposing a
//!    free identifier from a base name. The taken checks use the rename's identifier-space
//!    classification, so a unit definition, a local parameter and a `comp` port do not make an
//!    `SId` taken.
//!
//! # How the table was reconciled with the validator
//!
//! The validator resolves references in several places, each with its own shape: the core
//! reference family of `src/core/validation/reference_rules.rs`, the shared `check_reference`
//! family of the Qualitative Models, Layout and Flux Balance Constraints packages, the
//! distributions pass, the dynamic-structures pass, the Multi pass, and the Arrays pass (which
//! resolves the core `SIdRef` pairs the specification's `arrays-20114` names for its own
//! `arrays-20115`/`arrays-20303` rules). None of them publishes its pairs as data. The table
//! therefore does not try to be generated from the validator; it **cites its basis per row**
//! ([`crate::references::table::ReferenceBasis`]) and the agreement test of this module's `tests`
//! holds the two together:
//!
//!  * a [`crate::references::table::ReferenceBasis::Checked`] row names the rule ids under which the crate resolves the
//!    reference. The test asserts every such id is in [`crate::validation::RuleSet::CORE`],
//!    and for each package family it builds a document that breaks every reference of the family
//!    and one that keeps them, and asserts the cited rules fire and do not fire - so a row whose
//!    validator counterpart moved or disappeared fails the test;
//!  * the core `SIdRef` pairs have a second counterpart the test uses: the Arrays pass reads the
//!    list `SIDREF_ATTRIBUTES` (the pairs the specification's `arrays-20114` names) and resolves
//!    their values for its own rules; the test asserts every pair of that list is a `Checked`
//!    row of the table. The table's only core `SId` row beyond that list is the
//!    `modifierSpeciesReference` pair, also `Checked` under `21111`;
//!  * a [`crate::references::table::ReferenceBasis::SpecRule`] row cites the specification rule whose sentence states the
//!    reference without the crate resolving it, and a [`crate::references::table::ReferenceBasis::SpecRequirement`] row
//!    states the requirement in words (the pairs the crate does not resolve and whose rule id
//!    its documentation does not cite, so no id is cited).
//!
//! # What the table covers, and what it does not
//!
//! The table covers every reference attribute of the typed object model whose target the crate's
//! documentation or the specification's rule text names: the core classes, and the `arrays`,
//! `comp`, `distrib`, `dyn`, `fbc`, `groups`, `layout`, `multi` and `qual` packages. The module's
//! test derives the coverage figures (the row count, the per-package counts, the count of rows
//! the validator resolves) from the table itself, so the figures below cannot drift:
//!
//! The table has **104 rows** at the time of writing: core 23 (21 core-class rows plus the two
//! MathML `units` rows), `comp` 24, `multi` 18 (17 multi-class rows plus the `ci`
//! `multi:speciesReference` row), `layout` 17, `fbc` 7, `distrib` 6, `dyn` 3, `qual` 3,
//! `groups` 2, `arrays` 1. By kind: 73 `SId`, 18 `UnitSId`, 13 `MetaId`. By basis: 71 rows the
//! validator resolves (`Checked`), 7 that cite a specification rule the crate does not resolve
//! (`SpecRule`), 26 that state the requirement in words (`SpecRequirement`, the rows whose
//! rule id this crate's documentation does not cite). 17 rows are not rewritten -
//! all of them the `comp` chain references. The `references::tests` module derives every one of
//! these figures from the table, so they cannot drift from it.
//!
//! The denominator: the typed object model exposes 139 accessors whose type is `SId` or `MetaId`
//! (the count a grep of `Property<'_, SId>` / `Property<'_, MetaId>` over the typed modules
//! gives). 52 of them are the `id` declarations and one is the transition's `qual:id`, also a
//! declaration. Of the 86 remaining reference-shaped accessors the table covers all but the
//! three `multi` component-map attributes and `externalModelDefinition`'s `comp:modelRef` (the
//! gaps named below), and it adds the reference attributes that carry no typed accessor of their
//! own: the MathML `sbml:units` of `cn` and `ci`, the `multi:speciesReference` attribute of
//! `ci`, `fbc:activeObjective` on `listOfObjectives`, and the `fbc:geneProduct` attribute of
//! `geneProductAssociation`. The `distrib` `units` attributes are typed as `String` rather than
//! `SId`, so they sit in the table but outside the 139.
//!
//! The gaps, by name:
//!
//!  * **the `comp` chain references** (`comp:portRef`, `comp:idRef`, `comp:unitRef`,
//!    `comp:metaIdRef` on `sBaseRef`, `port`, `deletion`, `replacedElement` and `replacedBy`)
//!    are rows with `rewritten: false`. Their values resolve in the namespace of the referenced
//!    *submodel* rather than in the enclosing model, so [`crate::references::rename::rename_sid`] and
//!    [`crate::references::rename::rename_metaid`] **list** them when they match the renamed identifier and **do not rewrite** them. This is
//!    the version 1 scope: cross-submodel reference chains are listed, not rewritten, and a
//!    rename of a model definition's object is a call on that definition, which lists the chain
//!    references of the whole document that spell the value. The
//!    references whose target lives in the enclosing model (`comp:submodelRef`,
//!    `comp:modelRef`, `comp:deletion`, `comp:conversionFactor`,
//!    `comp:timeConversionFactor`, `comp:extentConversionFactor`) are rewritten like any other.
//!  * **the `multi` component-map attributes** (`multi:reactant`, `multi:reactantComponent`,
//!    `multi:productComponent` of `speciesTypeComponentMapInProduct`) are not rows: the crate's
//!    documentation does not name what they reference, and a guess would be a second source of
//!    truth. A `multi` document that renames a species does not have them rewritten; the view
//!    that reads them (workbench task C8) should read them off the raw element.
//!  * **`externalModelDefinition`'s `comp:modelRef`** is not a row: its value names the model
//!    inside the *referenced document*, not an object of the enclosing model, so it is neither a
//!    reference site nor something a rename of this model may touch.
//!  * **unit references and the MathML `units` attribute**: the crate's 10313 Math path reads
//!    the `units` attribute on `ci` elements while the specification places it on `cn` (rule
//!    10220 permits it there only). Both rows are in the table - the `cn` row as `SpecRule`, the
//!    `ci` row as `Checked` - and the discrepancy is recorded as an API finding for the
//!    maintainer.
//!
//! # The `ci` text of a flagged formula
//!
//! The infix text layer ([`crate::math::infix`]) flags formulas whose text form
//! cannot carry everything the document holds (a `semantics` wrapper, a distribution `csymbol`,
//! a `ci` that carries `multi:` attributes). Those flags are about the **text form** of a
//! formula, not about the identity of what it names: the text of a `<ci>` element is the
//! identifier, and rewriting it cannot lose MathML structure. [`crate::references::rename::rename_sid`] therefore rewrites
//! `ci` text in every formula, flagged or not, and the `multi:speciesReference` attribute of a
//! flagged `ci` is a row of the table (resolved under `multi-10202`) that the rename rewrites
//! like any other. The test of this module proves it on the fixture that carries those `ci`
//! elements.
//!
//! # Example
//!
//! ```rust
//! use biodivine_lib_sbml::references::{references_to, rename_sid};
//! use biodivine_lib_sbml::xml::OptionalXmlChild;
//! use biodivine_lib_sbml::Sbml;
//!
//! let mut document = Sbml::read_str(r#"
//! <sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
//!   <model id="m">
//!     <listOfCompartments>
//!       <compartment id="c" constant="true"/>
//!     </listOfCompartments>
//!     <listOfSpecies>
//!       <species id="s" compartment="c" initialAmount="1"
//!                hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true"/>
//!     </listOfSpecies>
//!   </model>
//! </sbml>"#)?;
//! let model = document.model().get().expect("a model");
//!
//! // One site: the species names the compartment.
//! assert_eq!(references_to(&model, "c").len(), 1);
//!
//! // The rename moves the declaration and the site in one call.
//! rename_sid(&model, "c", "cytosol")?;
//! assert_eq!(references_to(&model, "cytosol").len(), 1);
//! assert!(references_to(&model, "c").is_empty());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

pub mod identifiers;
pub mod rename;
pub mod scan;
pub mod table;

pub use identifiers::{
    is_known_sbo_term, is_metaid_free, is_sbo_term, is_sid, is_sid_free, is_unit_sid,
    is_unit_sid_free, is_xml_id, suggest_free_sid, suggest_free_unit_sid,
};
pub use rename::{rename_metaid, rename_sid, RenameError, RenameSite, RenameSiteKind};
pub use scan::{references_to, references_to_metaid, ReferenceSite, ReferenceSiteKind};
pub use table::{find_entry, ReferenceBasis, ReferenceEntry, ReferenceKind, REFERENCE_TABLE};

#[cfg(test)]
mod tests;
