//! The units of mathematical formulas, and the twenty-two rules that compare them: `10501`,
//! `10503`, `10511` to `10514`, `10521` to `10524`, `10531` to `10534`, `10541`, `10542`, `10551`
//! and `10561` to `10565`.
//!
//! # What this module computes
//!
//! The specification defines the unit of a formula by recursive dimensional analysis over its
//! operators (Level 3 core, `sec:unit-consistency`, "Consistency of units in mathematical
//! expressions and treatment of unspecified units"), and the `105xx` family states the
//! comparisons that analysis feeds:
//!
//! * `10501` - every argument of a function call, and every operator whose arguments the text
//!   constrains, must have the units that function or operator expects. The expectations are the
//!   recommendations of `sec:unit-consistency`: the same-units operators, the
//!   function-definition call (its `lambda` body, instantiated with the argument units), the
//!   piecewise branches, the `delay` second argument, the dimensionless-only operators, and the
//!   `power`/`root` exponent conditions.
//! * `10503` - the kinetic laws of a model share one unit (Level 3 only).
//! * `10511` to `10514`, `10521` to `10524` - the right-hand side of an [`AssignmentRule`] or an
//!   [`InitialAssignment`] whose `variable`/`symbol` names a compartment, a species, a parameter
//!   or a species reference, must be consistent with that object's unit (dimensionless for the
//!   stoichiometry rules).
//! * `10541` - a kinetic law's unit is the unit of reaction extent per the unit of time
//!   (Level 3: `extentUnits`/`timeUnits`; Level 2: substance per time, mole per second).
//! * `10542` - for every species a reaction consumes or produces, `extentUnits` times the
//!   species' conversion factor is consistent with the species' `substanceUnits` (Level 3 only).
//! * `10531` to `10534` - the right-hand side of a [`RateRule`] whose
//!   `variable` names a compartment, a species, a parameter or a species reference must be
//!   consistent with that object's unit per the unit of time (Level 3: the written `timeUnits`,
//!   absent nothing; Level 2: the predefined role identifier `time`, resolved through a
//!   UnitDefinition that redefines it and the second otherwise - the Level 2 model carries no
//!   `timeUnits` attribute). `10534` is Level 3 only.
//! * `10551` - an [`Event`](crate::core::Event) `delay` formula carries the unit of time.
//! * `10561` to `10564` - an [`EventAssignment`] whose `variable`
//!   names a compartment, a species, a parameter or a species reference must be consistent with
//!   that object's unit (the stoichiometry rules dimensionless). `10564` is Level 3 only.
//! * `10565` - an Event `priority` formula is dimensionless (Level 3 only: the `priority` element
//!   is a Level 3 class).
//!
//! The checks run as the `formula-units` phase of a validation call, once per model and per model
//! definition, with one [`UnitResolver`] and one [`ModelUnits`] per model (task brief 3.3). Every
//! formula is walked once per call; a function-definition body is walked once per call site,
//! because the units inside a function body come from the arguments of the call (the recursion
//! guard of [`crate::core::validation::formula_type`] is the precedent).
//!
//! # The convention for undeclared units
//!
//! A literal number without `sbml:units`, a quantity whose declared unit dangles, and every other
//! piece whose unit cannot be established is **undeclared**: its unit is
//! [`ResolvedUnit::Unknown`]. It is not dimensionless - the specification is explicit that
//! "being 'dimensionless' is not the same as having undeclared units" (`sec:units-of-mathml`) -
//! and in the absence of a verifiable *inconsistency* an expression is accepted as-is
//! (`sec:unit-consistency`, "Treatment of unspecified units"). The convention, applied once and
//! everywhere below:
//!
//! * **Unknown never reports, and never blocks a check of the known parts.** A same-units
//!   operator compares the pairs of known arguments; an undeclared operand is skipped, not
//!   propagated into the comparison. The specification's own example (`[Y][Z]^n/([Z]^m+1) V` is
//!   inconsistent "no matter what units the literal 1 takes on") endorses checking the rest of
//!   the expression around an unspecified quantity.
//! * **`plus` and `minus` let a known unit through**: their result is the common unit of the
//!   known arguments (the undeclared operand is assumed compatible, for if it were not, the
//!   comparison of the known arguments is what fails). `times` and `divide` do not: a product
//!   scales by every operand, so any Unknown makes the product Unknown. This asymmetry is the
//!   reference implementation's (oracle experiments `g-10541-plusbare` - reported, the known
//!   unit flows - and `g-10541-timesbare`/`g-10541-divbare` - silent), and it is what the suite's
//!   `10501-fail-01-51` (`plus(litre, metre, 0.5)` reported: the known pair fails) requires.
//! * **A rule compares two known units or stays silent** (task brief 3.4): target unknown, or
//!   formula unknown, reports nothing.
//!
//! `sbml:units` on a MathML `cn` is read at Level 3 only; at Level 2 the attribute is invalid
//! (`10220` reports the shape) and the number stays undeclared, as the Level 2 formula units come
//! from `ci` references.
//!
//! # The comparison of each rule
//!
//! Every suite document of these rules states its mismatch in the dimensions, so the suite does
//! not separate `dimensions_equal` from `equal_within_tolerance`; the reference implementation
//! breaks the tie, and where it is silent too the reports-less reading wins (task brief 5, and
//! the W7.2 discipline that each rule's choice comes from its own evidence; the experiments are
//! recorded in `notes/evidence/w73-calibration.md`):
//!
//! * `10501`, same-units operators (`plus`, `minus`, the relationals, and `max`/`min` at Level 3
//!   Version 2, the only version whose text lists them): **dimensions** - no suite document of
//!   the family states a factor-only mismatch (every one of the `10501` fail documents mismatches
//!   in the dimensions), one pass document forbids a factor-only report
//!   (`10501-pass-00-43`: `plus(mole x 6.3e-5, mole)`), and the reference implementation is
//!   self-inconsistent here - it reports `plus(gram, kilogram)` (oracle `q1`) and the same shapes
//!   with a complex operand stay silent (oracle `t-plus-factor3`, the pass document's shape), so
//!   it breaks no tie and the reports-less reading wins.
//! * `10501`, piecewise branches and the `delay` second argument: **dimensions** - the reference
//!   implementation is silent on a factor-only branch mismatch (oracle `f-10501-piecewise`) and
//!   on `delay(x, hour)` against `timeUnits="time"` (oracle `q7`, while `q7b` with a dimension
//!   mismatch reports).
//! * `10503`, `10511`, `10512`, `10513`, `10521`, `10522`, `10523`, `10541`, `10542`:
//!   **dimensions** - the reference implementation is silent on every factor-only shape the suite
//!   family admits (oracle `q2`/`q6`/`q4`/`q5`/`f-10512`/`f-10513`/`f-10521`/`f-10522`/
//!   `f-10523`), and dimensions is also the reports-less reading. `10513` agrees with the W7.1
//!   finding that the reference implementation compares dimensions there.
//! * `10514`, `10524`: **dimensionless** - the stoichiometry unit is dimensionless by definition
//!   (`sec:speciesreferences-units`); `is_dimensionless` is the check.
//! * `10531`, `10532`, `10533`, `10561`, `10562`, `10563`: **dimensions** - every suite document
//!   of the family (Level 3 and Level 2 alike) states its mismatch in the dimensions and no
//!   fail document is factor-only, so the suite does not separate the two comparisons and the
//!   reports-less reading wins, as for the assignment-target rules above.
//! * `10534`, `10564`: **dimensionless** (against the unit of time for `10534`) - the same
//!   stoichiometry reading as `10514`/`10524`; the suite's fail documents mismatch in the
//!   dimensions (`mole` against `1/second`, `mole` against dimensionless).
//! * `10565`: **dimensionless** - the priority is a number the simulator orders events by; the
//!   suite's fail document puts a concentration in it and its pass documents a ratio of two
//!   concentrations.
//! * `10551`: **the full units** (`equal_within_tolerance`) - the only rule of the family whose
//!   own suite documents separate the comparisons: every fail document of `10551` mismatches in
//!   the factor alone (a delay in minutes against `timeUnits="second"` or `"hour"`, at Level 3 and
//!   at Level 2), and every pass document carries identical units (including the custom `time`
//!   definition against a parameter in seconds). The text agrees: the delay unit "should be
//!   identical to" the model's time unit.
//! * `10501`'s dimensionless conditions (the exponent of `power`, the arguments of the
//!   transcendental operators, the fallback of `power`/`root`): `is_dimensionless`.
//!
//! # `power` and `root`
//!
//! The exponent (or degree) must be a constant: a literal `cn` with its arithmetic, or a `ci`
//! naming a parameter written `constant="true"` with a readable value, or - as the suite's
//! `10541-fail-01-10`/`-15` pin - a `ci` whose identifier an [`AssignmentRule`] binds to such a
//! value (the chain is followed to a bounded depth). With the exponent `n/d` in lowest terms:
//!
//! * an integer exponent allows any base unit (`power` case (1); oracle `q13` silent);
//! * a non-integer rational requires the `d`-th root of (base)^`n` to be derivable - every base
//!   exponent times `n` divisible by `d` (`power` cases (2); oracle `q14` silent for `m^2` with
//!   `1/2`, `q14b` reported for `m` with `1/2`; the suite's `10501-fail-01-39`/`-42` `pow(p, 2/3)`
//!   follow the same reading once `2/3` is folded);
//! * anything else requires the base to be dimensionless (`power` case (3), `root` case (3));
//! * an exponent that is not a constant reports when its unit is known and not dimensionless
//!   ("the second argument should always have the unit of `dimensionless`"; the suite's
//!   `10501-fail-01-37`/`-64` shape) and stays silent when it is unknown.
//!
//! Only the exact forms take part: an integer or `type="rational"` literal (and arithmetic over
//! them, and a constant parameter whose value is an integer) is exact; a decimal literal - or a
//! constant parameter whose value is one - is a number but not an exact rational, and both the
//! reference implementation and the suite stay silent on it (oracle `q14c`; the
//! `10501-pass-00-60` document `pow(metre, 2.3)` and the `10513-pass-00-21` parameter exponent
//! `1.3`). The text's cases turn on the integer and the rational-n/m forms - the same two forms
//! the `cn` type system names - and the reports-less reading takes them; a decimal falls to
//! silence at `power` and to case (3) at `root`, where the suite's `10501-fail-01-43` family
//! reports a dimensional radicand under a degree that is not a number at all.
//!
//! The whole `10501-fail-01-43`/`-44`/`-45`/`-69`/`-70`/`-71` family is a known difference: a
//! `root` whose degree names a parameter or a compartment (not a number the walk can read) and
//! whose radicand is a bare `cn`. Case (3) requires the radicand to be dimensionless, the
//! radicand is undeclared, and the text gives no report for a degree that is not a number; the
//! reference implementation reports the shape under its own "not an integer" opinion.
//!
//! # The rate-rule and event targets (W7.4)
//!
//! `10531` to `10534` read a [`RateRule`] the way `10511` to `10514` read an
//! [`AssignmentRule`] - the `variable` attribute per class, each class
//! its own report - but the target is the named object's unit **per the unit of time**: the
//! compartment's size, the species' quantity, the parameter's units, and for `10534` the
//! dimensionless stoichiometry over the time unit. The unit of time is the model's written
//! `timeUnits` at Level 3 (absent, nothing: brief 3.4, as for `10541` and the `delay` csymbol), and
//! at Level 2 the predefined role identifier `time`, whose model carries no `timeUnits` attribute
//! at any version: a UnitDefinition redefines it, and the second stands when nothing does.
//!
//! `10561` to `10564` read an [`EventAssignment`] the same way,
//! without the time: the compartment's size, the species' quantity, the parameter's declared units,
//! and the dimensionless stoichiometry for `10564`. One report per violating assignment - the
//! suite's `10561-fail-02-02` and `10562-fail-02-01` expect two, from two violating assignments in
//! two events. An event carries no local parameters at any level (the Level 2 and Level 3 schemas
//! give `Event` no `listOfParameters`), so its formulas are walked in the default scope, as the
//! trigger and delay already were.
//!
//! **`10562`'s target is the species' quantity, not its "size".** The Level 3 text says "the unit
//! of that species' size", but it cites `sec:eventassignment` (4.12.5), which says the assignment
//! resets "a species' quantity", and every Level 2 text says "species' quantity". The suite decides
//! between the two readings: its pass documents assign `mole/litre` - the quantity of a
//! concentration species - and pass, which the literal "size" reading (litre) would report. The
//! text's own reference resolves the typo; the check follows it.
//!
//! **`10551` compares the full units** (see the comparison section above): the delay is not "some
//! unit of time" but the model's time unit, factor included.
//!
//! **The Level 2 predefined role identifiers.** A Level 2 unit string may name one of the five
//! predefined roles (`substance`, `volume`, `area`, `length`, `time`, Table `tab:predefined`),
//! whose default units are mole, litre, metre squared, metre and second; a [`UnitDefinition`](crate::core::UnitDefinition)
//! of the same name redefines the role, and the resolver answers that first. The Level 2 branch of
//! the rate-rule and event rules resolves them through `l2_unit`; the Level 3 branch does not need
//! them (Level 3 has no role identifiers). The Level 2 compartment size also takes the default its
//! `spatialDimensions` names (the attribute defaults to 3, `tab:comp-size-units`): volume, area or
//! length, and a zero-dimensional compartment has no size units, so its species read Unknown.
//!
//! # What stays silent, and why
//!
//! * A malformed construct (an `apply` without an operator, a `piece` with one child, a call
//!   whose arity does not match its `bvar`s): the type-check and container rules own the shape
//!   (task brief 3.5), and the formula is Unknown.
//! * An identifier that names objects of more than one value class (the class-collision shape the
//!   suite's `10216` documents pin): which object a `ci` names is not established, so the unit
//!   is Unknown (task brief 3.4). The rule checks of `10511` to `10514` read the `variable`
//!   attribute per class, as their texts state it class by class.
//! * A reaction identifier used as a formula value: the unit is extent per time
//!   (`sec:reaction-as-symbol`), computed when both model attributes resolve and Unknown
//!   otherwise; no suite document exercises it.
//! * The last recommendation of `sec:unit-consistency` - a literal constant inside a function
//!   definition must take the same units in every call context - is not checked: it is a
//!   cross-call consistency the suite documents nowhere.
//! * The Boolean-context recommendation (numeric values in Boolean contexts dimensionless) is
//!   checked at the one context where the suite and the reference implementation agree on it -
//!   the condition of a `piece`, at Level 3 Version 2, the only version whose text states it
//!   (the `10213-pass-00-14` document pins the report of a bare-number condition) - and not at
//!   the other contexts the recommendation lists: the reference implementation does not enforce
//!   them (its `10522-fail-01-27`/`-28` keep a dimensional `and` argument unreported), and the
//!   Boolean/Numeric type rules own those contexts. A Boolean branch of a `piecewise` takes no
//!   part in the branch comparison: Version 2 mixes Boolean and numeric branches freely (the
//!   `21202-pass-00-21` document is one of them).
//!
//! # The level and version gating
//!
//! Each check runs for the levels and versions whose text states it (task brief 4.3): `10501`,
//! `10511` to `10513`, `10521` to `10523`, `10531` to `10533`, `10541` and `10551` for Level 2
//! Versions 2 to 5 and both Level 3 versions; `10503`, `10514`, `10524`, `10534`, `10542`, `10564`
//! and `10565` for Level 3 Versions 1 and 2 only; `10561` to `10563` for Level 2 Versions 3 to 5
//! (no Version 2 text) and both Level 3 versions. The Level 2
//! branches have no suite documents the harness reads (it skips Level 2); their evidence is the
//! text and the reference implementation (oracle `f-10541-l2`: substance per time is mole per
//! second at Level 2), and W9 re-studies them when the levels turn on.
//!
//! # The messages
//!
//! One message per rule id, worded for Level 3. The message is advisory - the issue carries the
//! element and the id, and the rule table carries one severity per id - so the messages do not
//! branch on level.

use std::collections::{HashMap, HashSet};

use crate::cancellation::CancellationCheck;
use crate::constants::version::{document_level_version_or_base, LevelVersion};
use crate::core::sbase::SId;
use crate::core::validation::formula_type::{lambda_body, lambda_of_function};
use crate::core::validation::units::{
    CanonicalUnit, ResolvedUnit, UnitResolver, EXPONENT_ABSOLUTE_TOLERANCE,
};
use crate::core::{
    AssignmentRule, Compartment, EventAssignment, InitialAssignment, KineticLaw, Model, RateRule,
    Rule, RuleTypes, SimpleSpeciesReference, Species,
};
use crate::math::MathSymbol;
use crate::xml::{OptionalSbmlProperty, OptionalXmlChild, XmlElement, XmlProperty, XmlWrapper};
use crate::{SbmlError, SbmlIssue, SbmlResult};

/// How deep a chain of function-definition calls the walk follows before it answers Unknown.
/// The same reasoning as the cap of [`crate::core::validation::formula_type`]: the `visiting`
/// set makes a cycle impossible, and the cap keeps a pathological document from overflowing the
/// stack. The cap answers Unknown - silence, not a report.
const MAX_CALL_CHAIN: usize = 512;

/// How many function bodies the walk of one model may walk in total. A body is walked once per
/// call, so a chain of definitions whose bodies each call the next more than once grows the walk
/// exponentially in the chain's length, which the depth cap alone does not bound. Past the budget
/// a call answers Unknown - silence, not a report - like the depth cap. No realistic model comes
/// near it.
const MAX_BODY_WALKS: usize = 100_000;

/// How deep the walk of an `assignmentRule` chain follows when it resolves the identifier of a
/// `power`/`root` exponent to a constant value (the `10541-fail-01-10` shape).
const MAX_ASSIGNMENT_CHAIN: usize = 16;

/// The operators whose arguments must all have the same units: recommendation 1 of
/// `sec:unit-consistency`, the list both Level 3 versions and every Level 2 version state.
const SAME_UNIT_OPERATORS: &[&str] = &["plus", "minus", "eq", "neq", "gt", "lt", "geq", "leq"];

/// The two operators Level 3 Version 2 adds to the same-units list - the only version whose text
/// lists them (the Level 2 lists and the Level 3 Version 1 list do not carry them).
const SAME_UNIT_OPERATORS_V2: &[&str] = &["max", "min"];

/// The same-units operators whose result is a Boolean, dimensionless for the arithmetic around it.
const RELATIONAL_OPERATORS: &[&str] = &["eq", "neq", "gt", "lt", "geq", "leq"];

/// Whether `element` is a Boolean-valued expression by its shape: a `true`/`false` constant, or
/// an `apply` of a relational or logical operator.
fn is_boolean_expression(element: &XmlElement) -> bool {
    match element.tag_name().as_str() {
        "true" | "false" => true,
        "apply" => element.child_elements().first().is_some_and(|operator| {
            let name = operator.tag_name();
            RELATIONAL_OPERATORS.contains(&name.as_str())
                || LOGICAL_OPERATORS.contains(&name.as_str())
        }),
        _ => false,
    }
}

/// The operators whose arguments must be dimensionless (recommendation 6), whose result is
/// dimensionless when the arguments are.
const DIMENSIONLESS_ARGUMENT_OPERATORS: &[&str] = &[
    "exp",
    "ln",
    "log",
    "factorial",
    "sin",
    "cos",
    "tan",
    "sec",
    "csc",
    "cot",
    "sinh",
    "cosh",
    "tanh",
    "sech",
    "csch",
    "coth",
    "arcsin",
    "arccos",
    "arctan",
    "arcsec",
    "arccsc",
    "arccot",
    "arcsinh",
    "arccosh",
    "arctanh",
    "arcsech",
    "arccsch",
    "arccoth",
];

/// The operators whose result carries the unit of their first argument without a check: the text
/// says the units "can be anything" for `abs`, `floor` and `ceiling`, and the remainder
/// operators take the unit of the dividend (the `10513-fail-01-14` document pins `rem`).
const FIRST_ARGUMENT_OPERATORS: &[&str] = &["abs", "floor", "ceiling", "rem", "mod"];

/// The logical operators: a Boolean result, dimensionless for the purposes of the arithmetic
/// around it (the `10522-fail-01-27`/`-28` documents put an `and` into a `quotient` and expect
/// the species rule to fire on the arithmetic result).
const LOGICAL_OPERATORS: &[&str] = &["and", "or", "xor", "not", "implies"];

/// The checks of one model: every formula's unit, the twenty-two rule comparisons, and the two
/// model-level passes (`10503`, `10542`).
///
/// The caller runs this once per model and per model definition (task brief 3.3); the
/// `formula-units` phase of [`crate::Sbml::validate_profile`] is the caller.
pub(crate) fn check_formula_units(
    model: &Model,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    let element = model.xml_element();
    let level_version = document_level_version_or_base(element);
    let facts = ModelUnits::collect(model, level_version);
    let mut walker = Walker {
        facts: &facts,
        issues,
        visiting: Vec::new(),
        body_walks: 0,
        check,
        cancelled: None,
    };

    // The rules: 10501 over every formula, and the target comparisons of 10511 to 10514.
    if let Some(rules) = model.rules().get() {
        for rule in rules.iter() {
            walker.checkpoint()?;
            check_rule(&mut walker, &rule.clone().cast(), level_version);
        }
    }
    // The initial assignments: 10501, and 10521 to 10524.
    if let Some(assignments) = model.initial_assignments().get() {
        for assignment in assignments.iter() {
            walker.checkpoint()?;
            check_initial_assignment(&mut walker, &assignment, level_version);
        }
    }
    // The constraints and the event formulas: 10501 only.
    if let Some(constraints) = model.constraints().get() {
        for constraint in constraints.iter() {
            walker.checkpoint()?;
            if let Some(math) = constraint.math().get() {
                let scope = Scope::default();
                walker.unit_of(math.xml_element(), &scope);
            }
        }
    }
    if let Some(events) = model.events().get() {
        for event in events.iter() {
            walker.checkpoint()?;
            check_event(&mut walker, &event);
        }
    }

    // The kinetic laws: their units feed 10541 (per law) and 10503 (the model-level comparison).
    let mut kinetic_law_units: Vec<(XmlElement, ResolvedUnit)> = Vec::new();
    if let Some(reactions) = model.reactions().get() {
        for reaction in reactions.iter() {
            walker.checkpoint()?;
            let Some(kinetic_law) = reaction.kinetic_law().get() else {
                continue;
            };
            let Some(math) = kinetic_law.math().get() else {
                continue;
            };
            let math_element = math.xml_element();
            let locals = kinetic_local_units(&kinetic_law);
            let scope = Scope {
                locals: Some(&locals),
                ..Scope::default()
            };
            let units = walker.unit_of(math_element, &scope);
            check_10541(&mut walker, &kinetic_law, &units);
            if matches!(level_version, LevelVersion::L3V1 | LevelVersion::L3V2) {
                kinetic_law_units.push((kinetic_law.xml_element().clone(), units));
            }
        }
    }
    if matches!(level_version, LevelVersion::L3V1 | LevelVersion::L3V2) {
        check_10503(&kinetic_law_units, &mut walker);
        check_10542(&facts, model, &mut walker);
    }
    walker.checkpoint()
}

// ---------------------------------------------------------------------------
// The per-model facts
// ---------------------------------------------------------------------------

/// One species, as `10512`/`10522` (its quantity) and `10542` (its substance and conversion
/// factor) read it.
struct SpeciesUnits {
    /// The unit of the species' quantity in a formula: its substance, over the size unit of its
    /// compartment when `hasOnlySubstanceUnits` is false.
    quantity: ResolvedUnit,
    /// The unit of its substance: the written `substanceUnits`, else the model's.
    substance: ResolvedUnit,
    /// The unit of its conversion factor when one is declared (see
    /// [`conversion_factor_units`]); `None` when neither the species nor the model declares a
    /// factor, and the `10542` check does not apply.
    conversion: Option<ResolvedUnit>,
    /// The species element, for the `10542` report.
    element: XmlElement,
}

/// The units of one model's identifiers, built once per model per validation call.
pub(crate) struct ModelUnits {
    resolver: UnitResolver,
    level_version: LevelVersion,
    /// The unit of the model's time, when `timeUnits` is written and resolves.
    time_unit: ResolvedUnit,
    /// The unit of reaction extent per time (the reaction-as-symbol reading and the Level 3
    /// kinetic-law target), when both model attributes resolve.
    extent_per_time: ResolvedUnit,
    /// The written `extentUnits` resolved, for `10542`.
    extent_unit: ResolvedUnit,
    compartments: HashMap<String, ResolvedUnit>,
    species: HashMap<String, SpeciesUnits>,
    /// The written `units` of every parameter, resolved; Unknown when the attribute is absent.
    parameters: HashMap<String, ResolvedUnit>,
    /// The identifiers that name a species reference: the stoichiometry is dimensionless.
    species_references: HashSet<String>,
    /// The identifiers that name a reaction: in a formula they carry the extent per time, the
    /// Level 3 reading of the two model unit attributes and the Level 2 reading of the role
    /// identifiers (`ModelUnits::collect` resolves both).
    reactions: HashSet<String>,
    /// The function definitions of the model, by id (the first of a duplicated id wins).
    functions: HashMap<String, XmlElement>,
    /// The `variable` of every well-formed `assignmentRule`, to its `math`: the chain the
    /// exponent resolution of `power`/`root` follows (`10541-fail-01-10`).
    assignment_math: HashMap<String, XmlElement>,
    /// The parameters written `constant="true"` whose `value` reads as a number: the rational
    /// and whether it is an integer (the exponent of `power`/`root`).
    constant_values: HashMap<String, ((i128, i128), bool)>,
    /// The Level 2 size of every compartment, with the defaults the text of `10531`/`10561`
    /// states (the written `units`, else the `spatialDimensions` default). Empty at Level 3,
    /// whose `compartments` map already carries the size (the two readings differ: the Level 3
    /// size inherits the model attribute and has no `spatialDimensions` default of its own).
    l2_compartments: HashMap<String, ResolvedUnit>,
    /// The Level 2 quantity of every species: its substance (the written `substanceUnits`, else
    /// the default `substance` = mole), over the size of its compartment unless the species is
    /// written `hasOnlySubstanceUnits="true"` (the attribute defaults to false). Empty at Level 3.
    l2_species_quantity: HashMap<String, ResolvedUnit>,
    /// The written `units` of every Level 2 parameter, with the predefined role identifiers
    /// resolved. Empty at Level 3.
    l2_parameters: HashMap<String, ResolvedUnit>,
}

impl ModelUnits {
    /// The unit facts of one model, built once per model per validation call (brief 3.3).
    pub(crate) fn collect(model: &Model, level_version: LevelVersion) -> ModelUnits {
        let resolver = UnitResolver::of_model(model);
        let written = |property: &OptionalSbmlProperty<'_, SId>| -> Option<String> {
            match XmlProperty::get_checked(property) {
                Ok(Some(id)) => Some(id.as_str().to_string()),
                _ => None,
            }
        };
        let substance = written(&model.substance_units());

        // The unit of time: the written `timeUnits` at Level 3 (absent, nothing - brief 3.4); at
        // Level 2 the model carries no such attribute and the predefined role identifier `time`
        // is the unit - resolved through a UnitDefinition that redefines it, and the second
        // otherwise (`l2_unit`).
        let time_unit = if level_version.level() == 2 {
            l2_unit(&resolver, "time")
        } else {
            match written(&model.time_units()) {
                Some(unit) => resolver.resolve_unit_string(&unit),
                None => ResolvedUnit::Unknown,
            }
        };
        // The unit of extent: the written `extentUnits` at Level 3 (the L2 model has none, and
        // its kinetic laws carry amounts of substance - the role identifier `substance`, the
        // same redefinition-aware reading as the unit of time).
        let extent_unit = if level_version.level() == 2 {
            l2_unit(&resolver, "substance")
        } else {
            match written(&model.extent_units()) {
                Some(unit) => resolver.resolve_unit_string(&unit),
                None => ResolvedUnit::Unknown,
            }
        };
        let extent_per_time = match (extent_unit.known(), time_unit.known()) {
            (Some(extent), Some(time)) => match extent.divide(time) {
                Some(unit) => ResolvedUnit::Known(unit),
                None => ResolvedUnit::Unknown,
            },
            _ => ResolvedUnit::Unknown,
        };

        // The compartments first: the species quantity divides by the compartment size.
        let mut compartments = HashMap::new();
        if let Some(list) = model.compartments().get() {
            for compartment in list.iter() {
                let Some(id) = written_id(&compartment.id()) else {
                    continue;
                };
                if compartments.contains_key(&id) {
                    continue; // the duplicate is the uniqueness rules' report (brief 3.5)
                }
                compartments.insert(
                    id,
                    if level_version.level() == 2 {
                        // The Level 2 reading: the written `units` with the role identifiers
                        // resolved, and the default the `spatialDimensions` names when the
                        // attribute is absent (`l2_compartment_size`).
                        l2_compartment_size(&resolver, &compartment)
                    } else {
                        compartment_size_units(&resolver, &compartment, level_version)
                    },
                );
            }
        }

        let model_conversion = written(&model.conversion_factor());
        // The written `units` of every parameter by id (the first parameter of an id wins), read
        // once so that the conversion factor of each species is a lookup, not a scan.
        let mut parameter_units: HashMap<String, Option<String>> = HashMap::new();
        if let Some(list) = model.parameters().get() {
            for parameter in list.iter() {
                if let Ok(Some(id)) = XmlProperty::get_checked(&parameter.id()) {
                    parameter_units
                        .entry(id.to_string())
                        .or_insert_with(|| written_of(&parameter.units()));
                }
            }
        }
        let mut species = HashMap::new();
        if let Some(list) = model.species().get() {
            for s in list.iter() {
                let Some(id) = written_id(&s.id()) else {
                    continue;
                };
                if species.contains_key(&id) {
                    continue;
                }
                // At Level 2 an unwritten `substanceUnits` defaults to the predefined role
                // identifier `substance` (Table `tab:predefined`), resolved through a
                // UnitDefinition that redefines it; a written value goes through the same
                // role-aware reading, because the value may be a role identifier. A written but
                // malformed value establishes nothing rather than taking the default or the
                // model's `substanceUnits`: the type check owns the malformed attribute.
                let substance_unit = match written(&s.substance_units()) {
                    Some(value) if level_version.level() == 2 => l2_unit(&resolver, &value),
                    Some(value) => resolver.resolve_unit_string(&value),
                    None if s.substance_units().is_set() => ResolvedUnit::Unknown,
                    None if level_version.level() == 2 => l2_unit(&resolver, "substance"),
                    None => match &substance {
                        Some(value) => resolver.resolve_unit_string(value),
                        None => ResolvedUnit::Unknown,
                    },
                };
                // The quantity: substance, over the size of the species' compartment when the
                // species is read as a concentration. `hasOnlySubstanceUnits` is required at
                // Level 3 and optional at Level 2, where its default is false (concentration).
                let has_only = match XmlProperty::get_checked(&s.has_only_substance_units()) {
                    Ok(Some(has_only)) => has_only,
                    Ok(None) => level_version.level() == 3,
                    Err(_) => true, // the type check owns a malformed attribute
                };
                let quantity = if has_only {
                    substance_unit.clone()
                } else {
                    let size = XmlProperty::get_checked(&s.compartment())
                        .ok()
                        .flatten()
                        .and_then(|id| compartments.get(id.as_str()).cloned());
                    match (substance_unit.known(), size) {
                        (Some(substance), Some(size)) if size.is_known() => {
                            match substance.divide(size.known().unwrap()) {
                                Some(unit) => ResolvedUnit::Known(unit),
                                None => ResolvedUnit::Unknown,
                            }
                        }
                        _ => ResolvedUnit::Unknown,
                    }
                };
                let conversion =
                    conversion_factor_units(&resolver, &parameter_units, &s, &model_conversion);
                species.insert(
                    id,
                    SpeciesUnits {
                        quantity,
                        substance: substance_unit,
                        conversion,
                        element: s.xml_element().clone(),
                    },
                );
            }
        }

        let mut parameters = HashMap::new();
        let mut constant_values = HashMap::new();
        if let Some(list) = model.parameters().get() {
            for parameter in list.iter() {
                let Some(id) = written_id(&parameter.id()) else {
                    continue;
                };
                if !parameters.contains_key(&id) {
                    let units = match written(&parameter.units()) {
                        // The Level 2 reading resolves the predefined role identifiers the
                        // parameter's units may be (a written value may be `substance` and the
                        // like); Level 3 resolves the predefined tokens and definitions only.
                        Some(value) if level_version.level() == 2 => l2_unit(&resolver, &value),
                        Some(value) => resolver.resolve_unit_string(&value),
                        None => ResolvedUnit::Unknown,
                    };
                    parameters.insert(id.clone(), units);
                }
                // The constant value for the exponent folding: a constant parameter with a value
                // that reads as an exact rational. Level 2 makes `constant` optional with the
                // default `true`; Level 3 requires it. `value` has no default in either level, so
                // a parameter that does not write one has no value to fold.
                let constant =
                    written_bool(&parameter.constant()).unwrap_or(level_version.level() == 2);
                if constant {
                    if let Some(text) = parameter.xml_element().get_attribute("value") {
                        if let Some(value) = parse_decimal_rational(&text) {
                            constant_values.entry(id.clone()).or_insert(value);
                        }
                    }
                }
            }
        }

        let mut species_references = HashSet::new();
        let mut reactions = HashSet::new();
        if let Some(list) = model.reactions().get() {
            for reaction in list.iter() {
                // A reaction identifier names its kinetic law's quantity (extent per time,
                // `extent_per_time`) in every level: the Level 2 model carries no `extentUnits`
                // attribute, and the module documentation states the Level 2 reading (the
                // substance role over the unit of time), which `ModelUnits::collect` resolves.
                if let Some(id) = written_id(&reaction.id()) {
                    reactions.insert(id);
                }
                for reference_list in [reaction.reactants().get(), reaction.products().get()]
                    .into_iter()
                    .flatten()
                {
                    for reference in reference_list.iter() {
                        if let Some(id) = reference.xml_element().get_attribute("id") {
                            species_references.insert(id);
                        }
                    }
                }
            }
        }

        let mut functions = HashMap::new();
        if let Some(list) = model.function_definitions().get() {
            for definition in list.iter() {
                if let Some(id) = written_id(&definition.id()) {
                    functions
                        .entry(id)
                        .or_insert_with(|| definition.xml_element().clone());
                }
            }
        }

        let mut assignment_math = HashMap::new();
        if let Some(rules) = model.rules().get() {
            for rule in rules.iter() {
                if let RuleTypes::Assignment(rule) = rule.clone().cast() {
                    if let (Some(variable), Some(math)) = (
                        written_id(&rule.variable()),
                        rule.math().get().map(|math| math.xml_element().clone()),
                    ) {
                        assignment_math.entry(variable).or_insert(math);
                    }
                }
            }
        }

        // The Level 2 facts (the module documentation, "The rate-rule and event targets"): the
        // predefined role identifiers and the compartment defaults the Level 2 texts of `10531`
        // to `10533` and `10561` to `10563` state. Level 3 leaves all three empty.
        let mut l2_compartments = HashMap::new();
        let mut l2_species_quantity = HashMap::new();
        let mut l2_parameters = HashMap::new();
        if level_version.level() == 2 {
            if let Some(list) = model.compartments().get() {
                for compartment in list.iter() {
                    let Some(id) = written_id(&compartment.id()) else {
                        continue;
                    };
                    if l2_compartments.contains_key(&id) {
                        continue; // the duplicate is the uniqueness rules' report (brief 3.5)
                    }
                    l2_compartments.insert(id, l2_compartment_size(&resolver, &compartment));
                }
            }
            if let Some(list) = model.species().get() {
                for s in list.iter() {
                    let Some(id) = written_id(&s.id()) else {
                        continue;
                    };
                    if l2_species_quantity.contains_key(&id) {
                        continue;
                    }
                    // The substance: the written `substanceUnits`, else the default `substance`
                    // (= mole, Table `tab:predefined`). The quantity: the substance itself when
                    // the species has only substance units, else the substance over the size of
                    // the species' compartment (`hasOnlySubstanceUnits` defaults to false).
                    // A written but malformed `substanceUnits` establishes nothing rather than
                    // taking the default.
                    let substance = match written(&s.substance_units()) {
                        Some(value) => l2_unit(&resolver, &value),
                        None if s.substance_units().is_set() => ResolvedUnit::Unknown,
                        None => l2_unit(&resolver, "substance"),
                    };
                    let has_only = match XmlProperty::get_checked(&s.has_only_substance_units()) {
                        Ok(Some(has_only)) => has_only,
                        Ok(None) => false,
                        Err(_) => {
                            // The type check owns a malformed attribute.
                            l2_species_quantity.insert(id, ResolvedUnit::Unknown);
                            continue;
                        }
                    };
                    if has_only {
                        l2_species_quantity.insert(id, substance);
                        continue;
                    }
                    let size = XmlProperty::get_checked(&s.compartment())
                        .ok()
                        .flatten()
                        .and_then(|id| l2_compartments.get(id.as_str()).cloned());
                    let quantity = match (substance.known(), size) {
                        (Some(substance), Some(size)) if size.is_known() => {
                            match substance.divide(size.known().unwrap()) {
                                Some(unit) => ResolvedUnit::Known(unit),
                                None => ResolvedUnit::Unknown,
                            }
                        }
                        _ => ResolvedUnit::Unknown,
                    };
                    l2_species_quantity.insert(id, quantity);
                }
            }
            if let Some(list) = model.parameters().get() {
                for parameter in list.iter() {
                    let Some(id) = written_id(&parameter.id()) else {
                        continue;
                    };
                    if l2_parameters.contains_key(&id) {
                        continue;
                    }
                    let units = match written(&parameter.units()) {
                        Some(value) => l2_unit(&resolver, &value),
                        None => ResolvedUnit::Unknown,
                    };
                    l2_parameters.insert(id, units);
                }
            }
        }

        ModelUnits {
            resolver,
            level_version,
            time_unit,
            extent_per_time,
            extent_unit,
            compartments,
            species,
            parameters,
            species_references,
            reactions,
            functions,
            assignment_math,
            constant_values,
            l2_compartments,
            l2_species_quantity,
            l2_parameters,
        }
    }

    /// The unit a `ci` names, when it names exactly one class of value.
    fn identifier_unit(&self, name: &str) -> ResolvedUnit {
        let in_species = self.species.contains_key(name);
        let in_compartment = self.compartments.contains_key(name);
        let in_parameter = self.parameters.contains_key(name);
        let in_reference = self.species_references.contains(name);
        let in_reaction = self.reactions.contains(name);
        let matches = usize::from(in_species)
            + usize::from(in_compartment)
            + usize::from(in_parameter)
            + usize::from(in_reference)
            + usize::from(in_reaction);
        if matches != 1 {
            // No value names it, or more than one class does: not established (brief 3.4).
            return ResolvedUnit::Unknown;
        }
        if in_species {
            return self.species[name].quantity.clone();
        }
        if in_compartment {
            return self.compartments[name].clone();
        }
        if in_parameter {
            return self.parameters[name].clone();
        }
        if in_reference {
            return ResolvedUnit::Known(CanonicalUnit::dimensionless());
        }
        self.extent_per_time.clone()
    }

    /// The unit `element` carries as an object of this model, for `comp-10501` of the comp
    /// package: the composition pass reads one element at a time, by its element rather than by
    /// the identifier it names.
    ///
    /// The classes are the ones the package's prose names as elements with defined units: a
    /// compartment (its size, with the `spatialDimensions` and model-attribute inheritance), a
    /// species (its quantity: its substance, over the size of its compartment when it reads as a
    /// concentration), a parameter (its written `units`) and a reaction (extent per time, when
    /// both model attributes resolve). Every other class - a species reference, a local parameter,
    /// a rule, a comp object - carries no unit of its own here, and the rule compares nothing for
    /// it (brief 3.4); a parameter without a written `units` is undeclared, and unknown never
    /// reports. The species-reference answer of [`Self::identifier_unit`] is a formula reading
    /// (the stoichiometry is dimensionless in a formula) and is not this rule's: the prose gives a
    /// species reference no defined units to compare.
    pub(crate) fn element_unit(&self, element: &XmlElement) -> ResolvedUnit {
        let id = element.attributes().into_iter().find_map(|(name, value)| {
            (name.local_name_str() == "id" && name.namespace().is_none())
                .then(|| value.as_str().to_string())
        });
        let Some(id) = id else {
            return ResolvedUnit::Unknown;
        };
        match element.tag_name().as_str() {
            "compartment" => self
                .compartments
                .get(&id)
                .cloned()
                .unwrap_or(ResolvedUnit::Unknown),
            "species" => self
                .species
                .get(&id)
                .map(|entry| entry.quantity.clone())
                .unwrap_or(ResolvedUnit::Unknown),
            "parameter" => self
                .parameters
                .get(&id)
                .cloned()
                .unwrap_or(ResolvedUnit::Unknown),
            "reaction" if self.reactions.contains(&id) => self.extent_per_time.clone(),
            _ => ResolvedUnit::Unknown,
        }
    }
}

/// The written identifier of an object, when there is one.
fn written_id<P: crate::xml::XmlProperty<SId>>(property: &P) -> Option<String> {
    match XmlProperty::get_checked(property) {
        Ok(Some(id)) => Some(id.as_str().to_string()),
        _ => None,
    }
}

/// The written value of a boolean attribute: the written value, and nothing where it is absent
/// or malformed (the caller knows the schema default).
fn written_bool<P: crate::xml::XmlProperty<bool>>(property: &P) -> Option<bool> {
    match property.get_checked() {
        Ok(Some(value)) => Some(value),
        Ok(None) | Err(_) => None,
    }
}

/// The unit of a compartment's size: the written `units`, else the model attribute its written
/// `spatialDimensions` selects (`tab:comp-size-units`), else nothing. Level 2 has no
/// `spatialDimensions` and no inheritance.
fn compartment_size_units(
    resolver: &UnitResolver,
    compartment: &Compartment,
    level_version: LevelVersion,
) -> ResolvedUnit {
    // A written `units` that does not read as an identifier reads as absent (`SId`'s reading);
    // it still establishes no size rather than falling back to the default: the type check owns
    // the malformed attribute.
    match XmlProperty::get_checked(&compartment.units()) {
        Ok(Some(units)) => return resolver.resolve_unit_string(units.as_str()),
        Ok(None) if compartment.units().is_set() => return ResolvedUnit::Unknown,
        Ok(None) => {}
        Err(_) => return ResolvedUnit::Unknown,
    }
    if level_version.level() != 3 {
        return ResolvedUnit::Unknown;
    }
    let dimensions = match XmlProperty::get_checked(&compartment.spatial_dimensions()) {
        Ok(Some(dimensions)) => dimensions,
        _ => return ResolvedUnit::Unknown,
    };
    // The selection is exact for the three integers the table names; any other value inherits
    // nothing.
    let model_attribute = if (dimensions - 1.0).abs() <= EXPONENT_ABSOLUTE_TOLERANCE {
        "lengthUnits"
    } else if (dimensions - 2.0).abs() <= EXPONENT_ABSOLUTE_TOLERANCE {
        "areaUnits"
    } else if (dimensions - 3.0).abs() <= EXPONENT_ABSOLUTE_TOLERANCE {
        "volumeUnits"
    } else {
        return ResolvedUnit::Unknown;
    };
    let Some(model) = Model::for_child_element(compartment.xml_element()) else {
        return ResolvedUnit::Unknown;
    };
    let value = match model_attribute {
        "lengthUnits" => written_of(&model.length_units()),
        "areaUnits" => written_of(&model.area_units()),
        _ => written_of(&model.volume_units()),
    };
    match value {
        Some(value) => resolver.resolve_unit_string(&value),
        None => ResolvedUnit::Unknown,
    }
}

fn written_of(property: &OptionalSbmlProperty<'_, SId>) -> Option<String> {
    match XmlProperty::get_checked(property) {
        Ok(Some(id)) => Some(id.as_str().to_string()),
        _ => None,
    }
}

/// The unit a Level 2 document gives a unit string: the resolver's answer when there is one (a
/// predefined base token the version admits, or a [`UnitDefinition`](crate::core::UnitDefinition)
/// of the model - which is how a model redefines a role), and otherwise the default unit of one of
/// the five Level 2 predefined roles (Table `tab:predefined`: `substance` = mole, `volume` =
/// litre, `area` = square metre, `length` = metre, `time` = second). Anything else is Unknown.
fn l2_unit(resolver: &UnitResolver, token: &str) -> ResolvedUnit {
    let resolved = resolver.resolve_unit_string(token);
    if let ResolvedUnit::Known(unit) = resolved {
        return ResolvedUnit::Known(unit);
    }
    let (base, exponent) = match token {
        "substance" => ("mole", 1.0),
        "volume" => ("litre", 1.0),
        "area" => ("metre", 2.0),
        "length" => ("metre", 1.0),
        "time" => ("second", 1.0),
        _ => return ResolvedUnit::Unknown,
    };
    let ResolvedUnit::Known(base) = resolver.resolve_unit_string(base) else {
        return ResolvedUnit::Unknown;
    };
    match base.pow(exponent) {
        Some(unit) => ResolvedUnit::Known(unit),
        None => ResolvedUnit::Unknown,
    }
}

/// The Level 2 size of a compartment: the written `units` (role identifiers resolved), and when
/// the attribute is absent the default its `spatialDimensions` names (Table `tab:comp-size-units`:
/// 3 = volume, 2 = area, 1 = length; the attribute defaults to 3 at Level 2). A zero-dimensional
/// compartment has no size units, and any other value establishes nothing (brief 3.4).
fn l2_compartment_size(resolver: &UnitResolver, compartment: &Compartment) -> ResolvedUnit {
    // A written `units` that does not read as an identifier reads as absent (`SId`'s reading);
    // it still establishes no size rather than falling back to the default: the type check owns
    // the malformed attribute.
    match XmlProperty::get_checked(&compartment.units()) {
        Ok(Some(units)) => return l2_unit(resolver, units.as_str()),
        Ok(None) if compartment.units().is_set() => return ResolvedUnit::Unknown,
        Ok(None) => {}
        Err(_) => return ResolvedUnit::Unknown,
    }
    let dimensions = match XmlProperty::get_checked(&compartment.spatial_dimensions()) {
        Ok(Some(dimensions)) => dimensions,
        Ok(None) => 3.0,                        // the Level 2 schema default
        Err(_) => return ResolvedUnit::Unknown, // the type check owns a malformed attribute
    };
    let token = if (dimensions - 3.0).abs() <= EXPONENT_ABSOLUTE_TOLERANCE {
        "volume"
    } else if (dimensions - 2.0).abs() <= EXPONENT_ABSOLUTE_TOLERANCE {
        "area"
    } else if (dimensions - 1.0).abs() <= EXPONENT_ABSOLUTE_TOLERANCE {
        "length"
    } else {
        return ResolvedUnit::Unknown;
    };
    l2_unit(resolver, token)
}

/// The unit of a species' conversion factor, or `None` when no factor is declared: the written
/// units of the parameter the factor names (the species' first, then the model's), and Unknown
/// when that parameter declares no units or the name resolves to no parameter (brief 3.4 - a
/// dangling `conversionFactor` is the reference rules' report).
///
/// A species with no declared conversion factor - neither on the species nor on the model - is
/// not checked by `10542` at all: the rule's subject is "the product of the units indicated by
/// the Model object's extentUnits and the conversionFactor attribute for that particular
/// Species", and with no attribute on either object there is no product to compare. The suite
/// and the reference implementation agree (the `10541-fail-01-07` documents carry
/// `extentUnits="item"` over `substanceUnits="substance"` with no factor and expect no `10542`;
/// oracle `h1`/`h2`/`h4` silent, `h5`/`h7`/`h8` reported once a factor is declared).
fn conversion_factor_units(
    resolver: &UnitResolver,
    parameter_units: &HashMap<String, Option<String>>,
    s: &Species,
    model_conversion: &Option<String>,
) -> Option<ResolvedUnit> {
    let name = written_of(&s.conversion_factor()).or_else(|| model_conversion.clone())?;
    match parameter_units.get(&name) {
        Some(Some(units)) => Some(resolver.resolve_unit_string(units)),
        // A parameter without written units, or a name that is no parameter of the model.
        _ => Some(ResolvedUnit::Unknown),
    }
}

/// One local parameter of a kinetic law, as the walk reads it: its written `units` text, or
/// nothing when the attribute is absent (undeclared).
#[derive(Default)]
struct LocalUnits {
    units: Option<String>,
}

/// The local parameters of one kinetic law, as text reads: Level 3 `listOfLocalParameters` over
/// `localParameter`, Level 2 `listOfParameters` over `parameter`.
fn kinetic_local_units(kinetic_law: &KineticLaw) -> HashMap<String, LocalUnits> {
    let mut locals = HashMap::new();
    let element = kinetic_law.xml_element();
    for list_name in ["listOfLocalParameters", "listOfParameters"] {
        let Some(list) = element.core_child(list_name) else {
            continue;
        };
        for local in list.child_elements() {
            if local.tag_name() != "localParameter" && local.tag_name() != "parameter" {
                continue;
            }
            let Some(id) = local.get_attribute("id") else {
                continue;
            };
            let units = local.get_attribute("units");
            locals.entry(id).or_insert(LocalUnits { units });
        }
    }
    locals
}

// ---------------------------------------------------------------------------
// The walk
// ---------------------------------------------------------------------------

/// The scope a formula is walked in: the `bvar` bindings of a function body (when the formula is
/// one) and the local parameters of the enclosing kinetic law (when there is one). A function
/// body does not see the locals of the kinetic law that calls it - the specification gives a
/// function definition the model scope and its own `bvar`s, and no suite document puts a local
/// into a body.
#[derive(Default)]
struct Scope<'a> {
    locals: Option<&'a HashMap<String, LocalUnits>>,
    bindings: Option<&'a HashMap<String, ResolvedUnit>>,
}

/// One walk over the formulas of one model: the facts, the report, and the call chain of the
/// function definitions being walked.
struct Walker<'a> {
    facts: &'a ModelUnits,
    issues: &'a mut Vec<SbmlIssue>,
    visiting: Vec<String>,
    /// The function bodies walked so far, against [`MAX_BODY_WALKS`].
    body_walks: usize,
    /// The cancellation check of the phase, ticked once per formula and once per function body.
    check: &'a mut CancellationCheck,
    /// A cancellation that fired inside a walk. The walk returns units, not results, so it
    /// records the error, walks no further function bodies, and the phase returns the error at
    /// its next [`Walker::checkpoint`].
    cancelled: Option<SbmlError>,
}

impl Walker<'_> {
    /// Between two formulas: returns a cancellation recorded inside the last walk, and otherwise
    /// accounts for one step.
    fn checkpoint(&mut self) -> SbmlResult<()> {
        if let Some(error) = self.cancelled.take() {
            return Err(error);
        }
        self.check.tick()
    }

    /// The unit of one MathML element under `scope`, reporting `10501` for the constructs the
    /// recommendations constrain as the walk meets them.
    fn unit_of(&mut self, element: &XmlElement, scope: &Scope<'_>) -> ResolvedUnit {
        match element.tag_name().as_str() {
            "cn" => self.cn_unit(element),
            "ci" => self.ci_unit(element, scope),
            "apply" => self.apply_unit(element, scope),
            "piecewise" => self.piecewise_unit(element, scope),
            "true" | "false" => ResolvedUnit::Known(CanonicalUnit::dimensionless()),
            "pi" | "infinity" | "exponentiale" | "notanumber" | "epsilon" => {
                // A MathML constant is a number without declared units, like a bare `cn`.
                ResolvedUnit::Unknown
            }
            "semantics" => match content_root(element) {
                Some(child) => self.unit_of(&child, scope),
                None => ResolvedUnit::Unknown,
            },
            "math" => match content_root(element) {
                Some(child) => self.unit_of(&child, scope),
                None => ResolvedUnit::Unknown,
            },
            // A `logbase` or `degree` qualifier, reached as an argument of its operator: the
            // formula inside it, walked like any other, so that the operator sees its unit and
            // a mismatch nested in it is reported.
            "logbase" | "degree" => match element.child_elements().first() {
                Some(child) => self.unit_of(child, scope),
                None => ResolvedUnit::Unknown,
            },
            // `bvar` declares, and everything else (annotation, a payload, an unknown construct)
            // gives the formula no unit.
            _ => ResolvedUnit::Unknown,
        }
    }

    /// The unit of a `cn`: its `sbml:units` at Level 3, undeclared otherwise (the module
    /// documentation). At Level 2 the attribute is invalid and `10220` owns it.
    fn cn_unit(&self, element: &XmlElement) -> ResolvedUnit {
        if self.facts.level_version.level() == 3 {
            if let Some(value) = element.get_attribute("units") {
                return self.facts.resolver.resolve_unit_string(&value);
            }
        }
        ResolvedUnit::Unknown
    }

    /// The unit of a `ci`: its `bvar` binding, then the kinetic law's locals, then the model
    /// identifier.
    fn ci_unit(&self, element: &XmlElement, scope: &Scope<'_>) -> ResolvedUnit {
        let name = element.interpreted_text();
        if let Some(bindings) = scope.bindings {
            if let Some(unit) = bindings.get(&name) {
                return unit.clone();
            }
        }
        if let Some(locals) = scope.locals {
            if let Some(local) = locals.get(&name) {
                return match &local.units {
                    Some(value) => self.facts.resolver.resolve_unit_string(value),
                    None => ResolvedUnit::Unknown,
                };
            }
        }
        self.facts.identifier_unit(&name)
    }

    fn apply_unit(&mut self, element: &XmlElement, scope: &Scope<'_>) -> ResolvedUnit {
        let children = element.child_elements();
        let Some(operator) = children.first() else {
            // An empty `<apply/>` carries no operator: the container rules own the shape.
            return ResolvedUnit::Unknown;
        };
        let operator_name = operator.tag_name();
        if operator_name == "ci" {
            return self.function_call(element, operator, scope);
        }
        if operator_name == "csymbol" {
            return self.csymbol_call(element, operator, scope);
        }
        // The arguments include a `logbase` or `degree` qualifier: the base of a `log` is one of
        // the arguments Recommendation 6 requires to be dimensionless.
        let args: Vec<XmlElement> = children[1..].to_vec();
        let arg_units: Vec<ResolvedUnit> =
            args.iter().map(|arg| self.unit_of(arg, scope)).collect();

        if SAME_UNIT_OPERATORS.contains(&operator_name.as_str())
            || (self.facts.level_version == LevelVersion::L3V2
                && SAME_UNIT_OPERATORS_V2.contains(&operator_name.as_str()))
        {
            // A Boolean operand carries no unit to compare: mixing a Boolean with a number is a
            // type error the formula-type rules (`10209` to `10211`) report, and the suite's
            // documents of that shape expect those alone (brief 3.5).
            let numeric_units: Vec<ResolvedUnit> = args
                .iter()
                .zip(&arg_units)
                .filter(|(arg, _)| !is_boolean_expression(arg))
                .map(|(_, unit)| unit.clone())
                .collect();
            let unit = self.same_unit_operator(element, &operator_name, &numeric_units);
            // A relational compares its arguments' units but is itself a Boolean result:
            // dimensionless for the arithmetic around it, not the unit of its arguments.
            if RELATIONAL_OPERATORS.contains(&operator_name.as_str()) {
                return ResolvedUnit::Known(CanonicalUnit::dimensionless());
            }
            return unit;
        }
        if matches!(operator_name.as_str(), "times" | "divide" | "quotient") {
            return self.product_unit(&operator_name, &arg_units);
        }
        if matches!(operator_name.as_str(), "scalarproduct" | "vectorproduct") {
            return self.product_unit("times", &arg_units);
        }
        if operator_name == "power" {
            return self.power_unit(element, &args, &arg_units, scope);
        }
        if operator_name == "root" {
            return self.root_unit(element, &args, &arg_units, scope);
        }
        if FIRST_ARGUMENT_OPERATORS.contains(&operator_name.as_str()) {
            return arg_units.first().cloned().unwrap_or(ResolvedUnit::Unknown);
        }
        if DIMENSIONLESS_ARGUMENT_OPERATORS.contains(&operator_name.as_str()) {
            return self.dimensionless_operator(element, &operator_name, &arg_units);
        }
        if LOGICAL_OPERATORS.contains(&operator_name.as_str()) {
            // A Boolean: dimensionless for the arithmetic around it.
            return ResolvedUnit::Known(CanonicalUnit::dimensionless());
        }
        ResolvedUnit::Unknown
    }

    /// Recommendation 1: the arguments of the same-units operators. The comparison is of the
    /// dimensions, not the factors (the module documentation records the evidence for that
    /// reading); the known arguments are compared pairwise, an undeclared argument is skipped, and
    /// a conflict makes the result Unknown so that nothing outside the construct inherits a unit
    /// the text does not give it.
    fn same_unit_operator(
        &mut self,
        element: &XmlElement,
        operator_name: &str,
        arg_units: &[ResolvedUnit],
    ) -> ResolvedUnit {
        let known: Vec<&CanonicalUnit> = arg_units.iter().filter_map(|unit| unit.known()).collect();
        if known.len() >= 2 {
            let first = known[0];
            if known
                .iter()
                .skip(1)
                .any(|unit| !first.dimensions_equal(unit))
            {
                let message = format!(
                    "The arguments of the <{operator_name}> operator must all have the same \
                     units, and some pair of arguments has different units."
                );
                // The rule id is a literal at the issue constructor (brief 4.2).
                self.issues.push(SbmlIssue::new("10501", element, message));
                return ResolvedUnit::Unknown;
            }
        }
        match known.first() {
            Some(unit) => ResolvedUnit::Known(**unit),
            None => ResolvedUnit::Unknown,
        }
    }

    /// `times`/`divide`/`quotient`: the result scales by every operand, so any undeclared
    /// operand makes it Unknown (the module documentation).
    fn product_unit(&self, operator_name: &str, arg_units: &[ResolvedUnit]) -> ResolvedUnit {
        let Some(first) = arg_units.first().and_then(|unit| unit.known()) else {
            return ResolvedUnit::Unknown;
        };
        let mut result = *first;
        let operands: Vec<&CanonicalUnit> = arg_units
            .iter()
            .skip(1)
            .filter_map(|unit| unit.known())
            .collect();
        if operands.len() != arg_units.len().saturating_sub(1) {
            return ResolvedUnit::Unknown;
        }
        for operand in operands {
            result = if operator_name == "divide" || operator_name == "quotient" {
                match result.divide(operand) {
                    Some(unit) => unit,
                    None => return ResolvedUnit::Unknown,
                }
            } else {
                match result.multiply(operand) {
                    Some(unit) => unit,
                    None => return ResolvedUnit::Unknown,
                }
            };
        }
        ResolvedUnit::Known(result)
    }

    /// Recommendation 6: the arguments of the transcendental operators must be dimensionless.
    fn dimensionless_operator(
        &mut self,
        element: &XmlElement,
        operator_name: &str,
        arg_units: &[ResolvedUnit],
    ) -> ResolvedUnit {
        if arg_units
            .iter()
            .filter_map(|unit| unit.known())
            .any(|unit| !unit.is_dimensionless())
        {
            let message = format!(
                "The arguments of the <{operator_name}> operator must be dimensionless, and one \
                 of them is not."
            );
            self.issues.push(SbmlIssue::new("10501", element, message));
            return ResolvedUnit::Unknown;
        }
        ResolvedUnit::Known(CanonicalUnit::dimensionless())
    }

    /// Recommendation 2: a call of a function definition. The `bvar`s are bound to the units of
    /// the arguments and the `lambda` body is walked under those bindings: the units a call
    /// brings into the body are the units the arguments carry, and a body whose operations are
    /// inconsistent under them is the call's report.
    fn function_call(
        &mut self,
        element: &XmlElement,
        operator: &XmlElement,
        scope: &Scope<'_>,
    ) -> ResolvedUnit {
        let name = operator.interpreted_text();
        let Some(definition) = self.facts.functions.get(&name).cloned() else {
            // An identifier that is not a function definition: no call to walk (the rules that
            // police that `ci` own the shape).
            return ResolvedUnit::Unknown;
        };
        if self.visiting.contains(&name)
            || self.visiting.len() >= MAX_CALL_CHAIN
            || self.body_walks >= MAX_BODY_WALKS
            || self.cancelled.is_some()
        {
            return ResolvedUnit::Unknown;
        }
        if let Err(error) = self.check.tick() {
            self.cancelled = Some(error);
            return ResolvedUnit::Unknown;
        }
        let Some(lambda) = lambda_of_function(&definition) else {
            return ResolvedUnit::Unknown;
        };
        let bvars = bvar_names(&lambda);
        let children = element.child_elements();
        let args: Vec<XmlElement> = children[1..].to_vec();
        if args.len() != bvars.len() {
            // An arity the lambda does not define: the type rules own the shape.
            return ResolvedUnit::Unknown;
        }
        let arg_units: Vec<ResolvedUnit> =
            args.iter().map(|arg| self.unit_of(arg, scope)).collect();
        let bindings: HashMap<String, ResolvedUnit> = bvars.into_iter().zip(arg_units).collect();
        let Some(body) = lambda_body(&lambda) else {
            return ResolvedUnit::Unknown;
        };
        let function_scope = Scope {
            locals: None,
            bindings: Some(&bindings),
        };
        self.body_walks += 1;
        self.visiting.push(name);
        let result = self.unit_of(&body, &function_scope);
        self.visiting.pop();
        result
    }

    /// The four SBML `csymbol`s: `delay` checks its second argument against the model's time
    /// (recommendation 4) and returns the unit of its first argument; `rateOf` returns the unit
    /// of its argument over the unit of time (recommendation 5); `time` is the model's time
    /// unit; any other `definitionURL` is a symbol of a package this crate does not interpret
    /// and stays Unknown (brief 3.4).
    fn csymbol_call(
        &mut self,
        element: &XmlElement,
        operator: &XmlElement,
        scope: &Scope<'_>,
    ) -> ResolvedUnit {
        let Some(url) = operator.get_attribute("definitionURL") else {
            return ResolvedUnit::Unknown;
        };
        let Some(symbol) = MathSymbol::from_url(url.trim()) else {
            return ResolvedUnit::Unknown;
        };
        let children = element.child_elements();
        let args: Vec<XmlElement> = children[1..].to_vec();
        match symbol {
            MathSymbol::Delay => {
                if args.len() != 2 {
                    return ResolvedUnit::Unknown;
                }
                let value = self.unit_of(&args[0], scope);
                let delay_unit = self.unit_of(&args[1], scope);
                // The second argument should match the model's unit of time; the comparison is
                // the dimensions (oracle `q7`/`q7b`).
                if let (Some(actual), Some(expected)) =
                    (delay_unit.known(), self.facts.time_unit.known())
                {
                    if !actual.dimensions_equal(expected) {
                        let message =
                            "The second argument of the delay symbol must have the units of the \
                             model's time, and it has different units."
                                .to_string();
                        self.issues.push(SbmlIssue::new("10501", element, message));
                    }
                }
                value
            }
            MathSymbol::RateOf => {
                if args.len() != 1 {
                    return ResolvedUnit::Unknown;
                }
                let value = self.unit_of(&args[0], scope);
                match (value.known(), self.facts.time_unit.known()) {
                    (Some(value), Some(time)) => match value.divide(time) {
                        Some(unit) => ResolvedUnit::Known(unit),
                        None => ResolvedUnit::Unknown,
                    },
                    _ => ResolvedUnit::Unknown,
                }
            }
            MathSymbol::Time => self.facts.time_unit.clone(),
            MathSymbol::Avogadro => ResolvedUnit::Unknown,
        }
    }

    /// Recommendation 8, `power`: the exponent must be dimensionless, and the base's unit must
    /// allow the power (an integer exponent allows any unit; a rational one requires the root to
    /// be derivable; anything else requires a dimensionless base).
    fn power_unit(
        &mut self,
        element: &XmlElement,
        args: &[XmlElement],
        arg_units: &[ResolvedUnit],
        scope: &Scope<'_>,
    ) -> ResolvedUnit {
        if args.len() != 2 {
            return ResolvedUnit::Unknown;
        }
        let base = &arg_units[0];
        match self.exponent_of(&args[1], scope) {
            Exponent::Constant((numerator, denominator), unit) => {
                // The exponent itself must be dimensionless when its unit is known.
                if let Some(unit) = unit {
                    if let Some(unit) = unit.known() {
                        if !unit.is_dimensionless() {
                            self.report_power(
                                element,
                                "The exponent of a power must be dimensionless, and it is not.",
                            );
                            return ResolvedUnit::Unknown;
                        }
                    }
                }
                if denominator == 1 {
                    // Case (1): an integer exponent allows any base unit.
                    return match base.known() {
                        Some(base) => match base.pow(numerator as f64) {
                            Some(unit) => ResolvedUnit::Known(unit),
                            None => ResolvedUnit::Unknown,
                        },
                        None => ResolvedUnit::Unknown,
                    };
                }
                // Case (2): the denominator's root of (base)^numerator must be derivable.
                match base.known() {
                    Some(base) => {
                        if derivable(base, numerator, denominator) {
                            match base.pow(numerator as f64 / denominator as f64) {
                                Some(unit) => ResolvedUnit::Known(unit),
                                None => ResolvedUnit::Unknown,
                            }
                        } else {
                            self.report_power(
                                element,
                                "The exponent of a power is a rational number whose root of the \
                                 base is not derivable from the base's units.",
                            );
                            ResolvedUnit::Unknown
                        }
                    }
                    None => ResolvedUnit::Unknown,
                }
            }
            Exponent::Inexact => ResolvedUnit::Unknown,
            Exponent::NotConstant => {
                // The exponent's own unit: it must be dimensionless when it is known, and a
                // known non-dimensionless exponent is the report (the `10501-fail-01-37`/`-64`
                // shape). The caller walked every argument already, so the unit is read from
                // `arg_units`: a second walk would report the exponent's own issues twice.
                let unit = &arg_units[1];
                if let Some(unit) = unit.known() {
                    if !unit.is_dimensionless() {
                        self.report_power(
                            element,
                            "The exponent of a power must be dimensionless, and it is not.",
                        );
                        return ResolvedUnit::Unknown;
                    }
                }
                // The exponent is a number whose value the walk cannot establish: the base must
                // be dimensionless (case (3)) when that is checkable.
                if let Some(base) = base.known() {
                    if !base.is_dimensionless() {
                        self.report_power(
                            element,
                            "The exponent of a power is not a constant number, and the base of \
                             the power is not dimensionless.",
                        );
                        return ResolvedUnit::Unknown;
                    }
                }
                ResolvedUnit::Unknown
            }
        }
    }

    /// Recommendation 9, `root`: the degree (optional, defaulting to 2) must allow the root of
    /// the radicand.
    fn root_unit(
        &mut self,
        element: &XmlElement,
        args: &[XmlElement],
        arg_units: &[ResolvedUnit],
        scope: &Scope<'_>,
    ) -> ResolvedUnit {
        // `<apply><root/>[<degree>...</degree>]<radicand/></apply>`. The caller walked every
        // argument already, so the radicand's unit is read from `arg_units` by position.
        let (degree_element, radicand) = match args.len() {
            1 => (None, 0),
            2 if args[0].tag_name() == "degree" => (Some(&args[0]), 1),
            2 => (None, 1),
            _ => return ResolvedUnit::Unknown,
        };
        let degree = match degree_element {
            Some(degree) => match degree.child_elements().first() {
                Some(inner) => self.exponent_of(inner, scope),
                None => Exponent::Constant((2, 1), None),
            },
            None => Exponent::Constant((2, 1), None),
        };
        let radicand_unit = arg_units[radicand].clone();
        match degree {
            Exponent::Constant((numerator, denominator), _unit) => {
                // root(n, a) = a^(1/n): the exponents of the radicand over the degree.
                if numerator == 0 {
                    return ResolvedUnit::Unknown;
                }
                match radicand_unit.known() {
                    Some(radicand) => {
                        if derivable(radicand, denominator, numerator.abs()) {
                            let power = denominator as f64 / numerator as f64;
                            match radicand.pow(power) {
                                Some(unit) => ResolvedUnit::Known(unit),
                                None => ResolvedUnit::Unknown,
                            }
                        } else {
                            self.report_root(
                                element,
                                "The degree of a root is a number whose root of the radicand is \
                                 not derivable from the radicand's units.",
                            );
                            ResolvedUnit::Unknown
                        }
                    }
                    None => ResolvedUnit::Unknown,
                }
            }
            Exponent::Inexact | Exponent::NotConstant => {
                // Case (3): the radicand must be dimensionless; a degree the walk cannot read as
                // an exact number establishes nothing else (the `10501-fail-01-43` document -
                // a decimal degree over a dimensional radicand - is this case, and the
                // `10501-fail-01-44`/`-45` known difference is the radicand being undeclared).
                if let Some(radicand) = radicand_unit.known() {
                    if !radicand.is_dimensionless() {
                        self.report_root(
                            element,
                            "The degree of a root is not an exact number, and the radicand is \
                             not dimensionless.",
                        );
                        return ResolvedUnit::Unknown;
                    }
                }
                ResolvedUnit::Unknown
            }
        }
    }

    fn report_power(&mut self, element: &XmlElement, message: &str) {
        self.issues
            .push(SbmlIssue::new("10501", element, message.to_string()));
    }

    fn report_root(&mut self, element: &XmlElement, message: &str) {
        self.issues
            .push(SbmlIssue::new("10501", element, message.to_string()));
    }

    /// The exponent of a `power` or the degree of a `root`.
    fn exponent_of(&self, element: &XmlElement, scope: &Scope<'_>) -> Exponent {
        self.fold_exponent(element, scope, 0)
    }

    fn fold_exponent(&self, element: &XmlElement, scope: &Scope<'_>, depth: usize) -> Exponent {
        if depth > MAX_ASSIGNMENT_CHAIN {
            return Exponent::NotConstant;
        }
        match element.tag_name().as_str() {
            "cn" => match parse_cn_rational(element) {
                Some(((numerator, denominator), true)) => {
                    Exponent::Constant((numerator, denominator), Some(self.cn_unit(element)))
                }
                Some((_, false)) => Exponent::Inexact,
                None => Exponent::NotConstant,
            },
            "ci" => {
                let name = element.interpreted_text();
                // A binding or a local: a number the walk cannot read as a constant.
                if scope
                    .bindings
                    .is_some_and(|bindings| bindings.contains_key(&name))
                    || scope
                        .locals
                        .is_some_and(|locals| locals.contains_key(&name))
                {
                    return Exponent::NotConstant;
                }
                // A parameter written constant with a readable value (the
                // `10541-fail-01-09` shape).
                if let Some(((numerator, denominator), exact)) =
                    self.facts.constant_values.get(&name)
                {
                    let units = self.facts.parameters.get(&name).cloned();
                    return if *exact {
                        Exponent::Constant((*numerator, *denominator), units)
                    } else {
                        Exponent::Inexact
                    };
                }
                // An `assignmentRule` chain (the `10541-fail-01-10` shape).
                if let Some(math) = self.facts.assignment_math.get(&name).cloned() {
                    return self.fold_assignment_chain(&math, scope, depth + 1);
                }
                Exponent::NotConstant
            }
            "apply" => {
                let children = element.child_elements();
                let Some(operator) = children.first() else {
                    return Exponent::NotConstant;
                };
                let name = operator.tag_name();
                if !matches!(name.as_str(), "plus" | "minus" | "times" | "divide") {
                    return Exponent::NotConstant;
                }
                let args: Vec<XmlElement> = children[1..].to_vec();
                let mut exact = true;
                let mut folded: Vec<(i128, i128)> = Vec::new();
                for arg in &args {
                    // Arithmetic nesting does not consume the assignment-chain budget: only a hop
                    // through an assignment rule does.
                    match self.fold_exponent(arg, scope, depth) {
                        // An exponent that carries declared units is not a pure number. A
                        // literal without `sbml:units` resolves to Unknown, and one declared
                        // dimensionless is a pure number too; both fold.
                        Exponent::Constant(rational, unit) => match unit
                            .as_ref()
                            .map(|it| it.known())
                        {
                            None | Some(None) => folded.push(rational),
                            Some(Some(unit)) if unit.is_dimensionless() => folded.push(rational),
                            Some(Some(_)) => return Exponent::NotConstant,
                        },
                        Exponent::Inexact => {
                            exact = false;
                            // The value of an inexact piece is unknown to the fold; keep a
                            // zero term so the arithmetic below stays defined, and the flag
                            // carries the news.
                            folded.push((0, 1));
                        }
                        Exponent::NotConstant => return Exponent::NotConstant,
                    }
                }
                let [first, rest @ ..] = folded.as_slice() else {
                    return Exponent::NotConstant;
                };
                let mut result = *first;
                for operand in rest {
                    // An operation that overflows the exact rationals is not a number the walk
                    // can establish: silence, like every other exponent it cannot read.
                    let next = match name.as_str() {
                        "plus" => rat_add(result, *operand),
                        "times" => rat_mul(result, *operand),
                        "minus" => rat_sub(result, *operand),
                        "divide" => rat_div(result, *operand),
                        _ => return Exponent::NotConstant,
                    };
                    result = match next.and_then(reduce) {
                        Some(rational) => rational,
                        None => return Exponent::NotConstant,
                    };
                }
                match reduce(result) {
                    Some(rational) if exact => Exponent::Constant(rational, None),
                    Some(_) => Exponent::Inexact,
                    None => Exponent::NotConstant,
                }
            }
            _ => Exponent::NotConstant,
        }
    }

    fn fold_assignment_chain(
        &self,
        math: &XmlElement,
        scope: &Scope<'_>,
        depth: usize,
    ) -> Exponent {
        // The bound formula: one child, or the formula itself when it is a bare expression.
        let children = math.child_elements();
        match children.len() {
            1 => self.fold_exponent(&children[0], scope, depth),
            _ => self.fold_exponent(math, scope, depth),
        }
    }

    /// Recommendation 3, `piecewise`: the branches must have the same units - the dimensions
    /// (oracle `f-10501-piecewise`). A branch whose type is Boolean takes no part in the
    /// comparison: Level 3 Version 2 lets a `piecewise` mix Boolean and numeric branches (the
    /// `21202-pass-00-21` document is one of them), and a Boolean is not a quantity the
    /// comparison is about. The recommendation on the piece condition - it should be Boolean or
    /// dimensionless - is checked at Version 2, the only version whose text states it: a
    /// condition whose units are not established as dimensionless is the report (the reference
    /// implementation reports the bare-number condition of `10213-pass-00-14`, and the suite's
    /// expectation file pins that report).
    fn piecewise_unit(&mut self, element: &XmlElement, scope: &Scope<'_>) -> ResolvedUnit {
        let mut values = Vec::new();
        for child in element.child_elements() {
            match child.tag_name().as_str() {
                "piece" => {
                    let children = child.child_elements();
                    if children.len() != 2 {
                        return ResolvedUnit::Unknown;
                    }
                    // The condition: Boolean or dimensionless, at Version 2.
                    self.check_piece_condition(element, &children[1], scope);
                    // Every value is walked, so the checks inside it run; only a value that is
                    // not Boolean takes part in the comparison of the branches.
                    let unit = self.unit_of(&children[0], scope);
                    if crate::core::validation::formula_type::type_of_element(&children[0])
                        != crate::core::validation::formula_type::FormulaType::Boolean
                    {
                        values.push(unit);
                    }
                }
                "otherwise" => {
                    let children = child.child_elements();
                    if children.is_empty() {
                        return ResolvedUnit::Unknown;
                    }
                    // Every value is walked, so the checks inside it run; only a value that is
                    // not Boolean takes part in the comparison of the branches.
                    let unit = self.unit_of(&children[0], scope);
                    if crate::core::validation::formula_type::type_of_element(&children[0])
                        != crate::core::validation::formula_type::FormulaType::Boolean
                    {
                        values.push(unit);
                    }
                }
                _ => {}
            }
        }
        let known: Vec<&CanonicalUnit> = values.iter().filter_map(|unit| unit.known()).collect();
        if known.len() >= 2 {
            let first = known[0];
            if known
                .iter()
                .skip(1)
                .any(|unit| !first.dimensions_equal(unit))
            {
                let message =
                    "The branches of a piecewise must all have the same units, and some pair of \
                     branches has different units."
                        .to_string();
                self.issues.push(SbmlIssue::new("10501", element, message));
                return ResolvedUnit::Unknown;
            }
        }
        match known.first() {
            Some(unit) => ResolvedUnit::Known(**unit),
            None => ResolvedUnit::Unknown,
        }
    }
}

/// The piece condition of recommendation 7, checked at Level 3 Version 2 only: the condition
/// should be Boolean or have units of `dimensionless`. A Boolean condition answers the check
/// (its unit is the dimensionless the arithmetic gives a Boolean); a numeric condition whose
/// units are known and dimensionless answers it; anything else - a dimensional condition, or one
/// whose units are not established - is the report.
impl Walker<'_> {
    fn check_piece_condition(
        &mut self,
        piecewise: &XmlElement,
        condition: &XmlElement,
        scope: &Scope<'_>,
    ) {
        // The condition is a formula like any other: it is walked first, so that the checks
        // inside it run whatever the version and whatever its type. Only the recommendation on
        // the condition itself is gated.
        let units = self.unit_of(condition, scope);
        if self.facts.level_version != LevelVersion::L3V2 {
            return;
        }
        if crate::core::validation::formula_type::type_of_element(condition)
            == crate::core::validation::formula_type::FormulaType::Boolean
        {
            return;
        }
        let ok = matches!(units.known(), Some(unit) if unit.is_dimensionless());
        if !ok {
            let message =
                "The condition of a piece must be Boolean or dimensionless, and it is neither."
                    .to_string();
            self.issues
                .push(SbmlIssue::new("10501", piecewise, message));
        }
    }
}

/// The exponent of a `power` or the degree of a `root`.
enum Exponent {
    /// An exact rational, with the declared unit of the expression it folded from (when the
    /// fold started at a `cn` that carries one). Exact means every piece of it is an integer or
    /// a `type="rational"` literal, or a constant parameter whose value is an integer.
    Constant((i128, i128), Option<ResolvedUnit>),
    /// A number the walk has established but not exactly: a decimal literal (or a constant
    /// parameter whose value is one). The text's `power` cases turn on the integer and the
    /// rational-n/m forms, and both the reference implementation and the suite stay silent on a
    /// decimal exponent (oracle `q14c`, the `10501-pass-00-60` document); a `root` degree that
    /// is not a number falls to case (3) instead.
    Inexact,
    /// A number the walk cannot establish: a `ci` of a non-constant quantity, an expression
    /// with variables, or anything else.
    NotConstant,
}

/// Whether the `denominator`-th root of (base)^`numerator` is derivable: every base exponent
/// times the numerator divisible by the denominator, within the algebra's exponent tolerance.
fn derivable(base: &CanonicalUnit, numerator: i128, denominator: i128) -> bool {
    if denominator == 0 {
        return false;
    }
    base.exponents().iter().all(|exponent| {
        let scaled = exponent * numerator as f64;
        let quotient = scaled / denominator as f64;
        (quotient - quotient.round()).abs() <= EXPONENT_ABSOLUTE_TOLERANCE
    })
}

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    if a == 0 {
        return b.max(1);
    }
    if b == 0 {
        return a.max(1);
    }
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a.max(1)
}

/// The rational in lowest terms with a positive denominator, or `None` for a zero denominator or
/// a term at `i128::MIN`, whose absolute value and negation do not fit.
fn reduce((numerator, denominator): (i128, i128)) -> Option<(i128, i128)> {
    if denominator == 0 || numerator == i128::MIN || denominator == i128::MIN {
        return None;
    }
    let divisor = gcd(numerator, denominator);
    let (mut n, mut d) = (numerator / divisor, denominator / divisor);
    if d < 0 {
        n = -n;
        d = -d;
    }
    Some((n, d))
}

// The four operations of the exact rationals, checked: a document can write terms as large as
// `i128` holds, so every product and sum answers `None` on overflow instead of panicking or
// wrapping.

fn rat_add((an, ad): (i128, i128), (bn, bd): (i128, i128)) -> Option<(i128, i128)> {
    Some((
        an.checked_mul(bd)?.checked_add(bn.checked_mul(ad)?)?,
        ad.checked_mul(bd)?,
    ))
}

fn rat_sub((an, ad): (i128, i128), (bn, bd): (i128, i128)) -> Option<(i128, i128)> {
    Some((
        an.checked_mul(bd)?.checked_sub(bn.checked_mul(ad)?)?,
        ad.checked_mul(bd)?,
    ))
}

fn rat_mul((an, ad): (i128, i128), (bn, bd): (i128, i128)) -> Option<(i128, i128)> {
    Some((an.checked_mul(bn)?, ad.checked_mul(bd)?))
}

fn rat_div((an, ad): (i128, i128), (bn, bd): (i128, i128)) -> Option<(i128, i128)> {
    Some((an.checked_mul(bd)?, ad.checked_mul(bn)?))
}

/// The exact rational of a `cn`, with whether it is exact: an integer or a `type="rational"`
/// pair around the `<sep/>` (whose text contributes nothing, so the whitespace split reads both
/// terms) is exact; a decimal literal is a number but not an exact rational (the module
/// documentation). `e-notation` is not folded.
fn parse_cn_rational(element: &XmlElement) -> Option<((i128, i128), bool)> {
    let text = element.interpreted_text();
    let tokens: Vec<&str> = text.split_whitespace().collect();
    match element.get_attribute("type").as_deref() {
        Some("rational") => {
            if tokens.len() != 2 {
                return None;
            }
            let numerator = parse_decimal_rational(tokens[0])?;
            let denominator = parse_decimal_rational(tokens[1])?;
            if denominator.0 .0 == 0 {
                return None;
            }
            let exact = numerator.1 && denominator.1;
            rat_div(numerator.0, denominator.0)
                .and_then(reduce)
                .map(|rational| (rational, exact))
        }
        Some("e-notation") => None,
        _ => parse_decimal_rational(&text),
    }
}

/// A decimal string as a rational, with whether it is an integer (exact): `-?digits(.digits)?`.
fn parse_decimal_rational(text: &str) -> Option<((i128, i128), bool)> {
    let text = text.trim();
    let (sign, text) = match text.strip_prefix('-') {
        Some(rest) => (-1i128, rest),
        None => (1i128, text.strip_prefix('+').unwrap_or(text)),
    };
    let (whole, fraction) = match text.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (text, None),
    };
    if whole.is_empty() && fraction.is_none_or(str::is_empty) {
        return None;
    }
    let mut digits = String::new();
    digits.push_str(if whole.is_empty() { "0" } else { whole });
    let mut scale = 1i128;
    if let Some(fraction) = fraction {
        if !fraction.is_empty() {
            digits.push_str(fraction);
            scale = 10i128.checked_pow(fraction.len() as u32)?;
        }
    }
    let value: i128 = digits.parse().ok()?;
    let exact = fraction.is_none_or(|text| text.is_empty());
    reduce((sign * value, scale)).map(|rational| (rational, exact))
}

/// The `bvar` names of a `lambda`, in declaration order: the `ci` text of each `bvar`'s single
/// `ci` child.
fn bvar_names(lambda: &XmlElement) -> Vec<String> {
    lambda
        .child_elements()
        .into_iter()
        .filter(|child| child.tag_name() == "bvar")
        .filter_map(|bvar| bvar.child_elements().first().cloned())
        .filter(|ci| ci.tag_name() == "ci")
        .map(|ci| ci.interpreted_text())
        .collect()
}

/// The single formula element inside a `semantics` wrapper.
fn content_root(element: &XmlElement) -> Option<XmlElement> {
    let children: Vec<XmlElement> = element
        .child_elements()
        .into_iter()
        .filter(|child| child.tag_name() != "annotation" && child.tag_name() != "annotation-xml")
        .collect();
    if children.len() == 1 {
        return children.into_iter().next();
    }
    None
}

// ---------------------------------------------------------------------------
// The rule checks
// ---------------------------------------------------------------------------

/// One rule of the model: `10501` over its formula, and the target comparisons when it is an
/// assignment rule whose `variable` names a compartment, a species, a parameter or a species
/// reference (`10511` to `10514`).
fn check_rule(walker: &mut Walker<'_>, rule: &RuleTypes, level_version: LevelVersion) {
    let math = match rule {
        RuleTypes::Assignment(rule) => rule.math(),
        RuleTypes::Rate(rule) => rule.math(),
        RuleTypes::Algebraic(rule) => rule.math(),
        RuleTypes::Other(rule) => rule.math(),
    };
    let Some(math) = math.get() else {
        return;
    };
    // The target comparisons: the `AssignmentRule` reads `10511` to `10514`, the `RateRule`
    // `10531` to `10534` (the module documentation, "The rate-rule and event targets").
    let math_element = math.xml_element();
    let scope = Scope::default();
    let units = walker.unit_of(math_element, &scope);
    match rule {
        RuleTypes::Assignment(rule) => check_assignment_target(walker, rule, &units, level_version),
        RuleTypes::Rate(rule) => check_rate_target(walker, rule, &units, level_version),
        _ => {}
    }
}

/// The target comparisons of `10511` to `10514`: the right-hand side of an
/// [`AssignmentRule`] against the unit of the object its `variable`
/// names, read per class as the texts state it.
fn check_assignment_target(
    walker: &mut Walker<'_>,
    rule: &AssignmentRule,
    units: &ResolvedUnit,
    level_version: LevelVersion,
) {
    let Some(target) = written_id(&rule.variable()) else {
        return;
    };
    let element = rule.xml_element().clone();
    let facts = &walker.facts;

    // 10511: the variable names a compartment.
    if let Some(size) = facts.compartments.get(&target) {
        if let (Some(actual), Some(expected)) = (units.known(), size.known()) {
            if !actual.dimensions_equal(expected) {
                let message =
                    "The units of the math expression of an assignmentRule whose variable names \
                     a compartment must be consistent with the units of that compartment's size, \
                     and they are not."
                        .to_string();
                walker
                    .issues
                    .push(SbmlIssue::new("10511", &element, message));
            }
        }
    }
    // 10512: the variable names a species.
    if let Some(quantity) = facts.species.get(&target).map(|species| &species.quantity) {
        if let (Some(actual), Some(expected)) = (units.known(), quantity.known()) {
            if !actual.dimensions_equal(expected) {
                let message =
                    "The units of the math expression of an assignmentRule whose variable names \
                     a species must be consistent with the units of that species' quantity, and \
                     they are not."
                        .to_string();
                walker
                    .issues
                    .push(SbmlIssue::new("10512", &element, message));
            }
        }
    }
    // 10513: the variable names a parameter.
    if let Some(declared) = facts.parameters.get(&target) {
        if let (Some(actual), Some(expected)) = (units.known(), declared.known()) {
            if !actual.dimensions_equal(expected) {
                let message =
                    "The units of the math expression of an assignmentRule whose variable names \
                     a parameter must be consistent with the units declared for that parameter's \
                     value, and they are not."
                        .to_string();
                walker
                    .issues
                    .push(SbmlIssue::new("10513", &element, message));
            }
        }
    }
    // 10514: the variable names a species reference - the stoichiometry is dimensionless.
    if facts.species_references.contains(&target)
        && matches!(level_version, LevelVersion::L3V1 | LevelVersion::L3V2)
    {
        if let Some(actual) = units.known() {
            if !actual.is_dimensionless() {
                let message =
                    "The units of the math expression of an assignmentRule whose variable names \
                     a species reference must be dimensionless, and they are not."
                        .to_string();
                walker
                    .issues
                    .push(SbmlIssue::new("10514", &element, message));
            }
        }
    }
}

/// The target comparisons of `10531` to `10534`: the right-hand side of a
/// [`RateRule`] against the unit of the object its `variable` names, per
/// the unit of time (the module documentation, "The rate-rule and event targets"). The `variable`
/// is read per class, as the texts state it; each report compares dimensions, the reading every
/// suite document of the family supports. The unit of time is the model's written `timeUnits` at
/// Level 3 (absent, nothing - brief 3.4, as for `10541`) and the predefined `time` unit at
/// Level 2 (second unless redefined), whose model carries no `timeUnits` attribute; with it
/// unknown, no target is established and nothing reports.
fn check_rate_target(
    walker: &mut Walker<'_>,
    rule: &RateRule,
    units: &ResolvedUnit,
    level_version: LevelVersion,
) {
    let Some(target) = written_id(&rule.variable()) else {
        return;
    };
    let element = rule.xml_element().clone();
    let facts = &walker.facts;
    // The unit of time: the written `timeUnits` at Level 3 and the predefined role identifier
    // `time` at Level 2 - both redefinition-aware, as `ModelUnits::collect` resolves them.
    let time = facts.time_unit.clone();
    let Some(time) = time.known() else {
        return;
    };

    // 10531: the variable names a compartment - the size per time.
    let size = if level_version.level() == 2 {
        facts.l2_compartments.get(&target)
    } else {
        facts.compartments.get(&target)
    };
    if let Some(size) = size.and_then(|unit| unit.known()) {
        if let (Some(actual), Some(expected)) = (units.known(), size.divide(time)) {
            if !actual.dimensions_equal(&expected) {
                let message =
                    "The units of the math expression of a rateRule whose variable names \
                     a compartment must be consistent with the units of that compartment's size \
                     per the unit of time, and they are not."
                        .to_string();
                walker
                    .issues
                    .push(SbmlIssue::new("10531", &element, message));
            }
        }
    }
    // 10532: the variable names a species - the quantity per time.
    let quantity = if level_version.level() == 2 {
        facts.l2_species_quantity.get(&target)
    } else {
        facts.species.get(&target).map(|species| &species.quantity)
    };
    if let Some(quantity) = quantity.and_then(|unit| unit.known()) {
        if let (Some(actual), Some(expected)) = (units.known(), quantity.divide(time)) {
            if !actual.dimensions_equal(&expected) {
                let message =
                    "The units of the math expression of a rateRule whose variable names \
                     a species must be consistent with the units of that species' quantity per \
                     the unit of time, and they are not."
                        .to_string();
                walker
                    .issues
                    .push(SbmlIssue::new("10532", &element, message));
            }
        }
    }
    // 10533: the variable names a parameter - the declared units per time.
    let declared = if level_version.level() == 2 {
        facts.l2_parameters.get(&target)
    } else {
        facts.parameters.get(&target)
    };
    if let Some(declared) = declared.and_then(|unit| unit.known()) {
        if let (Some(actual), Some(expected)) = (units.known(), declared.divide(time)) {
            if !actual.dimensions_equal(&expected) {
                let message =
                    "The units of the math expression of a rateRule whose variable names \
                     a parameter must be consistent with the units declared for that parameter's \
                     value per the unit of time, and they are not."
                        .to_string();
                walker
                    .issues
                    .push(SbmlIssue::new("10533", &element, message));
            }
        }
    }
    // 10534: the variable names a species reference - the dimensionless stoichiometry per time
    // (Level 3 only, the only version whose text states it).
    if facts.species_references.contains(&target)
        && matches!(level_version, LevelVersion::L3V1 | LevelVersion::L3V2)
    {
        if let (Some(actual), Some(expected)) =
            (units.known(), CanonicalUnit::dimensionless().divide(time))
        {
            if !actual.dimensions_equal(&expected) {
                let message =
                    "The units of the math expression of a rateRule whose variable names \
                     a species reference must be consistent with the unit derived from \
                     dimensionless per the unit of time, and they are not."
                        .to_string();
                walker
                    .issues
                    .push(SbmlIssue::new("10534", &element, message));
            }
        }
    }
}

/// An [`InitialAssignment`]: `10501` over its formula, and the target comparisons `10521` to
/// `10524`.
fn check_initial_assignment(
    walker: &mut Walker<'_>,
    assignment: &InitialAssignment,
    level_version: LevelVersion,
) {
    let Some(math) = assignment.math().get() else {
        return;
    };
    let math_element = math.xml_element();
    let scope = Scope::default();
    let units = walker.unit_of(math_element, &scope);
    let Some(target) = written_id(&assignment.symbol()) else {
        return;
    };
    let element = assignment.xml_element().clone();
    let facts = &walker.facts;
    // 10521: the symbol names a compartment.
    if let Some(size) = facts.compartments.get(&target) {
        if let (Some(actual), Some(expected)) = (units.known(), size.known()) {
            if !actual.dimensions_equal(expected) {
                let message =
                    "The units of the math expression of an initialAssignment whose symbol names \
                     a compartment must be consistent with the units of that compartment's size, \
                     and they are not."
                        .to_string();
                walker
                    .issues
                    .push(SbmlIssue::new("10521", &element, message));
            }
        }
    }
    // 10522: the symbol names a species.
    if let Some(quantity) = facts.species.get(&target).map(|species| &species.quantity) {
        if let (Some(actual), Some(expected)) = (units.known(), quantity.known()) {
            if !actual.dimensions_equal(expected) {
                let message =
                    "The units of the math expression of an initialAssignment whose symbol names \
                     a species must be consistent with the units of that species' quantity, and \
                     they are not."
                        .to_string();
                walker
                    .issues
                    .push(SbmlIssue::new("10522", &element, message));
            }
        }
    }
    // 10523: the symbol names a parameter.
    if let Some(declared) = facts.parameters.get(&target) {
        if let (Some(actual), Some(expected)) = (units.known(), declared.known()) {
            if !actual.dimensions_equal(expected) {
                let message =
                    "The units of the math expression of an initialAssignment whose symbol names \
                     a parameter must be consistent with the units declared for that parameter's \
                     value, and they are not."
                        .to_string();
                walker
                    .issues
                    .push(SbmlIssue::new("10523", &element, message));
            }
        }
    }
    // 10524: the symbol names a species reference - the stoichiometry is dimensionless.
    if facts.species_references.contains(&target)
        && matches!(level_version, LevelVersion::L3V1 | LevelVersion::L3V2)
    {
        if let Some(actual) = units.known() {
            if !actual.is_dimensionless() {
                let message =
                    "The units of the math expression of an initialAssignment whose symbol names \
                     a species reference must be dimensionless, and they are not."
                        .to_string();
                walker
                    .issues
                    .push(SbmlIssue::new("10524", &element, message));
            }
        }
    }
}

/// The formulas of one event: the trigger, the delay, the priority and the event assignments
/// carry `10501`; the delay additionally carries `10551` (its units against the unit of time),
/// the priority `10565` (dimensionless, Level 3 only - the element is a Level 3 class), and each
/// event assignment `10561` to `10564` (the unit of the object its `variable` names). An event
/// carries no local parameters at any level (the Level 2 and Level 3 schemas give `Event` no
/// `listOfParameters`), so every formula is walked in the default scope.
fn check_event(walker: &mut Walker<'_>, event: &crate::core::Event) {
    let level_version = walker.facts.level_version;
    let scope = Scope::default();
    if let Some(trigger) = event.trigger().get() {
        if let Some(math) = trigger.math().get() {
            walker.unit_of(math.xml_element(), &scope);
        }
    }
    if let Some(delay) = event.delay().get() {
        let delay_element = delay.xml_element().clone();
        if let Some(math) = delay.math().get() {
            let units = walker.unit_of(math.xml_element(), &scope);
            check_10551(walker, &delay_element, &units, event, level_version);
        }
    }
    if let Some(priority) = event.priority().get() {
        let priority_element = priority.xml_element().clone();
        if let Some(math) = priority.math().get() {
            let units = walker.unit_of(math.xml_element(), &scope);
            // 10565: the priority is dimensionless (Level 3 only).
            if matches!(level_version, LevelVersion::L3V1 | LevelVersion::L3V2) {
                if let Some(actual) = units.known() {
                    if !actual.is_dimensionless() {
                        let message = "The units of the math expression of a priority must be \
                             dimensionless, and they are not."
                            .to_string();
                        walker
                            .issues
                            .push(SbmlIssue::new("10565", &priority_element, message));
                    }
                }
            }
        }
    }
    if let Some(assignments) = event.event_assignments().get() {
        for assignment in assignments.iter() {
            let assignment_element = assignment.xml_element().clone();
            if let Some(math) = assignment.math().get() {
                let units = walker.unit_of(math.xml_element(), &scope);
                check_event_assignment(
                    walker,
                    &assignment,
                    &assignment_element,
                    &units,
                    level_version,
                );
            }
        }
    }
}

/// `10551`: the units of a delay formula against the unit of time, the full units (the suite's
/// fail documents mismatch in the factor alone). The unit of time is the model's written
/// `timeUnits` at Level 3 (absent, nothing - brief 3.4); at Level 2 it is the event's own
/// `timeUnits` attribute when written - the Level 2 schema carries it at every version, and the
/// suite's Level 2 documents state it (W9.1: the Version 1 pass documents of the shape pass
/// because the delay matches the event's time unit; the Versions 3 to 5 documents of this rule
/// carry no event attribute, so reading it at every Level 2 version moves no report there) - and
/// the predefined role identifier `time` otherwise, a UnitDefinition redefining it and the second
/// standing when nothing does (the Level 2 model carries no `timeUnits` attribute at any version).
fn check_10551(
    walker: &mut Walker<'_>,
    delay_element: &XmlElement,
    units: &ResolvedUnit,
    event: &crate::core::Event,
    level_version: LevelVersion,
) {
    let time = match level_version {
        // Level 2: the event's own `timeUnits` attribute when written (the schema carries it at
        // every version), the predefined role identifier `time` otherwise - resolved through a
        // UnitDefinition that redefines it, and the second when nothing does.
        level if level.level() == 2 => match event.xml_element().get_attribute("timeUnits") {
            Some(value) => l2_unit(&walker.facts.resolver, &value),
            None => walker.facts.time_unit.clone(),
        },
        _ => walker.facts.time_unit.clone(),
    };
    if let (Some(actual), Some(expected)) = (units.known(), time.known()) {
        if !actual.equal_within_tolerance(expected) {
            let message =
                "The units of the math expression of a delay must be identical to the units of \
                 time the model states, and they are not."
                    .to_string();
            walker
                .issues
                .push(SbmlIssue::new("10551", delay_element, message));
        }
    }
}

/// The target comparisons of `10561` to `10564`: an [`EventAssignment`]
/// against the unit of the object its `variable` names, read per class as the texts state it. One
/// report per violating assignment. `10562`'s target is the species' quantity (the module
/// documentation resolves the Level 3 text's "size"); the comparison is the dimensions, the
/// reading every suite document of the family supports.
fn check_event_assignment(
    walker: &mut Walker<'_>,
    assignment: &EventAssignment,
    element: &XmlElement,
    units: &ResolvedUnit,
    level_version: LevelVersion,
) {
    let Some(target) = written_id(&assignment.variable()) else {
        return;
    };
    let facts = &walker.facts;
    let l2 = level_version.level() == 2;
    // 10561 to 10563 are stated from Level 2 Version 3 on (no Version 2 text).
    let l2_stated = l2 && level_version >= LevelVersion::L2V3;

    // 10561: the variable names a compartment - its size.
    if l2_stated || !l2 {
        let size = if l2 {
            facts.l2_compartments.get(&target)
        } else {
            facts.compartments.get(&target)
        };
        if let Some(size) = size.and_then(|unit| unit.known()) {
            if let Some(actual) = units.known() {
                if !actual.dimensions_equal(size) {
                    let message =
                        "The units of the math expression of an eventAssignment whose variable \
                         names a compartment must be consistent with the units of that \
                         compartment's size, and they are not."
                            .to_string();
                    walker
                        .issues
                        .push(SbmlIssue::new("10561", element, message));
                }
            }
        }
    }
    // 10562: the variable names a species - its quantity.
    if l2_stated || !l2 {
        let quantity = if l2 {
            facts.l2_species_quantity.get(&target)
        } else {
            facts.species.get(&target).map(|species| &species.quantity)
        };
        if let Some(quantity) = quantity.and_then(|unit| unit.known()) {
            if let Some(actual) = units.known() {
                if !actual.dimensions_equal(quantity) {
                    let message =
                        "The units of the math expression of an eventAssignment whose variable \
                         names a species must be consistent with the units of that species' \
                         quantity, and they are not."
                            .to_string();
                    walker
                        .issues
                        .push(SbmlIssue::new("10562", element, message));
                }
            }
        }
    }
    // 10563: the variable names a parameter - the units declared for its value.
    if l2_stated || !l2 {
        let declared = if l2 {
            facts.l2_parameters.get(&target)
        } else {
            facts.parameters.get(&target)
        };
        if let Some(declared) = declared.and_then(|unit| unit.known()) {
            if let Some(actual) = units.known() {
                if !actual.dimensions_equal(declared) {
                    let message =
                        "The units of the math expression of an eventAssignment whose variable \
                         names a parameter must be consistent with the units declared for that \
                         parameter's value, and they are not."
                            .to_string();
                    walker
                        .issues
                        .push(SbmlIssue::new("10563", element, message));
                }
            }
        }
    }
    // 10564: the variable names a species reference - the stoichiometry is dimensionless
    // (Level 3 only).
    if facts.species_references.contains(&target)
        && matches!(level_version, LevelVersion::L3V1 | LevelVersion::L3V2)
    {
        if let Some(actual) = units.known() {
            if !actual.is_dimensionless() {
                let message =
                    "The units of the math expression of an eventAssignment whose variable names \
                     a species reference must be dimensionless, and they are not."
                        .to_string();
                walker
                    .issues
                    .push(SbmlIssue::new("10564", element, message));
            }
        }
    }
}

/// `10541`: the unit of a kinetic law against extent per time.
fn check_10541(walker: &mut Walker<'_>, kinetic_law: &KineticLaw, units: &ResolvedUnit) {
    // Level 3: the written extent over the written time; Level 2: the predefined role
    // identifiers `substance` and `time`, resolved through a UnitDefinition that redefines
    // them and the mole/second otherwise (the oracle's `f-10541-l2` pins the no-redefinition
    // reading: a kinetic law over mole per second passes, item per second is reported).
    // `extent_per_time` carries exactly this product, resolved the way `ModelUnits::collect`
    // resolves the units of each level.
    let target = walker.facts.extent_per_time.clone();
    if let (Some(actual), Some(expected)) = (units.known(), target.known()) {
        if !actual.dimensions_equal(expected) {
            let message =
                "The units of the math formula in a kineticLaw must be equal to the unit of \
                 reaction extent divided by the unit of time, and they are not."
                    .to_string();
            walker
                .issues
                .push(SbmlIssue::new("10541", kinetic_law.xml_element(), message));
        }
    }
}

/// `10503`: the kinetic laws of a Level 3 model share one unit. The first kinetic law whose
/// units are established is the reference; every later one whose units differ from it is
/// reported once (the suite's `10503-fail-02-01`/`-04` pin the counting: three laws, two of
/// them different from the first, two reports).
fn check_10503(kinetic_laws: &[(XmlElement, ResolvedUnit)], walker: &mut Walker<'_>) {
    let Some(reference) = kinetic_laws
        .iter()
        .find_map(|(_, units)| units.known().cloned())
    else {
        return;
    };
    for (element, units) in kinetic_laws.iter().skip(1) {
        if let Some(actual) = units.known() {
            if !actual.dimensions_equal(&reference) {
                let message =
                    "The unit of the math formula in a kineticLaw must be identical to the unit \
                     of the math formulas of the other kineticLaws of the model, and it is not."
                        .to_string();
                walker
                    .issues
                    .push(SbmlIssue::new("10503", element, message));
            }
        }
    }
}

/// `10542`: for every species a reaction consumes or produces, the model's extent times the
/// species' conversion factor against the species' substance. One report per species, however
/// many references name it; the references a modifier names do not produce or consume, and are
/// not read (the text says "produced or consumed", and names the `SpeciesReference` class).
fn check_10542(facts: &ModelUnits, model: &Model, walker: &mut Walker<'_>) {
    let Some(extent) = facts.extent_unit.known() else {
        return;
    };
    let extent = *extent;
    let mut reported: HashSet<String> = HashSet::new();
    let Some(reactions) = model.reactions().get() else {
        return;
    };
    for reaction in reactions.iter() {
        for reference_list in [reaction.reactants().get(), reaction.products().get()]
            .into_iter()
            .flatten()
        {
            for reference in reference_list.iter() {
                let Ok(Some(name)) = XmlProperty::get_checked(&reference.species()) else {
                    continue;
                };
                let name = name.as_str();
                if !reported.insert(name.to_string()) {
                    continue;
                }
                let Some(species) = facts.species.get(name) else {
                    // A dangling species reference is the reference rules' report (brief 3.5).
                    continue;
                };
                let Some(factor) = species.conversion.as_ref().and_then(|unit| unit.known()) else {
                    // No declared factor (the rule does not apply), or a factor whose units are
                    // not established (brief 3.4).
                    continue;
                };
                let Some(product) = extent.multiply(factor) else {
                    continue;
                };
                if let Some(substance) = species.substance.known() {
                    if !product.dimensions_equal(substance) {
                        let message =
                            "The product of the model's extent units and a species' conversion \
                             factor must be consistent with the units of that species' \
                             substance, and it is not."
                                .to_string();
                        walker
                            .issues
                            .push(SbmlIssue::new("10542", &species.element, message));
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::check_formula_units;
    use crate::cancellation::CancellationCheck;
    use crate::xml::OptionalXmlChild;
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

    /// The pieces a kinetic-law document needs: one compartment, one species, and a reaction
    /// whose kinetic law is `math` over the local parameters `locals`.
    fn kinetic_document(attributes: &str, math: &str, locals: &str) -> String {
        l3(
            "2",
            attributes,
            &format!(
                r#"<listOfCompartments><compartment id="c" spatialDimensions="3" units="litre" constant="true" size="1"/></listOfCompartments>
                   <listOfSpecies><species id="s1" compartment="c" substanceUnits="item" boundaryCondition="false" hasOnlySubstanceUnits="true" constant="false" initialAmount="1"/></listOfSpecies>
                   <listOfReactions><reaction id="R" reversible="false">
                     <listOfReactants><speciesReference species="s1" stoichiometry="1" constant="true"/></listOfReactants>
                     <kineticLaw><math xmlns="http://www.w3.org/1998/Math/MathML">{math}</math>
                       <listOfLocalParameters>{locals}</listOfLocalParameters></kineticLaw>
                   </reaction></listOfReactions>"#
            ),
        )
    }

    // ------------------------------------------------------------------
    // 10501: the unit consistency of a formula
    // ------------------------------------------------------------------

    /// The same-units operators: `plus` over a metre and a litre parameter reports and reports
    /// nothing else; the same pair of metres reports nothing.
    #[test]
    fn the_same_unit_operators_report_a_dimensional_mismatch_and_nothing_else() {
        let breaking = l3(
            "2",
            r#"timeUnits="second""#,
            r#"<listOfParameters>
                 <parameter id="p" value="1" units="metre" constant="false"/>
                 <parameter id="q" value="1" units="litre" constant="false"/>
               </listOfParameters>
               <listOfRules>
                 <algebraicRule><math xmlns="http://www.w3.org/1998/Math/MathML">
                   <apply><plus/><ci> p </ci><ci> q </ci></apply>
                 </math></algebraicRule>
               </listOfRules>"#,
        );
        assert_eq!(rule_ids(&breaking), vec!["10501".to_string()]);

        let passing = breaking.replace(r#"units="litre""#, r#"units="metre""#);
        assert!(
            !reports(&passing, "10501"),
            "two metres report nothing: {:?}",
            rule_ids(&passing)
        );
    }

    /// The undeclared-number convention, both halves: `plus` lets a known unit through (the
    /// kinetic law below reports `10541` with the item it carries), and `times` does not (the
    /// product of an item and an undeclared number is undeclared, and nothing reports). The two
    /// documents differ only in the operator.
    #[test]
    fn an_undeclared_number_flows_through_plus_and_swallows_times() {
        let plus = kinetic_document(
            r#"timeUnits="second" extentUnits="item""#,
            r#"<apply><plus/><ci> s1 </ci><cn type="integer"> 5 </cn></apply>"#,
            r#"<localParameter id="unused" value="1" units="item"/>"#,
        );
        assert_eq!(rule_ids(&plus), vec!["10541".to_string()]);

        let times = plus.replace(
            r#"<apply><plus/><ci> s1 </ci><cn type="integer"> 5 </cn></apply>"#,
            r#"<apply><times/><ci> s1 </ci><cn type="integer"> 5 </cn></apply>"#,
        );
        assert!(
            rule_ids(&times).is_empty(),
            "an item times an undeclared number reports nothing: {:?}",
            rule_ids(&times)
        );
    }

    /// A function call instantiates its body with the argument units: a `lambda` of `x + y`
    /// called with a metre and a litre reports, and the consistent call reports nothing.
    #[test]
    fn a_function_call_instantiates_its_body_with_the_argument_units() {
        let document = |args: &str| {
            l3(
                "2",
                r#"timeUnits="second""#,
                &format!(
                    r#"<listOfFunctionDefinitions>
                         <functionDefinition id="f"><math xmlns="http://www.w3.org/1998/Math/MathML">
                           <lambda><bvar><ci> x </ci></bvar><bvar><ci> y </ci></bvar>
                           <apply><plus/><ci> x </ci><ci> y </ci></apply>
                         </lambda></math></functionDefinition>
                       </listOfFunctionDefinitions>
                       <listOfCompartments><compartment id="c" spatialDimensions="3" units="litre" constant="false"/></listOfCompartments>
                       <listOfParameters><parameter id="p1" value="1" units="metre" constant="false"/></listOfParameters>
                       <listOfRules>
                         <algebraicRule><math xmlns="http://www.w3.org/1998/Math/MathML">
                           <apply><ci> f </ci>{args}</apply>
                         </math></algebraicRule>
                       </listOfRules>"#
                ),
            )
        };
        let breaking = document(r#"<ci> p1 </ci><ci> c </ci>"#);
        assert_eq!(rule_ids(&breaking), vec!["10501".to_string()]);

        let passing = document(r#"<ci> p1 </ci><ci> p1 </ci>"#);
        assert!(
            !reports(&passing, "10501"),
            "the consistent call reports nothing: {:?}",
            rule_ids(&passing)
        );
    }

    /// A cycle of function definitions answers Unknown instead of looping: the call chain of the
    /// suite-free recursion is silent, like every other Unknown.
    #[test]
    fn a_cycle_of_function_definitions_stays_silent() {
        let document = l3(
            "2",
            r#"timeUnits="second""#,
            r#"<listOfFunctionDefinitions>
                 <functionDefinition id="f"><math xmlns="http://www.w3.org/1998/Math/MathML">
                   <lambda><bvar><ci> x </ci></bvar>
                   <apply><ci> g </ci><ci> x </ci></apply>
                 </lambda></math></functionDefinition>
                 <functionDefinition id="g"><math xmlns="http://www.w3.org/1998/Math/MathML">
                   <lambda><bvar><ci> x </ci></bvar>
                   <apply><ci> f </ci><ci> x </ci></apply>
                 </lambda></math></functionDefinition>
               </listOfFunctionDefinitions>
               <listOfParameters><parameter id="p" value="1" units="metre" constant="false"/></listOfParameters>
               <listOfRules>
                 <algebraicRule><math xmlns="http://www.w3.org/1998/Math/MathML">
                   <apply><ci> f </ci><ci> p </ci></apply>
                 </math></algebraicRule>
               </listOfRules>"#,
        );
        assert!(
            !reports(&document, "10501"),
            "the recursive call stays silent: {:?}",
            rule_ids(&document)
        );
    }

    /// A mismatch inside the exponent of a `power` or the radicand of a `root` is reported once:
    /// the operator reads the unit the walk already computed instead of walking the argument a
    /// second time.
    #[test]
    fn a_mismatch_inside_a_power_or_root_argument_is_reported_once() {
        let document = |math: &str| {
            l3(
                "2",
                r#"timeUnits="second""#,
                &format!(
                    r#"<listOfParameters>
                         <parameter id="d" value="1" units="dimensionless" constant="false"/>
                         <parameter id="p" value="1" units="metre" constant="false"/>
                         <parameter id="q" value="1" units="litre" constant="false"/>
                       </listOfParameters>
                       <listOfRules>
                         <algebraicRule><math xmlns="http://www.w3.org/1998/Math/MathML">{math}</math></algebraicRule>
                       </listOfRules>"#
                ),
            )
        };
        let mismatch = "<apply><plus/><ci> p </ci><ci> q </ci></apply>";
        let power = document(&format!("<apply><power/><ci> d </ci>{mismatch}</apply>"));
        assert_eq!(rule_ids(&power), vec!["10501".to_string()]);
        let root = document(&format!("<apply><root/>{mismatch}</apply>"));
        assert_eq!(rule_ids(&root), vec!["10501".to_string()]);
    }

    /// The condition of a piece is walked in every version and whatever its type, so a mismatch
    /// nested inside a Boolean condition is reported; only the recommendation on the condition
    /// itself is limited to Level 3 Version 2.
    #[test]
    fn a_mismatch_inside_a_piece_condition_is_reported_in_every_version() {
        for version in ["1", "2"] {
            let document = l3(
                version,
                r#"timeUnits="second""#,
                r#"<listOfParameters>
                     <parameter id="a" value="1" units="metre" constant="false"/>
                     <parameter id="b" value="1" units="litre" constant="false"/>
                     <parameter id="p" value="1" units="metre" constant="false"/>
                   </listOfParameters>
                   <listOfRules>
                     <algebraicRule><math xmlns="http://www.w3.org/1998/Math/MathML">
                       <piecewise>
                         <piece><ci> p </ci><apply><gt/><apply><plus/><ci> a </ci><ci> b </ci></apply><cn sbml:units="metre" xmlns:sbml="http://www.sbml.org/sbml/level3/version1/core"> 0 </cn></apply></piece>
                         <otherwise><ci> p </ci></otherwise>
                       </piecewise>
                     </math></algebraicRule>
                   </listOfRules>"#,
            );
            assert_eq!(
                rule_ids(&document),
                vec!["10501".to_string()],
                "Level 3 Version {version}"
            );
        }
    }

    /// Arithmetic nesting inside an exponent does not consume the assignment-chain budget: an
    /// integer exponent nested twenty levels deep is still the integer, which allows any base.
    #[test]
    fn a_deeply_nested_exponent_is_still_a_constant() {
        let mut exponent = r#"<cn type="integer"> 2 </cn>"#.to_string();
        for _ in 0..20 {
            exponent = format!(r#"<apply><plus/>{exponent}<cn type="integer"> 0 </cn></apply>"#);
        }
        let document = l3(
            "2",
            r#"timeUnits="second""#,
            &format!(
                r#"<listOfParameters><parameter id="p" value="1" units="metre" constant="false"/></listOfParameters>
                   <listOfRules>
                     <algebraicRule><math xmlns="http://www.w3.org/1998/Math/MathML">
                       <apply><power/><ci> p </ci>{exponent}</apply>
                     </math></algebraicRule>
                   </listOfRules>"#
            ),
        );
        assert!(!reports(&document, "10501"), "{:?}", rule_ids(&document));
    }

    /// A Level 2 parameter that does not write `constant` is constant by the schema default, so
    /// its value is a constant exponent: `power(metre, n)` with `n` written `value="2"` is the
    /// integer case, not the non-constant one.
    #[test]
    fn a_level_2_parameter_is_constant_by_default() {
        let document = l2(
            "4",
            r#"<listOfParameters>
                 <parameter id="p" value="1" units="metre" constant="false"/>
                 <parameter id="n" value="2"/>
               </listOfParameters>
               <listOfRules>
                 <algebraicRule><math xmlns="http://www.w3.org/1998/Math/MathML">
                   <apply><power/><ci> p </ci><ci> n </ci></apply>
                 </math></algebraicRule>
               </listOfRules>"#,
        );
        assert!(!reports(&document, "10501"), "{:?}", rule_ids(&document));
        // The same parameter written non-constant is the non-constant case, which a metre base
        // breaks.
        let variable = document.replace(
            r#"<parameter id="n" value="2"/>"#,
            r#"<parameter id="n" value="2" constant="false"/>"#,
        );
        assert!(reports(&variable, "10501"), "{:?}", rule_ids(&variable));
    }

    /// An exponent whose exact value overflows the rationals the walk folds - a rational `cn`
    /// whose terms multiply past `i128` (a huge numerator over a denominator with 38 decimal
    /// places), or a sum of huge integers - is not a number the walk can establish:
    /// it is read as a non-constant exponent instead of panicking or wrapping.
    #[test]
    fn an_overflowing_exponent_is_not_a_constant() {
        let huge = "170141183460469231731687303715884105000";
        let document = |exponent: &str| {
            l3(
                "2",
                r#"timeUnits="second""#,
                &format!(
                    r#"<listOfParameters><parameter id="d" value="1" units="dimensionless" constant="false"/></listOfParameters>
                       <listOfRules>
                         <algebraicRule><math xmlns="http://www.w3.org/1998/Math/MathML">
                           <apply><power/><ci> d </ci>{exponent}</apply>
                         </math></algebraicRule>
                       </listOfRules>"#
                ),
            )
        };
        let rational = document(&format!(
            r#"<cn type="rational"> {huge} <sep/> 0.{tiny}1 </cn>"#,
            tiny = "0".repeat(37)
        ));
        let sum = document(&format!(
            r#"<apply><plus/><cn type="integer"> {huge} </cn><cn type="integer"> {huge} </cn></apply>"#
        ));
        for document in [rational, sum] {
            // A dimensionless base allows any exponent, so nothing is reported either way; the
            // point is that the fold does not overflow.
            assert!(!reports(&document, "10501"), "{:?}", rule_ids(&document));
        }
    }

    /// A chain of function definitions whose bodies each call the next one twice would walk an
    /// exponential number of bodies; the walk budget bounds it, and past the budget the calls
    /// are silent.
    #[test]
    fn an_exponential_chain_of_calls_is_bounded() {
        let depth = 40;
        let mut functions = String::new();
        for index in 0..depth {
            functions += &format!(
                r#"<functionDefinition id="f{index}"><math xmlns="http://www.w3.org/1998/Math/MathML">
                     <lambda><bvar><ci> x </ci></bvar>
                     <apply><plus/><apply><ci> f{next} </ci><ci> x </ci></apply><apply><ci> f{next} </ci><ci> x </ci></apply></apply>
                   </lambda></math></functionDefinition>"#,
                next = index + 1
            );
        }
        functions += &format!(
            r#"<functionDefinition id="f{depth}"><math xmlns="http://www.w3.org/1998/Math/MathML">
                 <lambda><bvar><ci> x </ci></bvar><ci> x </ci></lambda></math></functionDefinition>"#
        );
        let document = l3(
            "2",
            r#"timeUnits="second""#,
            &format!(
                r#"<listOfFunctionDefinitions>{functions}</listOfFunctionDefinitions>
                   <listOfParameters><parameter id="p" value="1" units="metre" constant="false"/></listOfParameters>
                   <listOfRules>
                     <algebraicRule><math xmlns="http://www.w3.org/1998/Math/MathML">
                       <apply><ci> f0 </ci><ci> p </ci></apply>
                     </math></algebraicRule>
                   </listOfRules>"#
            ),
        );
        assert!(
            !reports(&document, "10501"),
            "the bounded walk is silent: {:?}",
            rule_ids(&document)
        );
    }

    /// The function-body walk ticks the cancellation check: a trigger that fires after the
    /// phase's first consultation is seen inside the one formula whose calls drive the body-walk
    /// budget, not only once the whole phase is done.
    #[test]
    fn a_cancellation_is_seen_inside_a_chain_of_calls() {
        let depth = 20;
        let mut functions = String::new();
        for index in 0..depth {
            functions += &format!(
                r#"<functionDefinition id="f{index}"><math xmlns="http://www.w3.org/1998/Math/MathML">
                     <lambda><bvar><ci> x </ci></bvar>
                     <apply><plus/><apply><ci> f{next} </ci><ci> x </ci></apply><apply><ci> f{next} </ci><ci> x </ci></apply></apply>
                   </lambda></math></functionDefinition>"#,
                next = index + 1
            );
        }
        functions += &format!(
            r#"<functionDefinition id="f{depth}"><math xmlns="http://www.w3.org/1998/Math/MathML">
                 <lambda><bvar><ci> x </ci></bvar><ci> x </ci></lambda></math></functionDefinition>"#
        );
        let document = l3(
            "2",
            r#"timeUnits="second""#,
            &format!(
                r#"<listOfFunctionDefinitions>{functions}</listOfFunctionDefinitions>
                   <listOfParameters><parameter id="p" value="1" units="metre" constant="false"/></listOfParameters>
                   <listOfRules>
                     <algebraicRule><math xmlns="http://www.w3.org/1998/Math/MathML">
                       <apply><ci> f0 </ci><ci> p </ci></apply>
                     </math></algebraicRule>
                   </listOfRules>"#
            ),
        );
        let sbml = Sbml::read_str(&document).expect("the test document is well-formed XML");
        let model = sbml.model().get().expect("the document has a model");
        let trigger = cancel_this::CancelAtomic::new();
        let fire = trigger.clone();
        let result = cancel_this::on_atomic(trigger, || {
            let mut check = CancellationCheck::new();
            // The first step consults the (unfired) trigger; the next consultation is a full
            // interval later, well inside the million body walks the chain asks for.
            check.tick().expect("the trigger has not fired yet");
            fire.cancel();
            check_formula_units(&model, &mut Vec::new(), &mut check)
        });
        assert!(
            matches!(result, Err(crate::SbmlError::Cancelled(_))),
            "the chain of calls must see the cancellation: {result:?}"
        );
    }

    /// `power`: an integer exponent allows any base, a decimal exponent stays silent, and a
    /// rational whose root is not derivable reports - the three cases the module documentation
    /// names, pinned by the oracle experiments `q13`, `q14c` and `q14b`.
    #[test]
    fn the_power_exponent_cases_follow_their_texts() {
        let document = |exponent: &str| {
            l3(
                "2",
                r#"timeUnits="second""#,
                &format!(
                    r#"<listOfParameters><parameter id="p" value="1" units="metre" constant="false"/></listOfParameters>
                       <listOfRules>
                         <algebraicRule><math xmlns="http://www.w3.org/1998/Math/MathML">
                           <apply><power/><ci> p </ci>{exponent}</apply>
                         </math></algebraicRule>
                       </listOfRules>"#
                ),
            )
        };
        let integer = document(r#"<cn type="integer"> 2 </cn>"#);
        assert!(
            !reports(&integer, "10501"),
            "an integer exponent allows any base: {:?}",
            rule_ids(&integer)
        );
        let decimal = document(r#"<cn type="real"> 2.3 </cn>"#);
        assert!(
            !reports(&decimal, "10501"),
            "a decimal exponent stays silent: {:?}",
            rule_ids(&decimal)
        );
        let rational = document(r#"<cn type="rational"> 1 <sep/> 2 </cn>"#);
        assert_eq!(rule_ids(&rational), vec!["10501".to_string()]);
    }

    /// The base of a `log` is one of its arguments, so a dimensional base reports, and a
    /// mismatch nested inside a `logbase` or a `degree` is reported like one anywhere else.
    #[test]
    fn the_log_base_and_root_degree_are_walked() {
        let document = |math: &str| {
            l3(
                "2",
                "",
                &format!(
                    r#"<listOfParameters>
                         <parameter id="d" value="1" units="dimensionless" constant="true"/>
                         <parameter id="m" value="1" units="metre" constant="true"/>
                         <parameter id="l" value="1" units="litre" constant="true"/>
                         <parameter id="x" value="1" constant="false"/>
                       </listOfParameters>
                       <listOfRules><assignmentRule variable="x"><math xmlns="http://www.w3.org/1998/Math/MathML">{math}</math></assignmentRule></listOfRules>"#
                ),
            )
        };
        let dimensional_base =
            document("<apply><log/><logbase><ci> m </ci></logbase><ci> d </ci></apply>");
        assert_eq!(rule_ids(&dimensional_base), vec!["10501".to_string()]);
        let mismatch_in_base = document(
            "<apply><log/><logbase><apply><plus/><ci> m </ci><ci> l </ci></apply></logbase><ci> d </ci></apply>",
        );
        assert_eq!(rule_ids(&mismatch_in_base), vec!["10501".to_string()]);
        let mismatch_in_degree = document(
            "<apply><root/><degree><apply><plus/><ci> m </ci><ci> l </ci></apply></degree><ci> d </ci></apply>",
        );
        assert_eq!(rule_ids(&mismatch_in_degree), vec!["10501".to_string()]);
        let dimensionless_base =
            document("<apply><log/><logbase><ci> d </ci></logbase><ci> d </ci></apply>");
        assert!(
            rule_ids(&dimensionless_base).is_empty(),
            "{:?}",
            rule_ids(&dimensionless_base)
        );
    }

    /// `root`: a degree that is not a number falls to case (3) - a dimensional radicand reports,
    /// and an undeclared radicand stays silent (the `10501-fail-01-43` family is a known
    /// difference; the text gives the silent half).
    #[test]
    fn the_root_degree_cases_follow_their_texts() {
        let document = |degree: &str, radicand: &str| {
            l3(
                "2",
                r#"timeUnits="second""#,
                &format!(
                    r#"<listOfParameters><parameter id="p" value="1" units="metre" constant="false"/></listOfParameters>
                       <listOfRules>
                         <algebraicRule><math xmlns="http://www.w3.org/1998/Math/MathML">
                           <apply><root/><degree>{degree}</degree>{radicand}</apply>
                         </math></algebraicRule>
                       </listOfRules>"#
                ),
            )
        };
        let dimensional = document("<ci> p </ci>", "<ci> p </ci>");
        assert_eq!(rule_ids(&dimensional), vec!["10501".to_string()]);

        let undeclared = document("<ci> p </ci>", "<cn> 3 </cn>");
        // The radicand carries no `sbml:units`: undeclared, case (3) cannot be checked - the
        // shape of the suite's `10501-fail-01-43` family, a known difference.
        assert!(
            !reports(&undeclared, "10501"),
            "an undeclared radicand under a non-numeric degree stays silent: {:?}",
            rule_ids(&undeclared)
        );
    }

    /// The piecewise: branches of different dimensions report; a Boolean branch takes no part
    /// (the `21202-pass-00-21` shape); a bare-number condition reports at Version 2 and stays
    /// silent at Version 1 (the `10213-pass-00-14` shape and the Version 1 text).
    #[test]
    fn the_piecewise_branches_and_condition_follow_their_texts() {
        let document = |version: &str, value: &str, condition: &str, otherwise: &str| {
            let namespace = if version == "1" {
                "http://www.sbml.org/sbml/level3/version1/core"
            } else {
                "http://www.sbml.org/sbml/level3/version2/core"
            };
            format!(
                r#"<sbml xmlns="{namespace}" level="3" version="{version}">
                     <model timeUnits="second">
                       <listOfParameters>
                         <parameter id="p" value="1" units="metre" constant="false"/>
                         <parameter id="q" value="1" units="litre" constant="false"/>
                       </listOfParameters>
                       <listOfRules>
                         <algebraicRule><math xmlns="http://www.w3.org/1998/Math/MathML">
                           <piecewise>
                             <piece>{value}{condition}</piece>
                             <otherwise>{otherwise}</otherwise>
                           </piecewise>
                         </math></algebraicRule>
                       </listOfRules>
                     </model>
                   </sbml>"#
            )
        };
        // Branches of different dimensions report.
        let mismatch = document(
            "2",
            "<ci> p </ci>",
            "<apply><gt/><ci> p </ci><cn type=\"integer\"> 0 </cn></apply>",
            "<ci> q </ci>",
        );
        assert_eq!(rule_ids(&mismatch), vec!["10501".to_string()]);

        // A Boolean `otherwise` branch takes no part in the comparison.
        let boolean_branch = document(
            "2",
            "<ci> p </ci>",
            "<apply><gt/><ci> p </ci><cn type=\"integer\"> 0 </cn></apply>",
            "<false/>",
        );
        assert!(
            !reports(&boolean_branch, "10501"),
            "a Boolean branch is not a quantity: {:?}",
            rule_ids(&boolean_branch)
        );

        // A bare-number condition reports at Version 2 and stays silent at Version 1.
        let bare_condition_v2 = document(
            "2",
            "<ci> p </ci>",
            "<apply><plus/><cn type=\"integer\"> 5 </cn><cn type=\"integer\"> 4 </cn></apply>",
            "<ci> p </ci>",
        );
        assert_eq!(rule_ids(&bare_condition_v2), vec!["10501".to_string()]);
        let bare_condition_v1 = document(
            "1",
            "<ci> p </ci>",
            "<apply><plus/><cn type=\"integer\"> 5 </cn><cn type=\"integer\"> 4 </cn></apply>",
            "<ci> p </ci>",
        );
        assert!(
            !reports(&bare_condition_v1, "10501"),
            "the condition recommendation is Version 2 only: {:?}",
            rule_ids(&bare_condition_v1)
        );
    }

    // ------------------------------------------------------------------
    // 10503: the kinetic laws of a model share one unit
    // ------------------------------------------------------------------

    /// Two kinetic laws of different dimensions report once; the same pair in one unit reports
    /// nothing. The model declares no `extentUnits`, so `10541` stays silent and the report is
    /// `10503` alone - the suite's `10503-fail-02-01` shape.
    #[test]
    fn the_kinetic_laws_of_a_model_share_one_unit() {
        let document = |second: &str| {
            l3(
                "2",
                r#"timeUnits="second""#,
                &format!(
                    r#"<listOfCompartments><compartment id="c" spatialDimensions="3" units="litre" constant="true" size="1"/></listOfCompartments>
                       <listOfSpecies><species id="s1" compartment="c" substanceUnits="item" boundaryCondition="false" hasOnlySubstanceUnits="true" constant="false" initialAmount="1"/></listOfSpecies>
                       <listOfReactions>
                         <reaction id="R" reversible="false">
                           <listOfReactants><speciesReference species="s1" stoichiometry="1" constant="true"/></listOfReactants>
                           <kineticLaw><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> a </ci></math>
                             <listOfLocalParameters><localParameter id="a" value="1" units="item"/></listOfLocalParameters></kineticLaw>
                         </reaction>
                         <reaction id="R1" reversible="false">
                           <listOfReactants><speciesReference species="s1" stoichiometry="1" constant="true"/></listOfReactants>
                           <kineticLaw><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> b </ci></math>
                             <listOfLocalParameters>{second}</listOfLocalParameters></kineticLaw>
                         </reaction>
                       </listOfReactions>"#
                ),
            )
        };
        let breaking = document(r#"<localParameter id="b" value="1" units="metre"/>"#);
        assert_eq!(rule_ids(&breaking), vec!["10503".to_string()]);

        let passing = document(r#"<localParameter id="b" value="1" units="item"/>"#);
        assert!(
            !reports(&passing, "10503"),
            "one unit across the model reports nothing: {:?}",
            rule_ids(&passing)
        );
    }

    // ------------------------------------------------------------------
    // 10511 to 10514: the assignment rules
    // ------------------------------------------------------------------

    /// `10511`: an assignment rule over a compartment reports when its right-hand side is not
    /// the compartment's size unit, and nothing else.
    #[test]
    fn the_assignment_rule_over_a_compartment_reports_its_size_mismatch() {
        let document = |rhs: &str| {
            l3(
                "2",
                r#"timeUnits="second""#,
                &format!(
                    r#"<listOfCompartments><compartment id="c" spatialDimensions="3" units="litre" constant="false"/></listOfCompartments>
                       <listOfParameters>{rhs}</listOfParameters>
                       <listOfRules><assignmentRule variable="c"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> p </ci></math></assignmentRule></listOfRules>"#
                ),
            )
        };
        let breaking = document(r#"<parameter id="p" value="1" units="ampere" constant="false"/>"#);
        assert_eq!(rule_ids(&breaking), vec!["10511".to_string()]);

        let passing = document(r#"<parameter id="p" value="1" units="litre" constant="false"/>"#);
        assert!(
            !reports(&passing, "10511"),
            "the size unit itself reports nothing: {:?}",
            rule_ids(&passing)
        );
    }

    /// `10512`: an assignment rule over a species reports when its right-hand side is not the
    /// species' quantity.
    #[test]
    fn the_assignment_rule_over_a_species_reports_its_quantity_mismatch() {
        let document = |rhs: &str| {
            l3(
                "2",
                r#"timeUnits="second""#,
                &format!(
                    r#"<listOfCompartments><compartment id="c" spatialDimensions="3" units="litre" constant="true" size="1"/></listOfCompartments>
                       <listOfSpecies><species id="s1" compartment="c" substanceUnits="item" boundaryCondition="false" hasOnlySubstanceUnits="true" constant="false" initialAmount="1"/></listOfSpecies>
                       <listOfParameters>{rhs}</listOfParameters>
                       <listOfRules><assignmentRule variable="s1"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> p </ci></math></assignmentRule></listOfRules>"#
                ),
            )
        };
        let breaking = document(r#"<parameter id="p" value="1" units="ampere" constant="false"/>"#);
        assert_eq!(rule_ids(&breaking), vec!["10512".to_string()]);

        let passing = document(r#"<parameter id="p" value="1" units="item" constant="false"/>"#);
        assert!(
            !reports(&passing, "10512"),
            "the quantity itself reports nothing: {:?}",
            rule_ids(&passing)
        );
    }

    /// `10513`: an assignment rule over a parameter reports when its right-hand side is not the
    /// units declared for the parameter.
    #[test]
    fn the_assignment_rule_over_a_parameter_reports_its_declared_mismatch() {
        let document = l3(
            "2",
            r#"timeUnits="second""#,
            r#"<listOfParameters>
                 <parameter id="p" value="1" units="ampere" constant="false"/>
                 <parameter id="q" value="1" units="litre" constant="false"/>
               </listOfParameters>
               <listOfRules><assignmentRule variable="p"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> q </ci></math></assignmentRule></listOfRules>"#,
        );
        assert_eq!(rule_ids(&document), vec!["10513".to_string()]);

        let passing = l3(
            "2",
            r#"timeUnits="second""#,
            r#"<listOfParameters>
                 <parameter id="p" value="1" units="ampere" constant="false"/>
                 <parameter id="q" value="1" units="ampere" constant="false"/>
               </listOfParameters>
               <listOfRules><assignmentRule variable="p"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> q </ci></math></assignmentRule></listOfRules>"#,
        );
        assert!(
            !reports(&passing, "10513"),
            "the declared units themselves report nothing: {:?}",
            rule_ids(&passing)
        );
    }

    /// A Boolean operand of a same-units operator carries no unit to compare: `neq(gt(3, 6), c)`
    /// mixes a Boolean with a compartment, which is the type rules' report (`10211`), not a
    /// unit mismatch.
    #[test]
    fn a_boolean_operand_is_not_compared_by_units() {
        let document = l3(
            "2",
            r#"timeUnits="second""#,
            r#"<listOfCompartments><compartment id="c" spatialDimensions="3" units="litre" constant="false" size="1"/></listOfCompartments>
               <listOfConstraints><constraint><math xmlns="http://www.w3.org/1998/Math/MathML">
                 <apply><neq/><apply><gt/><cn> 3 </cn><cn> 6 </cn></apply><ci> c </ci></apply>
               </math></constraint></listOfConstraints>"#,
        );
        assert!(
            !reports(&document, "10501"),
            "a Boolean against a number is a type report: {:?}",
            rule_ids(&document)
        );
    }

    /// A relational compares the units of its arguments, but its own result is a Boolean: a
    /// `gt` over two litres multiplied by an ampere gives an ampere, not a litre times an ampere.
    #[test]
    fn a_relational_result_is_dimensionless() {
        let document = l3(
            "2",
            r#"timeUnits="second""#,
            r#"<listOfParameters>
                 <parameter id="x" value="1" units="ampere" constant="false"/>
                 <parameter id="y" value="1" units="ampere" constant="false"/>
                 <parameter id="q" value="1" units="litre" constant="false"/>
               </listOfParameters>
               <listOfRules><assignmentRule variable="x"><math xmlns="http://www.w3.org/1998/Math/MathML">
                 <apply><times/><apply><gt/><ci> q </ci><ci> q </ci></apply><ci> y </ci></apply>
               </math></assignmentRule></listOfRules>"#,
        );
        assert!(rule_ids(&document).is_empty(), "{:?}", rule_ids(&document));
    }

    /// `10514`: an assignment rule over a species reference must be dimensionless - the
    /// stoichiometry's unit.
    #[test]
    fn the_assignment_rule_over_a_species_reference_must_be_dimensionless() {
        let document = l3(
            "2",
            r#"timeUnits="second""#,
            r#"<listOfCompartments><compartment id="c" spatialDimensions="3" units="litre" constant="true" size="1"/></listOfCompartments>
               <listOfSpecies><species id="s" compartment="c" substanceUnits="item" boundaryCondition="false" hasOnlySubstanceUnits="true" constant="false" initialAmount="1"/></listOfSpecies>
               <listOfParameters><parameter id="p3" value="1" units="mole" constant="false"/></listOfParameters>
               <listOfReactions><reaction id="R" reversible="false">
                 <listOfReactants><speciesReference species="s" stoichiometry="1" constant="false" id="sr"/></listOfReactants>
               </reaction></listOfReactions>
               <listOfRules><assignmentRule variable="sr"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> p3 </ci></math></assignmentRule></listOfRules>"#,
        );
        assert_eq!(rule_ids(&document), vec!["10514".to_string()]);

        let passing = l3(
            "2",
            r#"timeUnits="second""#,
            r#"<listOfCompartments><compartment id="c" spatialDimensions="3" units="litre" constant="true" size="1"/></listOfCompartments>
               <listOfSpecies><species id="s" compartment="c" substanceUnits="item" boundaryCondition="false" hasOnlySubstanceUnits="true" constant="false" initialAmount="1"/></listOfSpecies>
               <listOfParameters><parameter id="p3" value="1" units="dimensionless" constant="false"/></listOfParameters>
               <listOfReactions><reaction id="R" reversible="false">
                 <listOfReactants><speciesReference species="s" stoichiometry="1" constant="false" id="sr"/></listOfReactants>
               </reaction></listOfReactions>
               <listOfRules><assignmentRule variable="sr"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> p3 </ci></math></assignmentRule></listOfRules>"#,
        );
        assert!(
            !reports(&passing, "10514"),
            "the dimensionless stoichiometry reports nothing: {:?}",
            rule_ids(&passing)
        );
    }

    // ------------------------------------------------------------------
    // 10521 to 10524: the initial assignments
    // ------------------------------------------------------------------

    /// `10521` to `10524`: the initial assignments carry the same four target comparisons as
    /// the assignment rules, one rule each and nothing else.
    #[test]
    fn the_initial_assignments_carry_the_same_four_comparisons() {
        let compartment_break = l3(
            "2",
            r#"timeUnits="second""#,
            r#"<listOfCompartments><compartment id="c" spatialDimensions="3" units="litre" constant="false"/></listOfCompartments>
               <listOfParameters><parameter id="p" value="1" units="ampere" constant="false"/></listOfParameters>
               <listOfInitialAssignments><initialAssignment symbol="c"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> p </ci></math></initialAssignment></listOfInitialAssignments>"#,
        );
        assert_eq!(rule_ids(&compartment_break), vec!["10521".to_string()]);

        let species_break = l3(
            "2",
            r#"timeUnits="second""#,
            r#"<listOfCompartments><compartment id="c" spatialDimensions="3" units="litre" constant="true" size="1"/></listOfCompartments>
               <listOfSpecies><species id="s1" compartment="c" substanceUnits="item" boundaryCondition="false" hasOnlySubstanceUnits="true" constant="false" initialAmount="1"/></listOfSpecies>
               <listOfParameters><parameter id="p" value="1" units="ampere" constant="false"/></listOfParameters>
               <listOfInitialAssignments><initialAssignment symbol="s1"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> p </ci></math></initialAssignment></listOfInitialAssignments>"#,
        );
        assert_eq!(rule_ids(&species_break), vec!["10522".to_string()]);

        let parameter_break = l3(
            "2",
            r#"timeUnits="second""#,
            r#"<listOfParameters>
                 <parameter id="p" value="1" units="ampere" constant="false"/>
                 <parameter id="q" value="1" units="litre" constant="false"/>
               </listOfParameters>
               <listOfInitialAssignments><initialAssignment symbol="p"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> q </ci></math></initialAssignment></listOfInitialAssignments>"#,
        );
        assert_eq!(rule_ids(&parameter_break), vec!["10523".to_string()]);

        let reference_break = l3(
            "2",
            r#"timeUnits="second""#,
            r#"<listOfCompartments><compartment id="c" spatialDimensions="3" units="litre" constant="true" size="1"/></listOfCompartments>
               <listOfSpecies><species id="s" compartment="c" substanceUnits="item" boundaryCondition="false" hasOnlySubstanceUnits="true" constant="false" initialAmount="1"/></listOfSpecies>
               <listOfParameters><parameter id="p3" value="1" units="mole" constant="false"/></listOfParameters>
               <listOfReactions><reaction id="R" reversible="false">
                 <listOfReactants><speciesReference species="s" stoichiometry="1" constant="false" id="sr"/></listOfReactants>
               </reaction></listOfReactions>
               <listOfInitialAssignments><initialAssignment symbol="sr"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> p3 </ci></math></initialAssignment></listOfInitialAssignments>"#,
        );
        assert_eq!(rule_ids(&reference_break), vec!["10524".to_string()]);

        // The passing sides: each target with its own unit reports nothing.
        let passing = [
            (
                compartment_break.replace(r#"units="ampere""#, r#"units="litre""#),
                "10521",
            ),
            (
                species_break.replace(r#"units="ampere""#, r#"units="item""#),
                "10522",
            ),
            (
                parameter_break.replace(r#"<ci> q </ci>"#, r#"<ci> ampere_param </ci>"#).replace(
                    r#"<parameter id="q" value="1" units="litre" constant="false"/>"#,
                    r#"<parameter id="ampere_param" value="1" units="ampere" constant="false"/>"#,
                ),
                "10523",
            ),
            (
                reference_break.replace(r#"units="mole""#, r#"units="dimensionless""#),
                "10524",
            ),
        ];
        for (document, id) in passing {
            assert!(
                !reports(&document, id),
                "the {id} target with its own unit reports nothing: {:?}",
                rule_ids(&document)
            );
        }
    }

    // ------------------------------------------------------------------
    // 10541 and 10542: the kinetic law and the extent
    // ------------------------------------------------------------------

    /// `10541`: a kinetic law whose unit is not extent per time reports; the exact shape reports
    /// nothing.
    #[test]
    fn the_kinetic_law_unit_is_extent_per_time() {
        let breaking = kinetic_document(
            r#"timeUnits="second" extentUnits="item""#,
            r#"<apply><divide/><ci> s1 </ci><ci> t </ci></apply>"#,
            r#"<localParameter id="t" value="1" units="metre"/>"#,
        );
        assert_eq!(rule_ids(&breaking), vec!["10541".to_string()]);

        let passing = kinetic_document(
            r#"timeUnits="second" extentUnits="item""#,
            r#"<apply><divide/><ci> s1 </ci><ci> t </ci></apply>"#,
            r#"<localParameter id="t" value="1" units="second"/>"#,
        );
        assert!(
            !reports(&passing, "10541"),
            "extent per time reports nothing: {:?}",
            rule_ids(&passing)
        );
    }

    /// `10542`: the species a reaction consumes or produces must carry a declared conversion
    /// factor consistent with the extent - and a species with no declared factor is not checked
    /// at all (the suite's `10541-fail-01-07` documents and the oracle `h1`/`h5`/`h8` pin both
    /// halves).
    #[test]
    fn the_conversion_factor_check_reads_only_declared_factors() {
        let document = |species: &str| {
            l3(
                "2",
                r#"timeUnits="second" extentUnits="item""#,
                &format!(
                    r#"<listOfCompartments><compartment id="c" spatialDimensions="3" units="litre" constant="true" size="1"/></listOfCompartments>
                       <listOfSpecies>{species}</listOfSpecies>
                       <listOfParameters><parameter id="cf" value="1" units="metre" constant="true"/></listOfParameters>
                       <listOfReactions><reaction id="R" reversible="false">
                         <listOfReactants><speciesReference species="s1" stoichiometry="1" constant="true"/></listOfReactants>
                       </reaction></listOfReactions>"#
                ),
            )
        };
        let breaking = document(
            r#"<species id="s1" compartment="c" substanceUnits="item" boundaryCondition="false" hasOnlySubstanceUnits="true" constant="false" initialAmount="1" conversionFactor="cf"/>"#,
        );
        assert_eq!(rule_ids(&breaking), vec!["10542".to_string()]);

        // No conversion factor on the species and none on the model: not checked, whatever the
        // extent and the substance are.
        let undeclared = document(
            r#"<species id="s1" compartment="c" substanceUnits="gram" boundaryCondition="false" hasOnlySubstanceUnits="true" constant="false" initialAmount="1"/>"#,
        );
        assert!(
            !reports(&undeclared, "10542"),
            "a species with no declared factor is not checked: {:?}",
            rule_ids(&undeclared)
        );
    }

    // ------------------------------------------------------------------
    // 10531 to 10534: the rate-rule targets (quantity per time)
    // ------------------------------------------------------------------

    /// `10531`: a rate rule over a compartment reports when its right-hand side is not the
    /// compartment's size per the unit of time; the size per time reports nothing.
    #[test]
    fn the_rate_rule_over_a_compartment_reports_size_per_time() {
        let document = |rhs: &str| {
            l3(
                "2",
                r#"timeUnits="second""#,
                &format!(
                    r#"<listOfCompartments><compartment id="c" spatialDimensions="3" units="litre" constant="false"/></listOfCompartments>
                       <listOfParameters>
                         <parameter id="p" value="1" units="{rhs}" constant="false"/>
                         <parameter id="t" value="1" units="second" constant="false"/>
                       </listOfParameters>
                       <listOfRules><rateRule variable="c"><math xmlns="http://www.w3.org/1998/Math/MathML"><apply><divide/><ci> p </ci><ci> t </ci></apply></math></rateRule></listOfRules>"#
                ),
            )
        };
        let breaking = document("ampere");
        assert_eq!(rule_ids(&breaking), vec!["10531".to_string()]);

        let passing = document("litre");
        assert!(
            !reports(&passing, "10531"),
            "litre per second is the size per time: {:?}",
            rule_ids(&passing)
        );
    }

    /// `10532`: a rate rule over a species reports when its right-hand side is not the species'
    /// quantity per the unit of time.
    #[test]
    fn the_rate_rule_over_a_species_reports_quantity_per_time() {
        let document = |rhs: &str| {
            l3(
                "2",
                r#"timeUnits="second""#,
                &format!(
                    r#"<listOfCompartments><compartment id="c" spatialDimensions="3" units="litre" constant="false"/></listOfCompartments>
                       <listOfSpecies><species id="s1" compartment="c" substanceUnits="mole" boundaryCondition="false" hasOnlySubstanceUnits="true" constant="false" initialAmount="1"/></listOfSpecies>
                       <listOfParameters>
                         <parameter id="p" value="1" units="{rhs}" constant="false"/>
                         <parameter id="t" value="1" units="second" constant="false"/>
                       </listOfParameters>
                       <listOfRules><rateRule variable="s1"><math xmlns="http://www.w3.org/1998/Math/MathML"><apply><divide/><ci> p </ci><ci> t </ci></apply></math></rateRule></listOfRules>"#
                ),
            )
        };
        let breaking = document("ampere");
        assert_eq!(rule_ids(&breaking), vec!["10532".to_string()]);

        let passing = document("mole");
        assert!(
            !reports(&passing, "10532"),
            "mole per second is the quantity per time: {:?}",
            rule_ids(&passing)
        );
    }

    /// `10533`: a rate rule over a parameter reports when its right-hand side is not the
    /// parameter's declared units per the unit of time.
    #[test]
    fn the_rate_rule_over_a_parameter_reports_declared_units_per_time() {
        let document = |rhs: &str| {
            l3(
                "2",
                r#"timeUnits="second""#,
                &format!(
                    r#"<listOfParameters>
                         <parameter id="p" value="1" units="ampere" constant="false"/>
                         <parameter id="q" value="1" units="{rhs}" constant="false"/>
                         <parameter id="t" value="1" units="second" constant="false"/>
                       </listOfParameters>
                       <listOfRules><rateRule variable="p"><math xmlns="http://www.w3.org/1998/Math/MathML"><apply><divide/><ci> q </ci><ci> t </ci></apply></math></rateRule></listOfRules>"#
                ),
            )
        };
        let breaking = document("litre");
        assert_eq!(rule_ids(&breaking), vec!["10533".to_string()]);

        let passing = document("ampere");
        assert!(
            !reports(&passing, "10533"),
            "ampere per second is the declared units per time: {:?}",
            rule_ids(&passing)
        );
    }

    /// `10534`: a rate rule over a species reference reports when its right-hand side is not the
    /// dimensionless stoichiometry per the unit of time.
    #[test]
    fn the_rate_rule_over_a_species_reference_reports_per_time() {
        let document = |rhs: &str| {
            l3(
                "2",
                r#"timeUnits="second""#,
                &format!(
                    r#"<listOfCompartments><compartment id="c" spatialDimensions="3" units="litre" constant="false"/></listOfCompartments>
                       <listOfSpecies><species id="s1" compartment="c" substanceUnits="mole" boundaryCondition="false" hasOnlySubstanceUnits="true" constant="false" initialAmount="1"/></listOfSpecies>
                       <listOfParameters>
                         <parameter id="p" value="1" units="{rhs}" constant="false"/>
                         <parameter id="t" value="1" units="second" constant="false"/>
                       </listOfParameters>
                       <listOfReactions><reaction id="R" reversible="false">
                         <listOfReactants><speciesReference species="s1" stoichiometry="1" constant="false" id="sr"/></listOfReactants>
                       </reaction></listOfReactions>
                       <listOfRules><rateRule variable="sr"><math xmlns="http://www.w3.org/1998/Math/MathML"><apply><divide/><ci> p </ci><ci> t </ci></apply></math></rateRule></listOfRules>"#
                ),
            )
        };
        let breaking = document("mole");
        assert_eq!(rule_ids(&breaking), vec!["10534".to_string()]);

        let passing = document("dimensionless");
        assert!(
            !reports(&passing, "10534"),
            "dimensionless per second is the stoichiometry per time: {:?}",
            rule_ids(&passing)
        );
    }

    // ------------------------------------------------------------------
    // 10551 and 10561 to 10565: the event targets
    // ------------------------------------------------------------------

    /// An event with a trigger over two dimensionless constants, so only the formula under test
    /// reports. `parts` are the delay, priority and event-assignment pieces.
    fn event_document(version: &str, attributes: &str, pieces: &str) -> String {
        l3(
            version,
            attributes,
            &format!(
                r#"<listOfCompartments><compartment id="c" spatialDimensions="3" units="litre" constant="false"/></listOfCompartments>
                   <listOfParameters>
                     <parameter id="dummy_p_1" value="1" units="dimensionless" constant="true"/>
                     <parameter id="dummy_p_2" value="1" units="dimensionless" constant="true"/>
                     {pieces}
                   </listOfParameters>
                   <listOfEvents><event useValuesFromTriggerTime="true">
                     <trigger initialValue="true" persistent="true">
                       <math xmlns="http://www.w3.org/1998/Math/MathML"><apply><gt/><ci> dummy_p_1 </ci><ci> dummy_p_2 </ci></apply></math>
                     </trigger>
                   </event></listOfEvents>"#
            ),
        )
    }

    /// `10551`: the delay formula must carry the model's time unit - the full units, so a factor
    /// alone (minutes against second) reports and the same unit reports nothing.
    #[test]
    fn the_delay_formula_reports_when_its_units_differ_from_the_model_time() {
        let with_delay = |delay_units: &str| {
            let mut doc = event_document(
                "2",
                r#"timeUnits="second""#,
                &format!(r#"<parameter id="p" value="1" units="{delay_units}" constant="false"/>"#),
            );
            doc = doc.replace(
                "</event></listOfEvents>",
                r#"<delay><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> p </ci></math></delay></event></listOfEvents>"#,
            );
            doc = doc.replace(
                "<listOfCompartments>",
                r#"<listOfUnitDefinitions><unitDefinition id="minutes"><listOfUnits><unit kind="second" exponent="1" scale="0" multiplier="60"/></listOfUnits></unitDefinition></listOfUnitDefinitions><listOfCompartments>"#,
            );
            doc
        };
        let breaking = with_delay("minutes");
        assert_eq!(rule_ids(&breaking), vec!["10551".to_string()]);

        let passing = with_delay("second");
        assert!(
            !reports(&passing, "10551"),
            "the model's time unit reports nothing: {:?}",
            rule_ids(&passing)
        );
    }

    /// `10561`: an event assignment over a compartment reports when its formula is not the
    /// compartment's size.
    #[test]
    fn the_event_assignment_over_a_compartment_reports_its_size_mismatch() {
        let document = |rhs: &str| {
            let mut doc = event_document(
                "2",
                r#"timeUnits="second""#,
                &format!(r#"<parameter id="p" value="1" units="{rhs}" constant="false"/>"#),
            );
            doc = doc.replace(
                "</event></listOfEvents>",
                r#"<listOfEventAssignments><eventAssignment variable="c"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> p </ci></math></eventAssignment></listOfEventAssignments></event></listOfEvents>"#,
            );
            doc
        };
        let breaking = document("ampere");
        assert_eq!(rule_ids(&breaking), vec!["10561".to_string()]);

        let passing = document("litre");
        assert!(
            !reports(&passing, "10561"),
            "the size unit itself reports nothing: {:?}",
            rule_ids(&passing)
        );
    }

    /// `10562`: an event assignment over a species reports when its formula is not the species'
    /// quantity - and the quantity, not the compartment's size, is the target (the module
    /// documentation resolves the Level 3 text's "size"): a concentration species assigned its
    /// quantity (mole per litre) passes where the literal "size" reading (litre) would report.
    #[test]
    fn the_event_assignment_over_a_species_reports_its_quantity_mismatch() {
        let document = |num: &str| {
            let mut doc = event_document(
                "2",
                r#"timeUnits="second""#,
                &format!(
                    r#"<parameter id="p" value="1" units="{num}" constant="false"/>
                       <parameter id="litre" value="1" units="litre" constant="false"/>"#
                ),
            );
            doc = doc.replace(
                "</event></listOfEvents>",
                r#"<listOfEventAssignments><eventAssignment variable="s1"><math xmlns="http://www.w3.org/1998/Math/MathML"><apply><divide/><ci> p </ci><ci> litre </ci></apply></math></eventAssignment></listOfEventAssignments></event></listOfEvents>"#,
            );
            doc = doc.replace(
                "<listOfCompartments>",
                r#"<listOfSpecies><species id="s1" compartment="c" substanceUnits="mole" boundaryCondition="false" hasOnlySubstanceUnits="false" constant="false" initialConcentration="1"/></listOfSpecies><listOfCompartments>"#,
            );
            doc
        };
        // The quantity of a concentration species is mole per litre; ampere per litre is not.
        let breaking = document("ampere");
        assert_eq!(rule_ids(&breaking), vec!["10562".to_string()]);

        // mole per litre IS the quantity, and passes - the suite's pass documents pin this.
        let passing = document("mole");
        assert!(
            !reports(&passing, "10562"),
            "the species' quantity reports nothing: {:?}",
            rule_ids(&passing)
        );
    }

    /// `10563`: an event assignment over a parameter reports when its formula is not the
    /// parameter's declared units.
    #[test]
    fn the_event_assignment_over_a_parameter_reports_its_declared_mismatch() {
        let document = |rhs: &str| {
            let mut doc = event_document(
                "2",
                r#"timeUnits="second""#,
                &format!(
                    r#"<parameter id="p" value="1" units="ampere" constant="false"/>
                       <parameter id="q" value="1" units="{rhs}" constant="false"/>"#
                ),
            );
            doc = doc.replace(
                "</event></listOfEvents>",
                r#"<listOfEventAssignments><eventAssignment variable="p"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> q </ci></math></eventAssignment></listOfEventAssignments></event></listOfEvents>"#,
            );
            doc
        };
        let breaking = document("litre");
        assert_eq!(rule_ids(&breaking), vec!["10563".to_string()]);

        let passing = document("ampere");
        assert!(
            !reports(&passing, "10563"),
            "the declared units report nothing: {:?}",
            rule_ids(&passing)
        );
    }

    /// `10564`: an event assignment over a species reference must be dimensionless.
    #[test]
    fn the_event_assignment_over_a_species_reference_must_be_dimensionless() {
        let document = |rhs: &str| {
            let mut doc = event_document(
                "2",
                r#"timeUnits="second""#,
                &format!(r#"<parameter id="p" value="1" units="{rhs}" constant="false"/>"#),
            );
            doc = doc.replace(
                "<listOfCompartments>",
                r#"<listOfSpecies><species id="s1" compartment="c" substanceUnits="mole" boundaryCondition="false" hasOnlySubstanceUnits="true" constant="false" initialAmount="1"/></listOfSpecies><listOfCompartments>"#,
            );
            doc = doc.replace(
                "<listOfEvents>",
                r#"<listOfReactions><reaction id="R" reversible="false"><listOfReactants><speciesReference species="s1" stoichiometry="1" constant="false" id="sr"/></listOfReactants></reaction></listOfReactions><listOfEvents>"#,
            );
            doc = doc.replace(
                "</event></listOfEvents>",
                r#"<listOfEventAssignments><eventAssignment variable="sr"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> p </ci></math></eventAssignment></listOfEventAssignments></event></listOfEvents>"#,
            );
            doc
        };
        let breaking = document("mole");
        assert_eq!(rule_ids(&breaking), vec!["10564".to_string()]);

        let passing = document("dimensionless");
        assert!(
            !reports(&passing, "10564"),
            "dimensionless reports nothing: {:?}",
            rule_ids(&passing)
        );
    }

    /// `10565`: the priority must be dimensionless.
    #[test]
    fn the_priority_must_be_dimensionless() {
        let document = |rhs: &str| {
            let mut doc = event_document(
                "2",
                r#"timeUnits="second""#,
                &format!(r#"<parameter id="p" value="1" units="{rhs}" constant="false"/>"#),
            );
            doc = doc.replace(
                "</event></listOfEvents>",
                r#"<priority><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> p </ci></math></priority></event></listOfEvents>"#,
            );
            doc
        };
        let breaking = document("mole");
        assert_eq!(rule_ids(&breaking), vec!["10565".to_string()]);

        let passing = document("dimensionless");
        assert!(
            !reports(&passing, "10565"),
            "dimensionless reports nothing: {:?}",
            rule_ids(&passing)
        );
    }

    // ------------------------------------------------------------------
    // The function-body unit propagation the rate-rule and event rules consume
    // ------------------------------------------------------------------

    /// A rate rule reads the units its function call supplies: the body `divide(x, y)` is
    /// instantiated with the argument units, so the call reports through the rate-rule target when
    /// the arguments mismatch and reports nothing when they match.
    #[test]
    fn a_rate_rule_reads_the_units_its_function_call_supplies() {
        let document = |num: &str| {
            l3(
                "2",
                r#"timeUnits="second""#,
                &format!(
                    r#"<listOfFunctionDefinitions>
                         <functionDefinition id="f"><math xmlns="http://www.w3.org/1998/Math/MathML">
                           <lambda><bvar><ci> x </ci></bvar><bvar><ci> y </ci></bvar>
                           <apply><divide/><ci> x </ci><ci> y </ci></apply>
                         </lambda></math></functionDefinition>
                       </listOfFunctionDefinitions>
                       <listOfCompartments><compartment id="c" spatialDimensions="3" units="litre" constant="false"/></listOfCompartments>
                       <listOfParameters>
                         <parameter id="p" value="1" units="{num}" constant="false"/>
                         <parameter id="t" value="1" units="second" constant="false"/>
                       </listOfParameters>
                       <listOfRules><rateRule variable="c"><math xmlns="http://www.w3.org/1998/Math/MathML">
                         <apply><ci> f </ci><ci> p </ci><ci> t </ci></apply>
                       </math></rateRule></listOfRules>"#
                ),
            )
        };
        let breaking = document("ampere");
        assert_eq!(rule_ids(&breaking), vec!["10531".to_string()]);

        let passing = document("litre");
        assert!(
            !reports(&passing, "10531"),
            "the call supplies litre per second: {:?}",
            rule_ids(&passing)
        );
    }

    /// A recursive function call answers Unknown through the guard, so the rate-rule target has
    /// nothing to compare and stays silent (the recursion never terminates the walk).
    #[test]
    fn a_recursive_function_call_stays_silent_through_the_guard() {
        let document = l3(
            "2",
            r#"timeUnits="second""#,
            r#"<listOfFunctionDefinitions>
                 <functionDefinition id="f"><math xmlns="http://www.w3.org/1998/Math/MathML">
                   <lambda><bvar><ci> x </ci></bvar>
                   <apply><times/><ci> x </ci><apply><ci> f </ci><ci> x </ci></apply></apply>
                 </lambda></math></functionDefinition>
               </listOfFunctionDefinitions>
               <listOfCompartments><compartment id="c" spatialDimensions="3" units="litre" constant="false"/></listOfCompartments>
               <listOfParameters><parameter id="p" value="1" units="litre" constant="false"/></listOfParameters>
               <listOfRules><rateRule variable="c"><math xmlns="http://www.w3.org/1998/Math/MathML">
                 <apply><ci> f </ci><ci> p </ci></apply>
               </math></rateRule></listOfRules>"#,
        );
        assert!(
            !reports(&document, "10531"),
            "the recursive call is Unknown, so nothing reports: {:?}",
            rule_ids(&document)
        );
    }

    /// A body unit that no call argument supports stays Unknown: the body multiplies its argument
    /// by a parameter that declares no units, so the call is Unknown whatever the argument is and
    /// the rate-rule target stays silent - while the same right-hand side without the call reports.
    #[test]
    fn a_body_unit_no_call_argument_supports_stays_unknown() {
        let via_call = l3(
            "2",
            r#"timeUnits="second""#,
            r#"<listOfFunctionDefinitions>
                 <functionDefinition id="f"><math xmlns="http://www.w3.org/1998/Math/MathML">
                   <lambda><bvar><ci> x </ci></bvar>
                   <apply><times/><ci> x </ci><ci> q </ci></apply>
                 </lambda></math></functionDefinition>
               </listOfFunctionDefinitions>
               <listOfCompartments><compartment id="c" spatialDimensions="3" units="litre" constant="false"/></listOfCompartments>
               <listOfParameters>
                 <parameter id="p" value="1" units="litre" constant="false"/>
                 <parameter id="q" value="1" constant="false"/>
               </listOfParameters>
               <listOfRules><rateRule variable="c"><math xmlns="http://www.w3.org/1998/Math/MathML">
                 <apply><ci> f </ci><ci> p </ci></apply>
               </math></rateRule></listOfRules>"#,
        );
        assert!(
            !reports(&via_call, "10531"),
            "the undeclared factor makes the call Unknown: {:?}",
            rule_ids(&via_call)
        );

        // The control: the same right-hand side without the call reports litre against litre per
        // second, so the silence above is the Unknown, not an inert check.
        let control = l3(
            "2",
            r#"timeUnits="second""#,
            r#"<listOfCompartments><compartment id="c" spatialDimensions="3" units="litre" constant="false"/></listOfCompartments>
               <listOfParameters><parameter id="p" value="1" units="litre" constant="false"/></listOfParameters>
               <listOfRules><rateRule variable="c"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> p </ci></math></rateRule></listOfRules>"#,
        );
        assert_eq!(rule_ids(&control), vec!["10531".to_string()]);
    }

    // ------------------------------------------------------------------
    // The Level 2 branches (oracle-calibrated; the harness skips Level 2)
    // ------------------------------------------------------------------

    /// An L2 event shell: a trigger over two dimensionless constants, a clean filler parameter
    /// `q` (dimensionless) and the species/compartment the targets read. `interior` is everything
    /// between the trigger and the event's close - the delay, if any, and the single
    /// `listOfEventAssignments` the Level 2 schema requires; `pieces` go inside the parameter list.
    fn event_l2(version: &str, interior: &str, pieces: &str) -> String {
        l2(
            version,
            &format!(
                r#"<listOfCompartments><compartment id="c" units="litre" constant="false"/></listOfCompartments>
                   <listOfSpecies><species id="s1" compartment="c" initialConcentration="0" substanceUnits="mole"/></listOfSpecies>
                   <listOfParameters>
                     <parameter id="dummy_p_1" value="1" units="dimensionless"/>
                     <parameter id="dummy_p_2" value="1" units="dimensionless"/>
                     <parameter id="q" value="1" units="dimensionless"/>
                     {pieces}
                   </listOfParameters>
                   <listOfEvents><event>
                     <trigger><math xmlns="http://www.w3.org/1998/Math/MathML"><apply><gt/><ci> dummy_p_1 </ci><ci> dummy_p_2 </ci></apply></math></trigger>
                     {interior}
                   </event></listOfEvents>"#
            ),
        )
    }

    /// The Level 2 rate rule reads the compartment's size - and with no written `units`, the
    /// default its (absent) `spatialDimensions` names: 3, volume, litre - per the fixed Level 2
    /// second (the Level 2 model carries no `timeUnits`).
    #[test]
    fn the_level_2_rate_rule_reads_the_compartment_default() {
        let document = |rhs: &str| {
            l2(
                "5",
                &format!(
                    r#"<listOfCompartments><compartment id="c" constant="false"/></listOfCompartments>
                       <listOfParameters>
                         <parameter id="p" value="1" units="{rhs}"/>
                         <parameter id="t" value="1" units="second"/>
                       </listOfParameters>
                       <listOfRules><rateRule variable="c"><math xmlns="http://www.w3.org/1998/Math/MathML"><apply><divide/><ci> p </ci><ci> t </ci></apply></math></rateRule></listOfRules>"#
                ),
            )
        };
        let breaking = document("ampere");
        assert!(
            reports(&breaking, "10531"),
            "ampere per second is not the default litre per second: {:?}",
            rule_ids(&breaking)
        );
        let passing = document("litre");
        assert!(
            !reports(&passing, "10531"),
            "litre per second is the default size per time: {:?}",
            rule_ids(&passing)
        );
    }

    /// The Level 2 delay compares the full units against the predefined second: minutes (factor 60)
    /// reports where seconds report nothing (the suite's Level 2 fail documents pin the factor).
    #[test]
    fn the_level_2_delay_compares_the_full_units() {
        let with_delay = |delay_units: &str| {
            let doc = event_l2(
                "5",
                r#"<delay><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> p </ci></math></delay>
                   <listOfEventAssignments><eventAssignment variable="q"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> q </ci></math></eventAssignment></listOfEventAssignments>"#,
                &format!(r#"<parameter id="p" value="1" units="{delay_units}"/>"#),
            );
            // The minutes definition sits in its own list, not the parameter list.
            doc.replace("<listOfCompartments>", r#"<listOfUnitDefinitions><unitDefinition id="minutes"><listOfUnits><unit kind="second" exponent="1" scale="0" multiplier="60"/></listOfUnits></unitDefinition></listOfUnitDefinitions><listOfCompartments>"#)
        };
        let breaking = with_delay("minutes");
        assert!(
            reports(&breaking, "10551"),
            "minutes is not the Level 2 second: {:?}",
            rule_ids(&breaking)
        );
        let passing = with_delay("second");
        assert!(
            !reports(&passing, "10551"),
            "the Level 2 second reports nothing: {:?}",
            rule_ids(&passing)
        );
    }

    /// The Level 2 event assignment over a species reads its quantity: the substance over the
    /// compartment's size (`hasOnlySubstanceUnits` defaults to false, a concentration), and the
    /// default `substance` is mole.
    #[test]
    fn the_level_2_event_assignment_reads_the_species_quantity() {
        let document = |num: &str| {
            event_l2(
                "5",
                r#"<listOfEventAssignments><eventAssignment variable="s1"><math xmlns="http://www.w3.org/1998/Math/MathML"><apply><divide/><ci> p </ci><ci> litre </ci></apply></math></eventAssignment></listOfEventAssignments>"#,
                &format!(
                    r#"<parameter id="p" value="1" units="{num}"/>
                       <parameter id="litre" value="1" units="litre"/>"#
                ),
            )
        };
        let breaking = document("ampere");
        assert!(
            reports(&breaking, "10562"),
            "ampere per litre is not the mole per litre quantity: {:?}",
            rule_ids(&breaking)
        );
        let passing = document("mole");
        assert!(
            !reports(&passing, "10562"),
            "mole per litre is the quantity: {:?}",
            rule_ids(&passing)
        );
    }

    /// A Level 2 species written `hasOnlySubstanceUnits="true"` has its substance as its quantity:
    /// an event assignment of moles to it reports nothing, and one of moles per litre reports.
    #[test]
    fn the_level_2_substance_only_species_reads_its_substance() {
        let document = |math: &str| {
            event_l2(
                "4",
                &format!(
                    r#"<listOfEventAssignments><eventAssignment variable="s1"><math xmlns="http://www.w3.org/1998/Math/MathML">{math}</math></eventAssignment></listOfEventAssignments>"#
                ),
                r#"<parameter id="p" value="1" units="mole"/>
                   <parameter id="litre" value="1" units="litre"/>"#,
            )
            .replace(
                r#"substanceUnits="mole"/>"#,
                r#"substanceUnits="mole" hasOnlySubstanceUnits="true"/>"#,
            )
        };
        let passing = document("<ci> p </ci>");
        assert!(
            !reports(&passing, "10562"),
            "moles are the quantity of a substance-only species: {:?}",
            rule_ids(&passing)
        );
        let breaking = document("<apply><divide/><ci> p </ci><ci> litre </ci></apply>");
        assert!(
            reports(&breaking, "10562"),
            "moles per litre are not the quantity of a substance-only species: {:?}",
            rule_ids(&breaking)
        );
    }

    /// A Level 2 model may redefine the predefined `time` unit: the delay and the rate rule are
    /// then compared against that definition (here minutes), not against the second.
    #[test]
    fn the_level_2_time_unit_follows_its_redefinition() {
        let minutes = r#"<listOfUnitDefinitions><unitDefinition id="time"><listOfUnits><unit kind="second" exponent="1" scale="0" multiplier="60"/></listOfUnits></unitDefinition></listOfUnitDefinitions><listOfCompartments>"#;
        let with_delay = |delay_units: &str| {
            event_l2(
                "4",
                r#"<delay><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> p </ci></math></delay>
                   <listOfEventAssignments><eventAssignment variable="q"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> q </ci></math></eventAssignment></listOfEventAssignments>"#,
                &format!(r#"<parameter id="p" value="1" units="{delay_units}"/>"#),
            )
            .replace("<listOfCompartments>", minutes)
        };
        let passing = with_delay("time");
        assert!(
            !reports(&passing, "10551"),
            "a delay in the redefined time unit reports nothing: {:?}",
            rule_ids(&passing)
        );
        let breaking = with_delay("second");
        assert!(
            reports(&breaking, "10551"),
            "a delay in seconds is not the redefined minute: {:?}",
            rule_ids(&breaking)
        );

        let rate = |time_units: &str| {
            l2(
                "4",
                &format!(
                    r#"<listOfCompartments><compartment id="c" units="litre" constant="false"/></listOfCompartments>
                       <listOfParameters>
                         <parameter id="v" value="1" units="litre"/>
                         <parameter id="t" value="1" units="{time_units}"/>
                       </listOfParameters>
                       <listOfRules><rateRule variable="c"><math xmlns="http://www.w3.org/1998/Math/MathML"><apply><divide/><ci> v </ci><ci> t </ci></apply></math></rateRule></listOfRules>"#
                ),
            )
            .replace("<listOfCompartments>", minutes)
        };
        let passing = rate("time");
        assert!(
            !reports(&passing, "10531"),
            "litre per redefined time unit reports nothing: {:?}",
            rule_ids(&passing)
        );
    }

    /// A malformed compartment `units` establishes no size: the walk does not fall back to the
    /// `spatialDimensions` default (Level 2) or the model attribute (Level 3), so a rate rule over
    /// the compartment reports nothing under `10531`.
    #[test]
    fn a_malformed_compartment_unit_establishes_no_size() {
        let rule = r#"<listOfParameters>
                        <parameter id="v" value="1" units="litre" constant="false"/>
                        <parameter id="t" value="1" units="second" constant="true"/>
                      </listOfParameters>
                      <listOfRules><rateRule variable="c"><math xmlns="http://www.w3.org/1998/Math/MathML"><apply><divide/><ci> v </ci><ci> t </ci></apply></math></rateRule></listOfRules>"#;
        let level_2 = l2(
            "4",
            &format!(
                r#"<listOfCompartments><compartment id="c" units="1bad" spatialDimensions="1" constant="false"/></listOfCompartments>{rule}"#
            ),
        );
        assert!(
            !reports(&level_2, "10531"),
            "a malformed unit is the type check's report: {:?}",
            rule_ids(&level_2)
        );
        let level_3 = l3(
            "2",
            r#"timeUnits="second" lengthUnits="metre""#,
            &format!(
                r#"<listOfCompartments><compartment id="c" units="1bad" spatialDimensions="1" constant="false"/></listOfCompartments>{rule}"#
            ),
        );
        assert!(
            !reports(&level_3, "10531"),
            "a malformed unit is the type check's report: {:?}",
            rule_ids(&level_3)
        );
    }

    /// A malformed species `substanceUnits` establishes no quantity: the walk does not fall back
    /// to the default `substance` (Level 2) or the model's `substanceUnits` (Level 3).
    #[test]
    fn a_malformed_species_unit_establishes_no_quantity() {
        let assignment = r#"<listOfEventAssignments><eventAssignment variable="s1"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> p </ci></math></eventAssignment></listOfEventAssignments>"#;
        let level_2 = event_l2(
            "4",
            assignment,
            r#"<parameter id="p" value="1" units="ampere"/>"#,
        )
        .replace(r#"substanceUnits="mole""#, r#"substanceUnits="1bad""#);
        assert!(
            !reports(&level_2, "10562"),
            "a malformed unit is the type check's report: {:?}",
            rule_ids(&level_2)
        );
        let level_3 = l3(
            "2",
            r#"timeUnits="second" substanceUnits="mole""#,
            &format!(
                r#"<listOfCompartments><compartment id="c" units="litre" spatialDimensions="3" constant="true" size="1"/></listOfCompartments>
                   <listOfSpecies><species id="s1" compartment="c" substanceUnits="1bad" hasOnlySubstanceUnits="true" boundaryCondition="false" constant="false" initialAmount="1"/></listOfSpecies>
                   <listOfParameters>
                     <parameter id="dummy_p_1" value="1" units="dimensionless" constant="true"/>
                     <parameter id="p" value="1" units="ampere" constant="true"/>
                   </listOfParameters>
                   <listOfEvents><event useValuesFromTriggerTime="true"><trigger initialValue="true" persistent="true"><math xmlns="http://www.w3.org/1998/Math/MathML"><apply><gt/><ci> dummy_p_1 </ci><ci> dummy_p_1 </ci></apply></math></trigger>
                     {assignment}
                   </event></listOfEvents>"#
            ),
        );
        assert!(
            !reports(&level_3, "10562"),
            "a malformed unit is the type check's report: {:?}",
            rule_ids(&level_3)
        );
        let control = level_3.replace(r#"substanceUnits="1bad""#, r#"substanceUnits="mole""#);
        assert!(
            reports(&control, "10562"),
            "the same assignment over a mole species reports: {:?}",
            rule_ids(&control)
        );
    }

    /// `10564` is Level 3 only; the Level 2 event-assignment-over-a-species-reference shape stays
    /// silent (its text states nothing at Level 2). (`10534` is a rate rule, and `10565` has no
    /// Level 2 `priority` element to walk.)
    #[test]
    fn the_level_3_only_event_rules_stay_silent_at_level_2() {
        // An L2 event assignment over a species reference: 10564 has no Level 2 text.
        let document = event_l2(
            "5",
            r#"<listOfEventAssignments><eventAssignment variable="sr"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> p </ci></math></eventAssignment></listOfEventAssignments>"#,
            r#"<parameter id="p" value="1" units="mole"/>"#,
        )
        .replace(
            "<listOfEvents>",
            r#"<listOfReactions><reaction id="R" reversible="false"><listOfReactants><speciesReference species="s1" stoichiometry="1"/></listOfReactants></reaction></listOfReactions><listOfEvents>"#,
        )
        .replace(
            r#"<speciesReference species="s1" stoichiometry="1"/>"#,
            r#"<speciesReference species="s1" stoichiometry="1" id="sr"/>"#,
        );
        assert!(
            !reports(&document, "10564"),
            "10564 has no Level 2 text: {:?}",
            rule_ids(&document)
        );
    }

    // ------------------------------------------------------------------
    // The level and version gating
    // ------------------------------------------------------------------

    /// The Level 2 Version 1 documents are checked with the Level 2 reading: the Version 1
    /// specification states no numbered rule of the twenty-two (the coverage matrix holds no
    /// Version 1 row), but its unit-definitions prose states the requirement the family
    /// formalizes ("by default, SBML mathematical entities have units composed from built-in
    /// units in a consistent fashion"), and the suite's Version 1 fail documents expect the
    /// reports - W9 adjudicated the missing rows in favour of the prose and the suite (the
    /// numbering is a Version 2 artifact, as the `10801` precedent shows). The fixture's
    /// assignment rule assigns an ampere to a litre compartment, and `10511` reports it.
    #[test]
    fn the_level_2_version_1_documents_are_checked_with_the_level_2_reading() {
        let document = l2(
            "1",
            r#"<listOfCompartments><compartment id="c" units="litre" constant="false"/></listOfCompartments>
               <listOfParameters><parameter id="p" value="1" units="ampere" constant="false"/></listOfParameters>
               <listOfRules><assignmentRule variable="c"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci> p </ci></math></assignmentRule></listOfRules>"#,
        );
        assert!(
            reports(&document, "10511"),
            "the Version 1 assignment is reported: {:?}",
            rule_ids(&document)
        );
        // The Level 3 only rules stay out at every Level 2 version.
        for id in [
            "10503", "10514", "10524", "10534", "10542", "10564", "10565",
        ] {
            assert!(!reports(&document, id), "L2V1 stays silent on {id}");
        }
        // And the Version 3-gated rules stay out at Version 1 as they do at Version 2.
        for id in ["10561", "10562", "10563"] {
            assert!(!reports(&document, id), "L2V1 stays silent on {id}");
        }
    }

    /// `10503`, `10514`, `10524`, `10534`, `10542`, `10564` and `10565` are Level 3 only: the
    /// Level 2 shapes of the same
    /// rules stay silent (their Level 2 texts state nothing).
    #[test]
    fn the_level_3_only_rules_stay_silent_at_level_2() {
        // The 10542 shape: extent is a Level 3 model attribute, and the Level 2 document has
        // none - the check has nothing to read.
        let document = l2(
            "5",
            r#"<listOfCompartments><compartment id="c" units="litre" size="1" constant="false"/></listOfCompartments>
               <listOfSpecies><species id="s1" compartment="c" substanceUnits="item" boundaryCondition="false" constant="false" hasOnlySubstanceUnits="false" initialConcentration="1"/></listOfSpecies>
               <listOfParameters><parameter id="cf" value="1" units="metre" constant="true"/></listOfParameters>
               <listOfReactions><reaction id="R" reversible="false">
                 <listOfReactants><speciesReference species="s1" stoichiometry="1"/></listOfReactants>
               </reaction></listOfReactions>"#,
        );
        assert!(
            !reports(&document, "10542"),
            "the Level 2 document has no extent to compare: {:?}",
            rule_ids(&document)
        );
    }

    /// The Level 2 kinetic law reads its local parameters from `listOfParameters` over
    /// `parameter`, and `10541` at Level 2 expects substance per time - mole per second (the
    /// oracle `f-10541-l2` pins both halves).
    #[test]
    fn the_level_2_kinetic_law_expects_mole_per_second() {
        let document = |substance: &str| {
            l2(
                "5",
                &format!(
                    r#"<listOfCompartments><compartment id="c" units="litre" size="1" constant="false"/></listOfCompartments>
                       <listOfSpecies><species id="s1" compartment="c" substanceUnits="item" boundaryCondition="false" constant="false" hasOnlySubstanceUnits="true" initialAmount="1"/></listOfSpecies>
                       <listOfReactions><reaction id="R" reversible="false">
                         <listOfReactants><speciesReference species="s1" stoichiometry="1"/></listOfReactants>
                         <kineticLaw><math xmlns="http://www.w3.org/1998/Math/MathML"><apply><divide/><ci> s1 </ci><ci> t </ci></apply></math>
                           <listOfParameters><parameter id="t" value="1" units="second"/><parameter id="unused" value="1" units="{substance}"/></listOfParameters></kineticLaw>
                       </reaction></listOfReactions>"#
                ),
            )
        };
        // The kinetic law is s1/t: item per second - not mole per second.
        let reporting = document("item");
        assert!(
            reports(&reporting, "10541"),
            "item per second is not substance per time at Level 2: {:?}",
            rule_ids(&reporting)
        );
    }

    /// A profile that excludes every rule of the phase skips it: the twenty-two ids out of the
    /// profile leave the breaking document silent without running the walk.
    #[test]
    fn a_profile_that_excludes_every_rule_of_the_phase_skips_it() {
        use crate::validation::{RuleSet, ValidationProfile};
        let document = l3(
            "2",
            r#"timeUnits="second""#,
            r#"<listOfParameters>
                 <parameter id="p" value="1" units="metre" constant="false"/>
                 <parameter id="q" value="1" units="litre" constant="false"/>
               </listOfParameters>
               <listOfRules><algebraicRule><math xmlns="http://www.w3.org/1998/Math/MathML"><apply><plus/><ci> p </ci><ci> q </ci></apply></math></algebraicRule></listOfRules>"#,
        );
        let sbml = Sbml::read_str(&document).expect("parses");
        let mut profile = ValidationProfile::complete();
        for id in [
            "10501", "10503", "10511", "10512", "10513", "10514", "10521", "10522", "10523",
            "10524", "10531", "10532", "10533", "10534", "10541", "10542", "10551", "10561",
            "10562", "10563", "10564", "10565",
        ] {
            profile = profile.without_rule(id);
        }
        let issues = sbml.validate_profile(&profile, &[]).expect("validates");
        assert!(
            issues.is_empty(),
            "the phase is skipped and nothing else reports: {issues:?}"
        );
        let _ = RuleSet::CORE;
    }
}
