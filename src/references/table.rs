//! The static reference table: one row per reference attribute of the typed object model.
//!
//! A row says that the attribute of one class holds the identifier (or `metaid`) of an object of
//! the classes the specification permits, which class namespace both sides live in, whether the
//! crate's validator resolves the attribute under a rule of its own, and whether [`crate::references::rename::rename_sid`]
//! and [`crate::references::rename::rename_metaid`] rewrite the attribute when they rename an
//! identifier. The table is data: it adds no behaviour, and the two functions of this module are
//! its only consumers inside the crate. The rows are ordered by package (core first, then the
//! packages alphabetically), and within a package by class.
//!
//! # How the table was reconciled with the validator
//!
//! The crate's validator resolves references in a handful of packages, each with its own shape:
//! the `check_reference` family of `crate::validation` (Qualitative Models, Layout, Flux Balance
//! Constraints), the distributions pass, the dynamic-structures pass, the Multi pass and the
//! Arrays pass. None of them publishes its pairs as data, so a table built by reading the checks
//! would be a second source of truth that nothing reconciles. This table therefore **cites its
//! basis per row** ([`ReferenceBasis`]):
//!
//!  * [`ReferenceBasis::Checked`] names the rule ids under which the crate's validator resolves
//!    the reference. Every such id is in the crate's rule table
//!    ([`crate::validation::RuleSet::CORE`]), and the agreement test of
//!    `references::tests` proves, per row, that a document whose reference does not resolve is
//!    reported under the cited id and a document whose reference resolves to a permitted target
//!    is not - the table and the validator cannot drift apart without failing that test.
//!  * [`ReferenceBasis::SpecRule`] names the specification rule that states the reference, for a
//!    pair the crate's validator does **not** resolve (its rule id may or may not be in the rule
//!    table; the crate simply never emits it).
//!  * [`ReferenceBasis::SpecRequirement`] states the requirement in words, for the core pairs:
//!    the specification requires them, but their rule ids are among the core rules the crate
//!    lists as missing in `spec-coverage/rules.csv`, and this crate does not carry a checkout of
//!    the specification to confirm an id against, so no id is cited.
//!
//! The core `SIdRef` pairs have one more validator counterpart that the agreement test uses: the
//! Arrays pass reads the list of the core `SIdRef` attributes the specification's `arrays-20114`
//! names (`SIDREF_ATTRIBUTES` in `src/arrays/validation/mod.rs`) and resolves their values for
//! rules `arrays-20115` and `arrays-20303`. The test asserts that every pair of that list is a
//! row of this table; the table's remaining core rows (the `modifierSpeciesReference` pair, the
//! unit-identifier references) are listed there as table-only rows with their basis.
//!
//! # What the table does not cover
//!
//! The module page of [`super`] states the gaps: the `comp` package's chain references are rows
//! with `rewritten: false`, the `multi` component-map attributes are not rows at all, and a
//! `SId`-shaped attribute whose target the crate's documentation does not name is a gap rather
//! than a guess. The coverage figures the page states are derived from this table by the
//! module's own test.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use biodivine_lib_xml_dom::QualifiedName;

use crate::constants::namespaces::{is_core_namespace, is_package_namespace_of, URL_MATHML};
use crate::layout::validation::GLYPH_TAGS;
use crate::xml::XmlElement;

/// The kind of identifier a reference attribute holds.
///
/// The three kinds live in three different uniqueness spaces of the document: `SId` values are
/// unique across the model's core identifiers and the package identifiers of the packages whose
/// identifier rule unions them (core rule `10301` and the package extensions of it), `MetaId`
/// values are unique across the whole document (core rule `10307`), and `UnitSId` values are
/// unique across the unit definitions and the predefined units (core rules `10302` and `10311`).
/// [`rename_sid`](super::rename_sid) renames within the first and the last, and
/// [`rename_metaid`](super::rename_metaid) within the second; the spaces do not mix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ReferenceKind {
    /// The value is an `SId` (or a package identifier of the model's `SId` namespace).
    SId,
    /// The value is a `metaid` (core rule `10307`: document-wide).
    MetaId,
    /// The value is a unit identifier: a `UnitDefinition` identifier or a predefined unit
    /// (core rule `10311`'s namespace).
    UnitSId,
}

/// Where a row's requirement comes from, and whether the crate's validator resolves it.
///
/// The agreement test of `references::tests` is the reconciliation this enum feeds: every
/// [`ReferenceBasis::Checked`] rule id must be in the crate's rule table, and a document
/// that breaks the reference must be reported under it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceBasis {
    /// The crate's validator resolves the reference under these rule ids; the ids are in
    /// [`crate::validation::RuleSet::CORE`].
    Checked(&'static [&'static str]),
    /// The specification states the reference under this rule id, and the crate's validator does
    /// not resolve it. The id is one the crate's own documentation cites; it is not necessarily
    /// in the rule table, because the crate never emits it.
    SpecRule(&'static str),
    /// The specification requires the reference, stated in words because no rule id is cited:
    /// the id would be one of the core rules the crate lists as missing in
    /// `spec-coverage/rules.csv`, and this crate does not carry a specification checkout to
    /// confirm an id against.
    SpecRequirement(&'static str),
}

/// One reference attribute of one typed class: what it holds, what it may name, and who says so.
///
/// The rows of [`REFERENCE_TABLE`] are the table. A row's four name fields locate the attribute
/// precisely enough to match it against a live element without reading the document's prefix
/// bindings:
///
///  * `class` is the local tag name of the carrying element, `class_package` the package namespace
///    the element lives in - `""` for the core namespace (any published Level 3 core URL),
///    `"mathml"` for the MathML namespace, and a package prefix (`"qual"`, `"fbc"`, ...) for a
///    package element;
///  * `attribute` is the local name of the reference attribute, `attribute_package` the namespace
///    it is written in - `""` for an attribute in no namespace (every core attribute), `"core"`
///    for an attribute whose namespace is a published core namespace URL (the `sbml:units` of a
///    MathML `cn` or `ci`), and a package prefix for a package attribute.
///
/// `targets` names the local tag names of the classes the value may name, in the namespace
/// `target_package` names (`""` for the core namespace, a package prefix otherwise); `None` asks
/// only that the value name *some* object of the model (the layout `reference` attributes, the
/// `dyn` and `distrib` and `groups` references), or, for a [`ReferenceKind::MetaId`] row, that it
/// name some element's `metaid`.
///
/// `kind` is the identifier space the value lives in, and `rewritten` says whether the rename
/// functions rewrite the attribute: every row is `true` except the `comp` package's chain
/// references, whose values resolve in the namespace of a referenced *submodel* rather than in
/// the enclosing model (the module page of [`super`] states the limitation).
///
/// `basis` is where the requirement comes from; see [`ReferenceBasis`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReferenceEntry {
    /// The local tag name of the carrying element (its class), without any prefix.
    pub class: &'static str,
    /// The package namespace the carrying element lives in: `""` for the core namespace,
    /// `"mathml"` for MathML, otherwise a package prefix.
    pub class_package: &'static str,
    /// The local name of the reference attribute, without any prefix.
    pub attribute: &'static str,
    /// The namespace the attribute is written in: `""` for no namespace, `"core"` for a published
    /// core namespace URL, otherwise a package prefix.
    pub attribute_package: &'static str,
    /// The local tag names of the classes the value may name, or `None` when the value may name
    /// any object of the model (any `metaid`, for a [`ReferenceKind::MetaId`] row).
    pub targets: Option<&'static [&'static str]>,
    /// The package namespace the target classes live in: `""` for the core namespace, otherwise a
    /// package prefix. Meaningful only when `targets` is `Some`.
    pub target_package: &'static str,
    /// The identifier space the value lives in.
    pub kind: ReferenceKind,
    /// Whether the rename functions rewrite this attribute. `false` marks the `comp` chain
    /// references, whose values resolve in the namespace of a submodel (see the module page).
    pub rewritten: bool,
    /// Where the requirement comes from, and whether the crate's validator resolves it.
    pub basis: ReferenceBasis,
}

impl ReferenceEntry {
    /// Whether `element` carries the class this row describes: the tag name matches and the
    /// element's namespace is the one `class_package` names.
    pub(crate) fn carries(&self, element: &XmlElement) -> bool {
        let url = element.namespace_url();
        match self.class_package {
            "" => is_core_namespace(&url),
            "mathml" => url == URL_MATHML,
            package => is_package_namespace_of(&url, package),
        }
    }

    /// Whether `name` is the attribute this row describes: the local name matches and the
    /// attribute's namespace is the one `attribute_package` names.
    pub(crate) fn attribute_matches(&self, name: &QualifiedName) -> bool {
        if name.local_name_str() != self.attribute {
            return false;
        }
        match self.attribute_package {
            "" => name.namespace().is_none(),
            "core" => name
                .namespace()
                .is_some_and(|namespace| is_core_namespace(namespace.uri())),
            package => name
                .namespace()
                .is_some_and(|namespace| is_package_namespace_of(namespace.uri(), package)),
        }
    }
}

/// The reference table: one row per reference attribute of the typed object model, core first and
/// then the packages alphabetically.
///
/// See [`ReferenceEntry`] for the meaning of a row and the module page of [`super`] for how the
/// rows were reconciled with the validator and what the table does not cover. The rows are the
/// single source for [`references_to`](super::references_to), [`references_to_metaid`](super::references_to_metaid),
/// [`rename_sid`](super::rename_sid) and [`rename_metaid`](super::rename_metaid); the manifest's
/// `refTargets` of the WASM binding layer (workbench task A4) reads them through
/// [`find_entry`].
pub const REFERENCE_TABLE: &[ReferenceEntry] = &[
    // ------------------------------------------------------------------------------------------
    // Core. The `SIdRef` pairs are the ones the specification's arrays appendix names
    // (rule `arrays-20114`, the list the Arrays pass reads as `SIDREF_ATTRIBUTES`) plus the
    // `modifierSpeciesReference` pair the appendix leaves out, and the three attributes the
    // crate's own documentation states a target for beyond the appendix (the two
    // `conversionFactor` attributes and the Level 2 `reaction` `compartment`). None of them is
    // resolved by the crate's validator (their rules are missing in `spec-coverage/rules.csv`),
    // so every one is a `SpecRequirement` row.
    // ------------------------------------------------------------------------------------------
    ReferenceEntry {
        class: "assignmentRule",
        class_package: "",
        attribute: "variable",
        attribute_package: "",
        targets: Some(&["species", "parameter"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::SpecRequirement(
            "The Level 3 Version 2 core specification requires the attribute to name a Species, \
             a Parameter or an InitialAssignment of the enclosing model; the crate does not \
             resolve it, and the target list states the two classes the crate's own documentation \
             and the arrays appendix agree on.",
        ),
    },
    ReferenceEntry {
        class: "rateRule",
        class_package: "",
        attribute: "variable",
        attribute_package: "",
        targets: Some(&["species", "parameter"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::SpecRequirement(
            "The Level 3 Version 2 core specification requires the attribute to name a Species, \
             a Parameter or an InitialAssignment of the enclosing model; the crate does not \
             resolve it.",
        ),
    },
    ReferenceEntry {
        class: "initialAssignment",
        class_package: "",
        attribute: "symbol",
        attribute_package: "",
        targets: Some(&["species", "parameter"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::SpecRequirement(
            "The Level 3 Version 2 core specification requires the attribute to name a Species, \
             a Parameter or an InitialAssignment of the enclosing model; the crate does not \
             resolve it.",
        ),
    },
    ReferenceEntry {
        class: "eventAssignment",
        class_package: "",
        attribute: "variable",
        attribute_package: "",
        targets: Some(&["species"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::SpecRequirement(
            "The Level 3 Version 2 core specification requires the attribute to name a Species \
             of the enclosing model; the crate does not resolve it.",
        ),
    },
    ReferenceEntry {
        class: "species",
        class_package: "",
        attribute: "compartment",
        attribute_package: "",
        targets: Some(&["compartment"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::SpecRequirement(
            "The Level 3 Version 2 core specification requires the attribute to name a \
             Compartment of the enclosing model; the crate does not resolve it.",
        ),
    },
    ReferenceEntry {
        class: "species",
        class_package: "",
        attribute: "conversionFactor",
        attribute_package: "",
        targets: Some(&["parameter"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::SpecRequirement(
            "The crate's core documentation (the `conversionFactor` section of the Model page, \
             Level 3 Version 2 core specification section 4.2.6) requires the attribute to name \
             a constant Parameter of the enclosing model; the crate does not resolve it.",
        ),
    },
    ReferenceEntry {
        class: "speciesReference",
        class_package: "",
        attribute: "species",
        attribute_package: "",
        targets: Some(&["species"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::SpecRequirement(
            "The Level 3 Version 2 core specification requires the attribute to name a Species \
             of the enclosing model; the crate does not resolve it.",
        ),
    },
    ReferenceEntry {
        class: "modifierSpeciesReference",
        class_package: "",
        attribute: "species",
        attribute_package: "",
        targets: Some(&["species"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::SpecRequirement(
            "The Level 3 Version 2 core specification requires the attribute to name a Species \
             of the enclosing model, as on a SpeciesReference; the arrays appendix's list (rule \
             `arrays-20114`) leaves the modifier pair out, so this is a table-only row beyond \
             that list, and the crate does not resolve it.",
        ),
    },
    ReferenceEntry {
        class: "model",
        class_package: "",
        attribute: "conversionFactor",
        attribute_package: "",
        targets: Some(&["parameter"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::SpecRequirement(
            "The crate's core documentation (the `conversionFactor` section of the Model page, \
             Level 3 Version 2 core specification section 4.2.6) requires the attribute to name \
             a constant Parameter of the model; the arrays appendix names the pair (rule \
             `arrays-20114`); the crate does not resolve it.",
        ),
    },
    ReferenceEntry {
        class: "reaction",
        class_package: "",
        attribute: "compartment",
        attribute_package: "",
        targets: Some(&["compartment"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::SpecRequirement(
            "A Level 2 attribute the crate types for lifted Level 2 documents; the arrays \
             appendix names the pair (rule `arrays-20114`). The Level 3 Version 2 core \
             specification has no such attribute, and the crate does not resolve it.",
        ),
    },
    // The unit-identifier references of rule 10313: the crate resolves the `units` attribute of
    // the core classes and of MathML under 10313 (a UnitDefinition identifier or a predefined
    // unit), so those rows are `Checked`. The two MathML rows split the way the crate behaves:
    // its 10313 Math path reads the attribute on `ci` elements (the crate's rule text says so),
    // while the specification places the attribute on `cn` (rule 10220 permits it there only) -
    // the `cn` row is therefore `SpecRule` and the `ci` row `Checked`, and the discrepancy is
    // recorded as an API finding for the maintainer.
    ReferenceEntry {
        class: "compartment",
        class_package: "",
        attribute: "units",
        attribute_package: "",
        targets: Some(&["unitDefinition"]),
        target_package: "",
        kind: ReferenceKind::UnitSId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["10313"]),
    },
    ReferenceEntry {
        class: "parameter",
        class_package: "",
        attribute: "units",
        attribute_package: "",
        targets: Some(&["unitDefinition"]),
        target_package: "",
        kind: ReferenceKind::UnitSId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["10313"]),
    },
    ReferenceEntry {
        class: "localParameter",
        class_package: "",
        attribute: "units",
        attribute_package: "",
        targets: Some(&["unitDefinition"]),
        target_package: "",
        kind: ReferenceKind::UnitSId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["10313"]),
    },
    ReferenceEntry {
        class: "species",
        class_package: "",
        attribute: "substanceUnits",
        attribute_package: "",
        targets: Some(&["unitDefinition"]),
        target_package: "",
        kind: ReferenceKind::UnitSId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["10313"]),
    },
    ReferenceEntry {
        class: "reaction",
        class_package: "",
        attribute: "units",
        attribute_package: "",
        targets: Some(&["unitDefinition"]),
        target_package: "",
        kind: ReferenceKind::UnitSId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["10313"]),
    },
    ReferenceEntry {
        class: "model",
        class_package: "",
        attribute: "substanceUnits",
        attribute_package: "",
        targets: Some(&["unitDefinition"]),
        target_package: "",
        kind: ReferenceKind::UnitSId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["10313"]),
    },
    ReferenceEntry {
        class: "model",
        class_package: "",
        attribute: "volumeUnits",
        attribute_package: "",
        targets: Some(&["unitDefinition"]),
        target_package: "",
        kind: ReferenceKind::UnitSId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["10313"]),
    },
    ReferenceEntry {
        class: "model",
        class_package: "",
        attribute: "areaUnits",
        attribute_package: "",
        targets: Some(&["unitDefinition"]),
        target_package: "",
        kind: ReferenceKind::UnitSId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["10313"]),
    },
    ReferenceEntry {
        class: "model",
        class_package: "",
        attribute: "lengthUnits",
        attribute_package: "",
        targets: Some(&["unitDefinition"]),
        target_package: "",
        kind: ReferenceKind::UnitSId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["10313"]),
    },
    ReferenceEntry {
        class: "model",
        class_package: "",
        attribute: "timeUnits",
        attribute_package: "",
        targets: Some(&["unitDefinition"]),
        target_package: "",
        kind: ReferenceKind::UnitSId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["10313"]),
    },
    ReferenceEntry {
        class: "model",
        class_package: "",
        attribute: "extentUnits",
        attribute_package: "",
        targets: Some(&["unitDefinition"]),
        target_package: "",
        kind: ReferenceKind::UnitSId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["10313"]),
    },
    ReferenceEntry {
        class: "cn",
        class_package: "mathml",
        attribute: "units",
        attribute_package: "core",
        targets: Some(&["unitDefinition"]),
        target_package: "",
        kind: ReferenceKind::UnitSId,
        rewritten: true,
        basis: ReferenceBasis::SpecRule(
            "10313", // the specification places the attribute on cn (rule 10220); the crate's 10313 Math path reads ci
        ),
    },
    ReferenceEntry {
        class: "ci",
        class_package: "mathml",
        attribute: "units",
        attribute_package: "core",
        targets: Some(&["unitDefinition"]),
        target_package: "",
        kind: ReferenceKind::UnitSId,
        rewritten: true,
        // The crate's own 10313 Math path reads the `units` attribute on `ci` elements, so this
        // is the row the crate resolves; see the `cn` row for the discrepancy.
        basis: ReferenceBasis::Checked(&["10313"]),
    },
    // ------------------------------------------------------------------------------------------
    // The arrays package: one row. The dimension's `size` names a Parameter; the crate resolves
    // it (arrays-20204) and checks that the parameter is a non-negative scalar constant integer
    // (arrays-20205). The Index's `referencedAttribute` is an attribute *name*, not an
    // identifier, so it is not a row.
    // ------------------------------------------------------------------------------------------
    ReferenceEntry {
        class: "dimension",
        class_package: "arrays",
        attribute: "size",
        attribute_package: "arrays",
        targets: Some(&["parameter"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["arrays-20204"]),
    },
    // ------------------------------------------------------------------------------------------
    // The comp package. The rows whose target lives in the enclosing model are rewritten by the
    // rename functions; the rows of the SBaseRef chain (`portRef`, `idRef`, `unitRef`,
    // `metaIdRef` on the five pointing classes) resolve in the namespace of the referenced
    // submodel, so they are listed (`rewritten: false`) and not rewritten - the module page of
    // [`super`] states the limitation. The crate does not resolve any comp reference (its
    // checks are the content model and the existence of the pointing attributes), so every row
    // cites the specification rule its own documentation names, or states the requirement.
    // ------------------------------------------------------------------------------------------
    ReferenceEntry {
        class: "submodel",
        class_package: "comp",
        attribute: "modelRef",
        attribute_package: "comp",
        targets: Some(&["modelDefinition", "externalModelDefinition", "model"]),
        target_package: "comp",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::SpecRequirement(
            "The crate's comp documentation states that the value names a ModelDefinition, an \
             ExternalModelDefinition or the document's own model; the crate does not resolve it.",
        ),
    },
    ReferenceEntry {
        class: "submodel",
        class_package: "comp",
        attribute: "timeConversionFactor",
        attribute_package: "comp",
        targets: Some(&["parameter"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::SpecRequirement(
            "The crate's comp documentation states that the value names a Parameter of the \
             containing model; the crate does not resolve it.",
        ),
    },
    ReferenceEntry {
        class: "submodel",
        class_package: "comp",
        attribute: "extentConversionFactor",
        attribute_package: "comp",
        targets: Some(&["parameter"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::SpecRequirement(
            "The crate's comp documentation states that the value names a Parameter of the \
             containing model; the crate does not resolve it.",
        ),
    },
    ReferenceEntry {
        class: "replacedElement",
        class_package: "comp",
        attribute: "submodelRef",
        attribute_package: "comp",
        targets: Some(&["submodel"]),
        target_package: "comp",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::SpecRule("comp-21104"),
    },
    ReferenceEntry {
        class: "replacedBy",
        class_package: "comp",
        attribute: "submodelRef",
        attribute_package: "comp",
        targets: Some(&["submodel"]),
        target_package: "comp",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::SpecRule("comp-21104"),
    },
    ReferenceEntry {
        class: "replacedElement",
        class_package: "comp",
        attribute: "deletion",
        attribute_package: "comp",
        targets: Some(&["deletion"]),
        target_package: "comp",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::SpecRule("comp-21005"),
    },
    ReferenceEntry {
        class: "replacedElement",
        class_package: "comp",
        attribute: "conversionFactor",
        attribute_package: "comp",
        targets: Some(&["parameter"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::SpecRule("comp-21006"),
    },
    // The chain references, listed and not rewritten. One row per (class, attribute) of the five
    // pointing classes; the targets are the submodel's own classes, which is why `portRef` and
    // `idRef` name no target class at all (the submodel decides) and `unitRef` names the unit
    // definitions of the referenced model.
    ReferenceEntry {
        class: "sBaseRef",
        class_package: "comp",
        attribute: "portRef",
        attribute_package: "comp",
        targets: None,
        target_package: "comp",
        kind: ReferenceKind::SId,
        rewritten: false,
        basis: ReferenceBasis::SpecRequirement(
            "The value names a Port of the referenced submodel (Comp Package, the SBaseRef \
             class); the crate does not resolve it, and the rename functions list but do not \
             rewrite it.",
        ),
    },
    ReferenceEntry {
        class: "sBaseRef",
        class_package: "comp",
        attribute: "idRef",
        attribute_package: "comp",
        targets: None,
        target_package: "comp",
        kind: ReferenceKind::SId,
        rewritten: false,
        basis: ReferenceBasis::SpecRequirement(
            "The value names a component of the referenced submodel, whatever class it is (Comp \
             Package, the SBaseRef class); the crate does not resolve it.",
        ),
    },
    ReferenceEntry {
        class: "sBaseRef",
        class_package: "comp",
        attribute: "unitRef",
        attribute_package: "comp",
        targets: Some(&["unitDefinition"]),
        target_package: "",
        kind: ReferenceKind::UnitSId,
        rewritten: false,
        basis: ReferenceBasis::SpecRequirement(
            "The value names a UnitDefinition; the namespace it resolves in is the referenced \
             submodel's, which the crate does not settle, so the rename functions list but do \
             not rewrite it.",
        ),
    },
    ReferenceEntry {
        class: "sBaseRef",
        class_package: "comp",
        attribute: "metaIdRef",
        attribute_package: "comp",
        targets: None,
        target_package: "",
        kind: ReferenceKind::MetaId,
        rewritten: false,
        basis: ReferenceBasis::SpecRequirement(
            "The value names the metaid of a component of the referenced submodel; a metaid is \
             document-wide, but the chain is the crate's listed-not-rewritten scope, so the \
             rename functions do not rewrite it in this version.",
        ),
    },
    ReferenceEntry {
        class: "port",
        class_package: "comp",
        attribute: "portRef",
        attribute_package: "comp",
        targets: None,
        target_package: "comp",
        kind: ReferenceKind::SId,
        rewritten: false,
        basis: ReferenceBasis::SpecRequirement(
            "A Port is an SBaseRef: the value names a Port of the referenced submodel; the \
             crate does not resolve it.",
        ),
    },
    ReferenceEntry {
        class: "port",
        class_package: "comp",
        attribute: "idRef",
        attribute_package: "comp",
        targets: None,
        target_package: "comp",
        kind: ReferenceKind::SId,
        rewritten: false,
        basis: ReferenceBasis::SpecRequirement(
            "A Port is an SBaseRef: the value names a component of the referenced submodel; the \
             crate does not resolve it.",
        ),
    },
    ReferenceEntry {
        class: "deletion",
        class_package: "comp",
        attribute: "portRef",
        attribute_package: "comp",
        targets: None,
        target_package: "comp",
        kind: ReferenceKind::SId,
        rewritten: false,
        basis: ReferenceBasis::SpecRequirement(
            "A Deletion is an SBaseRef: the value names a Port of the referenced submodel; the \
             crate does not resolve it.",
        ),
    },
    ReferenceEntry {
        class: "deletion",
        class_package: "comp",
        attribute: "idRef",
        attribute_package: "comp",
        targets: None,
        target_package: "comp",
        kind: ReferenceKind::SId,
        rewritten: false,
        basis: ReferenceBasis::SpecRequirement(
            "A Deletion is an SBaseRef: the value names a component of the referenced submodel; \
             the crate does not resolve it.",
        ),
    },
    ReferenceEntry {
        class: "deletion",
        class_package: "comp",
        attribute: "metaIdRef",
        attribute_package: "comp",
        targets: None,
        target_package: "",
        kind: ReferenceKind::MetaId,
        rewritten: false,
        basis: ReferenceBasis::SpecRequirement(
            "A Deletion is an SBaseRef: the value names the metaid of a component of the \
             referenced submodel; the rename functions do not rewrite it in this version.",
        ),
    },
    ReferenceEntry {
        class: "replacedElement",
        class_package: "comp",
        attribute: "portRef",
        attribute_package: "comp",
        targets: None,
        target_package: "comp",
        kind: ReferenceKind::SId,
        rewritten: false,
        basis: ReferenceBasis::SpecRequirement(
            "The inherited SBaseRef reference: the value names a Port of the referenced \
             submodel; the crate does not resolve it.",
        ),
    },
    ReferenceEntry {
        class: "replacedElement",
        class_package: "comp",
        attribute: "idRef",
        attribute_package: "comp",
        targets: None,
        target_package: "comp",
        kind: ReferenceKind::SId,
        rewritten: false,
        basis: ReferenceBasis::SpecRequirement(
            "The inherited SBaseRef reference: the value names a component of the referenced \
             submodel; the crate does not resolve it.",
        ),
    },
    ReferenceEntry {
        class: "replacedElement",
        class_package: "comp",
        attribute: "unitRef",
        attribute_package: "comp",
        targets: Some(&["unitDefinition"]),
        target_package: "",
        kind: ReferenceKind::UnitSId,
        rewritten: false,
        basis: ReferenceBasis::SpecRequirement(
            "The inherited SBaseRef reference: the value names a UnitDefinition in the \
             referenced submodel's namespace; the crate does not resolve it.",
        ),
    },
    ReferenceEntry {
        class: "replacedElement",
        class_package: "comp",
        attribute: "metaIdRef",
        attribute_package: "comp",
        targets: None,
        target_package: "",
        kind: ReferenceKind::MetaId,
        rewritten: false,
        basis: ReferenceBasis::SpecRequirement(
            "The inherited SBaseRef reference: the value names the metaid of a component of the \
             referenced submodel; the rename functions do not rewrite it in this version.",
        ),
    },
    ReferenceEntry {
        class: "replacedBy",
        class_package: "comp",
        attribute: "portRef",
        attribute_package: "comp",
        targets: None,
        target_package: "comp",
        kind: ReferenceKind::SId,
        rewritten: false,
        basis: ReferenceBasis::SpecRequirement(
            "The inherited SBaseRef reference: the value names a Port of the referenced \
             submodel; the crate does not resolve it.",
        ),
    },
    ReferenceEntry {
        class: "replacedBy",
        class_package: "comp",
        attribute: "idRef",
        attribute_package: "comp",
        targets: None,
        target_package: "comp",
        kind: ReferenceKind::SId,
        rewritten: false,
        basis: ReferenceBasis::SpecRequirement(
            "The inherited SBaseRef reference: the value names a component of the referenced \
             submodel; the crate does not resolve it.",
        ),
    },
    ReferenceEntry {
        class: "replacedBy",
        class_package: "comp",
        attribute: "unitRef",
        attribute_package: "comp",
        targets: Some(&["unitDefinition"]),
        target_package: "",
        kind: ReferenceKind::UnitSId,
        rewritten: false,
        basis: ReferenceBasis::SpecRequirement(
            "The inherited SBaseRef reference: the value names a UnitDefinition in the \
             referenced submodel's namespace; the crate does not resolve it.",
        ),
    },
    ReferenceEntry {
        class: "replacedBy",
        class_package: "comp",
        attribute: "metaIdRef",
        attribute_package: "comp",
        targets: None,
        target_package: "",
        kind: ReferenceKind::MetaId,
        rewritten: false,
        basis: ReferenceBasis::SpecRequirement(
            "The inherited SBaseRef reference: the value names the metaid of a component of the \
             referenced submodel; the rename functions do not rewrite it in this version.",
        ),
    },
    // ------------------------------------------------------------------------------------------
    // The distrib package. The `var` family names an object of the enclosing model without
    // constraining its class; the crate resolves all three under their rules. The `units`
    // attributes are unit references the crate resolves under distrib-20308.
    // ------------------------------------------------------------------------------------------
    ReferenceEntry {
        class: "uncertParameter",
        class_package: "distrib",
        attribute: "var",
        attribute_package: "distrib",
        targets: None,
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["distrib-20307"]),
    },
    ReferenceEntry {
        class: "uncertSpan",
        class_package: "distrib",
        attribute: "var",
        attribute_package: "distrib",
        targets: None,
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::SpecRequirement(
            "The value names an object of the enclosing model, as on an UncertParameter; the \
             crate checks the span's `varLower` and `varUpper` (rules distrib-20504 and \
             distrib-20506) but not this attribute.",
        ),
    },
    ReferenceEntry {
        class: "uncertSpan",
        class_package: "distrib",
        attribute: "varLower",
        attribute_package: "distrib",
        targets: None,
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["distrib-20504"]),
    },
    ReferenceEntry {
        class: "uncertSpan",
        class_package: "distrib",
        attribute: "varUpper",
        attribute_package: "distrib",
        targets: None,
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["distrib-20506"]),
    },
    ReferenceEntry {
        class: "uncertParameter",
        class_package: "distrib",
        attribute: "units",
        attribute_package: "distrib",
        targets: Some(&["unitDefinition"]),
        target_package: "",
        kind: ReferenceKind::UnitSId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["distrib-20308"]),
    },
    ReferenceEntry {
        class: "uncertSpan",
        class_package: "distrib",
        attribute: "units",
        attribute_package: "distrib",
        targets: Some(&["unitDefinition"]),
        target_package: "",
        kind: ReferenceKind::UnitSId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["distrib-20308"]),
    },
    // ------------------------------------------------------------------------------------------
    // The dyn package. The two references of a DynElement name an object of the enclosing model
    // (its `SId` namespace) or its metaid; the crate resolves both. The SpatialComponent's
    // `variable` names a non-constant Parameter of the model; the crate resolves it.
    // ------------------------------------------------------------------------------------------
    ReferenceEntry {
        class: "dynElement",
        class_package: "dyn",
        attribute: "idRef",
        attribute_package: "dyn",
        targets: None,
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["dyn-20306"]),
    },
    ReferenceEntry {
        class: "dynElement",
        class_package: "dyn",
        attribute: "metaIdRef",
        attribute_package: "dyn",
        targets: None,
        target_package: "",
        kind: ReferenceKind::MetaId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["dyn-20307"]),
    },
    ReferenceEntry {
        class: "spatialComponent",
        class_package: "dyn",
        attribute: "variable",
        attribute_package: "dyn",
        targets: Some(&["parameter"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["dyn-20508"]),
    },
    // ------------------------------------------------------------------------------------------
    // The flux balance constraints package. The two flux bounds and the two gene-product
    // references are resolved by the crate (the bounds under the `fbc:strict` gate); the other
    // three rows the package's documentation states and the crate does not resolve.
    // ------------------------------------------------------------------------------------------
    ReferenceEntry {
        class: "reaction",
        class_package: "",
        attribute: "lowerFluxBound",
        attribute_package: "fbc",
        targets: Some(&["parameter"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["fbc-20705"]),
    },
    ReferenceEntry {
        class: "reaction",
        class_package: "",
        attribute: "upperFluxBound",
        attribute_package: "fbc",
        targets: Some(&["parameter"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["fbc-20706"]),
    },
    ReferenceEntry {
        class: "geneProductRef",
        class_package: "fbc",
        attribute: "geneProduct",
        attribute_package: "fbc",
        targets: Some(&["geneProduct"]),
        target_package: "fbc",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["fbc-20908"]),
    },
    ReferenceEntry {
        class: "geneProduct",
        class_package: "fbc",
        attribute: "associatedSpecies",
        attribute_package: "fbc",
        targets: Some(&["species"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["fbc-21207"]),
    },
    ReferenceEntry {
        class: "fluxObjective",
        class_package: "fbc",
        attribute: "reaction",
        attribute_package: "fbc",
        targets: Some(&["reaction"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::SpecRequirement(
            "The Flux Balance Constraints specification requires the attribute to name a \
             Reaction of the enclosing model; the crate does not resolve it.",
        ),
    },
    ReferenceEntry {
        class: "geneProductAssociation",
        class_package: "fbc",
        attribute: "geneProduct",
        attribute_package: "fbc",
        targets: Some(&["geneProductRef"]),
        target_package: "fbc",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::SpecRequirement(
            "The Flux Balance Constraints specification requires the attribute to name a \
             GeneProductRef of the enclosing model; the crate does not resolve it.",
        ),
    },
    ReferenceEntry {
        class: "listOfObjectives",
        class_package: "fbc",
        attribute: "activeObjective",
        attribute_package: "fbc",
        targets: Some(&["objective"]),
        target_package: "fbc",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::SpecRequirement(
            "The Flux Balance Constraints specification requires the attribute to name the \
             `fbc:id` of an Objective of the enclosing model; the crate does not resolve it.",
        ),
    },
    // ------------------------------------------------------------------------------------------
    // The groups package. A Member names its target through exactly one of the two attributes;
    // the crate checks that exactly one is present (groups-20403) but does not resolve either,
    // so both rows cite the specification rule that states the resolution.
    // ------------------------------------------------------------------------------------------
    ReferenceEntry {
        class: "member",
        class_package: "groups",
        attribute: "idRef",
        attribute_package: "groups",
        targets: None,
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::SpecRule("groups-20405"),
    },
    ReferenceEntry {
        class: "member",
        class_package: "groups",
        attribute: "metaIdRef",
        attribute_package: "groups",
        targets: None,
        target_package: "",
        kind: ReferenceKind::MetaId,
        rewritten: true,
        basis: ReferenceBasis::SpecRule("groups-20406"),
    },
    // ------------------------------------------------------------------------------------------
    // The layout package. The `SIdRef` attributes name core classes, the layout's own glyphs, or
    // any element (the `reference` family); every row is resolved by the crate under the rule its
    // appendix states for the class. The `metaidRef` attribute of the eight graphical-object
    // classes is resolved per class; the appendix also states a base-class sentence (layout-20406)
    // that covers all of them, and the rows cite the per-class rule.
    // ------------------------------------------------------------------------------------------
    ReferenceEntry {
        class: "compartmentGlyph",
        class_package: "layout",
        attribute: "compartment",
        attribute_package: "layout",
        targets: Some(&["compartment"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["layout-20508"]),
    },
    ReferenceEntry {
        class: "speciesGlyph",
        class_package: "layout",
        attribute: "species",
        attribute_package: "layout",
        targets: Some(&["species"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["layout-20608"]),
    },
    ReferenceEntry {
        class: "reactionGlyph",
        class_package: "layout",
        attribute: "reaction",
        attribute_package: "layout",
        targets: Some(&["reaction"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["layout-20708"]),
    },
    ReferenceEntry {
        class: "speciesReferenceGlyph",
        class_package: "layout",
        attribute: "speciesReference",
        attribute_package: "layout",
        targets: Some(&["speciesReference", "modifierSpeciesReference"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["layout-21008"]),
    },
    ReferenceEntry {
        class: "speciesReferenceGlyph",
        class_package: "layout",
        attribute: "speciesGlyph",
        attribute_package: "layout",
        targets: Some(&["speciesGlyph"]),
        target_package: "layout",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["layout-21011"]),
    },
    ReferenceEntry {
        class: "generalGlyph",
        class_package: "layout",
        attribute: "reference",
        attribute_package: "layout",
        targets: None,
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["layout-20808"]),
    },
    ReferenceEntry {
        class: "textGlyph",
        class_package: "layout",
        attribute: "originOfText",
        attribute_package: "layout",
        targets: None,
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["layout-20908"]),
    },
    ReferenceEntry {
        class: "textGlyph",
        class_package: "layout",
        attribute: "graphicalObject",
        attribute_package: "layout",
        targets: Some(GLYPH_TAGS),
        target_package: "layout",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["layout-20911"]),
    },
    ReferenceEntry {
        class: "referenceGlyph",
        class_package: "layout",
        attribute: "reference",
        attribute_package: "layout",
        targets: None,
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["layout-21108"]),
    },
    ReferenceEntry {
        class: "referenceGlyph",
        class_package: "layout",
        attribute: "glyph",
        attribute_package: "layout",
        targets: Some(GLYPH_TAGS),
        target_package: "layout",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["layout-21111"]),
    },
    ReferenceEntry {
        class: "compartmentGlyph",
        class_package: "layout",
        attribute: "metaidRef",
        attribute_package: "layout",
        targets: None,
        target_package: "",
        kind: ReferenceKind::MetaId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["layout-20506"]),
    },
    ReferenceEntry {
        class: "speciesGlyph",
        class_package: "layout",
        attribute: "metaidRef",
        attribute_package: "layout",
        targets: None,
        target_package: "",
        kind: ReferenceKind::MetaId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["layout-20606"]),
    },
    ReferenceEntry {
        class: "reactionGlyph",
        class_package: "layout",
        attribute: "metaidRef",
        attribute_package: "layout",
        targets: None,
        target_package: "",
        kind: ReferenceKind::MetaId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["layout-20706"]),
    },
    ReferenceEntry {
        class: "generalGlyph",
        class_package: "layout",
        attribute: "metaidRef",
        attribute_package: "layout",
        targets: None,
        target_package: "",
        kind: ReferenceKind::MetaId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["layout-20806"]),
    },
    ReferenceEntry {
        class: "textGlyph",
        class_package: "layout",
        attribute: "metaidRef",
        attribute_package: "layout",
        targets: None,
        target_package: "",
        kind: ReferenceKind::MetaId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["layout-20906"]),
    },
    ReferenceEntry {
        class: "speciesReferenceGlyph",
        class_package: "layout",
        attribute: "metaidRef",
        attribute_package: "layout",
        targets: None,
        target_package: "",
        kind: ReferenceKind::MetaId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["layout-21006"]),
    },
    ReferenceEntry {
        class: "referenceGlyph",
        class_package: "layout",
        attribute: "metaidRef",
        attribute_package: "layout",
        targets: None,
        target_package: "",
        kind: ReferenceKind::MetaId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["layout-21106"]),
    },
    // ------------------------------------------------------------------------------------------
    // The multi package. The compartment references and the species-type references are resolved
    // by the crate; the component references name a component of a species type (a species type
    // instance, a component index or the type itself) and are resolved by the crate under the
    // rule their appendix states; the `ci` attribute is resolved under multi-10202. The
    // component-map attributes (`multi:reactant`, `multi:reactantComponent`,
    // `multi:productComponent`) are not rows: the crate's documentation does not name what they
    // reference, and a guess would be a second source of truth (the module page lists them as a
    // gap).
    // ------------------------------------------------------------------------------------------
    ReferenceEntry {
        class: "speciesType",
        class_package: "multi",
        attribute: "compartment",
        attribute_package: "multi",
        targets: Some(&["compartment"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["multi-20404"]),
    },
    ReferenceEntry {
        class: "compartmentReference",
        class_package: "multi",
        attribute: "compartment",
        attribute_package: "multi",
        targets: Some(&["compartment"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["multi-22004"]),
    },
    ReferenceEntry {
        class: "species",
        class_package: "",
        attribute: "speciesType",
        attribute_package: "multi",
        targets: Some(&["speciesType"]),
        target_package: "multi",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["multi-21202"]),
    },
    ReferenceEntry {
        class: "speciesTypeInstance",
        class_package: "multi",
        attribute: "speciesType",
        attribute_package: "multi",
        targets: Some(&["speciesType"]),
        target_package: "multi",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["multi-20805"]),
    },
    ReferenceEntry {
        class: "speciesTypeInstance",
        class_package: "multi",
        attribute: "compartmentReference",
        attribute_package: "multi",
        targets: Some(&["compartmentReference"]),
        target_package: "multi",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["multi-20806"]),
    },
    ReferenceEntry {
        class: "speciesTypeComponentIndex",
        class_package: "multi",
        attribute: "component",
        attribute_package: "multi",
        targets: Some(MULTI_COMPONENT_TAGS),
        target_package: "multi",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["multi-20904"]),
    },
    ReferenceEntry {
        class: "speciesTypeComponentIndex",
        class_package: "multi",
        attribute: "identifyingParent",
        attribute_package: "multi",
        targets: Some(MULTI_COMPONENT_TAGS),
        target_package: "multi",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["multi-20907"]),
    },
    ReferenceEntry {
        class: "speciesFeature",
        class_package: "multi",
        attribute: "speciesFeatureType",
        attribute_package: "multi",
        targets: Some(&["speciesFeatureType"]),
        target_package: "multi",
        kind: ReferenceKind::SId,
        rewritten: true,
        // The crate resolves the value, but transitively: the declaration may sit in a species
        // type the host reaches through its instances and component indexes (rule multi-21404).
        basis: ReferenceBasis::Checked(&["multi-21404"]),
    },
    ReferenceEntry {
        class: "speciesFeature",
        class_package: "multi",
        attribute: "component",
        attribute_package: "multi",
        targets: Some(MULTI_COMPONENT_TAGS),
        target_package: "multi",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["multi-21406"]),
    },
    ReferenceEntry {
        class: "subListOfSpeciesFeatures",
        class_package: "multi",
        attribute: "component",
        attribute_package: "multi",
        targets: Some(MULTI_COMPONENT_TAGS),
        target_package: "multi",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["multi-21212"]),
    },
    ReferenceEntry {
        class: "outwardBindingSite",
        class_package: "multi",
        attribute: "component",
        attribute_package: "multi",
        targets: Some(MULTI_COMPONENT_TAGS),
        target_package: "multi",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["multi-21305"]),
    },
    ReferenceEntry {
        class: "inSpeciesTypeBond",
        class_package: "multi",
        attribute: "bindingSite1",
        attribute_package: "multi",
        targets: Some(MULTI_COMPONENT_TAGS),
        target_package: "multi",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["multi-21104"]),
    },
    ReferenceEntry {
        class: "inSpeciesTypeBond",
        class_package: "multi",
        attribute: "bindingSite2",
        attribute_package: "multi",
        targets: Some(MULTI_COMPONENT_TAGS),
        target_package: "multi",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["multi-21105"]),
    },
    ReferenceEntry {
        class: "intraSpeciesReaction",
        class_package: "multi",
        attribute: "compartment",
        attribute_package: "",
        targets: Some(&["compartment"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::SpecRequirement(
            "The core `compartment` attribute on an intra-species reaction names a Compartment \
             of the enclosing model; the crate does not resolve it.",
        ),
    },
    ReferenceEntry {
        class: "ci",
        class_package: "mathml",
        attribute: "speciesReference",
        attribute_package: "multi",
        targets: Some(&["speciesReference", "modifierSpeciesReference"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["multi-10202"]),
    },
    ReferenceEntry {
        class: "possibleSpeciesFeatureValue",
        class_package: "multi",
        attribute: "numericValue",
        attribute_package: "multi",
        targets: Some(&["parameter"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["multi-20704"]),
    },
    ReferenceEntry {
        class: "speciesFeatureValue",
        class_package: "multi",
        attribute: "value",
        attribute_package: "multi",
        targets: Some(&["possibleSpeciesFeatureValue"]),
        target_package: "multi",
        kind: ReferenceKind::SId,
        rewritten: true,
        // The crate resolves the value, but against the feature type's permitted values rather
        // than against the class list alone (rule multi-21504).
        basis: ReferenceBasis::Checked(&["multi-21504"]),
    },
    ReferenceEntry {
        class: "compartment",
        class_package: "",
        attribute: "compartmentType",
        attribute_package: "multi",
        targets: Some(&["compartment"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::SpecRequirement(
            "The crate's core documentation states that the attribute names the compartment type \
             the compartment is an instance of (the Multi package's compartment typing; rules \
             multi-20304 and multi-20305 govern the attribute, and the crate checks the second \
             but does not resolve the value).",
        ),
    },
    // ------------------------------------------------------------------------------------------
    // The qual package. All three references are resolved by the crate under their rules.
    // ------------------------------------------------------------------------------------------
    ReferenceEntry {
        class: "qualitativeSpecies",
        class_package: "qual",
        attribute: "compartment",
        attribute_package: "qual",
        targets: Some(&["compartment"]),
        target_package: "",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["qual-20308"]),
    },
    ReferenceEntry {
        class: "input",
        class_package: "qual",
        attribute: "qualitativeSpecies",
        attribute_package: "qual",
        targets: Some(&["qualitativeSpecies"]),
        target_package: "qual",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["qual-20508"]),
    },
    ReferenceEntry {
        class: "output",
        class_package: "qual",
        attribute: "qualitativeSpecies",
        attribute_package: "qual",
        targets: Some(&["qualitativeSpecies"]),
        target_package: "qual",
        kind: ReferenceKind::SId,
        rewritten: true,
        basis: ReferenceBasis::Checked(&["qual-20607"]),
    },
];

/// The component a multi reference may name: the crate's own documentation states the same three
/// classes for the `component` attribute of a species feature, of a state group and of an outward
/// binding site (a [`SpeciesTypeInstance`](crate::multi::SpeciesTypeInstance), a
/// [`SpeciesTypeComponentIndex`](crate::multi::SpeciesTypeComponentIndex) or the
/// [`SpeciesType`](crate::multi::SpeciesType) itself).
const MULTI_COMPONENT_TAGS: &[&str] = &[
    "speciesTypeInstance",
    "speciesTypeComponentIndex",
    "speciesType",
];

/// Finds the row of one (class, attribute) pair, for the manifest's `refTargets` of the WASM
/// binding layer (workbench task A4) and for callers that know the pair and want its basis.
///
/// The pair is unique across the table (the module's test proves it), so the result is the one
/// row or no row.
pub fn find_entry(class: &str, attribute: &str) -> Option<&'static ReferenceEntry> {
    index().get(&(class, attribute)).copied()
}

/// The (class, attribute) index of the table, built on first use.
pub(crate) fn index() -> &'static BTreeMap<(&'static str, &'static str), &'static ReferenceEntry> {
    static INDEX: OnceLock<BTreeMap<(&str, &str), &ReferenceEntry>> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut map = BTreeMap::new();
        for entry in REFERENCE_TABLE {
            map.insert((entry.class, entry.attribute), entry);
        }
        map
    })
}
