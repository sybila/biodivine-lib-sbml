//! The rules about the SBO branch of an `sboTerm` value: `10701` to `10719`.
//!
//! # The rules
//!
//! Every one of them states the same shape: the value of the `sboTerm` attribute on one class of
//! object "should be a term derived from" one or more branch terms of the Systems Biology
//! Ontology, where the branch the rule names differs between classes and, for a few classes,
//! between the Level 3 versions. The table [`SBO_BRANCHES`] states the branches, keyed by the
//! class and the level and version of the document; the check [`check_sbo_branch`] reads the term
//! of one object, follows its ancestry and reports when the ancestry does not reach a branch.
//!
//! The semantics are the ones the specification's own vocabulary gives, and the ones the suite's
//! documents pin:
//!
//!  * **derived from** follows `is_a` in **every** direction at once: a term may have several
//!    parents (the ontology allows it, and the table holds them all), and a term is derived from a
//!    branch when **any** parent chain reaches the branch. A term with two parents, one of whose
//!    chains reaches the branch and the other of whose chains does not, **is** derived from it.
//!  * **the branch term itself counts as derived**: a rule that names `SBO:0000231` accepts
//!    `SBO:0000231` as well as its descendants.
//!  * a term the ontology table does not hold is **unknown**, and an unknown term is reported
//!    nowhere (task brief 3.4): the check cannot place it in the ontology, and a false report is
//!    worse than a missed one.
//!  * an **absent** `sboTerm` attribute states nothing, and a malformed one is reported by `10308`
//!    (the syntax rule), so the branch check stays silent on both (task brief 3.5).
//!
//! # The branches, and where each one comes from
//!
//! The Level 3 branches are read from the rule files of the specification (the `spec:` line of
//! the work list, `sbml-level-3/version-2/core/spec/validation-rules/`), which state a branch per
//! version; the Level 2 branches from the Level 2 specifications, where the Version 3 texts name
//! macros (`sboevent`, `sboparticipantfunctional`, `sboreactant`, `sboproduct`, `sbomodifier`,
//! `sboparticipantphysical`, `sbomaterialentity`) that the `config.tex` of each version resolves
//! to term identifiers. The resolutions, all from the macro tables of the specification sources:
//!
//! | macro | term |
//! | --- | --- |
//! | `sboevent` | `SBO:0000231` |
//! | `sboparticipantfunctional` / `sboparticipantrole` | `SBO:0000003` |
//! | `sboreactant` | `SBO:0000010` |
//! | `sboproduct` | `SBO:0000011` |
//! | `sbomodifier` | `SBO:0000019` |
//! | `sboparameter` | `SBO:0000002` in Level 2, `SBO:0000545` in Level 3 Version 2 |
//! | `sbomathformula` | `SBO:0000064` |
//! | `sboratelaw` | `SBO:0000001` |
//! | `sboframework` | `SBO:0000004` |
//! | `sboparticipantphysical` | `SBO:0000236` |
//! | `sbomaterialentity` | `SBO:0000240` |
//!
//! Three rules needed a decision the text does not state by itself, and each is recorded here:
//!
//!  * **`10708`, the species references.** The Level 3 texts state the branch as `SBO:0000003`
//!    ("participant role") and add that "the appropriate term depends on whether the entity is a
//!    reactant, product or modifier". The check enforces the first sentence, in every Level 3
//!    version: the suite's own pass documents (`10523-pass-00-10-l3v1`, `10523-pass-00-16-l3v2`)
//!    carry a **reactant** reference whose term is in the **product** hierarchy
//!    (`SBO:0000011`) and expect no report, and libSBML agrees - the role sentence is guidance
//!    about which term to pick, not a second checkable branch. The Level 2 Version 3 text is
//!    stricter ("the term should be chosen from the sboreactant hierarchy; ..."), and the table
//!    carries the role hierarchies for that version; the Level 2 Version 4 and 5 texts state the
//!    Level 3 shape again.
//!  * **`10712` and `10713`, the branches of Level 3 Version 2.** The Version 2 text moved the
//!    branch of Compartment and Species from `SBO:0000240` ("material entity") to `SBO:0000236`
//!    ("physical entity representation"), and the check follows the text. libSBML 5.22 still
//!    applies `SBO:0000240` in Version 2 (oracle-verified: it reports `10713` for a species whose
//!    term is `SBO:0000236` itself or `SBO:0000241`, a child of `SBO:0000236` that is not under
//!    `SBO:0000240`), and the suite's expectation files carry that behaviour
//!    (`20623-pass-00-04-sev1-l3v2` expects `10713` for a species term of `SBO:0000236`). The
//!    text decides over both (task brief section 5: the suite disagrees with the text), and the
//!    one suite document that tells the two readings apart is a known difference.
//!  * **`10701`, the branch of Level 3 Version 1.** The Version 1 text states the single branch
//!    `SBO:0000231` ("interaction"); the Version 2 text added `SBO:0000004` ("modeling
//!    framework"). The check follows each version's text, so a Version 1 model whose term is
//!    `SBO:0000004` **is** reported; libSBML and the suite accept it (the pass document
//!    `10701-pass-00-08-sev1-l3v1`), and that document is a known difference for the same reason
//!    as the section-5 row above.
//!
//! # `10718` and `10719`, the two rules of one version
//!
//! `10719` (the `sboTerm` of the `sbml` container element) is stated by
//! `\consistencyRuleVerTwo` in the Level 3 Version 2 appendix: it applies to Version 2 documents
//! alone, and the check reports it only there.
//!
//! `10718` (`sboTerm` of a `LocalParameter`) is listed by the Version 2 appendix without a
//! version marker, and the suite expects it on a Level 3 **Version 1** document
//! (`21172-pass-00-01-sev1-l3v1`, whose local parameter carries `SBO:0000001`), so the check
//! applies it to both Level 3 versions. The branch is the quantitative-parameter one of each
//! version's vocabulary - `SBO:0000002` in Version 1, `SBO:0000545` in Version 2 - which is the
//! branch `10703` states for the same two versions and the branch libSBML's own Version 1 message
//! cites; no suite document tells the two Version 1 branches apart, so the choice has no corpus
//! effect.
//!
//! # The Level 2 rows
//!
//! The table carries the Level 2 branches too (`10701` to `10717`, and `10714`/`10715`, the
//! `CompartmentType` and `SpeciesType` rules), and stage W9 turned the levels on: the rows of the
//! emitted rules (`10701` to `10713`, `10716`, `10717`) are checked at Level 2 like the Level 3
//! ones, with the Level 2 severity the exception table of `src/validation/severity_exceptions.rs`
//! states. The `10714`/`10715` rows stay data: no call site emits those ids yet (the W9 stages
//! that implement them own them), and [`check_sbo_branch`] holds the guard that keeps the walk
//! from reporting them at Level 2 in the meantime. The Level 2 Version 2 rows mirror
//! the Version 3 ones (the Version 2 specification states its requirements in the prose of each
//! class section, without numbered rules, and the suite's Version 2 documents agree with the
//! Version 3 branches); the one place the Version 2 prose and its suite documents disagree is the
//! reaction (`10707`: the prose says `sboframework`, the documents behave as `sboevent`), and the
//! row records the documents' reading with the disagreement named.

use crate::cancellation::CancellationCheck;
use crate::constants::sbo::sbo_term;
use crate::constants::version::{document_level_version, LevelVersion};
use crate::core::sbase::SBase;
use crate::core::Reaction;
use crate::xml::{OptionalXmlChild, OptionalXmlProperty, XmlElement};
use crate::SbmlIssue;
use crate::SbmlResult;

/// The class of object a branch rule is about.
///
/// The key of the [`SBO_BRANCHES`] table. `Reactant`, `Product` and `Modifier` are the three
/// roles of a species reference (`10708` distinguishes them in the Level 2 Version 3 text, and
/// the role of a reference is a fact about the list that holds it, not about the reference);
/// `CompartmentType` and `SpeciesType` are the two Level 2 classes of `10714`/`10715`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SboSubject {
    Model,
    FunctionDefinition,
    Parameter,
    InitialAssignment,
    /// One of `AlgebraicRule`, `RateRule`, `AssignmentRule` (`10705` states one branch for all three).
    Rule,
    Constraint,
    Reaction,
    Reactant,
    Product,
    Modifier,
    KineticLaw,
    Event,
    EventAssignment,
    Compartment,
    Species,
    Trigger,
    Delay,
    LocalParameter,
    /// The `sbml` container element (`10719`).
    SbmlRoot,
    CompartmentType,
    SpeciesType,
}

/// One row of the branch table: the branches a subject's `sboTerm` must be derived from, in one
/// level and version of the document.
struct SboBranch {
    subject: SboSubject,
    level_version: LevelVersion,
    /// The branch terms, identifiers of the ontology table. A subject may have several (the
    /// Level 3 Version 2 model accepts a term derived from either), and any one of them satisfies
    /// the rule.
    branches: &'static [&'static str],
}

/// The branches every subject of the table states, keyed by (subject, level and version).
///
/// The Level 2 rows are checked too (stage W9 turned the levels on), except the
/// `CompartmentType`/`SpeciesType` rows of `10714`/`10715`, which stay data until the W9 stages
/// that implement those ids land: [`check_sbo_branch`] holds the guard. The rows carry no rule id
/// on purpose - the id a check emits sits at its call site, as the crate's other checks do it -
/// but the table is grouped by rule so a reader can see which rule each row feeds.
static SBO_BRANCHES: &[SboBranch] = &[
    // 10701, the Model: Version 1 states the single interaction branch; Version 2 added the
    // modeling-framework branch. Level 2: Version 3 states the framework branch, Versions 4 and 5
    // the interaction one, and the suite's Version 2 documents behave as Version 3.
    SboBranch {
        subject: SboSubject::Model,
        level_version: LevelVersion::L3V1,
        branches: &["SBO:0000231"],
    },
    SboBranch {
        subject: SboSubject::Model,
        level_version: LevelVersion::L3V2,
        branches: &["SBO:0000231", "SBO:0000004"],
    },
    SboBranch {
        subject: SboSubject::Model,
        level_version: LevelVersion::L2V2,
        branches: &["SBO:0000004"],
    },
    SboBranch {
        subject: SboSubject::Model,
        level_version: LevelVersion::L2V3,
        branches: &["SBO:0000004"],
    },
    SboBranch {
        subject: SboSubject::Model,
        level_version: LevelVersion::L2V4,
        branches: &["SBO:0000231"],
    },
    SboBranch {
        subject: SboSubject::Model,
        level_version: LevelVersion::L2V5,
        branches: &["SBO:0000231"],
    },
    // 10702, the FunctionDefinition: the mathematical expression, in every version.
    SboBranch {
        subject: SboSubject::FunctionDefinition,
        level_version: LevelVersion::L3V1,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::FunctionDefinition,
        level_version: LevelVersion::L3V2,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::FunctionDefinition,
        level_version: LevelVersion::L2V2,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::FunctionDefinition,
        level_version: LevelVersion::L2V3,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::FunctionDefinition,
        level_version: LevelVersion::L2V4,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::FunctionDefinition,
        level_version: LevelVersion::L2V5,
        branches: &["SBO:0000064"],
    },
    // 10703, the Parameter: the quantitative-parameter branch of each version's vocabulary -
    // `SBO:0000002` before Version 2, `SBO:0000545` in it (`SBO:0000002` is a child of
    // `SBO:0000545`, so the Version 2 branch is the wider one). Level 2: `SBO:0000002` everywhere.
    SboBranch {
        subject: SboSubject::Parameter,
        level_version: LevelVersion::L3V1,
        branches: &["SBO:0000002"],
    },
    SboBranch {
        subject: SboSubject::Parameter,
        level_version: LevelVersion::L3V2,
        branches: &["SBO:0000545"],
    },
    SboBranch {
        subject: SboSubject::Parameter,
        level_version: LevelVersion::L2V2,
        branches: &["SBO:0000002"],
    },
    SboBranch {
        subject: SboSubject::Parameter,
        level_version: LevelVersion::L2V3,
        branches: &["SBO:0000002"],
    },
    SboBranch {
        subject: SboSubject::Parameter,
        level_version: LevelVersion::L2V4,
        branches: &["SBO:0000002"],
    },
    SboBranch {
        subject: SboSubject::Parameter,
        level_version: LevelVersion::L2V5,
        branches: &["SBO:0000002"],
    },
    // 10704, the InitialAssignment: the mathematical expression.
    SboBranch {
        subject: SboSubject::InitialAssignment,
        level_version: LevelVersion::L3V1,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::InitialAssignment,
        level_version: LevelVersion::L3V2,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::InitialAssignment,
        level_version: LevelVersion::L2V2,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::InitialAssignment,
        level_version: LevelVersion::L2V3,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::InitialAssignment,
        level_version: LevelVersion::L2V4,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::InitialAssignment,
        level_version: LevelVersion::L2V5,
        branches: &["SBO:0000064"],
    },
    // 10705, the three rule classes: the mathematical expression.
    SboBranch {
        subject: SboSubject::Rule,
        level_version: LevelVersion::L3V1,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::Rule,
        level_version: LevelVersion::L3V2,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::Rule,
        level_version: LevelVersion::L2V2,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::Rule,
        level_version: LevelVersion::L2V3,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::Rule,
        level_version: LevelVersion::L2V4,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::Rule,
        level_version: LevelVersion::L2V5,
        branches: &["SBO:0000064"],
    },
    // 10706, the Constraint: the mathematical expression.
    SboBranch {
        subject: SboSubject::Constraint,
        level_version: LevelVersion::L3V1,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::Constraint,
        level_version: LevelVersion::L3V2,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::Constraint,
        level_version: LevelVersion::L2V2,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::Constraint,
        level_version: LevelVersion::L2V3,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::Constraint,
        level_version: LevelVersion::L2V4,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::Constraint,
        level_version: LevelVersion::L2V5,
        branches: &["SBO:0000064"],
    },
    // 10707, the Reaction: the interaction/event branch (`sboevent`). The Level 2 Version 2 prose
    // states the modeling framework (`sboframework`, `SBO:0000004`) instead, and its suite
    // documents behave as the event branch (`10707-pass-00-01-sev1-l2v2` carries `SBO:0000231`
    // and expects nothing); the row follows the documents, and W9 adjudicates the prose.
    SboBranch {
        subject: SboSubject::Reaction,
        level_version: LevelVersion::L3V1,
        branches: &["SBO:0000231"],
    },
    SboBranch {
        subject: SboSubject::Reaction,
        level_version: LevelVersion::L3V2,
        branches: &["SBO:0000231"],
    },
    SboBranch {
        subject: SboSubject::Reaction,
        level_version: LevelVersion::L2V2,
        branches: &["SBO:0000231"],
    },
    SboBranch {
        subject: SboSubject::Reaction,
        level_version: LevelVersion::L2V3,
        branches: &["SBO:0000231"],
    },
    SboBranch {
        subject: SboSubject::Reaction,
        level_version: LevelVersion::L2V4,
        branches: &["SBO:0000231"],
    },
    SboBranch {
        subject: SboSubject::Reaction,
        level_version: LevelVersion::L2V5,
        branches: &["SBO:0000231"],
    },
    // 10708, the species references: the participant role. Level 3 states the one branch
    // `SBO:0000003` in both versions (the role sentence is guidance; see the module
    // documentation). The Level 2 Version 3 text states the three role hierarchies explicitly,
    // and the Version 2 prose states them too; Versions 4 and 5 state the Level 3 shape.
    SboBranch {
        subject: SboSubject::Reactant,
        level_version: LevelVersion::L3V1,
        branches: &["SBO:0000003"],
    },
    SboBranch {
        subject: SboSubject::Reactant,
        level_version: LevelVersion::L3V2,
        branches: &["SBO:0000003"],
    },
    SboBranch {
        subject: SboSubject::Reactant,
        level_version: LevelVersion::L2V2,
        branches: &["SBO:0000010"],
    },
    SboBranch {
        subject: SboSubject::Reactant,
        level_version: LevelVersion::L2V3,
        branches: &["SBO:0000010"],
    },
    SboBranch {
        subject: SboSubject::Reactant,
        level_version: LevelVersion::L2V4,
        branches: &["SBO:0000003"],
    },
    SboBranch {
        subject: SboSubject::Reactant,
        level_version: LevelVersion::L2V5,
        branches: &["SBO:0000003"],
    },
    SboBranch {
        subject: SboSubject::Product,
        level_version: LevelVersion::L3V1,
        branches: &["SBO:0000003"],
    },
    SboBranch {
        subject: SboSubject::Product,
        level_version: LevelVersion::L3V2,
        branches: &["SBO:0000003"],
    },
    SboBranch {
        subject: SboSubject::Product,
        level_version: LevelVersion::L2V2,
        branches: &["SBO:0000011"],
    },
    SboBranch {
        subject: SboSubject::Product,
        level_version: LevelVersion::L2V3,
        branches: &["SBO:0000011"],
    },
    SboBranch {
        subject: SboSubject::Product,
        level_version: LevelVersion::L2V4,
        branches: &["SBO:0000003"],
    },
    SboBranch {
        subject: SboSubject::Product,
        level_version: LevelVersion::L2V5,
        branches: &["SBO:0000003"],
    },
    SboBranch {
        subject: SboSubject::Modifier,
        level_version: LevelVersion::L3V1,
        branches: &["SBO:0000003"],
    },
    SboBranch {
        subject: SboSubject::Modifier,
        level_version: LevelVersion::L3V2,
        branches: &["SBO:0000003"],
    },
    SboBranch {
        subject: SboSubject::Modifier,
        level_version: LevelVersion::L2V2,
        branches: &["SBO:0000019"],
    },
    SboBranch {
        subject: SboSubject::Modifier,
        level_version: LevelVersion::L2V3,
        branches: &["SBO:0000019"],
    },
    SboBranch {
        subject: SboSubject::Modifier,
        level_version: LevelVersion::L2V4,
        branches: &["SBO:0000003"],
    },
    SboBranch {
        subject: SboSubject::Modifier,
        level_version: LevelVersion::L2V5,
        branches: &["SBO:0000003"],
    },
    // 10709, the KineticLaw: the rate law.
    SboBranch {
        subject: SboSubject::KineticLaw,
        level_version: LevelVersion::L3V1,
        branches: &["SBO:0000001"],
    },
    SboBranch {
        subject: SboSubject::KineticLaw,
        level_version: LevelVersion::L3V2,
        branches: &["SBO:0000001"],
    },
    SboBranch {
        subject: SboSubject::KineticLaw,
        level_version: LevelVersion::L2V2,
        branches: &["SBO:0000001"],
    },
    SboBranch {
        subject: SboSubject::KineticLaw,
        level_version: LevelVersion::L2V3,
        branches: &["SBO:0000001"],
    },
    SboBranch {
        subject: SboSubject::KineticLaw,
        level_version: LevelVersion::L2V4,
        branches: &["SBO:0000001"],
    },
    SboBranch {
        subject: SboSubject::KineticLaw,
        level_version: LevelVersion::L2V5,
        branches: &["SBO:0000001"],
    },
    // 10710, the Event: the interaction/event branch (`sboevent`) in every version.
    SboBranch {
        subject: SboSubject::Event,
        level_version: LevelVersion::L3V1,
        branches: &["SBO:0000231"],
    },
    SboBranch {
        subject: SboSubject::Event,
        level_version: LevelVersion::L3V2,
        branches: &["SBO:0000231"],
    },
    SboBranch {
        subject: SboSubject::Event,
        level_version: LevelVersion::L2V2,
        branches: &["SBO:0000231"],
    },
    SboBranch {
        subject: SboSubject::Event,
        level_version: LevelVersion::L2V3,
        branches: &["SBO:0000231"],
    },
    SboBranch {
        subject: SboSubject::Event,
        level_version: LevelVersion::L2V4,
        branches: &["SBO:0000231"],
    },
    SboBranch {
        subject: SboSubject::Event,
        level_version: LevelVersion::L2V5,
        branches: &["SBO:0000231"],
    },
    // 10711, the EventAssignment: the mathematical expression.
    SboBranch {
        subject: SboSubject::EventAssignment,
        level_version: LevelVersion::L3V1,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::EventAssignment,
        level_version: LevelVersion::L3V2,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::EventAssignment,
        level_version: LevelVersion::L2V2,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::EventAssignment,
        level_version: LevelVersion::L2V3,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::EventAssignment,
        level_version: LevelVersion::L2V4,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::EventAssignment,
        level_version: LevelVersion::L2V5,
        branches: &["SBO:0000064"],
    },
    // 10712, the Compartment: `SBO:0000240` ("material entity") before Level 3 Version 2,
    // `SBO:0000236` ("physical entity representation") in it - the Version 2 text moved the
    // branch up one level, and `SBO:0000240` is a child of `SBO:0000236`, so the Version 2 branch
    // is the wider one. Level 2: the participant-physical branch `SBO:0000236` in Versions 2 and
    // 3, the material-entity branch `SBO:0000240` in Versions 4 and 5.
    SboBranch {
        subject: SboSubject::Compartment,
        level_version: LevelVersion::L3V1,
        branches: &["SBO:0000240"],
    },
    SboBranch {
        subject: SboSubject::Compartment,
        level_version: LevelVersion::L3V2,
        branches: &["SBO:0000236"],
    },
    SboBranch {
        subject: SboSubject::Compartment,
        level_version: LevelVersion::L2V2,
        branches: &["SBO:0000236"],
    },
    SboBranch {
        subject: SboSubject::Compartment,
        level_version: LevelVersion::L2V3,
        branches: &["SBO:0000236"],
    },
    SboBranch {
        subject: SboSubject::Compartment,
        level_version: LevelVersion::L2V4,
        branches: &["SBO:0000240"],
    },
    SboBranch {
        subject: SboSubject::Compartment,
        level_version: LevelVersion::L2V5,
        branches: &["SBO:0000240"],
    },
    // 10713, the Species: the same two branches as the Compartment, per version.
    SboBranch {
        subject: SboSubject::Species,
        level_version: LevelVersion::L3V1,
        branches: &["SBO:0000240"],
    },
    SboBranch {
        subject: SboSubject::Species,
        level_version: LevelVersion::L3V2,
        branches: &["SBO:0000236"],
    },
    SboBranch {
        subject: SboSubject::Species,
        level_version: LevelVersion::L2V2,
        branches: &["SBO:0000236"],
    },
    SboBranch {
        subject: SboSubject::Species,
        level_version: LevelVersion::L2V3,
        branches: &["SBO:0000236"],
    },
    SboBranch {
        subject: SboSubject::Species,
        level_version: LevelVersion::L2V4,
        branches: &["SBO:0000240"],
    },
    SboBranch {
        subject: SboSubject::Species,
        level_version: LevelVersion::L2V5,
        branches: &["SBO:0000240"],
    },
    // 10716, the Trigger: the mathematical expression.
    SboBranch {
        subject: SboSubject::Trigger,
        level_version: LevelVersion::L3V1,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::Trigger,
        level_version: LevelVersion::L3V2,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::Trigger,
        level_version: LevelVersion::L2V2,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::Trigger,
        level_version: LevelVersion::L2V3,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::Trigger,
        level_version: LevelVersion::L2V4,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::Trigger,
        level_version: LevelVersion::L2V5,
        branches: &["SBO:0000064"],
    },
    // 10717, the Delay: the mathematical expression.
    SboBranch {
        subject: SboSubject::Delay,
        level_version: LevelVersion::L3V1,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::Delay,
        level_version: LevelVersion::L3V2,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::Delay,
        level_version: LevelVersion::L2V2,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::Delay,
        level_version: LevelVersion::L2V3,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::Delay,
        level_version: LevelVersion::L2V4,
        branches: &["SBO:0000064"],
    },
    SboBranch {
        subject: SboSubject::Delay,
        level_version: LevelVersion::L2V5,
        branches: &["SBO:0000064"],
    },
    // 10718, the LocalParameter: the quantitative-parameter branch of each Level 3 version (see
    // the module documentation for why the rule applies to both of them). No Level 2 row: the
    // Level 2 specifications do not state a branch rule for the local parameter.
    SboBranch {
        subject: SboSubject::LocalParameter,
        level_version: LevelVersion::L3V1,
        branches: &["SBO:0000002"],
    },
    SboBranch {
        subject: SboSubject::LocalParameter,
        level_version: LevelVersion::L3V2,
        branches: &["SBO:0000545"],
    },
    // 10719, the `sbml` container element: the modeling framework, Version 2 alone
    // (`\consistencyRuleVerTwo`). No Level 2 row: the Level 2 specifications do not state a
    // branch for the container element's own `sboTerm`.
    SboBranch {
        subject: SboSubject::SbmlRoot,
        level_version: LevelVersion::L3V2,
        branches: &["SBO:0000004"],
    },
    // 10714 and 10715, the CompartmentType and SpeciesType (Level 2 only): the participant
    // physical type `SBO:0000236` in Version 3, the material entity `SBO:0000240` in Versions 4
    // and 5. No Version 2 row: the Version 2 specification states no numbered rule for these two
    // classes, and the suite has no Version 2 document for them. W9 consumes these rows.
    SboBranch {
        subject: SboSubject::CompartmentType,
        level_version: LevelVersion::L2V3,
        branches: &["SBO:0000236"],
    },
    SboBranch {
        subject: SboSubject::CompartmentType,
        level_version: LevelVersion::L2V4,
        branches: &["SBO:0000240"],
    },
    SboBranch {
        subject: SboSubject::CompartmentType,
        level_version: LevelVersion::L2V5,
        branches: &["SBO:0000240"],
    },
    SboBranch {
        subject: SboSubject::SpeciesType,
        level_version: LevelVersion::L2V3,
        branches: &["SBO:0000236"],
    },
    SboBranch {
        subject: SboSubject::SpeciesType,
        level_version: LevelVersion::L2V4,
        branches: &["SBO:0000240"],
    },
    SboBranch {
        subject: SboSubject::SpeciesType,
        level_version: LevelVersion::L2V5,
        branches: &["SBO:0000240"],
    },
];

/// The branches the subject's `sboTerm` must be derived from in `level_version`, `None` when the
/// table states no branch for the pair (the rule does not apply to that level and version).
pub(crate) fn branches_for(
    subject: SboSubject,
    level_version: LevelVersion,
) -> Option<&'static [&'static str]> {
    SBO_BRANCHES
        .iter()
        .find(|row| row.subject == subject && row.level_version == level_version)
        .map(|row| row.branches)
}

/// Whether `term` is derived from any of `branches`: whether `term` or any of its ancestors -
/// following **every** `is_a` parent, at every level - is one of them.
///
/// The branch term itself counts as derived. A term the ontology table does not hold is not
/// derived from anything (its ancestry is exactly itself, and a caller that asked for an unknown
/// term stays silent before it gets here). The walk is iterative and keeps the visited terms, so
/// a cycle in the ontology - the table holds none, and the ontology's own tests pin it - cannot
/// loop.
fn is_derived_from(term: &str, branches: &[&'static str]) -> bool {
    let mut visited: Vec<&str> = vec![term];
    let mut pending: Vec<&str> = vec![term];
    while let Some(current) = pending.pop() {
        if branches.contains(&current) {
            return true;
        }
        if let Some(row) = sbo_term(current) {
            for parent in row.parents {
                if !visited.contains(parent) {
                    visited.push(parent);
                    pending.push(parent);
                }
            }
        }
    }
    false
}

/// The phrase that names the branches of a rule in a report: `SBO:0000231 or SBO:0000004`.
fn branches_phrase(branches: &[&'static str]) -> String {
    branches
        .iter()
        .map(|branch| format!("'{branch}'"))
        .collect::<Vec<_>>()
        .join(" or ")
}

/// The branch check of one object: whether its `sboTerm` value is derived from the branch (or
/// one of the branches) the rule of `subject` states for the document's level and version.
///
/// `rule` is the id of the rule the object's class reports, and the call sites of the check hold
/// it as a literal, as the crate's other checks do it. The check reports nothing when:
///
///  * the rule is `10714` or `10715` and the document is not Level 3 (their Level 2 rows are
///    data until the W9 stages that implement those ids land);
///  * the table states no branch for the subject in the document's version (the rule does not
///    apply there - `10719` in a Version 1 document, say; `10718` at Level 2, where the table
///    states no row);
///  * the object carries no `sboTerm` attribute, or a malformed one (`10308` reports that);
///  * the term is not one the ontology table holds (task brief 3.4: an unknown fact is reported
///    nowhere);
///  * the term, or one of its ancestors, is a branch.
pub(crate) fn check_sbo_branch<T: SBase>(
    object: &T,
    subject: SboSubject,
    rule: &'static str,
    issues: &mut Vec<SbmlIssue>,
) {
    let element = object.xml_element();
    let Some(level_version) = document_level_version(element) else {
        return;
    };
    // The two Level 2 classes (`10714`, `10715`): the branch table carries their Level 2 rows,
    // but no call site emits those ids yet - the W9 stages that implement them own the Level 2
    // severity and the L2V3/V4/V5 texts - and until then the walk must not report them at Level 2.
    if level_version.level() != 3 && (rule == "10714" || rule == "10715") {
        return;
    }
    let Some(branches) = branches_for(subject, level_version) else {
        return;
    };
    let Some(term) = object.sbo_term().get() else {
        return;
    };
    let term = term.as_str();
    if sbo_term(term).is_none() || is_derived_from(term, branches) {
        return;
    }
    let message = format!(
        "The value of the sboTerm attribute ('{term}') on the <{}> is not a term derived from \
         {}, as the rule for the sboTerm branch of this object requires.",
        element.tag_name(),
        branches_phrase(branches),
    );
    issues.push(SbmlIssue::new(rule, element, message));
}

/// Rule `10708`: the `sboTerm` of the species references of a reaction.
///
/// The role of a reference - reactant, product or modifier - is a fact about the list that holds
/// it, so the check reads the three lists of the reaction rather than the reference itself; the
/// Level 3 branches are the same (`SBO:0000003`) for the three roles, and the Level 2 Version 3
/// row of the table distinguishes them (see the module documentation).
pub(crate) fn apply_rule_10708(reaction: &Reaction, issues: &mut Vec<SbmlIssue>) {
    if let Some(list) = reaction.reactants().get() {
        for reference in list.iter() {
            check_sbo_branch(&reference, SboSubject::Reactant, "10708", issues);
        }
    }
    if let Some(list) = reaction.products().get() {
        for reference in list.iter() {
            check_sbo_branch(&reference, SboSubject::Product, "10708", issues);
        }
    }
    if let Some(list) = reaction.modifiers().get() {
        for reference in list.iter() {
            check_sbo_branch(&reference, SboSubject::Modifier, "10708", issues);
        }
    }
}

/// Rule `10719`: the `sboTerm` of the `sbml` container element, a Level 3 Version 2 rule.
///
/// The check runs on the root outside the object walk (the container element is the one element
/// the walk does not visit as an object), once per document, and reports nothing unless the
/// document is a Level 3 Version 2 one that carries a term the ontology does not derive from the
/// modeling-framework branch.
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of
/// the current thread has fired while the root was read.
pub(crate) fn apply_rule_10719_to_root(
    root: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    let Some(level_version) = document_level_version(root) else {
        return Ok(());
    };
    if level_version != LevelVersion::L3V2 {
        return Ok(());
    }
    let Some(branches) = branches_for(SboSubject::SbmlRoot, level_version) else {
        return Ok(());
    };
    // The container element is read as raw XML here (the root is the one element the object walk
    // does not visit as an object): the attribute of an SBML element is written without a prefix,
    // so an unprefixed `sboTerm` is the attribute the rule is about, and a malformed value reads
    // as no term at all (`10308` and the root's own rules report it).
    let Some(term) = root
        .attributes()
        .into_iter()
        .find(|(name, _)| name.local_name_str() == "sboTerm" && name.namespace().is_none())
        .map(|(_, value)| value.as_str().to_string())
    else {
        return Ok(());
    };
    if sbo_term(term.as_str()).is_none() || is_derived_from(term.as_str(), branches) {
        return Ok(());
    }
    let message = format!(
        "The value of the sboTerm attribute ('{term}') on the <sbml> element is not a term \
         derived from {}, as the rule for the sboTerm branch of the container element requires.",
        branches_phrase(branches),
    );
    issues.push(SbmlIssue::new("10719", root, message));
    Ok(())
}

#[cfg(test)]
mod tests;
