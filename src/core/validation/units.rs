//! The unit algebra of the core validation: a canonical form, and no reporting.
//!
//! # What this module is
//!
//! SBML units form a small algebra: a `<unit>` element is `(multiplier * 10^scale * kind)^exponent`
//! (the specification's `eq:unit-semantics`, Section 4.4.2 of the Level 3 core), a
//! [`UnitDefinition`] is the product of its `<unit>` elements
//! (`eq:unitDefinition-semantics`), and every other place a unit appears (the `units`,
//! `substanceUnits`, `volumeUnits`, ... attributes and the `sbml:units` attribute of MathML `cn`
//! and `ci` elements) names either one of the predefined base-unit tokens or the identifier of a
//! [`UnitDefinition`] - a **UnitSId**. The consistency rules of the
//! `105xx` family and the modeling rules of the `202xx`/`205xx`/`206xx` family ask whether two
//! such units are equal; this module answers that question and reports nothing.
//!
//! The canonical form of a unit is a **factor** (a finite, non-negative `f64`; zero only from
//! `multiplier="0"`) and an **exponent per
//! base dimension**. Two units are compared by their dimensions (the exponent vectors, each entry
//! within [`EXPONENT_ABSOLUTE_TOLERANCE`]) and, where a rule asks for it, by their factors (the
//! relative difference within [`FACTOR_RELATIVE_TOLERANCE`]). A result is `Known` or `Unknown`;
//! only two known results are ever compared (task brief 3.4: a false report is worse than a missed
//! one, so anything the algebra cannot establish is `Unknown`, and the rules of W7.2+ stay
//! silent on it).
//!
//! # The boundary to the structural layer
//!
//! The files beside this one own what a unit element *is*: [`crate::core::validation::type_check`]
//! types the attributes (the closed token set of `unit@kind` under rule `20410`, the `int` type of
//! `unit@scale` under rule `20417`, the `double` types of `exponent` and `multiplier`),
//! [`Unit`] and
//! [`UnitDefinition`] give the typed accessors, and
//! `apply_rule_10311`/`apply_rule_10313` in [`crate::core::validation`] own the syntax and the
//! existence of a UnitSId reference. This module owns what a unit *means*: the dimension table
//! below, the expansion of `multiplier`, `scale` and `exponent`, and the product of a
//! UnitDefinition. Where the structural layer has already flagged a document (a `kind` token no
//! version admits, a dangling unit reference), this module stays silent on the same fault (brief
//! 3.5): a token the document's version does not admit resolves to `Unknown`, never to a
//! dimension.
//!
//! One accessor is deliberately **not** consumed here: `Unit::scale()` is typed `u32`, while the
//! specification types `scale` as `int` (rule `20417`) and its own example defines the milligram
//! with `scale="-3"`. This module reads the attribute as text and parses it as `i32`, so a
//! negative scale - which the corpus and libSBML both accept - resolves; a consumer that reads
//! `Unit::scale()` instead would see the read fail on every such document.
//!
//! # The dimension model
//!
//! Eight atomic dimensions: mass, length, time, current, temperature, amount, luminous intensity
//! and **item**. `item` and `mole` are different dimensions (the task brief; the specification
//! describes `item` as the unit of "N items" where `mole` is not appropriate), and `item` is not
//! `dimensionless` either.
//!
//! The specification lists 33 predefined unit tokens and states that all but `avogadro`,
//! `dimensionless` and `item` "are names of base or derived SI units" - it gives no equations for
//! the derived ones. This module expands every derived token to its SI definition (the table
//! below), which is what the suite's expectation files support: libSBML reports no mismatch for
//! `gray` vs `m^2 s^-2`, `katal` vs `mol s^-1`, `litre` vs `m^3`, `gram` vs `kilogram`, `hertz`
//! vs `becquerel`, `radian`/`steradian` vs `dimensionless`, `lumen` vs `candela` and the rest,
//! and does report `second` vs `mole`, `mole` vs `item`, `candela` vs `item` and
//! `dimensionless` vs `item`. The two equivalences the specification itself defines are pinned
//! exactly: `avogadro` is `6.02214179 * 10^23` dimensionless (the CODATA 2008 value the
//! specification fixes), and `gram`/`litre` are scaled forms of `kilogram`/`metre^3`.
//!
//! The Level 2 token `Celsius` (admitted by Level 2 Version 1 only - the version delta in
//! [`crate::constants::deltas::ATTRIBUTE_VALUE_DELTAS`] is the gate this module consults) resolves
//! to the temperature dimension with factor 1: libSBML reports no mismatch between a `Celsius`-
//! based unit and `kelvin`, and Level 2 Version 1's `offset` attribute does not participate in the
//! canonical form (libSBML ignores it in unit comparison too). W9 owns the Level 2 adjudication.
//!
//! # Version awareness
//!
//! The set of admitted tokens is a version delta: Level 3 Versions 1 and 2 admit the same 33
//! tokens, no Level 2 version admits `avogadro`, and only Level 2 Version 1 admits `Celsius` (and
//! the lowercase `celsius` spelling the crate's typed read accepts for it). The resolver carries
//! the document's [`LevelVersion`] and applies the same delta logic as
//! `read_base_unit` in [`crate::core::validation::type_check`]; a token the version does not admit
//! resolves to `Unknown`.
//!
//! # Tolerances
//!
//! [`FACTOR_RELATIVE_TOLERANCE`] is `1e-9`, chosen from the arithmetic rather than from any
//! pair of units: a factor is a product and power chain of decimal literals parsed to `f64`
//! (each carries at most `2^-53` relative error), and even a chain of hundreds of operations
//! stays below `1e-12` relative error. `1e-9` sits three orders of magnitude above that noise
//! floor - so the same unit expressed through two definition paths compares equal - and three
//! orders of magnitude below the tightest distinction a model author can mean (the smallest
//! revision of a physical constant in play is about `1e-8` relative; SI prefixes jump by factors
//! of at least `10`). [`EXPONENT_ABSOLUTE_TOLERANCE`] is the same `1e-9` on the exponent vector:
//! exponents are sums and products of parsed doubles, and a deliberate dimensional difference is
//! at least about `0.5` (fractional exponents such as `1/2` or `1/3` sit far from zero), so the
//! boundary is safe in both directions. A unit whose exponents are all within the tolerance of
//! zero **is** dimensionless, tolerance and all: `is_dimensionless` asks
//! `dimensions_equal(dimensionless())`, not exact zero.
//!
//! # Cycles
//!
//! SBML unit definitions are *non-hierarchical*: a `<unit>` element's `kind` names a predefined
//! token and never a [`UnitDefinition`] (the specification states
//! this in Section 4.4.2, and rule `20410` reports any other value). A reference cycle therefore
//! cannot arise in a document the structural layer admits. The resolution walk is nonetheless
//! iterative and depth-limited ([`MAX_DEFINITION_CHAIN`]) and carries a visiting set, because a
//! `kind` that names a UnitDefinition identifier resolves to `Unknown` rather than looping, and
//! because the rules of W7.2+ may one day want to report the shape; until then this module is
//! silent on it (brief 3.4). A test pins all three properties: termination, silence, and no stack
//! growth over a 20,000-unit definition.
//!
//! # Consumers
//!
//! W7.2 (the rules about declared units), W7.3/W7.4 (the units of formulas) and W8 (composed
//! models) build on the entry points this module documents at each item:
//! [`UnitResolver::of_model`] (build once per model per validation call, brief 3.3),
//! [`UnitResolver::resolve_unit_string`] (a UnitSId from any `units`-shaped attribute) and
//! [`UnitResolver::resolve_unit_element`] (a parsed `<unit>` element); the comparison API is
//! [`CanonicalUnit::equal_within_tolerance`], [`CanonicalUnit::dimensions_equal`],
//! [`CanonicalUnit::is_dimensionless`] and [`CanonicalUnit::factor_relative_difference`]. The
//! formula walks that combine these results belong to W7.3/W7.4; this module emits no
//! [`crate::SbmlIssue`] - rule ids appear in this file only as documentation references.

use crate::constants::deltas;
use crate::constants::namespaces::NS_SBML_CORE;
use crate::constants::version::{document_level_version_or_base, LevelVersion};
use crate::core::sbase::SId;
use crate::core::{BaseUnit, Model, Unit, UnitDefinition};
use crate::xml::{OptionalSbmlProperty, OptionalXmlChild, XmlProperty, XmlWrapper};
use std::collections::HashMap;
use std::str::FromStr;

/// The number of atomic dimensions of the canonical form.
pub(crate) const N_DIMENSIONS: usize = 8;

/// The atomic dimension an exponent belongs to.
///
/// The variant order is the index order of the exponent vector; `Item` is an atomic dimension of
/// its own (it is neither `mole` nor `dimensionless`). The variants are constructed only through
/// [`Dimension::index`] and the tests until W7.3's formula-unit rules name dimensions directly.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dimension {
    /// Mass: the dimension of `kilogram` (and of `gram`, scaled by `1e-3`).
    Mass,
    /// Length: the dimension of `metre` (and of `litre`, scaled by `1e-3` over `metre^3`).
    Length,
    /// Time: the dimension of `second` (and of `hertz` and `becquerel`, `s^-1`).
    Time,
    /// Electric current: the dimension of `ampere`.
    Current,
    /// Thermodynamic temperature: the dimension of `kelvin` (and of Level 2 Version 1's
    /// `Celsius`, which the specification leaves without an equation).
    Temperature,
    /// Amount of substance: the dimension of `mole`.
    Amount,
    /// Luminous intensity: the dimension of `candela` (and of `lumen` and `lux` over it).
    LuminousIntensity,
    /// The dimension of `item`, atomic and unlike every other dimension.
    Item,
}

impl Dimension {
    /// The position of this dimension in an exponent vector.
    #[cfg_attr(not(test), allow(dead_code))] // consumed by W7.3's formula-unit rules
    pub(crate) const fn index(self) -> usize {
        match self {
            Dimension::Mass => 0,
            Dimension::Length => 1,
            Dimension::Time => 2,
            Dimension::Current => 3,
            Dimension::Temperature => 4,
            Dimension::Amount => 5,
            Dimension::LuminousIntensity => 6,
            Dimension::Item => 7,
        }
    }
}

/// An exponent vector: one entry per [`Dimension`], in [`Dimension::index`] order.
type Exponents = [f64; N_DIMENSIONS];

/// The exponent vector with `mass, length, time, current, temperature, amount, luminous, item`.
///
/// The eight arguments are the eight dimensions of the canonical form: the table below is data,
/// and one row per token is the shape that keeps it readable.
#[allow(clippy::too_many_arguments)] // the arguments are the eight dimensions (data, not a smell)
const fn ex(
    mass: f64,
    length: f64,
    time: f64,
    current: f64,
    temperature: f64,
    amount: f64,
    luminous: f64,
    item: f64,
) -> Exponents {
    [
        mass,
        length,
        time,
        current,
        temperature,
        amount,
        luminous,
        item,
    ]
}

/// Avogadro's constant as the specification fixes it (the CODATA 2008 value of the Level 3 core,
/// Section 4.4.2: "Software tools ... should always use the value of Avogadro's constant given
/// above").
const AVOGADRO_CONSTANT: f64 = 6.02214179e23;

/// The predefined unit tokens: `(token, factor of the kind, exponent vector of the kind)`.
///
/// Every token the Level 3 core lists; `Celsius` is the Level 2 Version 1 token, admitted through
/// the version delta and resolving to the temperature dimension (the module documentation states
/// the calibration). The derived tokens carry their SI definitions; `radian` and `steradian` are
/// dimensionless (the specification's table gives them no dimension of their own, and the suite's
/// documents support the reading: libSBML reports no mismatch against `dimensionless`).
static BASE_UNITS: &[(&str, f64, Exponents)] = &[
    ("ampere", 1.0, ex(0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0)),
    (
        "avogadro",
        AVOGADRO_CONSTANT,
        ex(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
    ),
    (
        "becquerel",
        1.0,
        ex(0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 0.0),
    ),
    ("candela", 1.0, ex(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0)),
    // Level 2 Version 1 only; the delta gate in `UnitResolver::base_unit` admits it nowhere else.
    ("Celsius", 1.0, ex(0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0)),
    ("coulomb", 1.0, ex(0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0)),
    (
        "dimensionless",
        1.0,
        ex(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
    ),
    ("farad", 1.0, ex(-1.0, -2.0, 4.0, 2.0, 0.0, 0.0, 0.0, 0.0)),
    ("gram", 1e-3, ex(1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
    ("gray", 1.0, ex(0.0, 2.0, -2.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
    ("hertz", 1.0, ex(0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
    ("henry", 1.0, ex(1.0, 2.0, -2.0, -2.0, 0.0, 0.0, 0.0, 0.0)),
    ("item", 1.0, ex(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0)),
    ("joule", 1.0, ex(1.0, 2.0, -2.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
    ("katal", 1.0, ex(0.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0)),
    ("kelvin", 1.0, ex(0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0)),
    ("kilogram", 1.0, ex(1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
    ("litre", 1e-3, ex(0.0, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
    ("lumen", 1.0, ex(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0)),
    ("lux", 1.0, ex(0.0, -2.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0)),
    ("metre", 1.0, ex(0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
    ("mole", 1.0, ex(0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0)),
    ("newton", 1.0, ex(1.0, 1.0, -2.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
    ("ohm", 1.0, ex(1.0, 2.0, -3.0, -2.0, 0.0, 0.0, 0.0, 0.0)),
    ("pascal", 1.0, ex(1.0, -1.0, -2.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
    ("radian", 1.0, ex(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
    ("second", 1.0, ex(0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
    ("siemens", 1.0, ex(-1.0, -2.0, 3.0, 2.0, 0.0, 0.0, 0.0, 0.0)),
    ("sievert", 1.0, ex(0.0, 2.0, -2.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
    ("steradian", 1.0, ex(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
    ("tesla", 1.0, ex(1.0, 0.0, -2.0, -1.0, 0.0, 0.0, 0.0, 0.0)),
    ("volt", 1.0, ex(1.0, 2.0, -3.0, -1.0, 0.0, 0.0, 0.0, 0.0)),
    ("watt", 1.0, ex(1.0, 2.0, -3.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
    ("weber", 1.0, ex(1.0, 2.0, -2.0, -1.0, 0.0, 0.0, 0.0, 0.0)),
];

/// The relative tolerance on the factor of a comparison (the module documentation states the
/// choice and its three-order-of-magnitude margin on both sides).
pub(crate) const FACTOR_RELATIVE_TOLERANCE: f64 = 1e-9;

/// The absolute tolerance on one entry of the exponent vector of a comparison.
pub(crate) const EXPONENT_ABSOLUTE_TOLERANCE: f64 = 1e-9;

/// The depth limit of a definition-resolution walk (the same shape as the call-chain guard of
/// [`crate::core::validation::formula_type`]); a walk past it is [`ResolvedUnit::Unknown`].
const MAX_DEFINITION_CHAIN: usize = 512;

/// The canonical form of a unit: a factor and one exponent per [`Dimension`].
///
/// The invariant every value of this type keeps - the resolver enforces it at construction, the
/// operations enforce it by answering [`None`] - is that the factor is finite and non-negative
/// and every exponent is finite. A computation whose result would break the invariant answers
/// [`None`], which the caller maps to [`ResolvedUnit::Unknown`] (brief 3.4).
///
/// The type deliberately has no `PartialEq`: two units reached through different definition paths
/// differ by floating-point noise, so exact equality would answer `false` for units the algebra
/// considers equal. Compare with [`CanonicalUnit::equal_within_tolerance`] or
/// [`CanonicalUnit::dimensions_equal`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct CanonicalUnit {
    factor: f64,
    exponents: Exponents,
}

impl CanonicalUnit {
    /// The canonical form of `dimensionless`: factor 1, no exponents.
    pub(crate) fn dimensionless() -> Self {
        CanonicalUnit {
            factor: 1.0,
            exponents: [0.0; N_DIMENSIONS],
        }
    }

    /// The factor of this canonical form (positive unless a `multiplier="0"` made it zero).
    #[cfg_attr(not(test), allow(dead_code))] // W7.3's formula-unit rules and W10's reports may quote it
    pub(crate) fn factor(&self) -> f64 {
        self.factor
    }

    /// The exponent vector, in [`Dimension::index`] order.
    #[cfg_attr(not(test), allow(dead_code))] // consumed by W7.3's formula-unit rules
    pub(crate) fn exponents(&self) -> &Exponents {
        &self.exponents
    }

    /// The exponent of one dimension.
    #[cfg_attr(not(test), allow(dead_code))] // consumed by W7.3's formula-unit rules
    pub(crate) fn exponent_of(&self, dimension: Dimension) -> f64 {
        self.exponents[dimension.index()]
    }

    /// The product of two canonical forms: the factors multiply, the exponents add.
    ///
    /// [`None`] when the result is not finite (brief 3.4: unknown, never a false value).
    #[cfg_attr(not(test), allow(dead_code))] // W7.3's formula walk builds products with it
    pub(crate) fn multiply(&self, other: &Self) -> Option<Self> {
        let factor = self.factor * other.factor;
        if !factor.is_finite() {
            return None;
        }
        let mut exponents = [0.0; N_DIMENSIONS];
        for (slot, entry) in exponents.iter_mut().enumerate() {
            let sum = self.exponents[slot] + other.exponents[slot];
            if !sum.is_finite() {
                return None;
            }
            *entry = sum;
        }
        Some(CanonicalUnit { factor, exponents })
    }

    /// The quotient of two canonical forms.
    ///
    /// [`None`] when the divisor's factor is zero or the result is not finite.
    #[cfg_attr(not(test), allow(dead_code))] // W7.3's formula walk builds quotients with it
    pub(crate) fn divide(&self, other: &Self) -> Option<Self> {
        if other.factor == 0.0 {
            return None;
        }
        let factor = self.factor / other.factor;
        if !factor.is_finite() {
            return None;
        }
        let mut exponents = [0.0; N_DIMENSIONS];
        for (slot, entry) in exponents.iter_mut().enumerate() {
            let difference = self.exponents[slot] - other.exponents[slot];
            if !difference.is_finite() {
                return None;
            }
            *entry = difference;
        }
        Some(CanonicalUnit { factor, exponents })
    }

    /// This canonical form raised to a real exponent: the factor is raised to it, the exponents
    /// multiply with it.
    ///
    /// [`None`] when the result is not finite - a zero factor under a negative exponent, an
    /// overflowing power, or a non-finite `exponent`.
    pub(crate) fn pow(&self, exponent: f64) -> Option<Self> {
        if !exponent.is_finite() {
            return None;
        }
        let factor = self.factor.powf(exponent);
        if !factor.is_finite() {
            return None;
        }
        let mut exponents = [0.0; N_DIMENSIONS];
        for (slot, a) in exponents.iter_mut().zip(self.exponents.iter()) {
            let product = *a * exponent;
            if !product.is_finite() {
                return None;
            }
            *slot = product;
        }
        Some(CanonicalUnit { factor, exponents })
    }

    /// Whether every exponent is within [`EXPONENT_ABSOLUTE_TOLERANCE`] of zero.
    ///
    /// The tolerance is part of the answer (the module documentation states why): a unit whose
    /// exponents are all within the tolerance of zero *is* dimensionless.
    pub(crate) fn is_dimensionless(&self) -> bool {
        self.exponents
            .iter()
            .all(|it| it.abs() <= EXPONENT_ABSOLUTE_TOLERANCE)
    }

    /// Whether the two canonical forms carry the same dimensions: every exponent pair within
    /// [`EXPONENT_ABSOLUTE_TOLERANCE`]. The factors play no part.
    pub(crate) fn dimensions_equal(&self, other: &Self) -> bool {
        self.exponents
            .iter()
            .zip(other.exponents.iter())
            .all(|(a, b)| (a - b).abs() <= EXPONENT_ABSOLUTE_TOLERANCE)
    }

    /// The relative difference of the two factors: `|a - b| / max(|a|, |b|)`, and `0` when both
    /// are zero. The factors are non-negative, so the absolute value is the difference.
    #[cfg_attr(not(test), allow(dead_code))] // W7.3's formula-unit rules and W10's reports may quote it
    pub(crate) fn factor_relative_difference(&self, other: &Self) -> f64 {
        let largest = self.factor.max(other.factor);
        if largest == 0.0 {
            return 0.0;
        }
        (self.factor - other.factor).abs() / largest
    }

    /// Whether the two canonical forms are equal within tolerance: the same dimensions (within
    /// [`EXPONENT_ABSOLUTE_TOLERANCE`]) and factors within [`FACTOR_RELATIVE_TOLERANCE`].
    ///
    /// This is the comparison the `105xx` rules of W7.2+ call when a rule text asks for units
    /// that are "equal" or "identical"; the rules that ask only for "consistent with" a target
    /// dimension may call [`CanonicalUnit::dimensions_equal`] alone - which of the two a
    /// rule calls is the suite's decision (libSBML's `10513` compares dimensions only, the module
    /// documentation records the experiments), not this module's.
    #[cfg_attr(not(test), allow(dead_code))] // the main comparison entry point of the 105xx family (W7.3/W7.4)
    pub(crate) fn equal_within_tolerance(&self, other: &Self) -> bool {
        self.dimensions_equal(other)
            && self.factor_relative_difference(other) <= FACTOR_RELATIVE_TOLERANCE
    }
}

/// The answer of the algebra: a unit whose dimension and factor are established, or none.
///
/// `Unknown` is not an error and carries no reason: it is every fault
/// the brief 3.4 names (an undeclared unit reference, a token the document's version does not
/// admit, a malformed attribute, a definition cycle, a non-finite intermediate) collapsed into
/// one answer, and the rules of W7.2+ stay silent on it. Only two known results are ever
/// compared.
///
/// Equality is the algebra's: two known units are equal when
/// [`CanonicalUnit::equal_within_tolerance`] says so, and `Unknown` equals only `Unknown`.
#[derive(Debug, Clone)]
pub(crate) enum ResolvedUnit {
    /// The unit is established: its canonical form.
    Known(CanonicalUnit),
    /// The unit could not be established; the caller reports nothing.
    Unknown,
}

impl PartialEq for ResolvedUnit {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (ResolvedUnit::Known(first), ResolvedUnit::Known(second)) => {
                first.equal_within_tolerance(second)
            }
            (ResolvedUnit::Unknown, ResolvedUnit::Unknown) => true,
            _ => false,
        }
    }
}

impl ResolvedUnit {
    /// Whether the unit is established.
    #[cfg_attr(not(test), allow(dead_code))] // consumed by W7.3's formula-unit rules
    pub(crate) fn is_known(&self) -> bool {
        matches!(self, ResolvedUnit::Known(_))
    }

    /// The canonical form, when there is one.
    #[cfg_attr(not(test), allow(dead_code))] // consumed by W7.3's formula-unit rules
    pub(crate) fn known(&self) -> Option<&CanonicalUnit> {
        match self {
            ResolvedUnit::Known(unit) => Some(unit),
            ResolvedUnit::Unknown => None,
        }
    }
}

/// Resolves the UnitSIds of one model against its [`UnitDefinition`]s
/// and the predefined tokens, into the canonical form.
///
/// Build one per model per validation call (brief 3.3: the analyses are internal and are never
/// cached on the document). The resolver holds the document's [`LevelVersion`], because the set
/// of admitted tokens is a version delta (the module documentation), and the definitions of the
/// model, keyed by their identifier - the first definition of a duplicated identifier wins, the
/// duplicate being rule `10302`'s report and not this module's concern (brief 3.5).
pub(crate) struct UnitResolver {
    version: LevelVersion,
    definitions: HashMap<SId, UnitDefinition>,
}

impl UnitResolver {
    /// The level and version the resolver admits tokens for.
    pub(crate) fn version(&self) -> LevelVersion {
        self.version
    }

    /// The resolver of one model: its version and its unit definitions.
    pub(crate) fn of_model(model: &Model) -> Self {
        let version = document_level_version_or_base(model.xml_element());
        let mut definitions = HashMap::new();
        if let Some(list) = model.unit_definitions().get() {
            for definition in list.iter() {
                // A definition without a readable identifier names nothing; the identifier rules
                // report it, and this module skips it (brief 3.5).
                if let Ok(Some(id)) = definition.id().get_checked() {
                    definitions.entry(id).or_insert(definition);
                }
            }
        }
        UnitResolver {
            version,
            definitions,
        }
    }

    /// Whether `token` is one of the predefined unit tokens the document's version admits.
    ///
    /// This is the admission gate the structural layer already applies - the typed read of a
    /// `kind` under rule `20410`, the same delta logic [`Self::base_unit`] uses - so the
    /// declared-unit checks stay silent on a token the version does not admit (brief 3.5): those
    /// rules report it, not the checks of what the token may stand for.
    pub(crate) fn admits_token(&self, token: &str) -> bool {
        self.base_unit(token).is_some()
    }

    /// The unit definition of the model that `id` names, when there is one.
    ///
    /// The first definition of a duplicated identifier wins, as in the resolver's own map (the
    /// duplicate being rule `10302`'s report, brief 3.5). A string that is not a valid [`SId`]
    /// names nothing; rule `10311` reports that shape, and rule `10313` reports a valid identifier
    /// that names no definition.
    pub(crate) fn definition(&self, id: &SId) -> Option<&UnitDefinition> {
        self.definitions.get(id)
    }

    /// The canonical form of a UnitSId: a predefined token the document's version admits, or the
    /// identifier of one of the model's unit definitions.
    ///
    /// Anything else is [`ResolvedUnit::Unknown`]: a string that is not a valid SId names no
    /// definition (rule `10313` reports it), an identifier no definition carries is undeclared,
    /// and a token the version does not admit was already flagged by the typed read (rule
    /// `20410`). This is the entry point for the `units`-shaped attributes of the object model and
    /// for the `sbml:units` attribute of MathML `cn` and `ci` elements.
    pub(crate) fn resolve_unit_string(&self, unit: &str) -> ResolvedUnit {
        if let Some(canonical) = self.base_unit(unit) {
            return ResolvedUnit::Known(canonical);
        }
        let Ok(id) = SId::try_from(unit) else {
            return ResolvedUnit::Unknown;
        };
        self.resolve_definition(&id, &mut Vec::new())
    }

    /// The canonical form of one parsed `<unit>` element: the specification's
    /// `(multiplier * 10^scale * kind)^exponent`, with the defaults the object model gives
    /// (kind `dimensionless`, multiplier `1`, scale `0`, exponent `1`).
    ///
    /// The attributes are read as text and parsed here rather than through the typed accessors:
    /// `scale` is typed `int` by rule `20417` and its own specification example uses `-3`, while
    /// `Unit::scale()` is typed `u32` (the module documentation names the boundary). An attribute
    /// that is present but not of its type, a `kind` the version does not admit, a negative or
    /// non-finite multiplier, a scale that overflows, or a result that is not finite, is
    /// [`ResolvedUnit::Unknown`].
    pub(crate) fn resolve_unit_element(&self, unit: &Unit) -> ResolvedUnit {
        let element = unit.xml_element();
        let kind = match read_attribute::<String>(element, "kind") {
            Read::Value(kind) => kind,
            Read::Absent => "dimensionless".to_string(),
            Read::Malformed => return ResolvedUnit::Unknown,
        };
        let exponent = match read_attribute::<f64>(element, "exponent") {
            Read::Value(exponent) => exponent,
            Read::Absent => 1.0,
            Read::Malformed => return ResolvedUnit::Unknown,
        };
        let scale = match read_attribute::<i32>(element, "scale") {
            Read::Value(scale) => scale,
            Read::Absent => 0,
            Read::Malformed => return ResolvedUnit::Unknown,
        };
        let multiplier = match read_attribute::<f64>(element, "multiplier") {
            Read::Value(multiplier) => multiplier,
            Read::Absent => 1.0,
            Read::Malformed => return ResolvedUnit::Unknown,
        };
        // A negative or non-finite multiplier, or a non-finite exponent, cannot establish a unit.
        // A zero multiplier is kept: the algebra computes with it (a zero factor compares equal
        // only to another zero factor).
        if !multiplier.is_finite() || multiplier < 0.0 || !exponent.is_finite() {
            return ResolvedUnit::Unknown;
        }
        let Some(kind_unit) = self.base_unit(kind.as_str()) else {
            return ResolvedUnit::Unknown;
        };
        // 10^scale overflows to infinity for a large |scale|; the finiteness check below catches
        // it, and `powi` takes the `i32` the specification types `scale` as.
        let scaled = 10.0f64.powi(scale);
        if !scaled.is_finite() {
            return ResolvedUnit::Unknown;
        }
        // The kind's factor sits inside the power (eq:unit-semantics raises the whole product).
        let base = multiplier * scaled * kind_unit.factor();
        if !base.is_finite() || base < 0.0 {
            return ResolvedUnit::Unknown;
        }
        let Some(factor) = pow_finite(base, exponent) else {
            return ResolvedUnit::Unknown;
        };
        let mut exponents = *kind_unit.exponents();
        for entry in exponents.iter_mut() {
            let product = *entry * exponent;
            if !product.is_finite() {
                return ResolvedUnit::Unknown;
            }
            *entry = product;
        }
        ResolvedUnit::Known(CanonicalUnit { factor, exponents })
    }

    /// The canonical form of a predefined token the document's version admits, if it is one.
    ///
    /// The admission test is the typed read's: the token is a [`BaseUnit`] variant, or the
    /// version's delta row adds it (Level 2 Version 1 adds `Celsius`), and no row removes it (no
    /// Level 2 version admits `avogadro`). The lowercase `celsius` spelling normalizes the way
    /// `read_base_unit` in the type check normalizes it.
    fn base_unit(&self, token: &str) -> Option<CanonicalUnit> {
        let token = if self.version == LevelVersion::L2V1 && token == "celsius" {
            "Celsius"
        } else {
            token
        };
        let delta = deltas::attribute_value_delta("unit", self.version);
        if delta.is_some_and(|row| row.removed.contains(&token)) {
            return None;
        }
        let admitted = BaseUnit::from_str(token).is_ok()
            || delta.is_some_and(|row| row.added.contains(&token));
        if !admitted {
            return None;
        }
        let (_, factor, exponents) = BASE_UNITS.iter().find(|(name, _, _)| *name == token)?;
        Some(CanonicalUnit {
            factor: *factor,
            exponents: *exponents,
        })
    }

    /// The product of the `<unit>` elements of the unit definition `id`.
    ///
    /// Iterative and depth-limited, with `visiting` carrying the identifiers already on the walk:
    /// an identifier that reappears is a cycle, and the answer is [`ResolvedUnit::Unknown`] (the
    /// module documentation explains why a cycle cannot arise in a document the structural layer
    /// admits, and why the guard stays). SBML unit definitions are non-hierarchical - a `<unit>`
    /// element's `kind` names a predefined token, never a definition - so the walk does not
    /// recurse; the guard is defence in depth, and W7.2 owns any reporting of the shape.
    fn resolve_definition(&self, id: &SId, visiting: &mut Vec<SId>) -> ResolvedUnit {
        if visiting.contains(id) || visiting.len() >= MAX_DEFINITION_CHAIN {
            return ResolvedUnit::Unknown;
        }
        let Some(definition) = self.definitions.get(id) else {
            return ResolvedUnit::Unknown;
        };
        visiting.push(id.clone());
        let result = self.resolve_definition_units(definition);
        visiting.pop();
        result
    }

    /// The product walk of one definition's `<unit>` elements.
    fn resolve_definition_units(&self, definition: &UnitDefinition) -> ResolvedUnit {
        // An empty list is the empty product: dimensionless with factor 1. Level 3 Version 1
        // reports the empty list (rule `20413`); the algebra resolves it either way (brief 3.5).
        let Some(list) = definition.units().get() else {
            return ResolvedUnit::Known(CanonicalUnit::dimensionless());
        };
        let mut product = CanonicalUnit::dimensionless();
        for element_unit in list.iter() {
            let ResolvedUnit::Known(unit) = self.resolve_unit_element(&element_unit) else {
                return ResolvedUnit::Unknown;
            };
            match product.multiply(&unit) {
                Some(next) => product = next,
                None => return ResolvedUnit::Unknown,
            }
        }
        ResolvedUnit::Known(product)
    }
}

/// The three answers of an attribute read: the value, the documented default (attribute absent),
/// or malformed (present, but not of its type - or unreadable for another structural reason).
pub(crate) enum Read<T> {
    Value(T),
    Absent,
    Malformed,
}

/// Reads one core attribute of a `<unit>` element as text and parses it as `T`.
///
/// The declared-unit checks ([`crate::core::validation::declared_units`]) read a `<unit>`'s `kind`
/// through it, so that every consumer of a unit attribute parses the element the same way.
pub(crate) fn read_attribute<T: crate::xml::XmlPropertyType>(
    element: &crate::xml::XmlElement,
    name: &'static str,
) -> Read<T> {
    match OptionalSbmlProperty::<T>::new(element, name, NS_SBML_CORE, NS_SBML_CORE).get_checked() {
        Ok(Some(value)) => Read::Value(value),
        Ok(None) => Read::Absent,
        Err(_) => Read::Malformed,
    }
}

/// `base.powf(exponent)`, or [`None`] when the result is not finite.
fn pow_finite(base: f64, exponent: f64) -> Option<f64> {
    let result = base.powf(exponent);
    if result.is_finite() {
        Some(result)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Sbml;

    /// The resolver of the first model of `document`.
    fn resolver_of(document: &str) -> UnitResolver {
        let sbml = Sbml::read_str(document).expect("the test document is well-formed XML");
        let model = sbml
            .model()
            .get()
            .expect("the test document carries a model");
        UnitResolver::of_model(&model)
    }

    /// A Level 3 document of the given version whose model carries `body`.
    fn document(version: &str, body: &str) -> String {
        let namespace = if version == "1" {
            "http://www.sbml.org/sbml/level3/version1/core"
        } else {
            "http://www.sbml.org/sbml/level3/version2/core"
        };
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="{namespace}" level="3" version="{version}">
  <model id="m">{body}</model>
</sbml>"#
        )
    }

    /// A Level 2 document of the given version whose model carries `body`.
    fn document_l2(version: &str, body: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level2" level="2" version="{version}">
  <model id="m">{body}</model>
</sbml>"#
        )
    }

    /// The `<listOfUnitDefinitions>` carrying `definitions`.
    fn unit_definitions(definitions: impl Into<String>) -> String {
        format!(
            "<listOfUnitDefinitions>{}</listOfUnitDefinitions>",
            definitions.into()
        )
    }

    /// One `<unitDefinition>`.
    fn definition(id: &str, units: impl Into<String>) -> String {
        format!(
            r#"<unitDefinition id="{id}"><listOfUnits>{}</listOfUnits></unitDefinition>"#,
            units.into()
        )
    }

    /// One `<unit>` element.
    fn unit(kind: &str, exponent: &str, scale: &str, multiplier: &str) -> String {
        format!(
            r#"<unit kind="{kind}" exponent="{exponent}" scale="{scale}" multiplier="{multiplier}"/>"#
        )
    }

    /// The eight dimensions and their positions in the exponent vector: the order `shape()`
    /// below prints, and the index order [`Dimension::index`] answers.
    #[test]
    fn the_dimensions_have_their_documented_positions() {
        let all = [
            (Dimension::Mass, 0),
            (Dimension::Length, 1),
            (Dimension::Time, 2),
            (Dimension::Current, 3),
            (Dimension::Temperature, 4),
            (Dimension::Amount, 5),
            (Dimension::LuminousIntensity, 6),
            (Dimension::Item, 7),
        ];
        for (dimension, index) in all {
            assert_eq!(dimension.index(), index);
        }
        assert_eq!(N_DIMENSIONS, all.len());
    }

    /// The canonical form of a UnitSId, panicking on [`ResolvedUnit::Unknown`].
    fn known(resolver: &UnitResolver, unit: &str) -> CanonicalUnit {
        match resolver.resolve_unit_string(unit) {
            ResolvedUnit::Known(unit) => unit,
            ResolvedUnit::Unknown => {
                panic!("`{unit}` resolved to Unknown, the test expects a form")
            }
        }
    }

    /// The exponent vector as `(mass, length, time, current, temperature, amount, luminous, item)`
    /// with the zero entries dropped, for a readable assertion.
    fn shape(unit: &CanonicalUnit) -> Vec<(&'static str, f64)> {
        let names = [
            "mass",
            "length",
            "time",
            "current",
            "temperature",
            "amount",
            "luminous",
            "item",
        ];
        unit.exponents()
            .iter()
            .zip(names.iter())
            .filter(|(exponent, _)| **exponent != 0.0)
            .map(|(exponent, name)| (*name, *exponent))
            .collect()
    }

    // ---------------------------------------------------------------------
    // multiplier / scale / exponent expansion
    // ---------------------------------------------------------------------

    /// The specification's own example: `foot` is `0.3048 metre`, and the power of a scaled kind
    /// raises the whole product (eq:unit-semantics), so squaring `foot` as one element gives
    /// `0.3048^2`, not `0.3048 * 1^2`.
    #[test]
    fn the_multiplier_scale_and_exponent_expand_as_the_specification_defines() {
        let resolver = resolver_of(&document(
            "2",
            &unit_definitions(definition("foot", unit("metre", "1", "0", "0.3048"))),
        ));
        let foot = known(&resolver, "foot");
        assert!((foot.factor() - 0.3048).abs() < 1e-15);
        assert_eq!(shape(&foot), vec![("length", 1.0)]);

        // The square of foot as one element: (0.3048 * 10^0 * 1)^2.
        let squared = resolver_of(&document(
            "2",
            &unit_definitions(definition("footsq", unit("metre", "2", "0", "0.3048"))),
        ));
        let squared = known(&squared, "footsq");
        assert!((squared.factor() - 0.3048f64.powi(2)).abs() < 1e-15);
        assert_eq!(shape(&squared), vec![("length", 2.0)]);
        // ... and it equals the product foot * foot, which is what the two definitions mean.
        assert!(squared.equal_within_tolerance(&foot.multiply(&foot).unwrap()));

        // scale=-3 on gram is the milligram: 1e-3 * 10^-3 * 1 = 1e-6 kilogram.
        let milligram = known(
            &resolver_of(&document(
                "2",
                &unit_definitions(definition("mg", unit("gram", "1", "-3", "1"))),
            )),
            "mg",
        );
        assert!((milligram.factor() - 1e-6).abs() < 1e-18);
        assert_eq!(shape(&milligram), vec![("mass", 1.0)]);

        // The same milligram through kilogram: 1 * 10^-6 * 1. Two definition paths, one factor.
        let milligram_kg = known(
            &resolver_of(&document(
                "2",
                &unit_definitions(definition("mg2", unit("kilogram", "1", "-6", "1"))),
            )),
            "mg2",
        );
        assert!(milligram.equal_within_tolerance(&milligram_kg));

        // A negative scale is the specification's own spelling (rule 20417 types `scale` as int);
        // the typed `Unit::scale()` accessor (u32) cannot read it, this module reads it as text.
        assert!(resolver_of(&document(
            "2",
            &unit_definitions(definition("neg", unit("metre", "1", "-2", "1"),)),
        ))
        .resolve_unit_string("neg")
        .is_known());
    }

    /// The defaults of the object model apply to an attribute the document leaves out: kind
    /// `dimensionless`, multiplier `1`, scale `0`, exponent `1`.
    #[test]
    fn a_unit_element_with_only_a_kind_resolves_through_the_defaults() {
        let resolver = resolver_of(&document(
            "2",
            &unit_definitions(definition("d", r#"<unit kind="mole"/>"#)),
        ));
        let value = known(&resolver, "d");
        assert_eq!(shape(&value), vec![("amount", 1.0)]);
        assert_eq!(value.factor(), 1.0);
        // An empty element: every attribute at its default, dimensionless with factor 1.
        let empty = known(
            &resolver_of(&document(
                "2",
                &unit_definitions(definition("e", "<unit/>")),
            )),
            "e",
        );
        assert!(empty.is_dimensionless());
        assert_eq!(empty.factor(), 1.0);
    }

    /// A unit whose exponent is zero contributes nothing to the product of its definition.
    #[test]
    fn a_unit_with_a_zero_exponent_contributes_nothing() {
        let resolver = resolver_of(&document(
            "2",
            &unit_definitions(definition(
                "d",
                unit("mole", "1", "0", "1") + &unit("second", "0", "0", "1"),
            )),
        ));
        let value = known(&resolver, "d");
        assert_eq!(shape(&value), vec![("amount", 1.0)]);
    }

    // ---------------------------------------------------------------------
    // derived units and the dimension table
    // ---------------------------------------------------------------------

    /// The derived tokens expand to their SI definitions; the pairs are the ones the oracle
    /// experiments of W7.1 pinned (libSBML reports no mismatch for any of them, and reports
    /// `second` vs `mole`, `mole` vs `item`, `candela` vs `item`, `dimensionless` vs `item`).
    #[test]
    fn the_derived_tokens_expand_to_their_si_definitions() {
        let resolver = resolver_of(&document(
            "2",
            &unit_definitions(
                &(definition(
                    "m2s2",
                    unit("metre", "2", "0", "1") + &unit("second", "-2", "0", "1"),
                ) + &definition(
                    "molps",
                    unit("mole", "1", "0", "1") + &unit("second", "-1", "0", "1"),
                ) + &definition("m3", unit("metre", "3", "0", "1"))
                    + &definition(
                        "as",
                        unit("ampere", "1", "0", "1") + &unit("second", "1", "0", "1"),
                    )
                    + &definition(
                        "kgm2s2",
                        unit("kilogram", "1", "0", "1")
                            + &unit("metre", "2", "0", "1")
                            + &unit("second", "-2", "0", "1"),
                    )
                    + &definition("cd", unit("candela", "1", "0", "1"))
                    + &definition("pers", unit("second", "-1", "0", "1"))),
            ),
        ));
        // (token, equivalent UnitSId, same dimensions?)
        let pairs = [
            ("gray", "m2s2"),
            ("sievert", "m2s2"),
            ("gray", "sievert"),
            ("katal", "molps"),
            ("litre", "m3"),
            ("coulomb", "as"),
            ("joule", "kgm2s2"),
            ("hertz", "becquerel"),
            ("becquerel", "pers"),
            ("radian", "dimensionless"),
            ("steradian", "dimensionless"),
            ("lumen", "cd"),
            ("gram", "kilogram"),
        ];
        for (token, equivalent) in pairs {
            let (a, b) = (known(&resolver, token), known(&resolver, equivalent));
            assert!(
                a.dimensions_equal(&b),
                "`{token}` and `{equivalent}` should carry the same dimensions"
            );
        }
        // The factors of the unifications the specification itself states.
        assert!((known(&resolver, "gram").factor() - 1e-3).abs() < 1e-15);
        assert!((known(&resolver, "litre").factor() - 1e-3).abs() < 1e-15);
        assert!((known(&resolver, "avogadro").factor() - AVOGADRO_CONSTANT).abs() < 1e6);
        // `hertz` and `becquerel` are both s^-1 with factor 1 (the suite's documents support the
        // unification; the specification gives the derived tokens no equations of their own).
        let pers = known(&resolver, "pers");
        assert!(known(&resolver, "hertz").equal_within_tolerance(&pers));
        assert!(known(&resolver, "becquerel").equal_within_tolerance(&pers));
    }

    /// The whole token table, pinned: every admitted token resolves to its factor and exponent
    /// vector, in both Level 3 versions alike (the token set is the same 33 in both).
    #[test]
    fn every_predefined_token_resolves_to_its_pinned_form() {
        let expected: &[(&str, f64, Exponents)] = &[
            ("ampere", 1.0, ex(0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0)),
            (
                "avogadro",
                AVOGADRO_CONSTANT,
                ex(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
            ),
            (
                "becquerel",
                1.0,
                ex(0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 0.0),
            ),
            ("candela", 1.0, ex(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0)),
            ("coulomb", 1.0, ex(0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0)),
            (
                "dimensionless",
                1.0,
                ex(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
            ),
            ("farad", 1.0, ex(-1.0, -2.0, 4.0, 2.0, 0.0, 0.0, 0.0, 0.0)),
            ("gram", 1e-3, ex(1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
            ("gray", 1.0, ex(0.0, 2.0, -2.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
            ("hertz", 1.0, ex(0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
            ("henry", 1.0, ex(1.0, 2.0, -2.0, -2.0, 0.0, 0.0, 0.0, 0.0)),
            ("item", 1.0, ex(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0)),
            ("joule", 1.0, ex(1.0, 2.0, -2.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
            ("katal", 1.0, ex(0.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0)),
            ("kelvin", 1.0, ex(0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0)),
            ("kilogram", 1.0, ex(1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
            ("litre", 1e-3, ex(0.0, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
            ("lumen", 1.0, ex(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0)),
            ("lux", 1.0, ex(0.0, -2.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0)),
            ("metre", 1.0, ex(0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
            ("mole", 1.0, ex(0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0)),
            ("newton", 1.0, ex(1.0, 1.0, -2.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
            ("ohm", 1.0, ex(1.0, 2.0, -3.0, -2.0, 0.0, 0.0, 0.0, 0.0)),
            ("pascal", 1.0, ex(1.0, -1.0, -2.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
            ("radian", 1.0, ex(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
            ("second", 1.0, ex(0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
            ("siemens", 1.0, ex(-1.0, -2.0, 3.0, 2.0, 0.0, 0.0, 0.0, 0.0)),
            ("sievert", 1.0, ex(0.0, 2.0, -2.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
            ("steradian", 1.0, ex(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
            ("tesla", 1.0, ex(1.0, 0.0, -2.0, -1.0, 0.0, 0.0, 0.0, 0.0)),
            ("volt", 1.0, ex(1.0, 2.0, -3.0, -1.0, 0.0, 0.0, 0.0, 0.0)),
            ("watt", 1.0, ex(1.0, 2.0, -3.0, 0.0, 0.0, 0.0, 0.0, 0.0)),
            ("weber", 1.0, ex(1.0, 2.0, -2.0, -1.0, 0.0, 0.0, 0.0, 0.0)),
        ];
        for version in ["1", "2"] {
            let resolver = resolver_of(&document(version, ""));
            for (token, factor, exponents) in expected {
                let unit = known(&resolver, token);
                assert!(
                    (unit.factor() - factor).abs() <= 1e-12 * factor.abs().max(1.0),
                    "the factor of `{token}` in version {version} moved"
                );
                assert_eq!(
                    unit.exponents(),
                    exponents,
                    "the exponent vector of `{token}` in version {version} moved"
                );
            }
            // `Celsius` is not a Level 3 token in either version.
            assert!(resolver.resolve_unit_string("Celsius").known().is_none());
        }
    }

    // ---------------------------------------------------------------------
    // UnitDefinitions
    // ---------------------------------------------------------------------

    /// A definition is the product of its units (eq:unitDefinition-semantics): the exponent of
    /// `molesperlitrepersecond` is `amount 1, length -3, time -1` over the litre's own `1e-3`.
    #[test]
    fn a_unit_definition_is_the_product_of_its_units() {
        let resolver = resolver_of(&document(
            "2",
            &unit_definitions(definition(
                "moll",
                unit("mole", "1", "0", "1")
                    + &unit("litre", "-1", "0", "1")
                    + &unit("second", "-1", "0", "1"),
            )),
        ));
        let value = known(&resolver, "moll");
        assert_eq!(
            shape(&value),
            vec![("length", -3.0), ("time", -1.0), ("amount", 1.0)]
        );
        // litre^-1 carries (1e-3)^-1 = 1e3.
        assert!((value.factor() - 1e3).abs() < 1e-9);
        // And it equals mole * litre^-1 * second^-1 built through the algebra: the litre's own
        // 1e-3 factor raised to -1 is what makes the two factors agree.
        let mole = known(&resolver, "mole");
        let litre = known(&resolver, "litre");
        let second = known(&resolver, "second");
        let built = mole
            .multiply(&litre.pow(-1.0).unwrap())
            .and_then(|it| it.multiply(&second.pow(-1.0).unwrap()));
        assert!(value.equal_within_tolerance(&built.unwrap()));
    }

    /// An empty definition is the empty product: dimensionless with factor 1 (Level 3 Version 2
    /// makes the empty list legal; Version 1 reports it under rule `20413`, and the algebra
    /// resolves it either way).
    #[test]
    fn an_empty_unit_definition_is_dimensionless() {
        for version in ["1", "2"] {
            let resolver = resolver_of(&document(
                version,
                &unit_definitions("<unitDefinition id=\"d\"/>"),
            ));
            let value = known(&resolver, "d");
            assert!(value.is_dimensionless());
            assert_eq!(value.factor(), 1.0);
        }
    }

    /// A duplicated definition identifier resolves through the first definition (the duplicate is
    /// rule `10302`'s report, brief 3.5).
    #[test]
    fn a_duplicated_definition_identifier_resolves_through_the_first_definition() {
        let resolver = resolver_of(&document(
            "2",
            &unit_definitions(
                &(definition("d", unit("mole", "1", "0", "1"))
                    + &definition("d", unit("second", "1", "0", "1"))),
            ),
        ));
        assert_eq!(shape(&known(&resolver, "d")), vec![("amount", 1.0)]);
    }

    // ---------------------------------------------------------------------
    // item vs mole vs dimensionless
    // ---------------------------------------------------------------------

    /// `item` is an atomic dimension of its own: unlike `mole`, unlike `dimensionless`, and equal
    /// to a definition built on it.
    #[test]
    fn item_is_a_dimension_of_its_own() {
        let resolver = resolver_of(&document(
            "2",
            &unit_definitions(definition("itemdef", unit("item", "1", "0", "1"))),
        ));
        let item = known(&resolver, "item");
        let mole = known(&resolver, "mole");
        let dimensionless = known(&resolver, "dimensionless");
        assert!(!item.dimensions_equal(&mole));
        assert!(!item.dimensions_equal(&dimensionless));
        assert!(item.equal_within_tolerance(&known(&resolver, "itemdef")));
        assert!(!item.is_dimensionless());
        assert!(!mole.is_dimensionless());
        assert!(dimensionless.is_dimensionless());
        assert_eq!(item.exponent_of(Dimension::Item), 1.0);
        assert_eq!(mole.exponent_of(Dimension::Amount), 1.0);
        assert_eq!(item.exponent_of(Dimension::Mass), 0.0);
    }

    // ---------------------------------------------------------------------
    // factor comparison at the tolerance boundary
    // ---------------------------------------------------------------------

    /// The tolerance boundary, both sides: a factor pair whose relative difference is `5e-10`
    /// (inside [`FACTOR_RELATIVE_TOLERANCE`] `1e-9`) compares equal, one whose difference is
    /// `5e-9` (outside) does not; the same pair of differences on an exponent entry does the same
    /// against [`EXPONENT_ABSOLUTE_TOLERANCE`].
    #[test]
    fn the_tolerance_boundary_is_where_the_documentation_states() {
        let resolver = resolver_of(&document(
            "2",
            &unit_definitions(
                &(definition("a", unit("dimensionless", "1", "0", "1"))
                    + &definition("b", unit("dimensionless", "1", "0", "1.0000000005"))
                    + &definition("c", unit("dimensionless", "1", "0", "1.000000005"))
                    // d and e carry a length exponent within and beyond the tolerance of zero.
                    + &definition("d", unit("metre", "0.0000000005", "0", "1"))
                    + &definition("e", unit("metre", "0.000000002", "0", "1"))),
            ),
        ));
        let (a, b, c, d, e) = (
            known(&resolver, "a"),
            known(&resolver, "b"),
            known(&resolver, "c"),
            known(&resolver, "d"),
            known(&resolver, "e"),
        );
        // Factors: 5e-10 relative inside, 5e-9 relative outside.
        assert!(a.equal_within_tolerance(&b));
        assert!(!a.equal_within_tolerance(&c));
        assert!((a.factor_relative_difference(&b) - 5e-10).abs() < 1e-16);
        assert!((a.factor_relative_difference(&c) - 5e-9).abs() < 1e-15);
        // Exponents: 5e-10 absolute inside, 2e-9 absolute outside.
        assert!(a.dimensions_equal(&d));
        assert!(!a.dimensions_equal(&e));
        // A dimensional mismatch is never equal, whatever the factors do.
        let metre = known(&resolver, "metre");
        assert!(!metre.equal_within_tolerance(&a));
        // Two zero factors are equal; a zero and a one are not.
        let zero = known(
            &resolver_of(&document(
                "2",
                &unit_definitions(definition("z", unit("metre", "1", "0", "0"))),
            )),
            "z",
        );
        let zero2 = known(
            &resolver_of(&document(
                "2",
                &unit_definitions(definition("z2", unit("metre", "1", "0", "0"))),
            )),
            "z2",
        );
        assert!(zero.equal_within_tolerance(&zero2));
        assert!(!zero.equal_within_tolerance(&a));
    }

    // ---------------------------------------------------------------------
    // unknown propagation
    // ---------------------------------------------------------------------

    /// Everything the algebra cannot establish is [`ResolvedUnit::Unknown`], and an unknown
    /// operand poisons every operation it enters (brief 3.4).
    #[test]
    fn unknown_propagates_through_every_operation() {
        let resolver = resolver_of(&document(
            "2",
            &unit_definitions(
                &(definition("d", unit("nosuchkind", "1", "0", "1"))
                    + &definition("badexponent", unit("metre", "abc", "0", "1"))
                    + &definition("badscale", unit("metre", "1", "1.5", "1"))
                    + &definition("badmultiplier", unit("metre", "1", "0", "x"))),
            ),
        ));
        // An undeclared token, an undeclared definition identifier, a string that is no SId.
        assert_eq!(
            resolver.resolve_unit_string("nosuchunit"),
            ResolvedUnit::Unknown
        );
        assert_eq!(
            resolver.resolve_unit_string("mole per second"),
            ResolvedUnit::Unknown
        );
        // A kind the table does not carry, and malformed attributes.
        assert!(!resolver.resolve_unit_string("d").is_known());
        assert!(!resolver.resolve_unit_string("badexponent").is_known());
        assert!(!resolver.resolve_unit_string("badscale").is_known());
        assert!(!resolver.resolve_unit_string("badmultiplier").is_known());
        // Non-finite and negative values: a scale that overflows, an `inf` exponent (Rust parses
        // it), a `NaN` multiplier, a negative multiplier.
        for (kind, exponent, scale, multiplier) in [
            ("metre", "1", "2147483647", "1"),
            ("metre", "inf", "0", "1"),
            ("metre", "1", "0", "NaN"),
            ("metre", "1", "0", "-1"),
            ("metre", "1e300", "0", "1e300"),
        ] {
            let resolver = resolver_of(&document(
                "2",
                &unit_definitions(definition("x", unit(kind, exponent, scale, multiplier))),
            ));
            assert!(
                !resolver.resolve_unit_string("x").is_known(),
                "({kind}, {exponent}, {scale}, {multiplier}) should be unknown"
            );
        }
        // An unknown operand carries no form and is not known.
        assert!(!ResolvedUnit::Unknown.is_known());
        assert!(ResolvedUnit::Unknown.known().is_none());
    }

    /// Two units the algebra considers equal compare equal as resolved units, whichever
    /// definition path reached them: a milligram written as `gram` with scale -3 and as `kilogram`
    /// with scale -6. Their factors differ by floating-point noise, which is why the canonical form
    /// itself has no exact equality.
    #[test]
    fn resolved_units_compare_within_the_tolerance() {
        let definitions = unit_definitions(
            definition("mg_from_gram", unit("gram", "1", "-3", "1"))
                + &definition("mg_from_kilogram", unit("kilogram", "1", "-6", "1"))
                + &definition("per_second", unit("second", "-1", "0", "1")),
        );
        let resolver = resolver_of(&document("2", &definitions));
        let from_gram = resolver.resolve_unit_string("mg_from_gram");
        let from_kilogram = resolver.resolve_unit_string("mg_from_kilogram");
        assert!(from_gram.is_known() && from_kilogram.is_known());
        assert_eq!(from_gram, from_kilogram);
        assert_ne!(from_gram, resolver.resolve_unit_string("per_second"));
        assert_ne!(from_gram, ResolvedUnit::Unknown);
        assert_eq!(ResolvedUnit::Unknown, ResolvedUnit::Unknown);
    }

    /// The oracle's calibration for Level 2 Version 1's `Celsius`: the temperature dimension with
    /// factor 1 (libSBML reports no mismatch between a Celsius-based unit and `kelvin`, and the
    /// control `mole` vs `second` reports). W9 owns the Level 2 adjudication.
    #[test]
    fn celsius_resolves_only_in_level_2_version_1_and_to_the_temperature_dimension() {
        let v1 = resolver_of(&document_l2(
            "1",
            &unit_definitions(definition("celsiusdef", unit("Celsius", "1", "0", "1"))),
        ));
        let celsius = known(&v1, "celsiusdef");
        let kelvin = known(&v1, "kelvin");
        assert!(celsius.dimensions_equal(&kelvin));
        assert_eq!(celsius.factor(), 1.0);
        // The lowercase spelling the typed read accepts for Level 2 Version 1 resolves too.
        let lower = resolver_of(&document_l2(
            "1",
            &unit_definitions(definition("celsiuslow", unit("celsius", "1", "0", "1"))),
        ));
        assert!(celsius.dimensions_equal(&known(&lower, "celsiuslow")));
        // No other version admits the token, in either spelling.
        for version in ["2", "3", "4", "5"] {
            let resolver = resolver_of(&document_l2(
                version,
                &unit_definitions(definition("celsiusdef", unit("Celsius", "1", "0", "1"))),
            ));
            assert!(
                resolver.resolve_unit_string("celsiusdef").known().is_none(),
                "Celsius must not resolve in Level 2 Version {version}"
            );
        }
        for version in ["1", "2"] {
            let resolver = resolver_of(&document(version, ""));
            assert!(resolver.resolve_unit_string("Celsius").known().is_none());
        }
    }

    /// The version delta on the token set, per version: `avogadro` is a Level 3 token only, and
    /// the rest of the table resolves in every modelled pair (the base-unit set is the same in the
    /// two Level 3 versions - the delta table of the crate states it).
    #[test]
    fn the_token_set_is_version_aware_through_the_delta_table() {
        for version in LevelVersion::ALL {
            let document = if version.level() == 2 {
                document_l2(&version.version().to_string(), "")
            } else {
                document(&version.version().to_string(), "")
            };
            let resolver = resolver_of(&document);
            let is_level_3 = version.level() == 3;
            assert_eq!(
                resolver.resolve_unit_string("avogadro").is_known(),
                is_level_3,
                "avogadro in {version:?}"
            );
            // A token every version admits resolves everywhere.
            assert!(resolver.resolve_unit_string("mole").is_known());
            assert!(resolver.resolve_unit_string("gram").is_known());
            assert!(resolver.resolve_unit_string("item").is_known());
        }
    }

    // ---------------------------------------------------------------------
    // cycles: termination, silence, no stack growth
    // ---------------------------------------------------------------------

    /// A `kind` that names a unit definition identifier is not a base token: the resolution is
    /// [`ResolvedUnit::Unknown`] (the structural layer reports the document under rule `20410`;
    /// brief 3.5 keeps this module silent), and a self-referential document terminates.
    #[test]
    fn a_self_referential_kind_resolves_to_unknown_and_terminates() {
        let resolver = resolver_of(&document(
            "2",
            &unit_definitions(definition("a", unit("a", "1", "0", "1"))),
        ));
        assert_eq!(resolver.resolve_unit_string("a"), ResolvedUnit::Unknown);
        // A definition whose id is another definition's id resolves through the map only.
        let resolver = resolver_of(&document(
            "2",
            &unit_definitions(
                &(definition("a", unit("metre", "1", "0", "1"))
                    + &definition("b", unit("a", "1", "0", "1"))),
            ),
        ));
        assert!(resolver.resolve_unit_string("a").is_known());
        assert_eq!(resolver.resolve_unit_string("b"), ResolvedUnit::Unknown);
    }

    /// The visiting set answers a re-entry with [`ResolvedUnit::Unknown`]: the guard of
    /// `resolve_definition` is live code, not decoration (the module documentation explains why a
    /// true cycle cannot arise and why the guard stays).
    #[test]
    fn the_visiting_set_answers_a_re_entry_with_unknown() {
        let resolver = resolver_of(&document(
            "2",
            &unit_definitions(definition("d", unit("mole", "1", "0", "1"))),
        ));
        let id = SId::try_from("d".to_string()).unwrap();
        // A walk that already carries the identifier answers Unknown without consulting the map.
        assert_eq!(
            resolver.resolve_definition(&id, &mut vec![id.clone()]),
            ResolvedUnit::Unknown
        );
        // A walk that does not carries it resolves.
        assert!(resolver.resolve_definition(&id, &mut Vec::new()).is_known());
    }

    /// A definition with 20,000 units resolves: the walk is iterative, the stack does not grow
    /// with the list, and the product is finite.
    #[test]
    fn a_twenty_thousand_unit_definition_resolves_iteratively() {
        let mut units = String::new();
        for index in 0..20_000 {
            // Every other unit cancels the one before it in the exponent vector, so the product
            // stays finite and the expected form is dimensionless.
            let exponent = if index % 2 == 0 { 1 } else { -1 };
            units.push_str(&unit("metre", &exponent.to_string(), "0", "1"));
        }
        let resolver = resolver_of(&document("2", &unit_definitions(definition("d", &units))));
        let value = known(&resolver, "d");
        assert!(value.is_dimensionless());
        assert_eq!(value.factor(), 1.0);
    }

    // ---------------------------------------------------------------------
    // the algebra operations
    // ---------------------------------------------------------------------

    /// The operations of the canonical form: products, quotients, powers, and the finiteness
    /// invariant (an operation whose result would break it answers [`None`]).
    #[test]
    fn the_operations_obey_the_algebra_and_the_finiteness_invariant() {
        let resolver = resolver_of(&document("2", ""));
        let metre = known(&resolver, "metre");
        let second = known(&resolver, "second");
        // metre * second^-1 * second = metre.
        let velocity = metre.divide(&second).unwrap();
        assert_eq!(shape(&velocity), vec![("length", 1.0), ("time", -1.0)]);
        let back = velocity.multiply(&second).unwrap();
        assert!(back.equal_within_tolerance(&metre));
        // (metre^2)^3 = metre^6, and metre * metre = metre^2.
        let cubed = metre.pow(2.0).unwrap().pow(3.0).unwrap();
        assert!(cubed.equal_within_tolerance(&metre.pow(6.0).unwrap()));
        assert!(metre
            .multiply(&metre)
            .unwrap()
            .equal_within_tolerance(&metre.pow(2.0).unwrap()));
        // The exponents add as reals: metre^0.5 * metre^0.5 = metre.
        let half = metre.pow(0.5).unwrap();
        assert!(half.multiply(&half).unwrap().equal_within_tolerance(&metre));
        // The finiteness invariant: a zero factor under a negative exponent, a power that
        // overflows, and a non-finite exponent all answer None.
        let zero = known(
            &resolver_of(&document(
                "2",
                &unit_definitions(definition("z", unit("metre", "1", "0", "0"))),
            )),
            "z",
        );
        assert!(zero.pow(-1.0).is_none());
        assert!(zero.divide(&zero).is_none());
        assert!(metre.pow(f64::INFINITY).is_none());
        // An exponent product that overflows answers None: 1e300 squared is not finite.
        let resolver = resolver_of(&document(
            "2",
            &unit_definitions(definition("huge", unit("metre", "1e300", "0", "1"))),
        ));
        let huge = known(&resolver, "huge");
        assert!(huge.pow(1e300).is_none());
        // 0^0 is 1, and a zero factor survives a zero power.
        assert!(zero
            .pow(0.0)
            .unwrap()
            .equal_within_tolerance(&CanonicalUnit::dimensionless()));
    }

    /// `is_dimensionless` carries the tolerance: an exponent within [`EXPONENT_ABSOLUTE_TOLERANCE`]
    /// of zero is dimensionless (the module documentation states the choice).
    #[test]
    fn dimensionlessness_carries_the_exponent_tolerance() {
        let resolver = resolver_of(&document(
            "2",
            &unit_definitions(
                &(definition("d", unit("metre", "1e-12", "0", "1"))
                    + &definition("e", unit("metre", "1e-6", "0", "1"))),
            ),
        ));
        assert!(known(&resolver, "d").is_dimensionless());
        assert!(!known(&resolver, "e").is_dimensionless());
    }
}
