//! The declared-unit rules: what the unit attributes of a model, its compartments and its species
//! may name.
//!
//! # What this module checks
//!
//! Ten rules of the specification state which units a unit-bearing attribute is allowed to name:
//! the six unit attributes of the [`Model`] (`timeUnits`, `volumeUnits`,
//! `areaUnits`, `lengthUnits`, `extentUnits`, `substanceUnits` - rules `20217` to `20221` and
//! `20233`), the `units` attribute of a [`Compartment`] read against its
//! `spatialDimensions` (rules `20507` to `20509`), and the `substanceUnits` attribute of a
//! [`Species`] (rule `20608`). Every one of them is a statement about a
//! *declared* unit - a unit string or a [`UnitDefinition`](crate::core::UnitDefinition) identifier
//! - and none of them compares two formulas, which is what the `105xx` family of W7.3/W7.4 does.
//!
//! The checks run as the `declared-units` phase of a validation call, once per model and per model
//! definition, with one [`UnitResolver`] per model (task brief 3.3). They report nothing when the
//! value they are given cannot be established (brief 3.4): a `kind` the document's version does not
//! admit is rule `20410`'s report, a malformed attribute value is the type check's, and an empty
//! `listOfUnits` in Level 3 Version 1 is rule `20413`'s - this module stays silent on all of those
//! shapes (brief 3.5). A dangling unit reference is rule `10313`'s report at Level 3, where this
//! module stays silent on it too; at Level 2 the rule itself reports it, because the Level 2 texts
//! state the admitted values closed (the Level 2 paragraph below).
//!
//! One further rule of the unit family lives in this module: `20412`, the removed predefined unit
//! `Celsius` (Level 2 Version 2 alone). It is a statement about the *names* a unit-bearing
//! attribute may carry rather than about what they may name, and it runs as its own `removed-units`
//! phase - the declared-units phase carries only Modeling-category rules, and a Validation-category
//! rule must not change when the work-skipping of the profile skips that phase (the pinning test
//! of `validation::profile` states the contract). [`check_celsius_references`] carries the
//! adjudications: the three attributes it reads, the two spellings, and the versions whose text
//! states no rule of this number.
//!
//! # The two mechanisms, and why each rule has its own
//!
//! The specification words the ten rules the same way - the value "should be either the units X,
//! dimensionless, or the identifier of a UnitDefinition object based on these units, or a
//! combination of these units" - but the suite's documents and the reference implementation
//! disagree about what "based on" means, and the disagreement is not one decision but two, split
//! by level:
//!
//! * **Level 3: a check of the unit kinds.** A value that names a predefined token must be one of
//!   the rule's bare tokens; a value that names a [`UnitDefinition`](crate::core::UnitDefinition) must consist - every `<unit>`
//!   element, at any exponent, scale or multiplier - only of the rule's admitted kinds. The
//!   dimensions a unit resolves to play no part: `timeUnits` over a definition of `hertz` (which is
//!   `s^-1`, dimensionally time) is reported, and `volumeUnits` over a definition of `avogadro`
//!   (dimensionless) is reported, while `volumeUnits` over `litre` times `metre` (dimensionally
//!   `m^7`) is not. The suite pins both sides: `20217-pass-00-09` (second and dimensionless
//!   together) passes, `20217-fail-01-05` and the `hertz`/`becquerel`/`katal` shapes are reported,
//!   and `20218-pass-00-11` (`litre^2` and `metre^1` together) passes where a dimensional reading
//!   would report it.
//! * **Level 2: a check of the dimensions.** The Level 2 texts of `20507` to `20509` and `20608`
//!   add exponent clauses the Level 3 texts dropped ("metre (with an exponent equal to 1)",
//!   "derived from 'mole' (with an exponent of 1)"), and the reference implementation enforces
//!   them: a one-dimensional compartment over `metre^2` is reported where Level 3 passes it, and a
//!   species over `mole^2` is reported (suite `20608-fail-01-07-sev2-l2v3`). The Level 2 check
//!   therefore resolves the value with the algebra of [`crate::core::validation::units`] and asks
//!   whether the result is dimensionless or has the same dimensions as one of the rule's target
//!   units - a unit is "based on" a target when it is convertible to it. `metre^3` passes a
//!   three-dimensional compartment, `litre^2` (`m^6`) does not, and `metre` does not either.
//!
//! The Level 2 texts also admit three words that are not predefined tokens at all - `length`,
//! `area` and `volume` (and `substance` for a species) - and the reference implementation admits
//! them literally (`20507` passes over `units="length"`, `20508` over `units="area"`, `20509` over
//! `units="volume"`, `20608` over `substanceUnits="substance"`); the L2 bare lists below carry
//! them. A Level 2 value that is neither a token, nor one of those words, nor the identifier of a
//! definition of the model is reported by the rule - the Level 2 texts state the admitted values
//! closed, and the reference implementation reports `20507` over `units="area"` on a
//! one-dimensional compartment (suite `20507-fail-01-05-sev2-l2v3`) and `20608` over a dangling
//! `substanceUnits` - where Level 3 stays silent and `10313` reports.
//!
//! # The empty definition
//!
//! A [`UnitDefinition`](crate::core::UnitDefinition) without any `<unit>` element resolves to `dimensionless` (the empty
//! product, and Level 3 Version 1 reports the shape itself under rule `20413`). The suite's three
//! empty-definition documents - `20217-fail-01-05`, `20219-fail-01-05`, `20220-fail-01-05`, all
//! Level 3 Version 2 - expect `20217`, `20219` and `20220` to report it: a definition that defines
//! no unit is "based on" nothing, and `20413` does not exist in Version 2 to report the shape.
//! In Level 3 Version 2, `20507` and `20508` report it too (the reference implementation does; no
//! suite document), while `20218`, `20221`, `20233`, `20509` and `20608` stay silent on it (the reference implementation
//! resolves the empty definition to `dimensionless`, which every one of those rules admits in some
//! form). In Level 3 Version 1, where `20413` reports the shape, and in Level 2, where the
//! dimension check admits the `dimensionless` the empty product resolves to, none of the ten rules
//! reports an empty definition. The asymmetry is the reference implementation's, the suite's documents pin the three
//! reporting rules, and the text says nothing about empty definitions; this module mirrors it and
//! names every rule's verdict in the [`DeclaredUnitRule`] table.
//!
//! # The calibration
//!
//! Every choice above comes from the suite's documents first and the reference implementation
//! second (task brief 3.6), over the oracle experiments of `/sandbox/tmp-w72` (the documents and
//! the per-rule verdicts are recorded in `notes/evidence/w72-calibration.md`). The per-rule
//! statements - bare tokens, admitted kinds, Level 2 targets, the empty-definition verdict - are
//! the [`DeclaredUnitRule`] constants below; the level and version gating is the text's:
//!
//! * `20217` to `20221` are stated for Level 3 Versions 1 and 2 only;
//! * `20233` is stated for Level 3 Version 2 only - a Version 1 document reports nothing under it
//!   (pinned by a test);
//! * `20507` to `20509` and `20608` are stated for Level 2 Versions 1 to 5 and Level 3 Versions 1
//!   and 2. The Version 1 specification states no numbered rule of these (the coverage matrix
//!   holds no Version 1 row), but its prose states the requirements - the compartment-units
//!   section: the units of the compartment size must agree with the number of spatial dimensions;
//!   the species-units section: the substance units must be a variant of mole or item - and the
//!   suite's Version 1 fail documents expect the reports, so W9 adjudicated the missing rows in
//!   favour of the prose and the suite (the numbering is a Version 2 artifact, as the `10801`
//!   precedent shows). The Version 1 text is narrower than the Version 2 one for `20608`, and the
//!   suite's Version 1 documents do not tell the readings apart; the check keeps the Level 2
//!   target table, the reports-less side of the two.
//!
//! The severities and the categories of the ten rows are the suite's: `Warning` and
//! [`crate::RuleCategory::Modeling`] (the newest Level 3 kind of every
//! id).
//!
//! # A note on the messages
//!
//! One message per rule id, worded for Level 3: the Level 2 admitted sets are wider (the four
//! literal words, the exponent clauses), so a Level 2 report's message names a subset of what the
//! Level 2 text admits. The message is advisory - the issue carries the element and the id, and
//! the rule table carries one severity per id - so the messages do not branch on level.

use crate::cancellation::CancellationCheck;
use crate::constants::version::{
    document_level_version, document_level_version_or_base, LevelVersion,
};
use crate::core::sbase::SId;
use crate::core::validation::units::{
    read_attribute, CanonicalUnit, Read, ResolvedUnit, UnitResolver, EXPONENT_ABSOLUTE_TOLERANCE,
};
use crate::core::{Compartment, Model, Species, Unit};
use crate::xml::{OptionalSbmlProperty, OptionalXmlChild, XmlElement, XmlProperty, XmlWrapper};
use crate::{SbmlIssue, SbmlResult};

/// The answer of one attribute value against one rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// The value names what the rule admits.
    Compliant,
    /// The value names something the rule does not admit: report.
    Violation,
    /// The value could not be established (brief 3.4): a dangling reference, a `kind` or an
    /// attribute value the structural layer reports, an unreadable identifier. Report nothing.
    Unknown,
}

/// What one rule admits, as a table the checks read.
///
/// The fields are the two mechanisms of the module documentation: `bare` and `kinds` are the
/// Level 3 statements (a predefined token, or a definition whose every `<unit>` kind is listed),
/// `literals` and `targets` are the Level 2 statements (the non-token words the Level 2 text
/// admits, and the units a value must be convertible to). A rule that exists at one level only
/// leaves the other level's fields unused. `targets` carries the `(token, exponent)` pairs whose
/// powers a Level 2 value must match in dimensions; every target token is admitted by every Level 2
/// version this crate checks.
struct DeclaredUnitRule {
    /// The predefined tokens a bare value may be (Level 3), and the resolvable tokens of Level 2.
    bare: &'static [&'static str],
    /// The `<unit>` kinds a referenced definition may consist of (Level 3).
    kinds: &'static [&'static str],
    /// The non-token values the Level 2 text admits literally (`length`, `area`, `volume`,
    /// `substance`).
    literals: &'static [&'static str],
    /// The Level 2 targets: `(token, exponent)` pairs whose powers a value must match in
    /// dimensions (or be dimensionless).
    targets: &'static [(&'static str, f64)],
    /// Whether a referenced definition with no `<unit>` element at all is a violation (Level 3
    /// Version 2; the module documentation states the evidence per rule).
    empty_definition_reports: bool,
    /// The admitted units, for the message.
    description: &'static str,
}

/// `timeUnits` (rule 20217): second or dimensionless, or a definition based on them.
const TIME_UNITS: DeclaredUnitRule = DeclaredUnitRule {
    bare: &["second", "dimensionless"],
    kinds: &["second", "dimensionless"],
    literals: &[],
    targets: &[("second", 1.0)],
    empty_definition_reports: true,
    description: "the unit 'second' or 'dimensionless', or the identifier of a UnitDefinition \
                  based on them",
};

/// `volumeUnits` (rule 20218): litre or dimensionless, or a definition based on them or on metre.
const VOLUME_UNITS: DeclaredUnitRule = DeclaredUnitRule {
    bare: &["litre", "dimensionless"],
    kinds: &["litre", "metre", "dimensionless"],
    literals: &[],
    targets: &[("metre", 3.0)],
    empty_definition_reports: false,
    description: "the unit 'litre' or 'dimensionless', or the identifier of a UnitDefinition \
                  based on them or on a unit derived from metre",
};

/// `areaUnits` (rule 20219): dimensionless, or a definition based on dimensionless or on metre.
const AREA_UNITS: DeclaredUnitRule = DeclaredUnitRule {
    bare: &["dimensionless"],
    kinds: &["metre", "dimensionless"],
    literals: &[],
    targets: &[("metre", 2.0)],
    empty_definition_reports: true,
    description: "'dimensionless', or the identifier of a UnitDefinition based on 'dimensionless' \
                  or on a unit derived from metre",
};

/// `lengthUnits` (rule 20220): metre or dimensionless, or a definition based on them.
const LENGTH_UNITS: DeclaredUnitRule = DeclaredUnitRule {
    bare: &["metre", "dimensionless"],
    kinds: &["metre", "dimensionless"],
    literals: &[],
    targets: &[("metre", 1.0)],
    empty_definition_reports: true,
    description: "the unit 'metre' or 'dimensionless', or the identifier of a UnitDefinition \
                  based on them",
};

/// `extentUnits` (rule 20221) and the model's `substanceUnits` (rule 20233): mole, item, avogadro,
/// dimensionless, kilogram or gram, or a definition based on them.
const SUBSTANCE_UNITS: DeclaredUnitRule = DeclaredUnitRule {
    bare: &[
        "mole",
        "item",
        "gram",
        "kilogram",
        "avogadro",
        "dimensionless",
    ],
    kinds: &[
        "mole",
        "item",
        "gram",
        "kilogram",
        "avogadro",
        "dimensionless",
    ],
    literals: &[],
    targets: &[("mole", 1.0), ("item", 1.0), ("gram", 1.0)],
    empty_definition_reports: false,
    description: "the units 'mole', 'item', 'avogadro', 'dimensionless', 'kilogram' or 'gram', or \
                  the identifier of a UnitDefinition based on them",
};

/// `units` of a one-dimensional compartment (rule 20507).
const COMPARTMENT_LENGTH: DeclaredUnitRule = DeclaredUnitRule {
    bare: &["metre", "dimensionless"],
    kinds: &["metre", "dimensionless"],
    literals: &["length"],
    targets: &[("metre", 1.0)],
    empty_definition_reports: true,
    description: "the unit 'metre' or 'dimensionless' (the Level 2 text also admits the word \
                  'length'), or the identifier of a UnitDefinition based on them",
};

/// `units` of a two-dimensional compartment (rule 20508).
const COMPARTMENT_AREA: DeclaredUnitRule = DeclaredUnitRule {
    bare: &["dimensionless"],
    kinds: &["metre", "dimensionless"],
    literals: &["area"],
    targets: &[("metre", 2.0)],
    empty_definition_reports: true,
    description: "'dimensionless' (the Level 2 text also admits the word 'area'), or the \
                  identifier of a UnitDefinition based on metre or on 'dimensionless'",
};

/// `units` of a three-dimensional compartment (rule 20509).
const COMPARTMENT_VOLUME: DeclaredUnitRule = DeclaredUnitRule {
    bare: &["litre", "dimensionless"],
    kinds: &["litre", "metre", "dimensionless"],
    literals: &["volume"],
    targets: &[("litre", 1.0), ("metre", 3.0)],
    empty_definition_reports: false,
    description: "the unit 'litre' (the Level 2 text also admits the word 'volume') or \
                  'dimensionless', or the identifier of a UnitDefinition based on litre, metre or \
                  'dimensionless'",
};

/// `substanceUnits` of a species (rule 20608): the substance units; the Level 2 text admits the
/// literal word `substance` and enforces the exponents of the units a definition names.
const SPECIES_SUBSTANCE_UNITS: DeclaredUnitRule = DeclaredUnitRule {
    bare: &[
        "mole",
        "item",
        "gram",
        "kilogram",
        "avogadro",
        "dimensionless",
    ],
    kinds: &[
        "mole",
        "item",
        "gram",
        "kilogram",
        "avogadro",
        "dimensionless",
    ],
    literals: &["substance"],
    targets: &[("mole", 1.0), ("item", 1.0), ("gram", 1.0)],
    empty_definition_reports: false,
    description: "the units 'mole', 'item', 'gram', 'kilogram', 'avogadro' or 'dimensionless' \
                  (the Level 2 text also admits the word 'substance'), or the identifier of a \
                  UnitDefinition based on them",
};

/// The checks of one model: its six unit attributes, its compartments and its species.
///
/// The caller runs this once per model and per model definition (task brief 3.3); the
/// `declared-units` phase of [`crate::Sbml::validate_profile`] is the caller, and the resolver is
/// built here, once for the model.
pub(crate) fn check_declared_units(
    model: &Model,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    let element = model.xml_element();
    let level_version = document_level_version_or_base(element);
    let resolver = UnitResolver::of_model(model);

    // The six unit attributes of the model: stated for Level 3 only (the Level 2 model has none
    // of them), `substanceUnits` for Version 2 only.
    if matches!(level_version, LevelVersion::L3V1 | LevelVersion::L3V2) {
        check_model_attribute(
            &resolver,
            element,
            &model.time_units(),
            "timeUnits",
            &TIME_UNITS,
            level_version,
            issues,
        );
        check_model_attribute(
            &resolver,
            element,
            &model.volume_units(),
            "volumeUnits",
            &VOLUME_UNITS,
            level_version,
            issues,
        );
        check_model_attribute(
            &resolver,
            element,
            &model.area_units(),
            "areaUnits",
            &AREA_UNITS,
            level_version,
            issues,
        );
        check_model_attribute(
            &resolver,
            element,
            &model.length_units(),
            "lengthUnits",
            &LENGTH_UNITS,
            level_version,
            issues,
        );
        check_model_attribute(
            &resolver,
            element,
            &model.extent_units(),
            "extentUnits",
            &SUBSTANCE_UNITS,
            level_version,
            issues,
        );
        if level_version == LevelVersion::L3V2 {
            check_model_attribute(
                &resolver,
                element,
                &model.substance_units(),
                "substanceUnits",
                &SUBSTANCE_UNITS,
                level_version,
                issues,
            );
        }
    }

    // The compartments and the species: `20507` to `20509` and `20608` are stated for Level 2
    // Versions 1 to 5 (the Version 1 prose states the requirements; the module documentation
    // names the adjudication) and both Level 3 versions.
    if applies_to_level(level_version) {
        if let Some(compartments) = model.compartments().get() {
            for compartment in compartments.iter() {
                check.tick()?;
                check_compartment(
                    &resolver,
                    compartment.xml_element(),
                    &compartment,
                    level_version,
                    issues,
                );
            }
        }
        if let Some(species) = model.species().get() {
            for s in species.iter() {
                check.tick()?;
                check_species(&resolver, s.xml_element(), &s, level_version, issues);
            }
        }
    }
    Ok(())
}

/// ### Rule 20412
/// The predefined unit `Celsius`, previously available in SBML Level 1 and Level 2 Version 1, was
/// removed as of Level 2 Version 2, and the Version 2 text requires that "any references to the
/// previously predefined unit `Celsius` must be removed". The rule is stated by the Version 2 text
/// alone - the Version 3 to 5 rule files state "Rule does not apply in SBML thisLV" - so the check
/// runs at Version 2 only, and the reference implementation's reports of the shape at Versions 3 to
/// 5 (it keeps the check alive; no suite document pins either side) are a divergence the text
/// decides against.
///
/// The three unit-bearing attributes of the Level 2 object model are the references the rule can
/// reach: the `units` attribute of a [Parameter](crate::core::Parameter) and of a
/// [Compartment], and the `substanceUnits` attribute of a
/// [Species] - the same three the Level 2 text of rule `10313` names. A `<parameter>` of a kinetic
/// law's `listOfParameters` is a [Parameter](crate::core::Parameter) of the Level 2 specification
/// too, and rule `20701` leaves its `Celsius` to this rule, so the check reads those as well. The
/// reference implementation reports the shape on the parameter alone (it answers a compartment or
/// species reference under `20509`/`20608` instead); the text's "any references" is wider, and no
/// suite document distinguishes the two scopes, so the check states the text.
///
/// Both spellings report: the Version 1 specification's value space holds `Celsius`, and the
/// suite's own Level 1 and Version 1 documents of the rule carry the lowercase `celsius` spelling
/// in the wild, which the reference implementation reports too. At Version 2 the lowercase
/// spelling is not a unit the version knows either, so the rule that reports it would otherwise
/// be `20701`/`10313` - and at Version 3 and 4 it is: the check there reports the token as an
/// unknown unit under those rules (the reference implementation answers `20412`, a divergence the
/// text decides against, as above). At Version 1 both spellings are legal units, and the suite's
/// Version 1 pass document of the rule directory carries the lowercase one.
///
/// A [UnitDefinition](crate::core::UnitDefinition) *named* `Celsius` is not a reference and stays
/// silent: from Version 2 on the name is no longer predefined, so the definition is an ordinary
/// user definition (rule `20401` does not name it - the Level 2 base-unit table holds no
/// `Celsius` - and the reference implementation stays silent on the shape too).
pub(crate) fn check_celsius_references(model: &Model, issues: &mut Vec<SbmlIssue>) {
    // The rule is stated by the Version 2 text alone (the function documentation names the
    // evidence), so the check is silent at every other level and version.
    let Some(level_version) = document_level_version(model.xml_element()) else {
        return;
    };
    if level_version != LevelVersion::L2V2 {
        return;
    }
    let celsius = |value: &SId| matches!(value.as_str(), "Celsius" | "celsius");
    if let Some(parameters) = model.parameters().get() {
        for parameter in parameters.iter() {
            if let Some(value) = written_unit_value(&parameter.units()) {
                if celsius(&value) {
                    let message = format!(
                        "The value of the 'units' attribute on the <parameter> ('{value}') refers \
                         to 'Celsius', a predefined unit removed as of SBML Level 2 Version 2: \
                         the reference must be replaced by a unit definition that converts \
                         between Celsius and kelvin.",
                        value = value.as_str()
                    );
                    issues.push(SbmlIssue::new("20412", parameter.xml_element(), &message));
                }
            }
        }
    }
    if let Some(compartments) = model.compartments().get() {
        for compartment in compartments.iter() {
            if let Some(value) = written_unit_value(&compartment.units()) {
                if celsius(&value) {
                    let message = format!(
                        "The value of the 'units' attribute on the <compartment> ('{value}') refers \
                         to 'Celsius', a predefined unit removed as of SBML Level 2 Version 2: \
                         the reference must be replaced by a unit definition that converts \
                         between Celsius and kelvin.",
                        value = value.as_str()
                    );
                    issues.push(SbmlIssue::new("20412", compartment.xml_element(), &message));
                }
            }
        }
    }
    if let Some(species) = model.species().get() {
        for s in species.iter() {
            if let Some(value) = written_unit_value(&s.substance_units()) {
                if celsius(&value) {
                    let message = format!(
                        "The value of the 'substanceUnits' attribute on the <species> ('{value}') refers \
                         to 'Celsius', a predefined unit removed as of SBML Level 2 Version 2: \
                         the reference must be replaced by a unit definition that converts \
                         between Celsius and kelvin.",
                        value = value.as_str()
                    );
                    issues.push(SbmlIssue::new("20412", s.xml_element(), &message));
                }
            }
        }
    }
    // The parameters of the kinetic laws: Level 2 `Parameter` objects of their own scope.
    if let Some(reactions) = model.reactions().get() {
        for reaction in reactions.iter() {
            let Some(law) = reaction.kinetic_law().get() else {
                continue;
            };
            for element in law.local_parameter_elements() {
                let Some(value) = element
                    .get_attribute("units")
                    .and_then(|value| SId::try_from(value.as_str()).ok())
                else {
                    continue;
                };
                if celsius(&value) {
                    let message = format!(
                        "The value of the 'units' attribute on the <parameter> ('{value}') of a \
                         <kineticLaw> refers to 'Celsius', a predefined unit removed as of SBML \
                         Level 2 Version 2: the reference must be replaced by a unit definition \
                         that converts between Celsius and kelvin.",
                        value = value.as_str()
                    );
                    issues.push(SbmlIssue::new("20412", &element, &message));
                }
            }
        }
    }
}

/// Whether the rule texts of `20507` to `20509` and `20608` state the rule for the version.
fn applies_to_level(level_version: LevelVersion) -> bool {
    matches!(
        level_version,
        LevelVersion::L2V1
            | LevelVersion::L2V2
            | LevelVersion::L2V3
            | LevelVersion::L2V4
            | LevelVersion::L2V5
            | LevelVersion::L3V1
            | LevelVersion::L3V2
    )
}

/// The value written on a unit-shaped attribute, when the checks can act on it.
///
/// An absent attribute and a value that is not a valid `SId` both answer `None`: the attribute
/// rules `10311` and the type check report those shapes, and the checks stay silent (brief 3.5).
fn written_unit_value(property: &OptionalSbmlProperty<'_, SId>) -> Option<SId> {
    match property.get_checked() {
        Ok(Some(value)) => Some(value),
        _ => None,
    }
}

/// One unit attribute of the model.
///
/// The six attributes are stated for Level 3 only, so the check is the Level 3 kind check; the
/// rule id is a literal at the `SbmlIssue::new` call, selected by the attribute name.
fn check_model_attribute(
    resolver: &UnitResolver,
    element: &XmlElement,
    property: &OptionalSbmlProperty<'_, SId>,
    attribute: &str,
    rule: &DeclaredUnitRule,
    level_version: LevelVersion,
    issues: &mut Vec<SbmlIssue>,
) {
    let Some(value) = written_unit_value(property) else {
        return;
    };
    let verdict = l3_verdict(resolver, value.as_str(), rule, level_version);
    if verdict == Verdict::Violation {
        let message = format!(
            "The value of the '{attribute}' attribute on the <model> ('{value}') is not {desc}.",
            desc = rule.description
        );
        // The rule id is a literal at the issue constructor, one per attribute (the module
        // documentation and the rule table name them).
        match attribute {
            "timeUnits" => issues.push(SbmlIssue::new("20217", element, &message)),
            "volumeUnits" => issues.push(SbmlIssue::new("20218", element, &message)),
            "areaUnits" => issues.push(SbmlIssue::new("20219", element, &message)),
            "lengthUnits" => issues.push(SbmlIssue::new("20220", element, &message)),
            "extentUnits" => issues.push(SbmlIssue::new("20221", element, &message)),
            "substanceUnits" => issues.push(SbmlIssue::new("20233", element, &message)),
            other => unreachable!("no declared-unit rule states the model attribute '{other}'"),
        };
    }
}

/// One compartment: `units` against its written `spatialDimensions`.
///
/// A compartment without a written `spatialDimensions` is not "having" one of them - the rule text
/// is about the attribute's value, and the reference implementation stays silent on the absent
/// attribute (the oracle experiments of the module documentation) - and a `spatialDimensions` the
/// type check reports (`20514`) is nobody's business here.
fn check_compartment(
    resolver: &UnitResolver,
    element: &XmlElement,
    compartment: &Compartment,
    level_version: LevelVersion,
    issues: &mut Vec<SbmlIssue>,
) {
    // The rule text is about a compartment "having" 1, 2 or 3 spatial dimensions; the tolerance
    // is the algebra's exponent tolerance, so a written `3.0` reads as `3`. Level 2 states the
    // default of the attribute (the component section of the Level 2 specification gives it the
    // value 3), so an absent attribute reads as 3 there; at Level 3 the checks read the written
    // value only - the Level 3 Version 2 text withdrew the default, and the Level 3 report is
    // pinned by the corpus.
    let written_sd = match compartment.spatial_dimensions().get_checked() {
        Ok(Some(value)) => value,
        Ok(None) if level_version.level() == 2 => 3.0,
        _ => return,
    };
    let (rule, dims) = if (written_sd - 1.0).abs() <= EXPONENT_ABSOLUTE_TOLERANCE {
        (&COMPARTMENT_LENGTH, 1)
    } else if (written_sd - 2.0).abs() <= EXPONENT_ABSOLUTE_TOLERANCE {
        (&COMPARTMENT_AREA, 2)
    } else if (written_sd - 3.0).abs() <= EXPONENT_ABSOLUTE_TOLERANCE {
        (&COMPARTMENT_VOLUME, 3)
    } else {
        return;
    };
    let Some(value) = written_unit_value(&compartment.units()) else {
        return;
    };
    let verdict = if level_version_matches_l2(level_version) {
        l2_verdict(resolver, value.as_str(), rule)
    } else {
        l3_verdict(resolver, value.as_str(), rule, level_version)
    };
    if verdict == Verdict::Violation {
        let message = format!(
            "The value of the 'units' attribute on the <compartment> with spatialDimensions of \
             {dims} ('{value}') is not {desc}.",
            desc = rule.description
        );
        match dims {
            1 => issues.push(SbmlIssue::new("20507", element, &message)),
            2 => issues.push(SbmlIssue::new("20508", element, &message)),
            _ => issues.push(SbmlIssue::new("20509", element, &message)),
        };
    }
}

/// One species: `substanceUnits`, under rule `20608`.
fn check_species(
    resolver: &UnitResolver,
    element: &XmlElement,
    species: &Species,
    level_version: LevelVersion,
    issues: &mut Vec<SbmlIssue>,
) {
    let Some(value) = written_unit_value(&species.substance_units()) else {
        return;
    };
    let verdict = if level_version_matches_l2(level_version) {
        l2_verdict(resolver, value.as_str(), &SPECIES_SUBSTANCE_UNITS)
    } else {
        l3_verdict(
            resolver,
            value.as_str(),
            &SPECIES_SUBSTANCE_UNITS,
            level_version,
        )
    };
    if verdict == Verdict::Violation {
        let message = format!(
            "The value of the 'substanceUnits' attribute on the <species> ('{value}') is not \
             {desc}.",
            desc = SPECIES_SUBSTANCE_UNITS.description
        );
        issues.push(SbmlIssue::new("20608", element, &message));
    }
}

/// The Level 2 versions whose texts state `20507` to `20509` and `20608`: every one of them,
/// Version 1 included - its prose states the requirements without the rule numbers, and the
/// suite's Version 1 documents pin the reports (the module documentation gives the reading).
fn level_version_matches_l2(level_version: LevelVersion) -> bool {
    matches!(
        level_version,
        LevelVersion::L2V1
            | LevelVersion::L2V2
            | LevelVersion::L2V3
            | LevelVersion::L2V4
            | LevelVersion::L2V5
    )
}

/// The Level 3 check: the admitted kinds (the module documentation states the evidence).
///
/// A bare value that is a predefined token the version admits must be one of the rule's bare
/// tokens; any other value names a [`UnitDefinition`](crate::core::UnitDefinition), whose every
/// `<unit>` must carry an admitted `kind`. A token the version does not admit, an identifier that
/// names no definition, and a `kind` the structural layer reports are `Unknown` (briefs 3.4/3.5).
fn l3_verdict(
    resolver: &UnitResolver,
    value: &str,
    rule: &DeclaredUnitRule,
    level_version: LevelVersion,
) -> Verdict {
    if resolver.admits_token(value) {
        return if rule.bare.contains(&value) {
            Verdict::Compliant
        } else {
            Verdict::Violation
        };
    }
    let Ok(sid) = SId::try_from(value) else {
        return Verdict::Unknown;
    };
    let Some(definition) = resolver.definition(&sid) else {
        return Verdict::Unknown;
    };
    match definition.units().get() {
        None => empty_definition_verdict(rule, level_version),
        Some(list) if list.iter().next().is_none() => empty_definition_verdict(rule, level_version),
        Some(list) => {
            // A unit the check cannot establish anywhere in the definition makes the whole
            // definition unknown, whatever the order of its units: the verdict reads every unit
            // before it reports.
            let mut verdict = Verdict::Compliant;
            for unit in list.iter() {
                match verdict_of_unit(resolver, &unit, rule) {
                    Verdict::Unknown => return Verdict::Unknown,
                    Verdict::Violation => verdict = Verdict::Violation,
                    Verdict::Compliant => {}
                }
            }
            verdict
        }
    }
}

/// One `<unit>` of a referenced definition, against the Level 3 kind list.
fn verdict_of_unit(resolver: &UnitResolver, unit: &Unit, rule: &DeclaredUnitRule) -> Verdict {
    let kind = match read_attribute::<String>(unit.xml_element(), "kind") {
        Read::Value(kind) => kind,
        // A `<unit>` without a `kind` is the dimensionless kind (the object model's default).
        Read::Absent => "dimensionless".to_string(),
        Read::Malformed => return Verdict::Unknown,
    };
    if !resolver.admits_token(&kind) {
        // A kind the version does not admit: rule 20410 (or the type check) reports it.
        return Verdict::Unknown;
    }
    if rule.kinds.contains(&kind.as_str()) {
        Verdict::Compliant
    } else {
        Verdict::Violation
    }
}

/// The verdict of a referenced definition with no units at all (the module documentation).
fn empty_definition_verdict(rule: &DeclaredUnitRule, level_version: LevelVersion) -> Verdict {
    if level_version == LevelVersion::L3V2 && rule.empty_definition_reports {
        Verdict::Violation
    } else {
        Verdict::Compliant
    }
}

/// The Level 2 check: convertibility to a target unit (the module documentation states the
/// evidence).
///
/// A literal word the Level 2 text admits (`length`, `area`, `volume`, `substance`) is compliant;
/// every other value resolves with the algebra, and the result is compliant when it is
/// dimensionless or has the dimensions of one of the rule's targets raised to their exponent. A
/// value that names neither a token the version admits, nor one of the literal words, nor a
/// definition of the model is a violation - the Level 2 texts state the admitted values closed -
/// while a definition whose `kind` the version does not admit, or whose attributes are malformed,
/// is `Unknown`: the structural layer reports those shapes (brief 3.5).
fn l2_verdict(resolver: &UnitResolver, value: &str, rule: &DeclaredUnitRule) -> Verdict {
    if rule.literals.contains(&value) {
        return Verdict::Compliant;
    }
    // The unit the value names: a predefined token the version admits, one of the five
    // predefined role identifiers of Level 2, or a definition of the model. A value that is
    // none of them names nothing - rules `10311` and `10313` report that shape and this rule
    // stays silent on it (brief 3.5): the suite's `10313-fail-01-02-sev2-l2v5` expects `10313`
    // alone on a dangling `substanceUnits`, and no Level 2 document of these rules expects a
    // report on a value that names no definition.
    // A model definition of a role identifier's name redefines the role (Table `tab:predefined`),
    // so the role's default unit stands only where no definition carries the name - the reading
    // `l2_unit` of `formula_units` gives the same values.
    let redefined = SId::try_from(value)
        .ok()
        .is_some_and(|sid| resolver.definition(&sid).is_some());
    let resolved = if resolver.admits_token(value) {
        resolver.resolve_unit_string(value)
    } else if let Some(canonical) = (!redefined)
        .then(|| l2_role_identifier_unit(resolver, value))
        .flatten()
    {
        ResolvedUnit::Known(canonical)
    } else {
        let Ok(sid) = SId::try_from(value) else {
            // Not even an identifier: rule `10311` states that shape at every version that
            // states it (Version 2 and later), and this rule stays silent (brief 3.5).
            return Verdict::Unknown;
        };
        let Some(definition) = resolver.definition(&sid) else {
            // A value that names nothing: an identifier no definition carries. At Level 2
            // Version 5 rule `10313` states the dangling reference and the suite's
            // `10313-fail-01-02-sev2-l2v5` expects `10313` alone, so this rule stays silent
            // (brief 3.5); at Versions 2 to 4 no rule of that number is stated (the rule text
            // reaches Version 5), the value violates this rule's own text, and the reference
            // implementation reports it here (the W7.2 oracle experiment on `avogadro`).
            return if resolver.version() == LevelVersion::L2V5 {
                Verdict::Unknown
            } else {
                Verdict::Violation
            };
        };
        // The definition exists: the structural layer owns a kind it does not admit and a
        // malformed attribute value, so the checks stay silent on those shapes.
        if let Some(list) = definition.units().get() {
            for unit in list.iter() {
                if unit_kind_unadmitted(resolver, &unit) {
                    return Verdict::Unknown;
                }
            }
        }
        resolver.resolve_unit_string(value)
    };
    match resolved {
        ResolvedUnit::Unknown => Verdict::Unknown,
        ResolvedUnit::Known(unit) => {
            if unit.is_dimensionless() {
                return Verdict::Compliant;
            }
            for (token, exponent) in rule.targets {
                let admitted = resolver
                    .resolve_unit_string(token)
                    .known()
                    .and_then(|base| base.pow(*exponent));
                if let Some(target) = admitted {
                    if unit.dimensions_equal(&target) {
                        return Verdict::Compliant;
                    }
                }
            }
            Verdict::Violation
        }
    }
}

/// The Level 2 verdict of one unit-attribute value against a list of dimension targets: the
/// `spatialSizeUnits` rules (`20605` to `20607`) and the event `timeUnits` rule (`21204`).
///
/// The shape is [`l2_verdict`]'s with the differences the suite's documents pin for this family,
/// whose texts state the admitted values closed:
///
///   * a value that names neither a token the version admits, nor one of the five predefined role
///     identifiers, nor a definition of the model is a violation - the suite's `21204-fail-01-01`
///     and `-03` over `parsec`, and the W9.4 experiment over a dangling `spatialSizeUnits`,
///     report. (The declared-unit family answers a dangling value `Unknown` at Version 5, where
///     `10313` states the shape; these rules are stated at Versions 1 and 2 alone, where no rule
///     of that number exists, so there is no shape for another rule to own.)
///   * a definition with no `listOfUnits` child at all stays `Unknown`: no suite document carries
///     the shape (the `21204-fail-01-02`/`-04` documents define `minutes` as a second squared,
///     which fails on its dimension), the empty product reads as dimensionless - an admitted
///     value - and the redefinition rules stay silent on the same shape, so a report would be
///     a guess.
///   * a role identifier (`length`, `area`, `volume`, `substance`, `time`) that the model
///     redefines names the model's definition, not the role's default unit, as in
///     [`l2_verdict`].
///   * a `listOfUnits` that is present but empty stays `Unknown`: rule `20409` reports that
///     shape (task brief 3.5, and the suite's `20409` documents carry it).
///
/// A definition whose `kind` the version does not admit, or whose attributes are malformed, stays
/// `Unknown` as in [`l2_verdict`] (the structural layer reports those shapes), and a value that
/// is not even an identifier stays `Unknown` (rule `10311` states that shape).
pub(crate) fn l2_attribute_verdict(
    resolver: &UnitResolver,
    value: &str,
    targets: &[(&'static str, f64)],
) -> Verdict {
    if resolver.admits_token(value) {
        return match resolver.resolve_unit_string(value) {
            ResolvedUnit::Known(unit) => dimension_verdict(&unit, resolver, targets),
            ResolvedUnit::Unknown => Verdict::Unknown,
        };
    }
    // A model definition of a role identifier's name redefines the role, so the role's default
    // unit stands only where no definition carries the name.
    let redefined = SId::try_from(value)
        .ok()
        .is_some_and(|sid| resolver.definition(&sid).is_some());
    if !redefined {
        if let Some(unit) = l2_role_identifier_unit(resolver, value) {
            return dimension_verdict(&unit, resolver, targets);
        }
    }
    let Ok(sid) = SId::try_from(value) else {
        // Not even an identifier: rule 10311 states that shape at every version that states it,
        // and this family stays silent on it (brief 3.5).
        return Verdict::Unknown;
    };
    let Some(definition) = resolver.definition(&sid) else {
        // The text states the admitted values closed, and a value that names no definition is
        // none of them.
        return Verdict::Violation;
    };
    match definition.units().get() {
        // No listOfUnits child at all: no document pins the shape, and the empty product reads
        // as dimensionless, so the family stays silent on it.
        None => Verdict::Unknown,
        Some(list) if list.is_empty() => {
            // Present but empty: rule 20409 reports that shape.
            Verdict::Unknown
        }
        Some(list) => {
            for unit in list.iter() {
                if unit_kind_unadmitted(resolver, &unit) {
                    return Verdict::Unknown;
                }
            }
            match resolver.resolve_unit_string(value) {
                ResolvedUnit::Known(unit) => dimension_verdict(&unit, resolver, targets),
                ResolvedUnit::Unknown => Verdict::Unknown,
            }
        }
    }
}

/// One resolved unit against the rule's dimension targets: dimensionless is admitted whatever
/// the rule's text says of it (every text of this family admits it), and so is a unit with the
/// dimensions of one of the targets raised to their exponent.
fn dimension_verdict(
    unit: &CanonicalUnit,
    resolver: &UnitResolver,
    targets: &[(&'static str, f64)],
) -> Verdict {
    if unit.is_dimensionless() {
        return Verdict::Compliant;
    }
    for (token, exponent) in targets {
        let admitted = resolver
            .resolve_unit_string(token)
            .known()
            .and_then(|base| base.pow(*exponent));
        if let Some(target) = admitted {
            if unit.dimensions_equal(&target) {
                return Verdict::Compliant;
            }
        }
    }
    Verdict::Violation
}

/// The unit one of the five predefined role identifiers of Level 2 stands for: `length` is
/// metre, `area` square metre, `volume` cubic metre (the predefined `volume` unit is the litre,
/// which is dimensionally cubic metre and the rules of this family compare dimensions), `substance`
/// mole and `time` second.
///
/// The identifiers are values of the type `UnitSId` the component section of the Level 2
/// specification lists (the redefinable ones, Table "SBML's predefined units"); a rule's own
/// `literals` name the ones it admits bare, and the rest reach this table: what they may stand
/// for is the rule's targets, and a value that is none of a token, a role identifier or a
/// definition names nothing and stays silent (see [`l2_verdict`]).
pub(crate) fn l2_role_identifier_unit(
    resolver: &UnitResolver,
    token: &str,
) -> Option<CanonicalUnit> {
    let power = |name: &str, exponent: f64| -> Option<CanonicalUnit> {
        resolver
            .resolve_unit_string(name)
            .known()
            .and_then(|base| base.pow(exponent))
    };
    match token {
        "length" => power("metre", 1.0),
        "area" => power("metre", 2.0),
        "volume" => power("metre", 3.0),
        "substance" => power("mole", 1.0),
        "time" => power("second", 1.0),
        _ => None,
    }
}

/// Whether one `<unit>` of a referenced definition carries a kind the version does not admit.
///
/// The Level 2 walk asks this before resolving: a definition over a kind like `avogadro` on a
/// Level 2 document is rule `20410`'s document, not this rule's (the oracle experiment on
/// `20608` over a definition of `avogadro` reports `20410` alone).
fn unit_kind_unadmitted(resolver: &UnitResolver, unit: &Unit) -> bool {
    match read_attribute::<String>(unit.xml_element(), "kind") {
        Read::Value(kind) => !resolver.admits_token(&kind),
        Read::Absent => false,
        Read::Malformed => true,
    }
}
#[cfg(test)]
mod tests {
    use crate::Sbml;

    /// The rule ids `document` reports, in report order.
    fn rule_ids(document: &str) -> Vec<String> {
        let sbml = Sbml::read_str(document).expect("the test document is well-formed XML");
        sbml.validate()
            .expect("validation runs")
            .iter()
            .map(|issue| issue.rule().to_string())
            .collect()
    }

    /// Whether `document` reports `id`.
    fn reports(document: &str, id: &str) -> bool {
        rule_ids(document).iter().any(|it| it == id)
    }

    /// A Level 3 document of the given version: `attributes` on the model, `body` inside it.
    fn l3(version: &str, attributes: &str, body: &str) -> String {
        let namespace = if version == "1" {
            "http://www.sbml.org/sbml/level3/version1/core"
        } else {
            "http://www.sbml.org/sbml/level3/version2/core"
        };
        format!(
            r#"<sbml xmlns="{namespace}" level="3" version="{version}"><model {attributes}>{body}</model></sbml>"#
        )
    }

    /// A Level 2 document of the given version.
    fn l2(version: &str, body: &str) -> String {
        // Level 2 Version 1's namespace carries no version suffix (the one without a suffix is
        // the Version 1 namespace; `version1` is not a published namespace and 20101 reports it).
        let namespace = if version == "1" {
            "http://www.sbml.org/sbml/level2".to_string()
        } else {
            format!("http://www.sbml.org/sbml/level2/version{version}")
        };
        format!(
            r#"<sbml xmlns="{namespace}" level="2" version="{version}"><model>{body}</model></sbml>"#
        )
    }

    /// One `<unit>` element with an explicit exponent.
    fn unit(kind: &str, exponent: &str) -> String {
        format!(r#"<unit kind="{kind}" exponent="{exponent}" scale="0" multiplier="1"/>"#)
    }

    /// One `<unit>` element with a scale and no multiplier (the defaults then apply).
    fn scaled_unit(kind: &str, exponent: &str, scale: &str) -> String {
        format!(r#"<unit kind="{kind}" exponent="{exponent}" scale="{scale}"/>"#)
    }

    /// A UnitDefinition over the given `<unit>` elements.
    fn ud(id: &str, units: &str) -> String {
        format!(r#"<unitDefinition id="{id}"><listOfUnits>{units}</listOfUnits></unitDefinition>"#)
    }

    /// A UnitDefinition without any `<unit>` element.
    fn empty_ud(id: &str) -> String {
        format!(r#"<unitDefinition id="{id}"><listOfUnits></listOfUnits></unitDefinition>"#)
    }

    /// The `listOfUnitDefinitions` container, or nothing when there are no definitions.
    fn udefs(defs: &str) -> String {
        if defs.is_empty() {
            String::new()
        } else {
            format!("<listOfUnitDefinitions>{defs}</listOfUnitDefinitions>")
        }
    }

    /// A compartment of the given written `spatialDimensions` and `units`.
    fn compartment(sd: &str, units: &str) -> String {
        format!(r#"<compartment id="c" spatialDimensions="{sd}" units="{units}" constant="true"/>"#)
    }

    /// A compartment without a written `spatialDimensions` (Level 3).
    fn compartment_without_sd(units: &str) -> String {
        format!(r#"<compartment id="c" units="{units}" constant="true"/>"#)
    }

    /// A Level 3 document with one compartment.
    fn l3_with_compartment(version: &str, compartment_xml: &str, defs: &str) -> String {
        l3(
            version,
            "",
            &format!(
                "{}<listOfCompartments>{compartment_xml}</listOfCompartments>",
                udefs(defs)
            ),
        )
    }

    /// A Level 2 document with one compartment (the L2 shape: no `constant` attribute).
    fn l2_with_compartment(version: &str, compartment_xml: &str, defs: &str) -> String {
        l2(
            version,
            &format!(
                "{}<listOfCompartments>{compartment_xml}</listOfCompartments>",
                udefs(defs)
            ),
        )
    }

    /// A Level 3 document with one compartment and one species, `substance` being the species'
    /// written `substanceUnits` (none when `None`) and `model_attributes` landing on the model.
    fn l3_with_species(
        version: &str,
        substance: Option<&str>,
        model_attributes: &str,
        defs: &str,
    ) -> String {
        let substance_attribute = substance
            .map(|value| format!(r#" substanceUnits="{value}""#))
            .unwrap_or_default();
        l3(
            version,
            model_attributes,
            &format!(
                "{}<listOfCompartments><compartment id=\"c\" spatialDimensions=\"3\" \
                 constant=\"true\"/></listOfCompartments><listOfSpecies><species id=\"s\" \
                 compartment=\"c\"{substance_attribute} hasOnlySubstanceUnits=\"false\" \
                 boundaryCondition=\"false\" constant=\"false\"/></listOfSpecies>",
                udefs(defs)
            ),
        )
    }

    /// A Level 2 document with one compartment and one species (the L2 shape).
    fn l2_with_species(version: &str, substance: Option<&str>, defs: &str) -> String {
        let substance_attribute = substance
            .map(|value| format!(r#" substanceUnits="{value}""#))
            .unwrap_or_default();
        l2(
            version,
            &format!(
                "{}<listOfCompartments><compartment id=\"c\" spatialDimensions=\"3\"/></listOfCompartments>\
                 <listOfSpecies><species id=\"s\" compartment=\"c\"{substance_attribute}/></listOfSpecies>",
                udefs(defs)
            ),
        )
    }

    /// The six model attributes: a violating value reports exactly its own rule, a passing value
    /// reports nothing. The pairs are the suite's documents' shapes (`20217` to `20221`, `20233`).
    #[test]
    fn the_six_model_attributes_report_their_own_rule_and_no_other() {
        let cases = [
            ("timeUnits", "mole", "second", "20217"),
            ("volumeUnits", "metre", "litre", "20218"),
            ("areaUnits", "metre", "dimensionless", "20219"),
            ("lengthUnits", "weber", "metre", "20220"),
            ("extentUnits", "ampere", "mole", "20221"),
            ("substanceUnits", "ampere", "mole", "20233"),
        ];
        for (attribute, violating, passing, id) in cases {
            let bad = l3("2", &format!(r#"{attribute}="{violating}""#), "");
            assert_eq!(
                rule_ids(&bad),
                vec![id.to_string()],
                "the {attribute} value '{violating}' reports only {id}"
            );
            let good = l3("2", &format!(r#"{attribute}="{passing}""#), "");
            assert!(
                !reports(&good, id),
                "the {attribute} value '{passing}' does not report {id}: {:?}",
                rule_ids(&good)
            );
        }
    }

    /// The Level 3 check is of the unit kinds, not of the dimensions: `hertz` (dimensionally
    /// time) fails `timeUnits`, `avogadro` (dimensionless) fails `volumeUnits`, and a definition
    /// over `litre` and `metre` (dimensionally `m^7`) passes `volumeUnits` - the suite's
    /// `20218-pass-00-11` shape.
    #[test]
    fn the_level_3_check_is_of_kinds_and_not_of_dimensions() {
        let hertz = l3(
            "2",
            r#"timeUnits="t""#,
            &udefs(&ud("t", &unit("hertz", "1"))),
        );
        assert!(
            reports(&hertz, "20217"),
            "timeUnits over hertz is reported: {hertz:?} -> {:?}",
            rule_ids(&hertz)
        );
        let second_and_dimless = l3(
            "2",
            r#"timeUnits="t""#,
            &udefs(&ud(
                "t",
                &(unit("second", "2") + &unit("dimensionless", "1")),
            )),
        );
        assert!(
            !reports(&second_and_dimless, "20217"),
            "timeUnits over second and dimensionless passes: {:?}",
            rule_ids(&second_and_dimless)
        );
        let litre_and_metre = l3(
            "2",
            r#"volumeUnits="v""#,
            &udefs(&ud("v", &(unit("litre", "2") + &unit("metre", "1")))),
        );
        assert!(
            !reports(&litre_and_metre, "20218"),
            "volumeUnits over litre^2 and metre passes: {:?}",
            rule_ids(&litre_and_metre)
        );
        let avogadro = l3(
            "2",
            r#"volumeUnits="v""#,
            &udefs(&ud("v", &unit("avogadro", "1"))),
        );
        assert!(
            reports(&avogadro, "20218"),
            "volumeUnits over avogadro is reported: {:?}",
            rule_ids(&avogadro)
        );
    }

    /// An empty definition: reported under `20217`, `20219`, `20220`, `20507` and `20508`
    /// (the suite's three empty-definition documents and the reference implementation), silent
    /// under the other five. Level 3 Version 1 stays silent everywhere: rule `20413` reports the
    /// empty container itself there.
    #[test]
    fn an_empty_definition_reports_under_the_pinned_rules_and_stays_silent_under_the_rest() {
        let model_cases = [
            ("timeUnits", "20217", true),
            ("volumeUnits", "20218", false),
            ("areaUnits", "20219", true),
            ("lengthUnits", "20220", true),
            ("extentUnits", "20221", false),
            ("substanceUnits", "20233", false),
        ];
        for (attribute, id, reported) in model_cases {
            let document = l3("2", &format!(r#"{attribute}="t""#), &udefs(&empty_ud("t")));
            assert_eq!(
                reports(&document, id),
                reported,
                "the empty definition under {attribute} (Version 2): {:?}",
                rule_ids(&document)
            );
            // The same document at Version 1: `20413` reports the empty container, this rule is
            // silent (and `20233` does not exist at Version 1 at all).
            let version_1 = l3("1", &format!(r#"{attribute}="t""#), &udefs(&empty_ud("t")));
            assert!(
                !reports(&version_1, id),
                "the empty definition under {attribute} (Version 1) is silent: {:?}",
                rule_ids(&version_1)
            );
        }
        let compartment_cases = [
            ("1", "20507", true),
            ("2", "20508", true),
            ("3", "20509", false),
        ];
        for (sd, id, reported) in compartment_cases {
            let document = l3_with_compartment("2", &compartment(sd, "t"), &empty_ud("t"));
            assert_eq!(
                reports(&document, id),
                reported,
                "the empty definition on a {sd}-dimensional compartment: {:?}",
                rule_ids(&document)
            );
        }
        let species = l3_with_species("2", Some("t"), "", &empty_ud("t"));
        assert!(
            !reports(&species, "20608"),
            "the empty definition on a species is silent: {:?}",
            rule_ids(&species)
        );
        // Version 1: 20413 owns the empty container.
        let version_1 = l3_with_compartment("1", &compartment("1", "t"), &empty_ud("t"));
        assert!(
            reports(&version_1, "20413") && !reports(&version_1, "20507"),
            "Version 1 reports the empty container under 20413 and not 20507: {:?}",
            rule_ids(&version_1)
        );
    }

    /// Rule `20233` is stated for Level 3 Version 2 only: the Version 1 document with the same
    /// attribute reports nothing under it.
    #[test]
    fn the_substance_attribute_of_the_model_is_version_2_only() {
        let version_1 = l3("1", r#"substanceUnits="ampere""#, "");
        assert!(
            !reports(&version_1, "20233"),
            "the Version 1 document reports nothing under 20233: {:?}",
            rule_ids(&version_1)
        );
        let version_2 = l3("2", r#"substanceUnits="ampere""#, "");
        assert_eq!(rule_ids(&version_2), vec!["20233".to_string()]);
    }

    /// A dangling unit reference and a `kind` the version does not admit belong to rules `10313`
    /// and `20410`: these checks stay silent on them (briefs 3.4/3.5).
    #[test]
    fn a_dangling_reference_and_an_unadmitted_kind_stay_silent() {
        let dangling = l3("2", r#"timeUnits="no_such_ud""#, "");
        assert!(
            !reports(&dangling, "20217") && reports(&dangling, "10313"),
            "the dangling reference is 10313's report: {:?}",
            rule_ids(&dangling)
        );
        let unadmitted = l3(
            "2",
            r#"timeUnits="t""#,
            &udefs(&ud("t", &unit("minute", "1"))),
        );
        assert!(
            !reports(&unadmitted, "20217") && reports(&unadmitted, "20410"),
            "the unadmitted kind is 20410's report: {:?}",
            rule_ids(&unadmitted)
        );
        // A value that is not a valid SId at all: the attribute syntax rules own it.
        let malformed = l3("2", r#"timeUnits="1abc""#, "");
        assert!(
            !reports(&malformed, "20217"),
            "the malformed value is silent here: {:?}",
            rule_ids(&malformed)
        );
    }

    /// The compartment and species reports sit on the offending element, not on the model, so a
    /// reader of the issue can find which compartment or species it is about.
    #[test]
    fn the_compartment_and_species_reports_sit_on_their_element() {
        let locations = |document: &str, id: &str| -> Vec<String> {
            Sbml::read_str(document)
                .expect("the test document is well-formed XML")
                .validate()
                .expect("validation runs")
                .iter()
                .filter(|issue| issue.rule() == id)
                .map(|issue| issue.location())
                .collect()
        };
        let compartment = l3_with_compartment("2", &compartment("1", "litre"), "");
        let found = locations(&compartment, "20507");
        assert!(
            found.len() == 1 && found[0].ends_with("> compartment \"c\""),
            "{found:?}"
        );
        let species = l3_with_species("2", Some("t"), "", &ud("t", &unit("second", "1")));
        let found = locations(&species, "20608");
        assert!(
            found.len() == 1 && found[0].contains("> species "),
            "{found:?}"
        );
    }

    /// The compartment rules read the written `spatialDimensions`: an absent or foreign value
    /// makes them silent, a written `3.0` reads as `3`.
    #[test]
    fn the_compartment_rules_read_the_written_spatial_dimensions() {
        let without_sd = l3_with_compartment("2", &compartment_without_sd("mole"), "");
        assert!(
            !reports(&without_sd, "20507")
                && !reports(&without_sd, "20508")
                && !reports(&without_sd, "20509"),
            "a compartment without a written spatialDimensions is silent: {:?}",
            rule_ids(&without_sd)
        );
        let zero = l3_with_compartment("2", &compartment("0", "mole"), "");
        assert!(
            !reports(&zero, "20507") && !reports(&zero, "20508") && !reports(&zero, "20509"),
            "a zero-dimensional compartment is silent: {:?}",
            rule_ids(&zero)
        );
        let one = l3_with_compartment("2", &compartment("1", "litre"), "");
        assert_eq!(rule_ids(&one), vec!["20507".to_string()]);
        let two = l3_with_compartment("2", &compartment("2", "t"), &ud("t", &unit("litre", "1")));
        assert_eq!(rule_ids(&two), vec!["20508".to_string()]);
        let three_metre = l3_with_compartment("2", &compartment("3", "metre"), "");
        assert_eq!(rule_ids(&three_metre), vec!["20509".to_string()]);
        let three_litre = l3_with_compartment("2", &compartment("3", "litre"), "");
        assert!(
            !reports(&three_litre, "20509"),
            "litre passes a three-dimensional compartment: {:?}",
            rule_ids(&three_litre)
        );
        let three_mole =
            l3_with_compartment("2", &compartment("3", "t"), &ud("t", &unit("mole", "1")));
        assert_eq!(rule_ids(&three_mole), vec!["20509".to_string()]);
        let decimal = l3_with_compartment("2", &compartment("3.0", "mole"), "");
        assert_eq!(
            rule_ids(&decimal),
            vec!["20509".to_string()],
            "a written 3.0 reads as 3: {:?}",
            rule_ids(&decimal)
        );
        let malformed = l3_with_compartment("2", &compartment("three", "mole"), "");
        assert!(
            !reports(&malformed, "20507")
                && !reports(&malformed, "20508")
                && !reports(&malformed, "20509"),
            "a spatialDimensions the type check reports is silent here: {:?}",
            rule_ids(&malformed)
        );
    }

    /// The Level 3 compartment check admits any exponent of an admitted kind: the Version 1 and
    /// Version 2 texts' exponent clauses are not enforced at Level 3 (the reference implementation
    /// is not either; the module documentation records the choice).
    #[test]
    fn the_level_3_compartment_check_admits_any_exponent_of_an_admitted_kind() {
        let one = l3_with_compartment("2", &compartment("1", "t"), &ud("t", &unit("metre", "2")));
        assert!(
            !reports(&one, "20507"),
            "metre^2 passes a one-dimensional compartment at Level 3: {:?}",
            rule_ids(&one)
        );
        let two = l3_with_compartment("2", &compartment("2", "t"), &ud("t", &unit("metre", "1")));
        assert!(
            !reports(&two, "20508"),
            "metre^1 passes a two-dimensional compartment at Level 3: {:?}",
            rule_ids(&two)
        );
        let three = l3_with_compartment("2", &compartment("3", "t"), &ud("t", &unit("metre", "1")));
        assert!(
            !reports(&three, "20509"),
            "metre^1 passes a three-dimensional compartment at Level 3: {:?}",
            rule_ids(&three)
        );
        let litre_squared =
            l3_with_compartment("2", &compartment("3", "t"), &ud("t", &unit("litre", "2")));
        assert!(
            !reports(&litre_squared, "20509"),
            "litre^2 passes a three-dimensional compartment at Level 3: {:?}",
            rule_ids(&litre_squared)
        );
    }

    /// The Level 2 compartment check enforces the exponent clauses of its text and admits the
    /// literal words the Level 2 text states (`length`, `area`, `volume`); a value that names
    /// nothing is a violation (the reference implementation reports it, and the suite's
    /// `20507-fail-01-05-sev2-l2v3` pins `area` on a one-dimensional compartment).
    #[test]
    fn the_level_2_compartment_check_enforces_the_exponents_and_the_literal_words() {
        let cases: &[(&str, &str, &str, bool)] = &[
            // (spatialDimensions, units value, definitions, the rule reports?)
            ("1", "metre", "", false),
            ("1", "length", "", false),
            ("1", "dimensionless", "", false),
            ("1", "area", "", true),
            ("1", "t", &ud("t", &unit("metre", "1")), false),
            ("1", "t", &ud("t", &unit("metre", "2")), true),
            ("1", "t", &ud("t", &unit("litre", "1")), true),
            ("1", "no_such_ud", "", true),
            ("2", "area", "", false),
            ("2", "dimensionless", "", false),
            ("2", "metre", "", true),
            ("2", "t", &ud("t", &unit("metre", "2")), false),
            ("2", "t", &ud("t", &unit("metre", "1")), true),
            ("2", "t", &ud("t", &unit("metre", "3")), true),
            ("2", "t", &ud("t", &unit("litre", "1")), true),
            ("3", "volume", "", false),
            ("3", "litre", "", false),
            ("3", "dimensionless", "", false),
            ("3", "length", "", true),
            ("3", "metre", "", true),
            ("3", "t", &ud("t", &unit("metre", "3")), false),
            ("3", "t", &ud("t", &unit("metre", "1")), true),
            ("3", "t", &ud("t", &unit("litre", "2")), true),
            (
                "3",
                "t",
                &ud("t", &scaled_unit("dimensionless", "3", "-2")),
                false,
            ),
            ("3", "t", &empty_ud("t"), false),
        ];
        for (sd, units, defs, expected) in cases {
            let document = l2_with_compartment("3", &compartment(sd, units), defs);
            let id = match *sd {
                "1" => "20507",
                "2" => "20508",
                _ => "20509",
            };
            assert_eq!(
                reports(&document, id),
                *expected,
                "L2V3 compartment sd={sd} units={units} ({defs}): {id} reports? {:?}",
                rule_ids(&document)
            );
        }
    }

    /// The species rule at Level 3: the reported shapes are the suite's (`20608-fail-01-23` over
    /// `time`, a definition of `second`), the passing shapes the suite's pass documents (a
    /// definition of `mole`, of `avogadro`, of `dimensionless`), and the exponent clauses of the
    /// Version 1 and 2 texts are not enforced at Level 3.
    #[test]
    fn the_species_rule_reports_under_level_3_and_passes_the_suite_shapes() {
        let time = l3_with_species("2", Some("t"), "", &ud("t", &unit("second", "1")));
        assert_eq!(rule_ids(&time), vec!["20608".to_string()]);
        let concentration = l3_with_species(
            "2",
            Some("t"),
            "",
            &ud("t", &(unit("mole", "1") + &unit("litre", "-1"))),
        );
        assert!(
            reports(&concentration, "20608"),
            "a species over mole per litre is reported: {:?}",
            rule_ids(&concentration)
        );
        for passing in [
            "mole",
            "item",
            "gram",
            "kilogram",
            "avogadro",
            "dimensionless",
        ] {
            let document = l3_with_species("2", Some(passing), "", "");
            assert!(
                !reports(&document, "20608"),
                "the token {passing} passes: {:?}",
                rule_ids(&document)
            );
        }
        let mole_squared = l3_with_species("2", Some("t"), "", &ud("t", &unit("mole", "2")));
        assert!(
            !reports(&mole_squared, "20608"),
            "mole^2 passes at Level 3 (the exponent clause is Level 2's): {:?}",
            rule_ids(&mole_squared)
        );
        let avogadro_squared =
            l3_with_species("2", Some("t"), "", &ud("t", &unit("avogadro", "2")));
        assert!(
            !reports(&avogadro_squared, "20608"),
            "avogadro^2 passes at Level 3: {:?}",
            rule_ids(&avogadro_squared)
        );
        let absent = l3_with_species("2", None, r#"substanceUnits="ampere""#, "");
        assert!(
            !reports(&absent, "20608") && reports(&absent, "20233"),
            "a species without the attribute is silent; the model reports 20233: {:?}",
            rule_ids(&absent)
        );
    }

    /// The species rule at Level 2: the exponent clauses are enforced (the suite's
    /// `20608-fail-01-07-sev2-l2v3` is `mole^2`), the literal word `substance` passes, and a
    /// value that names nothing is reported (the reference implementation reports it; the
    /// Version 2 text states the admitted values closed).
    #[test]
    fn the_level_2_species_rule_enforces_the_exponents_and_the_literal_word() {
        let cases: &[(&str, bool)] = &[
            ("t-mole2", true),
            ("t-mole1", false),
            ("substance", false),
            // `avogadro` is a Level 3 token: a Level 2 document has no such unit, so the value
            // names nothing, like `no_such_ud` below (the Level 2 text does not list it).
            ("avogadro", true),
            ("t-gram2", true),
            ("t-item2", true),
            ("t-kilogram2", true),
            ("no_such_ud", true),
            ("mole", false),
            ("kilogram", false),
            ("dimensionless", false),
            ("t-dimless", false),
        ];
        for (case, expected) in cases {
            let document = match *case {
                "t-mole2" => l2_with_species("3", Some("t"), &ud("t", &unit("mole", "2"))),
                "t-mole1" => l2_with_species("3", Some("t"), &ud("t", &unit("mole", "1"))),
                "substance" => l2_with_species("3", Some("substance"), ""),
                "avogadro" => l2_with_species("3", Some("avogadro"), ""),
                "t-gram2" => l2_with_species("3", Some("t"), &ud("t", &unit("gram", "2"))),
                "t-item2" => l2_with_species("3", Some("t"), &ud("t", &unit("item", "2"))),
                "t-kilogram2" => l2_with_species("3", Some("t"), &ud("t", &unit("kilogram", "2"))),
                "no_such_ud" => l2_with_species("3", Some("no_such_ud"), ""),
                "mole" => l2_with_species("3", Some("mole"), ""),
                "kilogram" => l2_with_species("3", Some("kilogram"), ""),
                "dimensionless" => l2_with_species("3", Some("dimensionless"), ""),
                _ => l2_with_species("3", Some("t"), &ud("t", &unit("dimensionless", "1"))),
            };
            assert_eq!(
                reports(&document, "20608"),
                *expected,
                "L2V3 species {case}: 20608 reports? {:?}",
                rule_ids(&document)
            );
        }
    }

    /// The Level 2 Version 1 documents are checked with the Level 2 reading: the Version 1
    /// specification states the requirements in its prose (the compartment-units and
    /// species-units sections: the units of the compartment size must agree with the number of
    /// spatial dimensions, and the substance units must be a variant of mole or item), the suite's
    /// Version 1 fail documents expect the reports (`20507-fail-01-01-sev2-l2v1` and the
    /// `20608-fail-01-01-sev2-l2v1` shape), and W9 adjudicated the coverage matrix's missing
    /// Version 1 rows in favour of the prose and the suite (the numbering is a Version 2 artifact,
    /// as the 10801 precedent shows). The Version 1 text is narrower than the Version 2 one for
    /// `20608` ("a variant of mole or item units", no gram or dimensionless), and the suite's
    /// Version 1 documents do not tell the two readings apart; the check keeps the Level 2 target
    /// table, the reports-less side of the two.
    #[test]
    fn the_level_2_version_1_documents_are_checked_with_the_level_2_reading() {
        let document = l2_with_compartment("1", &compartment("1", "area"), "");
        assert!(
            reports(&document, "20507"),
            "the Version 1 compartment is reported: {:?}",
            rule_ids(&document)
        );
        let species = l2_with_species("1", Some("time"), "");
        assert!(
            reports(&species, "20608"),
            "the Version 1 species is reported: {:?}",
            rule_ids(&species)
        );
    }

    /// A model definition of a role identifier's name redefines the role: a one-dimensional
    /// compartment in `volume` reports when `volume` keeps its default cubic metre, and reports
    /// nothing when the model redefines `volume` as dimensionless.
    #[test]
    fn a_redefined_role_identifier_takes_the_definition() {
        let default = l2_with_compartment("3", &compartment("1", "volume"), "");
        assert!(
            reports(&default, "20507"),
            "the default volume is not a length: {:?}",
            rule_ids(&default)
        );
        let redefined = l2_with_compartment(
            "3",
            &compartment("1", "volume"),
            &ud("volume", &unit("dimensionless", "1")),
        );
        assert!(
            !reports(&redefined, "20507"),
            "the redefined volume is dimensionless: {:?}",
            rule_ids(&redefined)
        );
    }

    /// The fault shapes the structural layer owns: a malformed attribute value (the type check
    /// reports it under 20416 and its family) and a `kind` that names a definition identifier
    /// (the cycle shape the non-hierarchical rule forbids; 20410 reports it). These checks stay
    /// silent on both (briefs 3.4/3.5) - the Level 3 kind check never reads the exponent at all,
    /// and the Level 2 dimension check cannot establish a unit whose attributes are malformed.
    #[test]
    fn the_fault_shapes_the_structural_layer_owns_stay_silent() {
        let malformed =
            l2_with_compartment("3", &compartment("1", "t"), &ud("t", &unit("metre", "abc")));
        assert!(
            !reports(&malformed, "20507") && reports(&malformed, "20416"),
            "the malformed exponent is 20416's report: {:?}",
            rule_ids(&malformed)
        );
        let malformed_l3 =
            l3_with_compartment("2", &compartment("1", "t"), &ud("t", &unit("metre", "abc")));
        assert!(
            !reports(&malformed_l3, "20507") && reports(&malformed_l3, "20416"),
            "the Level 3 kind check is silent on the malformed exponent: {:?}",
            rule_ids(&malformed_l3)
        );
        let cycle = l3(
            "2",
            r#"timeUnits="t""#,
            &udefs(&(ud("t", &unit("s", "1")) + &ud("s", &unit("t", "1")))),
        );
        assert!(
            !reports(&cycle, "20217") && reports(&cycle, "20410"),
            "the kind cycle is 20410's report: {:?}",
            rule_ids(&cycle)
        );
        // A definition that mixes a rejected kind (`hertz`) with a kind the version does not
        // admit (`minute`) is unknown whatever the order of its units.
        for units in [
            unit("hertz", "1") + &unit("minute", "1"),
            unit("minute", "1") + &unit("hertz", "1"),
        ] {
            let mixed = l3("2", r#"timeUnits="t""#, &udefs(&ud("t", &units)));
            assert!(
                !reports(&mixed, "20217"),
                "an unadmitted kind anywhere makes the definition unknown: {:?}",
                rule_ids(&mixed)
            );
        }
    }

    /// The `declared-units` phase does no work when the profile excludes all ten rules, and runs
    /// under the complete profile.
    #[test]
    fn a_profile_that_excludes_every_rule_of_the_phase_skips_it() {
        use crate::validation::profile::skip_spy;
        use crate::validation::ValidationProfile;

        let document = Sbml::read_str(&l3("2", r#"timeUnits="mole""#, "")).expect("well-formed");
        skip_spy::reset();
        let complete = ValidationProfile::complete();
        let report = document
            .validate_profile(&complete, &[])
            .expect("validation runs");
        assert!(
            report.iter().any(|issue| issue.rule() == "20217"),
            "the complete profile reports 20217: {report:?}"
        );
        assert!(
            !skip_spy::skipped().contains(&"declared-units".to_string()),
            "the phase runs under the complete profile: {:?}",
            skip_spy::skipped()
        );

        let mut excluding = ValidationProfile::complete();
        for id in [
            "20217", "20218", "20219", "20220", "20221", "20233", "20507", "20508", "20509",
            "20608",
        ] {
            excluding = excluding.without_rule(id);
        }
        skip_spy::reset();
        let report = document
            .validate_profile(&excluding, &[])
            .expect("validation runs");
        assert!(
            !report.iter().any(|issue| issue.rule() == "20217"),
            "the excluded profile reports nothing: {report:?}"
        );
        assert!(
            skip_spy::skipped().contains(&"declared-units".to_string()),
            "the phase is skipped when every rule of it is out: {:?}",
            skip_spy::skipped()
        );
        skip_spy::reset();
    }

    /// ### Rule 20412
    /// The removed predefined unit `Celsius`: a reference to it in one of the three unit-bearing
    /// attributes reports `20412` at Version 2 alone. Version 1 admits both spellings (the suite's
    /// Version 1 pass document carries the lowercase one); Versions 3 to 5 state no rule of this
    /// number, and the reference there is an ordinary unknown token (`20701` at Versions 3 and 4,
    /// `10313` at Version 5); a definition *named* Celsius is not a reference.
    #[test]
    fn the_removed_celsius_unit_reports_20412_at_version_2_only() {
        let parameter_doc = |version: &str, units: &str| {
            l2(
                version,
                &format!(
                    r#"<listOfParameters><parameter id="p" units="{units}" value="1"/></listOfParameters>"#
                ),
            )
        };
        // Version 2: both spellings report, on the attribute's element.
        for units in ["Celsius", "celsius"] {
            assert!(
                reports(&parameter_doc("2", units), "20412"),
                "version 2: the parameter reference '{units}' reports 20412"
            );
        }
        // Version 1: both spellings are legal units there.
        for units in ["Celsius", "celsius"] {
            assert!(
                !reports(&parameter_doc("1", units), "20412")
                    && !reports(&parameter_doc("1", units), "20701"),
                "version 1: '{units}' is a legal unit and reports nothing"
            );
        }
        // Versions 3 to 5 state no rule of this number: the reference is an unknown token under
        // the version's unit-reference rule instead.
        for version in ["3", "4"] {
            let document = parameter_doc(version, "Celsius");
            assert!(
                !reports(&document, "20412") && reports(&document, "20701"),
                "version {version}: 20701 reports the unknown token, not 20412"
            );
        }
        let document = parameter_doc("5", "Celsius");
        assert!(
            !reports(&document, "20412") && reports(&document, "10313"),
            "version 5: 10313 owns the shape at Version 5"
        );
        // The other two unit-bearing attributes report at Version 2 as well (the text's "any
        // references"), and a definition named Celsius is not a reference.
        let compartment = l2(
            "2",
            r#"<listOfCompartments><compartment id="c" units="Celsius"/></listOfCompartments>"#,
        );
        assert!(
            reports(&compartment, "20412"),
            "the compartment reference reports"
        );
        let species = l2(
            "2",
            r#"<listOfCompartments><compartment id="c"/></listOfCompartments>
               <listOfSpecies><species id="s" compartment="c" substanceUnits="Celsius" initialConcentration="1"/></listOfSpecies>"#,
        );
        assert!(
            reports(&species, "20412"),
            "the substanceUnits reference reports"
        );
        let definition = l2(
            "2",
            r#"<listOfUnitDefinitions><unitDefinition id="Celsius"><listOfUnits><unit kind="kelvin"/></listOfUnits></unitDefinition></listOfUnitDefinitions>
               <listOfParameters><parameter id="p" units="kelvin" value="1"/></listOfParameters>"#,
        );
        assert!(
            !reports(&definition, "20412"),
            "a definition named Celsius is not a reference to the removed unit"
        );
    }
}
