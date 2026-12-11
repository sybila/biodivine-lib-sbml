//! The element tables: what each SBML element permits, requires and types.
//!
//! One row per element name, in five keyed tables: the attributes an element permits
//! ([`ALLOWED_ATTRIBUTES`]), the ones it requires ([`REQUIRED_ATTRIBUTES`]), the children it
//! permits ([`ALLOWED_CHILDREN`]) and requires ([`REQUIRED_CHILDREN`]), the children that may
//! appear at most once ([`UNIQUE_CHILDREN`]), and the attributes whose values the type check
//! reads ([`ATTRIBUTE_TYPES`]). The rows are the Level 3 Version 2 statement of the content
//! models — the version this crate writes with — and every other modelled version is a delta
//! against them ([`crate::constants::deltas`]).
//!
//! A permission these tables grant is a statement about a *name*, and a name is only half of an
//! element: the namespaces that define an element of each permitted child name are the rows of
//! [`crate::constants::child_namespaces`], and the check that reads both halves is
//! [`crate::core::validation::type_check`]. The specification rules behind the rows are cited in
//! the comments beside them, and the table tests at the end of this file pin the rows against
//! each other so a hand-written row cannot drift from the ones the macros build.
use phf::{phf_map, Map};

/// The attributes every `SBase`-derived element permits, plus the ones a caller adds.
///
/// The first four names are the core half of every class's attribute set in Level 3 Version 2:
/// `metaid` and `sboTerm` from the `SBase` class itself, and the core `id` and `name`, which
/// Version 2 added to the classes that had neither (every `ListOf` container and `unit`). A row
/// built from this macro therefore states "an `SBase` with these attributes"; the elements of the
/// packages that give their classes no core `id` or `name` (Layout, groups, multi, distrib, dyn,
/// arrays, the Flux Balance Constraints and Qualitative Models classes, and the two rows of req) are
/// written out by hand instead, so that the row does not claim a core attribute the specification
/// does not grant. Layout is the largest of them: its appendix grants every class of the package the
/// core `metaid` and `sboTerm` and nothing else, and its identifiers are `layout:id` and
/// `layout:name`. The two Level 3 packages are the mirror image - their classes carry a *package*
/// identifier (`fbc:id`, `qual:id`) and their Core half is those same two names - which is why the
/// class rows of both name `metaid` and `sboTerm` explicitly.
macro_rules! extended_sbase_attributes {
    ($($y:expr),*) => {
        &["id", "name", "sboTerm", "metaid", $($y),*]
    };
}

/// The children every `SBase`-derived element permits, plus the ones a caller adds.
///
/// The names in the middle are the extensions of `SBase` itself: every SBML object may carry a
/// `<listOfReplacedElements>` and a `<replacedBy>` (the Hierarchical Model Composition package,
/// Section 3.1), a `<listOfChangedMaths>` (the Required Elements package, Section 3.3) and the two
/// children of the Distributions package, a `<listOfUncertainties>` (the release) and a
/// single `<uncertainty>` (the draft schema), whichever package defines the object. They are
/// here rather than in the rows because a row that forgot them would report a legal document, and the
/// table test `every_sbase_element_permits_the_package_children` fails if a row is written out by hand
/// and forgets.
///
/// The exceptions are the elements of the `SBase`-extending packages themselves, whose rows are
/// written out: `listOfChangedMaths` may not contain itself, and a `changedMath` may not carry a
/// `listOfChangedMaths` at all (rule `req-20202`, which the specification states in prose too: the
/// element "has no mathematical meaning and no child Math object, so it may not itself have a
/// ChangedMath child"). `listOfUncertainties` is the third: it *holds* uncertainties, so the
/// uniqueness table of the container cannot list `uncertainty` the way this macro does for every
/// other row, and its row is written out below.
///
/// The two containers of the Arrays package are the last pair, and they are here for the reason that
/// package's rule `arrays-20101` gives: a `listOfDimensions` may stand on "any object derived from the
/// extended `SBase` class", so every object permits it. The exceptions the package states (a `ListOf`
/// object, a `dimension` or an `index`, and the nine core classes rule `arrays-20107` names) are
/// reported by the package's document pass rather than by writing out one row per element. The two
/// containers' own rows are written out below, because their item repeats and this macro's
/// uniqueness row cannot name it.
macro_rules! extended_sbase_children {
    ($($y:expr),*) => {
        &[
            "notes",
            "annotation",
            "listOfReplacedElements",
            "replacedBy",
            "listOfChangedMaths",
            "listOfUncertainties",
            "uncertainty",
            "listOfDimensions",
            "listOfIndices",
            $($y),*
        ]
    };
}

/// The attributes of a core `<model>`, shared verbatim by the comp package's `<modelDefinition>`.
///
/// A `modelDefinition` *is* a model: `sbml-comp/sbml-comp.rng` wraps `model.datatype` inside the
/// `<element name="modelDefinition">` of `listOfModelDefinitions.datatype`, so the content model of
/// the two elements is the same one, plus comp's own two lists. The package attributes of the other
/// packages (`fbc:strict`) are part of that content model too, because a package extends the
/// *class* `Model` and a model definition is an instance of it.
macro_rules! model_attributes {
    () => {
        extended_sbase_attributes!(
            "substanceUnits",
            "timeUnits",
            "volumeUnits",
            "areaUnits",
            "lengthUnits",
            "extentUnits",
            "conversionFactor",
            "fbc:strict"
        )
    };
}
/// The children of a `<model>`, shared verbatim by the comp package's `<modelDefinition>`.
///
/// The reason is the same one `model_attributes!` states: a model definition has the content model
/// of a model. That includes the lists the *other* packages add to it (`listOfLayouts`,
/// `listOfGeneProducts`, ...) and the two lists comp adds (`listOfSubmodels`, `listOfPorts`),
/// because a package extends the class `Model` and both elements are instances of it.
macro_rules! model_children {
    () => {
        extended_sbase_children!(
            "listOfFunctionDefinitions",
            "listOfUnitDefinitions",
            "listOfCompartments",
            "listOfSpecies",
            "listOfParameters",
            "listOfInitialAssignments",
            "listOfRules",
            "listOfConstraints",
            "listOfReactions",
            "listOfEvents",
            "listOfLayouts",
            "listOfGeneProducts",
            "listOfObjectives",
            "listOfTransitions",
            "listOfQualitativeSpecies",
            "listOfSubmodels",
            "listOfPorts",
            "listOfGroups",
            "listOfSpeciesTypes"
        )
    };
}
/// The attribute set of an `SBase` with nothing added: the base most rows of [`ALLOWED_ATTRIBUTES`]
/// start from. The rows of the packages whose classes the core grants no `id` or `name` are written
/// out by hand instead; see [`extended_sbase_attributes!`] for what the four names are and which
/// packages those are.
pub(crate) const ALLOWED_SBASE_ATTRIBUTES: &[&str] = extended_sbase_attributes!();
/// The child set of an `SBase` with nothing added: the base every row of [`ALLOWED_CHILDREN`] starts
/// from. See [`extended_sbase_children!`] for what the nine names are.
pub(crate) const ALLOWED_SBASE_CHILDREN: &[&str] = extended_sbase_children!();

/// The attributes each element permits, by local element name.
///
/// A row is the element's complete attribute set: the core names unprefixed, and a package's own
/// names with the package prefix (`fbc:strict`, `qual:constant`). The core half is not the same for
/// every element — a package whose classes get their identifiers from its own namespace grants the
/// core `metaid` and `sboTerm` only, never an `id` or a `name` — so the rows of those packages are
/// written out by hand (see [`extended_sbase_attributes!`]). The whitelist half of rule 10102
/// consults only the unprefixed names — an attribute a package adds lives in that package's
/// namespace and is checked by the package's own rules — but a row still lists the prefixed ones,
/// because the table is the crate's one statement of what an element permits. The required half of
/// the same statement is [`REQUIRED_ATTRIBUTES`], and the names a version takes away are rows of
/// [`crate::constants::deltas::ALLOWED_ATTRIBUTE_DELTAS`].
pub(crate) const ALLOWED_ATTRIBUTES: Map<&str, &[&str]> = phf_map! {
    //  `comp:required` is comp's one attribute on a core element. It is listed and typed here, but
    //  not required: whether a document that declares the package must carry it is rule comp-20201
    //  ("the `SBML` object must include a value for `comp:required`") and comp-20202 (its value is a
    //  `boolean`), and the *required*-attribute table is consulted before any of the package's own
    //  rules run. FBC's `required` attribute on this same element is treated the same way (it is
    //  absent from every table and left to the namespace-declaration rules), so the two packages
    //  agree rather than one of them reporting a mistake the other does not.
    "sbml" => extended_sbase_attributes!(
        "xmlns",
        "level",
        "version",
        "comp:required",
        "groups:required",
        "req:required",
        "multi:required",
        "distrib:required",
        "dyn:required",
        "arrays:required"
    ),
    "model" => model_attributes!(),
    "listOfFunctionDefinitions" => ALLOWED_SBASE_ATTRIBUTES,
    "functionDefinition" => ALLOWED_SBASE_ATTRIBUTES,
    "listOfUnitDefinitions" => ALLOWED_SBASE_ATTRIBUTES,
    "unitDefinition" => ALLOWED_SBASE_ATTRIBUTES,
    "listOfUnits" => ALLOWED_SBASE_ATTRIBUTES,
    "unit" => extended_sbase_attributes!("kind", "exponent", "scale", "multiplier"),
    "listOfCompartments" => ALLOWED_SBASE_ATTRIBUTES,
    //  The multi package adds two attributes to a compartment; one of them (`multi:isType`) is
    //  required of every compartment of a document that declares the package (rule `multi-20303`),
    //  which the required-attribute table below states.
    "compartment" => extended_sbase_attributes!("spatialDimensions", "size", "units", "constant", "multi:isType", "multi:compartmentType"),
    "listOfSpecies" => ALLOWED_SBASE_ATTRIBUTES,
    "species" => extended_sbase_attributes!("compartment", "initialAmount", "initialConcentration", "substanceUnits", "hasOnlySubstanceUnits", "boundaryCondition", "constant", "conversionFactor", "fbc:charge", "fbc:chemicalFormula", "multi:speciesType"),
    "listOfParameters" => ALLOWED_SBASE_ATTRIBUTES,
    "parameter" => extended_sbase_attributes!("value", "units", "constant"),
    "listOfInitialAssignments" => ALLOWED_SBASE_ATTRIBUTES,
    "initialAssignment" => extended_sbase_attributes!("symbol"),
    "listOfRules" => ALLOWED_SBASE_ATTRIBUTES,
    "algebraicRule" => ALLOWED_SBASE_ATTRIBUTES,
    "assignmentRule" => extended_sbase_attributes!("variable"),
    "rateRule" => extended_sbase_attributes!("variable"),
    "listOfConstraints" => ALLOWED_SBASE_ATTRIBUTES,
    "constraint" => ALLOWED_SBASE_ATTRIBUTES,
    "listOfReactions" => ALLOWED_SBASE_ATTRIBUTES,
    "reaction" => extended_sbase_attributes!("reversible", "compartment", "fbc:lowerFluxBound", "fbc:upperFluxBound", "multi:isIntraSpeciesReaction"),
    "listOfReactants" => ALLOWED_SBASE_ATTRIBUTES,
    "listOfProducts" => ALLOWED_SBASE_ATTRIBUTES,
    "speciesReference" => extended_sbase_attributes!("species", "stoichiometry", "constant", "multi:compartmentReference"),
    "listOfModifiers" => ALLOWED_SBASE_ATTRIBUTES,
    "modifierSpeciesReference" => extended_sbase_attributes!("species", "multi:compartmentReference"),
    "kineticLaw" => ALLOWED_SBASE_ATTRIBUTES,
    "listOfLocalParameters" => ALLOWED_SBASE_ATTRIBUTES,
    "localParameter" => extended_sbase_attributes!("value", "units"),
    "listOfEvents" => ALLOWED_SBASE_ATTRIBUTES,
    //  The Dynamic Structures package adds `dyn:applyToAll` to an event (rule `dyn-20201`, which the
    //  package-attribute table states and the value-rule table types).
    "event" => extended_sbase_attributes!("useValuesFromTriggerTime", "dyn:applyToAll"),
    "trigger" => extended_sbase_attributes!("initialValue", "persistent"),
    "priority" => ALLOWED_SBASE_ATTRIBUTES,
    "delay" => ALLOWED_SBASE_ATTRIBUTES,
    "listOfEventAssignments" => ALLOWED_SBASE_ATTRIBUTES,
    "eventAssignment" => extended_sbase_attributes!("variable"),
    // layout package
    //  The Layout appendix states the attribute set of every one of its classes in two rules: the
    //  core half, which is the same sentence for all of them — "A <class> object may have the
    //  optional SBML Level 3 Core attributes `metaid` and `sboTerm`. No other attributes from the
    //  SBML Level 3 Core namespace are permitted on a <class>" (rules `layout-20204` for a
    //  `listOfLayouts`, `-20302` for a `layout`, `-20307` `-20309` `-20311` `-20313` `-20316` for
    //  the five glyph lists, `-20402` `-20502` `-20602` `-20702` `-20802` `-20902` `-21002`
    //  `-21102` for the eight glyph classes, `-20711` and `-20811` for the two nested glyph
    //  lists, `-20813` for a `listOfSubGlyphs`, `-21202` for a `point`, `-21302` for a
    //  `boundingBox`, `-21402` `-21405` for the curve and its list, `-21502` and `-21602` for
    //  the two curve segments and `-21702` for a `dimensions`) — and the package half, which
    //  names the `layout:` attributes the class requires and permits. So **no class of this
    //  package is granted a core `id` or `name`**, and no row of this block is built from
    //  [`extended_sbase_attributes!`]: that macro injects both, and a Layout identifier is
    //  `layout:id`, which is the attribute the required rows below name and the typed reads read.
    //  The rows therefore start from the two core names by hand, like the groups, multi, distrib,
    //  dyn and arrays rows do.
    //
    //  The `layout:` names of a row are listed for the reason the glyph rows give below: the table
    //  is the crate's statement of what an element permits. They are not what reports a stray
    //  attribute of the package's own namespace — an attribute with a prefix is never checked
    //  against this table (the whitelist half of rule 10102 consults the unprefixed names only),
    //  and the rules that police a package attribute are the rows of
    //  [`crate::constants::package_rules`].
    "layout" => &["metaid", "sboTerm", "layout:id", "layout:name"],  // 20302 + 20305
    "listOfLayouts" => &["metaid", "sboTerm"],  // 20204
    "listOfCompartmentGlyphs" => &["metaid", "sboTerm"],  // 20307
    "listOfSpeciesGlyphs" => &["metaid", "sboTerm"],  // 20309
    "listOfReactionGlyphs" => &["metaid", "sboTerm"],  // 20311
    "listOfAdditionalGraphicalObjects" => &["metaid", "sboTerm"],  // 20313
    "listOfTextGlyphs" => &["metaid", "sboTerm"],  // 20316
    //  Every glyph class of the package carries its identifier as `layout:id` — the required row
    //  below says so, and the typed read of each class reads it — while an attribute with a
    //  prefix is never checked against this table anyway (the whitelist half of rule 10102 only
    //  consults the unprefixed names). The rows list the identifiers for the reason the req rows
    //  below give: the table is the crate's statement of what an element permits, and a row that
    //  omitted the one attribute every document writes would be read as a claim that it does not.
    "graphicalObject" => &["metaid", "sboTerm", "layout:id", "layout:metaidRef"],  // 20402 + 20404
    "compartmentGlyph" => &["metaid", "sboTerm", "layout:id", "layout:metaidRef", "layout:compartment", "layout:order"],  // 20502 + 20504
    "speciesGlyph" => &["metaid", "sboTerm", "layout:id", "layout:metaidRef", "layout:species"],  // 20602 + 20604
    "reactionGlyph" => &["metaid", "sboTerm", "layout:id", "layout:metaidRef", "layout:reaction"],  // 20702 + 20704
    "listOfSpeciesReferenceGlyphs" => &["metaid", "sboTerm"],  // 20711
    "generalGlyph" => &["metaid", "sboTerm", "layout:id", "layout:metaidRef", "layout:reference"],  // 20802 + 20804
    "listOfReferenceGlyphs" => &["metaid", "sboTerm"],  // 20811
    "listOfSubGlyphs" => &["metaid", "sboTerm"],  // 20813
    "textGlyph" => &["metaid", "sboTerm", "layout:id", "layout:metaidRef", "layout:graphicalObject", "layout:text", "layout:originOfText"],  // 20902 + 20904
    "speciesReferenceGlyph" => &["metaid", "sboTerm", "layout:id", "layout:speciesGlyph", "layout:metaidRef", "layout:speciesReference", "layout:role"],  // 21002 + 21004
    //  `role` is `layout:role` in the specification, like every attribute of the package: the
    //  unprefixed spelling this row carried before could never appear in a legal document, and
    //  as the one name the whitelist check actually consults it accepted the wrong one.
    "referenceGlyph" => &["metaid", "sboTerm", "layout:id", "layout:glyph", "layout:metaidRef", "layout:reference", "layout:role"],  // 21102 + 21104
    //  The five names of the `point` class (`position`, and the start, end and two base points of a
    //  curve segment): rules `layout-21202` (the core half) and `layout-21203`, which requires
    //  `layout:x` and `layout:y` and may have the optional `layout:id` and `layout:z`.
    "position" => &["metaid", "sboTerm", "layout:id", "layout:z", "layout:x", "layout:y"],
    "start" => &["metaid", "sboTerm", "layout:id", "layout:z", "layout:x", "layout:y"],
    "end" => &["metaid", "sboTerm", "layout:id", "layout:z", "layout:x", "layout:y"],
    "basePoint1" => &["metaid", "sboTerm", "layout:id", "layout:z", "layout:x", "layout:y"],
    "basePoint2" => &["metaid", "sboTerm", "layout:id", "layout:z", "layout:x", "layout:y"],
    "boundingBox" => &["metaid", "sboTerm", "layout:id"],  // 21302 + 21304 (the optional `layout:id`)
    "curve" => &["metaid", "sboTerm"],  // 21402 + 21404 (which permits no Layout attribute at all)
    "listOfCurveSegments" => &["metaid", "sboTerm"],  // 21405
    "lineSegment" => &["metaid", "sboTerm"],  // 21502 (+ 21504: no Layout attribute)
    "cubicBezier" => &["metaid", "sboTerm"],  // 21602 (+ 21604: no Layout attribute)
    //  A `<curveSegment>` is one element with two shapes: the `xsi:type` attribute says which, and
    //  it is the only name beside the two core ones (rules `layout-21502` and `-21602` for the core
    //  half, `layout-10401` for the discriminator).
    "curveSegment" => &["metaid", "sboTerm", "xsi:type"],
    "dimensions" => &["metaid", "sboTerm", "layout:width", "layout:depth", "layout:height"],  // 21702 + 21703
    // fbc package
    //  Rule `fbc-20206` states the attribute set of a `<listOfObjectives>` in one sentence that
    //  names both namespaces: "A `<listOfObjectives>` object may have the optional attributes
    //  `metaid` and `sboTerm` defined by SBML Level 3 Core. Additionally the `listOfObjectives`
    //  must contain the attribute `fbc:activeObjective`. No other attributes from the SBML Level 3
    //  Core namespace or the Flux Balance Constraints namespace are permitted on a
    //  `<listOfObjectives>` object." The core `id` and `name` are therefore *not* permitted on it,
    //  so the row is written out by hand rather than built from [`extended_sbase_attributes!`] -
    //  the same reason the `<listOfFluxBounds>` row below is, and the corpus's
    //  `fbc-20206-fail-01-01` (Version 1) and `-01-03` (Version 2) are the two documents that write
    //  the core `id` and expect this rule.
    "listOfObjectives" => &["metaid", "sboTerm", "fbc:activeObjective"],
    //  `listOfGeneProducts` and `listOfFluxObjectives` (below) keep the macro's row although their
    //  own rules (`fbc-20212`, `fbc-20509`) refuse the Core `id` and `name` as well: neither rule is
    //  compared, and `fbc-20509` is *gated* with two corpus expectations it misses
    //  (`fbc-20509-fail-01-02` and `-01-05`), so tightening the rows would add two reports to a rule
    //  that is not in the comparison set without making it clean (`review-notes.md`'s pass-up #164
    //  has the measurement). A class row has no such excuse: each of those rules is compared.
    "listOfGeneProducts" => ALLOWED_SBASE_ATTRIBUTES,
    //  The four classes of the package state their Core half in a rule of its own - "An `Objective`
    //  object may have the optional SBML Level 3 Core attributes `metaid` and `sboTerm`. No other
    //  attributes from the SBML Level 3 Core namespaces are permitted on an `Objective`"
    //  (`fbc-20501`, and the same sentence for a `fluxObjective`, a `geneProductRef` and a
    //  `geneProduct`) - so the Core `id` and `name` are *not* permitted on any of them and the rows
    //  are written out by hand rather than built from [`extended_sbase_attributes!`]. A row built
    //  from the macro leaves those four rules with nothing to report: the whitelist check is what
    //  reports a Core attribute the sentence refuses, and the two names the sentence refuses are
    //  exactly the two the macro grants.
    "objective" => &["metaid", "sboTerm", "fbc:id", "fbc:type", "fbc:name"],
    "listOfFluxObjectives" => ALLOWED_SBASE_ATTRIBUTES,
    //  Rule `fbc-20205`: a `<listOfFluxBounds>` "may have the optional attributes 'metaid' and
    //  'sboTerm' defined by SBML Level 3 Core. No other attributes from the SBML Level 3 Core
    //  namespace or the Flux Balance Constraints namespace are permitted", so the row is written out
    //  by hand rather than built from `extended_sbase_attributes!`, whose four names include the
    //  core `id` and `name` the sentence refuses. Version 1 and Version 2 documents write the
    //  element; Version 3 retired both it and the rule. The element has no typed class, so the type
    //  check never reaches it and `crate::constraint::validation` is what calls
    //  [`validate_allowed_attributes`](crate::core::validation::type_check) on it.
    "listOfFluxBounds" => &["metaid", "sboTerm"],
    "fluxObjective" => &["metaid", "sboTerm", "fbc:reaction", "fbc:coefficient"],
    //  A `geneProductAssociation` keeps the macro's row: this crate implements no check of its Core
    //  half (`fbc-20801`), so the Core `id` and `name` stay permitted here until that rule lands
    //  (`review-notes.md`'s pass-up #159), and the `KnownDifference` for
    //  `fbc-20801/fbc-20801-fail-01-01` is the record of the current answer.
    "geneProductAssociation" => extended_sbase_attributes!("fbc:id", "fbc:name"),
    "geneProductRef" => &["metaid", "sboTerm", "fbc:id", "fbc:geneProduct"],
    "and" => ALLOWED_SBASE_ATTRIBUTES,
    "or" => ALLOWED_SBASE_ATTRIBUTES,
    "geneProduct" => &[
        "metaid",
        "sboTerm",
        "fbc:id",
        "fbc:label",
        "fbc:name",
        "fbc:associatedSpecies",
    ],
    //qual package
    //  The three containers of a transition state their attribute set in one sentence each, and the
    //  sentence names both namespaces: "A <listOfX> object may have the optional attributes
    //  `metaid` and `sboTerm` defined by SBML Level 3 Core. No other attributes from the SBML
    //  Level 3 Core namespace or the Qualitative Models namespace are permitted on a <listOfX>
    //  object" (`qual-20205` for the species list, `qual-20206` for the transitions, `qual-20410`
    //  for the inputs, `qual-20411` for the outputs and `qual-20412` for the function terms). So no
    //  container of this package is granted a core `id` or `name`, and their rows are written out by
    //  hand rather than built from [`extended_sbase_attributes!`]. The `listOfOutputs` row was
    //  missing entirely until it was measured: the whitelist check returns before it consults
    //  `tag_to_attribute_rule_id` when the element has no row, so `qual-20411` was a rule no
    //  document could trigger.
    //
    //  The *classes* state the same sentence in a rule of their own ("A `QualitativeSpecies` object
    //  may have the optional SBML Level 3 Core attributes `metaid` and `sboTerm`. No other
    //  attributes from the SBML Level 3 Core namespaces are permitted on a `QualitativeSpecies`" -
    //  `qual-20301`, and the same sentence for the other five), so the Core `id` and `name` are not
    //  permitted on any of them and every class row is written out by hand. A row built from
    //  [`extended_sbase_attributes!`] leaves those six rules with nothing to report: the whitelist
    //  check is what reports a Core attribute the sentence refuses, and the two names the sentence
    //  refuses are exactly the two the macro grants.
    "qualitativeSpecies" => &[
        "metaid",
        "sboTerm",
        "qual:id",
        "qual:name",
        "qual:compartment",
        "qual:constant",
        "qual:initialLevel",
        "qual:maxLevel",
    ],
    "listOfQualitativeSpecies" => &["metaid", "sboTerm"],  // 20205
    "listOfTransitions" => &["metaid", "sboTerm"],  // 20206
    "listOfFunctionTerms" => &["metaid", "sboTerm"],  // 20412
    "transition" => &["metaid", "sboTerm", "qual:id", "qual:name"],  // 20401 + 20403
    "listOfInputs" => &["metaid", "sboTerm"],  // 20410
    "listOfOutputs" => &["metaid", "sboTerm"],  // 20411
    "input" => &[
        "metaid",
        "sboTerm",
        "qual:id",
        "qual:name",
        "qual:sign",
        "qual:qualitativeSpecies",
        "qual:transitionEffect",
        "qual:thresholdLevel",
    ],
    "output" => &[
        "metaid",
        "sboTerm",
        "qual:id",
        "qual:name",
        "qual:qualitativeSpecies",
        "qual:transitionEffect",
        "qual:outputLevel",
    ],
    "defaultTerm" => &["metaid", "sboTerm", "qual:resultLevel"],
    //  Rule `qual-20801` is the Core half of a `<functionTerm>`'s attribute set: "A `FunctionTerm`
    //  object may have the optional SBML Level 3 Core attributes `metaid` and `sboTerm`. No other
    //  attributes from the SBML Level 3 Core namespaces are permitted on a `FunctionTerm`." The core
    //  `id` and `name` are therefore not permitted, so the row is written out by hand; the corpus's
    //  `qual-20801-fail-01-01` writes the core `id` and expects this rule. The `defaultTerm` row
    //  above is hand-written for the same reason - rule `qual-20701` states the same sentence for a
    //  `DefaultTerm` - and no corpus document writes a core `id` or `name` on a `defaultTerm`
    //  (0 of 7,825).
    "functionTerm" => &["metaid", "sboTerm", "qual:resultLevel"],
    //comp package
    "modelDefinition" => model_attributes!(),
    "listOfModelDefinitions" => ALLOWED_SBASE_ATTRIBUTES,
    "listOfExternalModelDefinitions" => ALLOWED_SBASE_ATTRIBUTES,
    "externalModelDefinition" => extended_sbase_attributes!("comp:id", "comp:name", "comp:modelRef", "comp:source", "comp:md5"),
    "listOfSubmodels" => ALLOWED_SBASE_ATTRIBUTES,
    "submodel" => extended_sbase_attributes!("comp:id", "comp:name", "comp:modelRef", "comp:timeConversionFactor", "comp:extentConversionFactor"),
    "listOfPorts" => ALLOWED_SBASE_ATTRIBUTES,
    //  `comp-20803` states Port's one-of reference set as `comp:idRef`, `comp:unitRef` and
    //  `comp:metaIdRef` - no `comp:portRef` - but the prose the rule cites (the `SBaseRef` class a
    //  Port derives from) and the release RelaxNG both give a Port a `comp:portRef` as well, so the
    //  rule text diverges from the rest of its own specification. The row follows the prose and the
    //  schema: a `comp:portRef` on a Port is accepted, which is the reading a document conforming
    //  to the schema needs.
    "port" => extended_sbase_attributes!("comp:id", "comp:name", "comp:portRef", "comp:idRef", "comp:unitRef", "comp:metaIdRef"),
    "listOfDeletions" => ALLOWED_SBASE_ATTRIBUTES,
    "deletion" => extended_sbase_attributes!("comp:id", "comp:name", "comp:portRef", "comp:idRef", "comp:unitRef", "comp:metaIdRef"),
    "listOfReplacedElements" => ALLOWED_SBASE_ATTRIBUTES,
    "replacedElement" => extended_sbase_attributes!("comp:portRef", "comp:idRef", "comp:unitRef", "comp:metaIdRef", "comp:submodelRef", "comp:deletion", "comp:conversionFactor"),
    "replacedBy" => extended_sbase_attributes!("comp:portRef", "comp:idRef", "comp:unitRef", "comp:metaIdRef", "comp:submodelRef"),
    "sBaseRef" => extended_sbase_attributes!("comp:portRef", "comp:idRef", "comp:unitRef", "comp:metaIdRef"),
    //groups package
    //  A container of the package permits only the two core attributes the package's rules name:
    //  `metaid` and `sboTerm`. It carries no core `id` or `name` (its identifier, where it has one,
    //  is `groups:id`), which is why the row is written out rather than built from
    //  `extended_sbase_attributes!`, whose first four entries are the two core attributes this class
    //  does *not* permit.
    "listOfGroups" => &["metaid", "sboTerm"],
    //  A `group` states its own attributes in `groups:kind`, `groups:id` and `groups:name`; the core
    //  half is the same two attributes as the container's (rule `groups-20301`).
    "group" => &["metaid", "sboTerm", "groups:id", "groups:name", "groups:kind"],
    "listOfMembers" => &["metaid", "sboTerm", "groups:id", "groups:name"],
    "member" => &[
        "metaid",
        "sboTerm",
        "groups:id",
        "groups:name",
        "groups:idRef",
        "groups:metaIdRef",
    ],
    //req package
    //  The container permits the two core attributes and nothing of the package (rule `req-20103`);
    //  a `changedMath` permits the four attributes the package defines (rule `req-20203`) and the same
    //  two core ones (rule `req-20201`). The rows list the package attributes as well even though the
    //  permitted-attribute check only consults the unprefixed names: the table is the crate's
    //  statement of what an element permits, and a row that listed two of six attributes would be
    //  read as a claim.
    "listOfChangedMaths" => &["metaid", "sboTerm"],
    "changedMath" => &[
        "metaid",
        "sboTerm",
        "req:id",
        "req:name",
        "req:changedBy",
        "req:viableWithoutChange",
    ],
    //multi package
    //  Every class of the package is an `SBase`, so `metaid` and `sboTerm` are permitted
    //  everywhere, and no class carries a core `id` or `name`: the package's own `multi:id` and
    //  `multi:name` are the identifiers of these elements. The containers therefore permit the two
    //  core attributes and nothing of the package, which the rows below state (rules `multi-20203`,
    //  `multi-20408`, `multi-20411`, `multi-20414`, `multi-20417`, `multi-20606`, `multi-21204`,
    //  `multi-21206`, `multi-21409`, `multi-21802`).
    "listOfSpeciesTypes" => &["metaid", "sboTerm"],
    "speciesType" => &["metaid", "sboTerm", "multi:id", "multi:name", "multi:compartment"],
    //  A binding site declares the same attributes as any other species type; the class differs in
    //  what it may contain, which rule `multi-20501` states and `crate::multi::validation` checks.
    "bindingSiteSpeciesType" => &["metaid", "sboTerm", "multi:id", "multi:name", "multi:compartment"],
    "listOfSpeciesFeatureTypes" => &["metaid", "sboTerm"],
    "speciesFeatureType" => &["metaid", "sboTerm", "multi:id", "multi:name", "multi:occur"],
    "listOfPossibleSpeciesFeatureValues" => &["metaid", "sboTerm"],
    "possibleSpeciesFeatureValue" => &["metaid", "sboTerm", "multi:id", "multi:name", "multi:numericValue"],
    "listOfSpeciesTypeInstances" => &["metaid", "sboTerm"],
    "speciesTypeInstance" => &["metaid", "sboTerm", "multi:id", "multi:name", "multi:speciesType", "multi:compartmentReference"],
    "listOfSpeciesTypeComponentIndexes" => &["metaid", "sboTerm"],
    "speciesTypeComponentIndex" => &["metaid", "sboTerm", "multi:id", "multi:name", "multi:component", "multi:identifyingParent"],
    "listOfInSpeciesTypeBonds" => &["metaid", "sboTerm"],
    "inSpeciesTypeBond" => &["metaid", "sboTerm", "multi:id", "multi:name", "multi:bindingSite1", "multi:bindingSite2"],
    "listOfOutwardBindingSites" => &["metaid", "sboTerm"],
    "outwardBindingSite" => &["metaid", "sboTerm", "multi:id", "multi:name", "multi:bindingStatus", "multi:component"],
    "listOfSpeciesFeatures" => &["metaid", "sboTerm"],
    "subListOfSpeciesFeatures" => &["metaid", "sboTerm", "multi:id", "multi:name", "multi:component", "multi:relation"],
    "speciesFeature" => &["metaid", "sboTerm", "multi:id", "multi:name", "multi:speciesFeatureType", "multi:occur", "multi:component"],
    "listOfSpeciesFeatureValues" => &["metaid", "sboTerm"],
    "speciesFeatureValue" => &["metaid", "sboTerm", "multi:value"],
    "listOfCompartmentReferences" => &["metaid", "sboTerm"],
    "compartmentReference" => &["metaid", "sboTerm", "multi:id", "multi:name", "multi:compartment"],
    "listOfSpeciesTypeComponentMapsInProduct" => &["metaid", "sboTerm"],
    "speciesTypeComponentMapInProduct" => &["metaid", "sboTerm", "multi:id", "multi:name", "multi:reactant", "multi:reactantComponent", "multi:productComponent"],
    //  An intra species reaction has the content model of a reaction (the package says the class
    //  "inherits the Reaction class"), including the flux bounds FBC adds to every reaction.
    "intraSpeciesReaction" => extended_sbase_attributes!("reversible", "compartment", "fbc:lowerFluxBound", "fbc:upperFluxBound"),
    //distrib package
    //  Every class of the package is an `SBase`, so `metaid` and `sboTerm` are permitted everywhere, and
    //  no class carries a core `id` or `name`: the package's own `distrib:id` and `distrib:name` are
    //  the identifiers of these elements (the package exists for Level 3 Version 1 and Version 2
    //  alike). The rows state the attribute sets of rules `distrib-20203`, `20301`, `20303`, `20311`,
    //  `20312`, `20401`, `20404`, `20501` and `20503`; the two schema-generation elements have no
    //  package rule at all, so their rows are the schema's content model and nothing more.
    //
    //  `listOfUncertainties` carries the two identifiers as well, and no rule of this table grants
    //  them: `distrib-20203` is about the *Core* namespaces ("no other attributes from the SBML
    //  Level 3 Core namespaces are permitted"), and rule `distrib-10301` names the class when it
    //  says that "the `distrib:id` attribute of every `ListOfUncertainties`, `Uncertainty`,
    //  `UncertParameter` and `UncertSpan` is added to the general SId namespace of the Model". The
    //  row and the `PACKAGE_ATTRIBUTE_RULES` row of `distrib-20203` therefore both permit them,
    //  which is what makes a release-legal `<distrib:listOfUncertainties distrib:id="…"
    //  distrib:name="…">` report nothing (see `crate::distrib`).
    "listOfUncertainties" => &["metaid", "sboTerm", "distrib:id", "distrib:name"],
    //  No core `id` or `name`: rule `distrib-20401` permits the two core attributes `metaid` and
    //  `sboTerm` and nothing else of the core, so the row is written out rather than built from
    //  `extended_sbase_attributes!`, whose first two entries are the two names this class does not
    //  permit.
    "uncertainty" => &["metaid", "sboTerm", "distrib:id", "distrib:name"],
    "uncertParameter" => &[
        "metaid",
        "sboTerm",
        "distrib:id",
        "distrib:name",
        "distrib:type",
        "distrib:value",
        "distrib:var",
        "distrib:units",
        "distrib:definitionURL",
    ],
    "uncertSpan" => &[
        "metaid",
        "sboTerm",
        "distrib:id",
        "distrib:name",
        "distrib:type",
        "distrib:value",
        "distrib:var",
        "distrib:units",
        "distrib:definitionURL",
        "distrib:valueLower",
        "distrib:valueUpper",
        "distrib:varLower",
        "distrib:varUpper",
    ],
    "listOfUncertParameters" => &["metaid", "sboTerm", "distrib:id", "distrib:name"],
    "drawFromDistribution" => ALLOWED_SBASE_ATTRIBUTES,
    "distribInput" => extended_sbase_attributes!("distrib:id", "distrib:name", "distrib:index"),
    "listOfDistribInputs" => ALLOWED_SBASE_ATTRIBUTES,
    //dyn package
    //  The four classes of the package, written out rather than built from the macro for the reason
    //  the Distributions rows are: a `dynElement` and a `spatialComponent` permit no core `id` or
    //  `name` (rules `dyn-20301` and `dyn-20502` grant `metaid` and `sboTerm` only, and the
    //  package's own identifiers are `dyn:id` and `dyn:name`), and the two containers permit the
    //  same two core attributes (rules `dyn-20206` and `dyn-20404`).
    //
    //  `dyn:cboTerm` is absent from every row of this table on purpose: the extended `SBase` class
    //  permits it on every object, and an attribute in a package namespace is not checked against
    //  this table at all (the type check skips a prefixed attribute before the whitelist test). What
    //  states the permission is the specification (`comp-20101`) and, for the classes of this
    //  package, the `cboTerm` entry of their `PACKAGE_ATTRIBUTE_RULES` rows. `crate::dyn` says so.
    "listOfDynElements" => &["metaid", "sboTerm"],
    "dynElement" => &["metaid", "sboTerm", "dyn:id", "dyn:name", "dyn:idRef", "dyn:metaIdRef"],
    "listOfSpatialComponents" => &["metaid", "sboTerm"],
    "spatialComponent" => &["metaid", "sboTerm", "dyn:id", "dyn:name", "dyn:spatialIndex", "dyn:variable"],
    //arrays package
    //  The four classes of the package. The two containers permit the two core attributes and nothing
    //  else (rules `arrays-20105` and `arrays-20113`), and the two items permit `metaid` and `sboTerm`
    //  beside the attributes the package defines (rules `arrays-20201` and `arrays-20301`), so the rows
    //  are written out rather than built from the macro: the package's own `arrays:id` and `arrays:name`
    //  are the identifiers of these elements, and no rule of the package grants the core `id` or `name`.
    "listOfDimensions" => &["metaid", "sboTerm"],
    "dimension" => &["metaid", "sboTerm", "arrays:id", "arrays:name", "arrays:size", "arrays:arrayDimension"],
    "listOfIndices" => &["metaid", "sboTerm"],
    "index" => &["metaid", "sboTerm", "arrays:id", "arrays:name", "arrays:arrayDimension", "arrays:referencedAttribute"],
};

// The value of a `<String>` attribute is whatever the document writes, so no type row states one;
// the table types only the attributes whose values have a lexical space.
pub(crate) const ATTRIBUTE_TYPES: Map<&str, &[(&str, &str)]> = phf_map! {
    //distrib package
    //  The draft schema's `distrib:index` is a non-negative integer and no rule of the package
    //  states its type, so the row is what reports a value that does not parse: the document pass
    //  runs the type check over the elements of this package (`crate::distrib::validation`), and the
    //  report is the crate's own sanity check. Every other attribute of the package is typed by a
    //  row of `constants::package_value_rules`, which reports it under the specification's rule.
    "distribInput" => &[("distrib:index", "positive_int")],
    "sbml" => &[
        ("level", "positive_int"),
        ("version", "positive_int"),
        ("comp:required", "boolean"),
        ("groups:required", "boolean"),
        ("multi:required", "boolean"),
        // Required Elements states no rule about the *type* of its `required` attribute (rule
        // `req-10103` is about its value), so the row is here for the type check alone: a value that
        // is not a boolean is reported as the library's `SANITY_CHECK` lint, not under a rule of the
        // package. See `crate::req` for the whole of the treatment.
        ("req:required", "boolean"),
        // Distributions states two rules about its `required` attribute, and both are rows of the
        // value-rule table (`distrib-20102` for the type, `distrib-20103` for the value); the type row
        // here is what reports a value that is not a boolean at all when the other rows are not
        // consulted. See `crate::distrib`.
        ("distrib:required", "boolean"),
    ],
    "model" => &[("fbc:strict", "boolean")],
    //  `kind` is the one attribute of the core table whose type is a *closed set of tokens* rather
    //  than a lexical space: rule `20410` enumerates the base units it may name. The type check
    //  reads it as `base_unit` (`crate::core::validation::type_check`), and the tokens a published
    //  version adds to or takes out of that set are a version delta
    //  (`crate::constants::deltas::ATTRIBUTE_VALUE_DELTAS`): Level 2 Version 1 has `Celsius` and no
    //  `avogadro`, and Level 2 Version 2 to Version 5 have neither.
    "unit" => &[("kind", "base_unit"), ("exponent", "double"), ("scale", "int"), ("multiplier", "double")],
    "compartment" => &[("spatialDimensions", "double"), ("size", "double"), ("constant", "boolean"), ("multi:isType", "boolean")],
    //  The core `charge` is not here: it is a Level 2 attribute (`species@charge`, deprecated in
    //  Level 2 Version 2 and absent from Level 3), so the type belongs to a version delta rather
    //  than to a base row. See `ATTRIBUTE_TYPE_DELTAS`.
    //
    //  `fbc:charge` is, and it is the row whose type differs between the published versions of the
    //  package: Flux Balance Constraints Version 1 and Version 2 state an *integer*
    //  (`fbc-20302`) and Version 3 a `double` (`fbc-20304`, whose appendix retires 20302). The
    //  table states the wider of the two, so no value the integer rule admits is reported here; the
    //  Version 3 rule is the one the crate checks, and `constants::package_value_rules` says which
    //  published versions it reaches. The document's own package version decides whether this typed
    //  read happens at all (`namespace_is_live`), exactly as for every other package row.
    "species" => &[("initialAmount", "double"), ("initialConcentration", "double"), ("hasOnlySubstanceUnits", "boolean"), ("boundaryCondition", "boolean"), ("constant", "boolean"), ("fbc:charge", "double")],
    "parameter" => &[("value", "double"), ("constant", "boolean")],
    //  `lowerFluxBound` and `upperFluxBound` are attributes of the *Flux Balance Constraints*
    //  package; the rows for them here spelled them without a prefix, so they could never match an
    //  attribute a document writes. The package's own value rules report a bad `fbc:lowerFluxBound`
    //  (`fbc-20703`).
    "reaction" => &[("reversible", "boolean"), ("multi:isIntraSpeciesReaction", "boolean")],
    "speciesReference" => &[("stoichiometry", "double"), ("constant", "boolean")],
    "localParameter" => &[("value", "double")],
    "event" => &[("useValuesFromTriggerTime", "boolean")],
    "trigger" => &[("initialValue", "boolean"), ("persistent", "boolean")],
    //fbc package
    "objective" => &[("fbc:id", "sid"), ("fbc:type", "fbc_type")],
    "listOfObjectives" => &[("fbc:activeObjective", "sid")],
    "fluxObjective" => &[("fbc:reaction", "sid"), ("fbc:coefficient", "double")],
    "geneProductAssociation" => &[("fbc:id", "sid")],
    "geneProductRef" => &[("fbc:id", "sid"), ("fbc:geneProduct", "sid")],
    //  The `SId` attribute of the class is `fbc:associatedSpecies` (rule `fbc-21203` names it as the
    //  fourth attribute of a GeneProduct); the row named `fbc:geneProduct` here, which is the
    //  reference attribute of a *geneProductRef* and no attribute a document writes on a
    //  `geneProduct`, so a malformed `fbc:associatedSpecies` was read by nothing at all.
    "geneProduct" => &[("fbc:id", "sid"), ("fbc:associatedSpecies", "sid")],
    //qual package
    "qualitativeSpecies" => &[("qual:id", "sid"), ("qual:compartment", "sid"), ("qual:constant", "boolean"), ("qual:initialLevel", "positive_int"), ("qual:maxLevel", "positive_int")],
    "input" => &[("qual:id", "sid"), ("qual:sign", "sign"), ("qual:qualitativeSpecies", "sid"), ("qual:transitionEffect", "input_effect"), ("qual:thresholdLevel", "positive_int")],
    "output" => &[("qual:id", "sid"), ("qual:qualitativeSpecies", "sid"), ("qual:transitionEffect", "output_effect"), ("qual:outputLevel", "positive_int")],
    "defaultTerm" => &[("qual:resultLevel", "positive_int")],
    "functionTerm" => &[("qual:resultLevel", "positive_int")],
    //layout package
    "position" => &[("layout:x", "double"), ("layout:y", "double"), ("layout:z", "double")],
    "dimensions" => &[("layout:width", "double"), ("layout:height", "double"), ("layout:depth", "double")],
    //comp package
    //  `comp:portRef` and `comp:idRef` are the two attributes whose *syntax* this crate has a value
    //  type for: both are `SId`-shaped (`PortSIdRef` and `SIdRef` are defined by the package as
    //  `SId`). `comp:unitRef` is a `UnitSIdRef` and `comp:metaIdRef` an XML `ID`; the type check of
    //  this crate has no registered name for either, so the two are absent here rather than mapped
    //  to an approximation (`"sid"` for both would accept a value the specification refuses).
    "modelDefinition" => &[("fbc:strict", "boolean")],
    "externalModelDefinition" => &[("comp:id", "sid"), ("comp:modelRef", "sid")],
    "submodel" => &[("comp:id", "sid"), ("comp:modelRef", "sid"), ("comp:timeConversionFactor", "sid"), ("comp:extentConversionFactor", "sid")],
    "port" => &[("comp:id", "sid"), ("comp:portRef", "sid"), ("comp:idRef", "sid")],
    "deletion" => &[("comp:id", "sid"), ("comp:portRef", "sid"), ("comp:idRef", "sid")],
    "replacedElement" => &[("comp:portRef", "sid"), ("comp:idRef", "sid"), ("comp:submodelRef", "sid"), ("comp:deletion", "sid"), ("comp:conversionFactor", "sid")],
    "replacedBy" => &[("comp:portRef", "sid"), ("comp:idRef", "sid"), ("comp:submodelRef", "sid")],
    "sBaseRef" => &[("comp:portRef", "sid"), ("comp:idRef", "sid")],
    //groups package
    //  `groups:kind` is the package's own enumeration (`GroupKind`); `groups:id` and `groups:idRef`
    //  are `SId`-shaped (`SIdRef` is a restriction of `SId`), and `groups:metaIdRef` is an XML
    //  `IDREF`, whose lexical space is the `Name` the crate's `MetaId` read accepts. The reads are
    //  the type check's second opinion: the value-rule table reports the rule of each of these
    //  attributes, so a value that does not parse is reported there and not as a sanity check.
    "group" => &[("groups:id", "sid"), ("groups:kind", "group_kind")],
    "listOfMembers" => &[("groups:id", "sid")],
    "member" => &[("groups:id", "sid"), ("groups:idRef", "sid")],
    //req package
    //  These rows are the table's record of the element, not the live check: the type check never
    //  visits a req element (no typed walk reaches one), so `req-10202` and `req-10205` are reported
    //  by the value-rule rows of `constants::package_value_rules`, which the document pass applies to
    //  every element. The rows are here because the table is the crate's one statement of what an
    //  element's attributes are, and a reader who comes from a core element expects to find them.
    //  `req:changedBy` is an `xs:string` in the schema and a URL by intent, so it has no type row:
    //  the value rule that states the URL space is `req-20204`.
    "changedMath" => &[("req:id", "sid"), ("req:viableWithoutChange", "boolean")],
    //multi package
    //  The rows are the type check's second opinion for the attributes whose type the crate has a
    //  reader for. Every `SIdRef` attribute of the package is a `multi:id`-shaped value (the
    //  specification defines `SIdRef` as a restriction of `SId`), so the read is the `sid` one; the
    //  value-rule table of `constants::package_value_rules` states the rule of each of them, and a
    //  value that does not parse is reported there rather than as `SANITY_CHECK`.
    "speciesType" => &[("multi:id", "sid")],
    "bindingSiteSpeciesType" => &[("multi:id", "sid")],
    "speciesFeatureType" => &[("multi:id", "sid"), ("multi:occur", "positive_int")],
    "possibleSpeciesFeatureValue" => &[("multi:id", "sid")],
    "speciesTypeInstance" => &[("multi:id", "sid")],
    "speciesTypeComponentIndex" => &[("multi:id", "sid")],
    "inSpeciesTypeBond" => &[("multi:id", "sid")],
    "outwardBindingSite" => &[("multi:id", "sid"), ("multi:bindingStatus", "binding_status")],
    "speciesFeature" => &[("multi:id", "sid"), ("multi:occur", "positive_int")],
    "subListOfSpeciesFeatures" => &[("multi:id", "sid"), ("multi:relation", "relation")],
    "compartmentReference" => &[("multi:id", "sid")],
    "speciesTypeComponentMapInProduct" => &[("multi:id", "sid")],
};

/// The attributes each element *must* carry, by local element name.
///
/// A row lists only the names the specification makes required — everything else in
/// [`ALLOWED_ATTRIBUTES`] is optional. The check that reads this table is the presence half of the
/// required-attribute rules, reported under the rule of the element (`20515` for a compartment);
/// the requirement a version takes away (Level 2 makes most of them optional with a default) is a
/// row of [`crate::constants::deltas::REQUIRED_ATTRIBUTE_DELTAS`], and a default the version gives
/// to the attribute it makes optional is a row of
/// [`crate::constants::deltas::ATTRIBUTE_DEFAULTS`].
pub(crate) const REQUIRED_ATTRIBUTES: Map<&str, &[&str]> = phf_map! {
    //  `multi:required` is *not* a row here, for the reason comp's `comp:required` is not: whether a
    //  document that uses the package must carry the attribute is rule `multi-20101`, and a
    //  document's *declaration* is what this crate reads to decide whether the package is used at
    //  all, so a requirement in this table could never fire on the document that breaks it. The
    //  package's own pass owns the rule, as `crate::comp` and `crate::groups` own theirs.
    "sbml" => &["level", "version"],
    "model" => &["fbc:strict"],
    "listOfFunctionDefinitions" => &[],
    "functionDefinition" => &["id"],
    "listOfUnitDefinitions" => &[],
    "unitDefinition" => &["id"],
    "listOfUnits" => &[],
    "unit" => &["kind", "exponent", "scale", "multiplier"],
    "listOfCompartments" => &[],
    //  `multi:isType` is required of every compartment of a document that declares the multi package
    //  (rule `multi-20303`); the requirement is skipped for a document that does not declare it.
    "compartment" => &["id", "constant", "multi:isType"],
    "listOfSpecies" => &[],
    "species" => &["id", "compartment", "hasOnlySubstanceUnits", "boundaryCondition", "constant"],
    "listOfParameters" => &[],
    "parameter" => &["id", "constant"],
    "listOfInitialAssignments" => &[],
    "initialAssignment" => &["symbol"],
    "listOfRules" => &[],
    "algebraicRule" => &[],
    "assignmentRule" => &["variable"],
    "rateRule" => &["variable"],
    "listOfConstraints" => &[],
    "constraint" => &[],
    "listOfReactions" => &[],
    "reaction" => &["id", "reversible"],
    "listOfReactants" => &[],
    "listOfProducts" => &[],
    "speciesReference" => &["constant", "species"],
    "listOfModifiers" => &[],
    "modifierSpeciesReference" => &["species"],
    "kineticLaw" => &[],
    "listOfLocalParameters" => &[],
    "localParameter" => &["id"],
    "listOfEvents" => &[],
    "event" => &["useValuesFromTriggerTime"],
    "trigger" => &["initialValue", "persistent"],
    "priority" => &[],
    "delay" => &[],
    "listOfEventAssignments" => &[],
    "eventAssignment" => &["variable"],
    //layout package
    "layout" => &["layout:id"],
    "listOfLayouts" => &[],
    "graphicalObject" => &["layout:id"],
    "compartmentGlyph" => &["layout:id"],
    "speciesGlyph" => &["layout:id"],
    "reactionGlyph" => &["layout:id"],
    "generalGlyph" => &["layout:id"],
    "textGlyph" => &["layout:id"],
    "speciesReferenceGlyph" => &["layout:id", "layout:speciesGlyph"],
    "referenceGlyph" => &["layout:id", "layout:glyph"],
    "position" => &["layout:x", "layout:y"],
    "start" => &["layout:x", "layout:y"],
    "end" => &["layout:x", "layout:y"],
    "basePoint1" => &["layout:x", "layout:y"],
    "basePoint2" => &["layout:x", "layout:y"],
    "dimensions" => &["layout:width", "layout:height"],
    //fbc package
    "objective" => &["fbc:id", "fbc:type"],
    "fluxObjective" => &["fbc:reaction", "fbc:coefficient"],
    "geneProductRef" => &["fbc:geneProduct"],
    "geneProduct" => &["fbc:id", "fbc:label"],
    //qual package
    "qualitativeSpecies" => &["qual:id", "qual:compartment", "qual:constant"],
    "input" => &["qual:qualitativeSpecies", "qual:transitionEffect"],
    "output" => &["qual:qualitativeSpecies", "qual:transitionEffect"],
    "defaultTerm" => &["qual:resultLevel"],
    "functionTerm" => &["qual:resultLevel"],
    //comp package
    //  A model definition is a model, so it carries the requirement of the model row (`fbc:strict`
    //  is required of every `Model` in FBC Version 2, and the check is skipped for a document that
    //  does not declare FBC). The consequences for the three corpus documents that declare comp and
    //  FBC at once are none today: the type check of a `modelDefinition` runs only once the walk
    //  visits it, which is the rules batch's change.
    "modelDefinition" => &["fbc:strict"],
    //  `comp:id` and `comp:source` are the two required attributes of an `externalModelDefinition`;
    //  `comp:modelRef` decides which model of the referenced file is the definition and is optional
    //  (its absence means "the main model of that file").
    "externalModelDefinition" => &["comp:id", "comp:source"],
    //  `comp:modelRef` is what a submodel instantiates; without it the submodel has no meaning.
    "submodel" => &["comp:id", "comp:modelRef"],
    "port" => &["comp:id"],
    //  `comp:submodelRef` names the submodel whose content is referenced, on both replacement
    //  classes. `comp:portRef`/`comp:idRef`/`comp:unitRef`/`comp:metaIdRef` are *mutually
    //  exclusive* alternatives of `SBaseRef` (`comp-20712`: exactly one, `comp-20713`: at most
    //  one), which a whitelist of required names cannot express; that pair is a rule of the
    //  package, not a table row.
    "replacedElement" => &["comp:submodelRef"],
    "replacedBy" => &["comp:submodelRef"],
    //  Both attributes of a `deletion` are optional, and an `sBaseRef` has none of its own.
    "deletion" => &[],
    "sBaseRef" => &[],
    //groups package
    //  `groups:kind` is what the group *means*; without it a group states no relationship at all
    //  (rule `groups-20303`). `groups:required` is required of a document that uses the package, but
    //  it is not in the row of `<sbml>` above: the requirement belongs to rule `groups-20101`, which
    //  is checked by the package's own pass, and putting it here would report it before the package's
    //  rules run (the same division comp uses for `comp:required`).
    "group" => &["groups:kind"],
    //req package
    //  Both attributes of a `changedMath` are required by rule `req-20203`: what changes the
    //  mathematics, and whether the component is usable without understanding it.
    "changedMath" => &["req:changedBy", "req:viableWithoutChange"],
    //multi package
    //  The required attributes of the package's own classes, each stated by the rule named beside
    //  the row: `multi-20403` (a species type), `multi-20603` (a feature type), `multi-20703` (a
    //  permitted value), `multi-20803` (a component instance), `multi-20903` (a component index),
    //  `multi-21103` (a bond), `multi-21303` (an outward binding site), `multi-21207` (the relation
    //  of a feature group), `multi-21403` (a feature), `multi-21503` (a feature value),
    //  `multi-21903` (a component map) and `multi-22003` (a compartment reference).
    "speciesType" => &["multi:id"],
    "bindingSiteSpeciesType" => &["multi:id"],
    "speciesFeatureType" => &["multi:id", "multi:occur"],
    "possibleSpeciesFeatureValue" => &["multi:id"],
    "speciesTypeInstance" => &["multi:id", "multi:speciesType"],
    "speciesTypeComponentIndex" => &["multi:id", "multi:component"],
    "inSpeciesTypeBond" => &["multi:bindingSite1", "multi:bindingSite2"],
    //  `multi:bindingStatus` is required by rule `multi-21303`, and it is absent from this row on
    //  purpose: the corpus's own pass documents state an outward binding site with a component and
    //  no status (`multi-21213-pass-00-01`, `multi-21305-pass-00-01`), so a check of the requirement
    //  would report two documents the suite expects to pass. The omission is named in
    //  `crate::multi` beside the rules this crate does not check.
    "outwardBindingSite" => &["multi:component"],
    "subListOfSpeciesFeatures" => &["multi:relation"],
    "speciesFeature" => &["multi:speciesFeatureType", "multi:occur"],
    "speciesFeatureValue" => &["multi:value"],
    "speciesTypeComponentMapInProduct" => &["multi:reactant", "multi:reactantComponent", "multi:productComponent"],
    "compartmentReference" => &["multi:compartment"],
    //distrib package
    //  The required attribute of each statistic class (rules `distrib-20303` and `distrib-20503`), and
    //  the one required attribute of the draft schema's `distribInput`, for which the package
    //  states no rule: a missing `distrib:index` is reported by the crate's own sanity check, because
    //  no specification rule names it.
    "uncertParameter" => &["distrib:type"],
    "uncertSpan" => &["distrib:type"],
    "distribInput" => &["distrib:index"],
    //dyn package
    //  Rule `dyn-20501`: "A SpatialComponent object must have the attributes dyn:spatialIndex and
    //  dyn:variable because they are required". The two are in the package namespace, so this row is
    //  the only presence check there is: the type check consults it when the package's document pass
    //  runs the type check over the element (`crate::dyn::validation`), and reports the missing one
    //  under `dyn-20501` through `tag_to_attribute_rule_id`.
    "spatialComponent" => &["dyn:spatialIndex", "dyn:variable"],
    //arrays package
    //  Rule `arrays-20202` for a dimension and rule `arrays-20302` for an index: each class must have
    //  its two package attributes. As with the other packages, the row is the only presence check
    //  there is, and `tag_to_attribute_rule_id` names the rule the missing attribute is reported under
    //  (`arrays-20202`, `arrays-20302`).
    "dimension" => &["arrays:arrayDimension", "arrays:size"],
    "index" => &["arrays:arrayDimension", "arrays:referencedAttribute"],
};

/// The children each element *must* contain when it appears, by local element name.
///
/// The rows are the packages' statements: a container that must not be empty when present (the
/// `listOf*` rows, each with the rule that says so in a comment), and the classes whose shape
/// requires a child (a glyph's bounding box, a function term's `math`). The core states no row
/// of its own: its one container requirement (a Level 3 Version 1 `unitDefinition`'s
/// `listOfUnits` must not be empty when present, rule `20413`, which the Version 2 text removed)
/// is enforced by the unit validator rather than by a row here, and the requirements a *version*
/// adds on top — Level 3 Version 1's `math` children and `model` — are rows of
/// [`crate::constants::deltas::REQUIRED_CHILD_DELTAS`], which the validation layer
/// keeps apart from this table (a row here stops the walk of the element; a version's row is a
/// rule that does not).
pub(crate) const REQUIRED_CHILDREN: Map<&str, &[&str]> = phf_map! {
    "layout" => &["dimensions"],
    "listOfLayouts" => &["layout"],
    "listOfCompartmentGlyphs" => &["compartmentGlyph"],
    "listOfSpeciesGlyphs" => &["speciesGlyph"],
    "listOfReactionGlyphs" => &["reactionGlyph"],
    "listOfTextGlyphs" => &["textGlyph"],
    "reactionGlyph" => &["listOfSpeciesReferenceGlyphs"],
    "listOfSpeciesReferenceGlyphs" => &["speciesReferenceGlyph"],
    "listOfReferenceGlyphs" => &["referenceGlyph"],
    // A glyph that carries its geometry as a bounding box has to have one: the rule of the class
    // says so ("must contain exactly one BoundingBox object"), and the schema agrees (the
    // `graphicalObjectBB` datatype is not optional). The glyph classes whose schema *chooses*
    // between a bounding box and a curve (generalGlyph, reactionGlyph, speciesReferenceGlyph,
    // referenceGlyph) have no such requirement and are absent here.
    "graphicalObject" => &["boundingBox"],
    "textGlyph" => &["boundingBox"],
    "boundingBox" => &["position", "dimensions"],
    "curve" => &["listOfCurveSegments"],
    "listOfCurveSegments" => &["curveSegment"],
    // The required children of a curve segment are not here: the two variants require different
    // points and only the `xsi:type` discriminator says which variant an element is, so the check
    // in `layout::validation::curve` owns them and reports the variant's rule id
    // (`layout-21503` or `layout-21603`) instead of the generic one.
    //fbc package
    "listOfObjectives" => &["objective"],
    "listOfGeneProducts" => &["geneProduct"],
    //  The two halves of the objective's content model, in two rules: `fbc-20506` says the object
    //  "may contain one and only one instance of the ListOfFluxObjectives elements" (the row below,
    //  and the uniqueness row of an objective), and `fbc-20507` says the list "within an Objective
    //  object must not be empty" (the row of the list itself). A list that is present but empty
    //  therefore reports `fbc-20507` on the list, not `fbc-20506` on the objective.
    "objective" => &["listOfFluxObjectives"],
    "listOfFluxObjectives" => &["fluxObjective"],
    //qual package
    "listOfTransitions" => &["transition"],
    "listOfQualitativeSpecies" => &["qualitativeSpecies"],
    "transition" => &["listOfFunctionTerms"],
    "functionTerm" => &["math"],
    "listOfFunctionTerms" => &["defaultTerm"],
    "listOfInputs" => &["input"],
    "listOfOutputs" => &["output"],
    //comp package
    //  Every `listOf*` container of the package that the specification says must not be empty, with
    //  the rule that says so. The check is the one the crate applies to a container's members
    //  (a missing item element of a present container); the rule ids are recorded here because the
    //  report currently falls back to 10102 until the rules batch maps these tags.
    "listOfModelDefinitions" => &["modelDefinition"], // comp-20206
    "listOfExternalModelDefinitions" => &["externalModelDefinition"], // comp-20206
    "listOfSubmodels" => &["submodel"],           // comp-20502
    "listOfPorts" => &["port"],                   // comp-20502
    "listOfDeletions" => &["deletion"],           // comp-20604
    "listOfReplacedElements" => &["replacedElement"], // comp-20104
    //groups package
    //  The two containers of the package that must not be empty when present, with the rule that
    //  says so: a `listOfGroups` of a model and a `listOfMembers` of a group.
    "listOfGroups" => &["group"],          // groups-20202
    "listOfMembers" => &["member"],        // groups-20307
    //req package
    "listOfChangedMaths" => &["changedMath"], // req-20104
    //multi package
    //  Every container of the package that must not be empty, with the rule that says so, plus the
    //  two classes of the package that require a child. Two containers are absent on purpose: a
    //  `listOfSpeciesTypes` may hold a `speciesType` *or* a `bindingSiteSpeciesType` (rule
    //  `multi-20202`) and a `listOfSpeciesFeatures` may hold a `speciesFeature` *or* a
    //  `subListOfSpeciesFeatures` (rule `multi-21203`). This table requires *each* name of a row, so
    //  a row naming one of the two would report a document whose list holds only the other; the
    //  non-emptiness of those two containers is therefore checked by `crate::multi::validation`,
    //  which counts the children of both names.
    "listOfSpeciesFeatureTypes" => &["speciesFeatureType"], // multi-20405
    "listOfSpeciesTypeInstances" => &["speciesTypeInstance"], // multi-20405
    "listOfSpeciesTypeComponentIndexes" => &["speciesTypeComponentIndex"], // multi-20405
    "listOfInSpeciesTypeBonds" => &["inSpeciesTypeBond"], // multi-20405
    "listOfPossibleSpeciesFeatureValues" => &["possibleSpeciesFeatureValue"], // multi-20608
    "speciesFeatureType" => &["listOfPossibleSpeciesFeatureValues"], // multi-20605
    "listOfOutwardBindingSites" => &["outwardBindingSite"], // multi-21203
    "listOfSpeciesFeatureValues" => &["speciesFeatureValue"], // multi-21408
    "listOfCompartmentReferences" => &["compartmentReference"], // multi-20307
    "listOfSpeciesTypeComponentMapsInProduct" => &["speciesTypeComponentMapInProduct"], // multi-21801
    //distrib package
    //  The draft schema makes the input list of a draw a `oneOrMore` container, and no rule of
    //  the package states it, so a present but empty list is reported by the crate's sanity check.
    "listOfDistribInputs" => &["distribInput"],
    //dyn package
    //  Rule `dyn-20402`: the container "is optional, but if present, this container object must not
    //  be empty". The other container of the package has no row: rule `dyn-20204` says a
    //  `listOfDynElements` "may contain 0 or more" objects, and the schema's narrower `oneOrMore` is
    //  not a rule of the appendix.
    "listOfSpatialComponents" => &["spatialComponent"],
    //arrays package
    //  Rule `arrays-20306`: "An Index object must have exactly one MathML math element". The presence
    //  is this row and the uniqueness is the `math` entry of the uniqueness table for the same element.
    "index" => &["math"],
};

/// The children each element permits, by local element name.
///
/// A row is keyed by the child's *local* name alone, so a permission it grants is half of a
/// statement: the namespaces that define an element of that name are the rows of
/// [`crate::constants::child_namespaces`], and the check reads both halves (see
/// [`validate_allowed_children`](crate::core::validation::type_check::validate_allowed_children)).
/// Rows built from [`extended_sbase_children!`] carry the comp, req, distrib and arrays children of
/// `SBase`; the rows written out by hand are the ones the macros cannot express, and each such row's
/// comment says which of the `SBase` children it leaves out and why. The names a version adds to or
/// takes from a row are [`crate::constants::deltas::ALLOWED_CHILD_DELTAS`].
pub(crate) const ALLOWED_CHILDREN: Map<&str, &[&str]> = phf_map! {
    // The SBML container is not derived from `SBase`, so it takes neither comp child; the model and
    // the package's two definition lists are its whole content model.
    "sbml" => &[
        "notes",
        "annotation",
        "model",
        "listOfModelDefinitions",
        "listOfExternalModelDefinitions",
    ],
    "model" => model_children!(),
    "listOfFunctionDefinitions" => extended_sbase_children!("functionDefinition"),
    //  A function definition carries a `math` child, and the draft schema of the Distributions
    //  package adds its `drawFromDistribution` alternative to it: the two are alternatives of the
    //  same content model, and the package states no rule that forbids writing both.
    "functionDefinition" => extended_sbase_children!("math", "drawFromDistribution"),
    "listOfUnitDefinitions" => extended_sbase_children!("unitDefinition"),
    "unitDefinition" => extended_sbase_children!("listOfUnits"),
    "listOfUnits" => extended_sbase_children!("unit"),
    "unit" => ALLOWED_SBASE_CHILDREN,
    "listOfCompartments" => extended_sbase_children!("compartment"),
    //  The multi package adds a list of compartment references and the Dynamic Structures package a
    //  list of spatial components; the core row is otherwise its own.
    "compartment" => extended_sbase_children!("listOfCompartmentReferences", "listOfSpatialComponents"),
    "listOfSpecies" => extended_sbase_children!("species"),
    "species" => extended_sbase_children!("listOfOutwardBindingSites", "listOfSpeciesFeatures"),
    "listOfParameters" => extended_sbase_children!("parameter"),
    "parameter" => ALLOWED_SBASE_CHILDREN,
    "listOfInitialAssignments" => extended_sbase_children!("initialAssignment"),
    "initialAssignment" => extended_sbase_children!("math"),
    "listOfRules" => extended_sbase_children!("algebraicRule", "assignmentRule", "rateRule"),
    "algebraicRule" => extended_sbase_children!("math"),
    "assignmentRule" => extended_sbase_children!("math"),
    "rateRule" => extended_sbase_children!("math"),
    "listOfConstraints" => extended_sbase_children!("constraint"),
    "constraint" => extended_sbase_children!("math", "message"),
    //  The multi package adds a second item element to this list: a reaction that happens inside a
    //  species (`multi-21601`, `multi-21602` are its content-model rules).
    "listOfReactions" => extended_sbase_children!("reaction", "intraSpeciesReaction"),
    "reaction" => extended_sbase_children!("listOfReactants", "listOfProducts", "listOfModifiers", "kineticLaw", "geneProductAssociation"),
    "listOfReactants" => extended_sbase_children!("speciesReference"),
    "listOfProducts" => extended_sbase_children!("speciesReference"),
    "speciesReference" => extended_sbase_children!("listOfSpeciesTypeComponentMapsInProduct"),
    "listOfModifiers" => extended_sbase_children!("modifierSpeciesReference"),
    "modifierSpeciesReference" => ALLOWED_SBASE_CHILDREN,
    "kineticLaw" => extended_sbase_children!("math", "listOfLocalParameters"),
    "listOfLocalParameters" => extended_sbase_children!("localParameter"),
    "localParameter" => ALLOWED_SBASE_CHILDREN,
    "listOfEvents" => extended_sbase_children!("event"),
    //  A Dynamic Structures event also carries the objects it applies to. Rule `dyn-20203` makes the
    //  container unique, which is the row of the uniqueness table; this row permits it.
    "event" => extended_sbase_children!("trigger", "priority", "delay", "listOfEventAssignments", "listOfDynElements"),
    "trigger" => extended_sbase_children!("math"),
    "priority" => extended_sbase_children!("math"),
    "delay" => extended_sbase_children!("math"),
    "listOfEventAssignments" => extended_sbase_children!("eventAssignment"),
    "eventAssignment" => extended_sbase_children!("math"),
    //layout package
    "layout" => extended_sbase_children!("listOfCompartmentGlyphs", "listOfSpeciesGlyphs", "listOfReactionGlyphs", "listOfTextGlyphs", "listOfAdditionalGraphicalObjects", "dimensions"),
    "listOfLayouts" => extended_sbase_children!("layout"),
    "listOfCompartmentGlyphs" => extended_sbase_children!("compartmentGlyph"),
    "listOfSpeciesGlyphs" => extended_sbase_children!("speciesGlyph"),
    "listOfReactionGlyphs" => extended_sbase_children!("reactionGlyph"),
    "listOfAdditionalGraphicalObjects" => extended_sbase_children!("graphicalObject", "generalGlyph"),
    "listOfTextGlyphs" => extended_sbase_children!("textGlyph"),
    "graphicalObject" => extended_sbase_children!("boundingBox"),
    "compartmentGlyph" => extended_sbase_children!("boundingBox"),
    "speciesGlyph" => extended_sbase_children!("boundingBox"),
    "reactionGlyph" => extended_sbase_children!("boundingBox", "curve", "listOfSpeciesReferenceGlyphs"),
    "listOfSpeciesReferenceGlyphs" => extended_sbase_children!("speciesReferenceGlyph"),
    "generalGlyph" => extended_sbase_children!("curve", "listOfReferenceGlyphs", "listOfSubGlyphs", "boundingBox"),
    "listOfReferenceGlyphs" => extended_sbase_children!("referenceGlyph"),
    "textGlyph" => extended_sbase_children!("boundingBox"),
    "speciesReferenceGlyph" => extended_sbase_children!("curve", "boundingBox"),
    // Layout 21103: "There may be at most one instance of an BoundingBox and Curve object on a
    // ReferenceGlyph." The Curve name is also in the unique-children row below, which is what
    // makes it "at most one" rather than "any number".
    "referenceGlyph" => extended_sbase_children!("boundingBox", "curve"),
    // Layout 20812: "A ListOfSubGlyphs object may only contain CompartmentGlyph, SpeciesGlyph,
    // ReactionGlyph, GeneralGlyph, GraphicalObject, TextGlyph, SpeciesReferenceGlyph and
    // ReferenceGlyph objects."
    "listOfSubGlyphs" => extended_sbase_children!(
        "compartmentGlyph",
        "speciesGlyph",
        "reactionGlyph",
        "generalGlyph",
        "graphicalObject",
        "textGlyph",
        "speciesReferenceGlyph",
        "referenceGlyph"
    ),
    "position" => ALLOWED_SBASE_CHILDREN,
    "start" => ALLOWED_SBASE_CHILDREN,
    "end" => ALLOWED_SBASE_CHILDREN,
    "basePoint1" => ALLOWED_SBASE_CHILDREN,
    "basePoint2" => ALLOWED_SBASE_CHILDREN,
    "boundingBox" => extended_sbase_children!("position", "dimensions"),
    "curve" => extended_sbase_children!("listOfCurveSegments"),
    "listOfCurveSegments" => extended_sbase_children!("curveSegment"),
    "curveSegment" => extended_sbase_children!("start", "basePoint1", "basePoint2", "end"),
    "dimensions" => ALLOWED_SBASE_CHILDREN,
    //distrib package
    //  The item elements of the two release containers, the children of the three classes, and the
    //  two schema-generation elements. The `listOfUncertainties` row is written with the item it
    //  holds and the macro carries the rest: a container of the package is an `SBase` as well, so it
    //  may carry the comp and req children like any other object, and the macro is how every row of
    //  this table says so.
    "listOfUncertainties" => extended_sbase_children!("uncertainty"),
    //  A `uncertainty` holds its measures in either of the two shapes (`crate::distrib` states both),
    //  and no other element of the package. The two nested children are the shapes; the items
    //  themselves repeat, which is a property of the uniqueness table below.
    "uncertainty" => extended_sbase_children!(
        "uncertParameter",
        "uncertSpan",
        "listOfUncertParameters"
    ),
    //  A statistic may carry the MathML formula of its distribution and a nested parameter list; both
    //  are permitted here and forbidden by a rule for the kinds that may not have them
    //  (`distrib-20353` and `distrib-20554`), because the class of the element does not decide it.
    "uncertParameter" => extended_sbase_children!("math", "listOfUncertParameters"),
    "uncertSpan" => extended_sbase_children!("math", "listOfUncertParameters"),
    "listOfUncertParameters" => extended_sbase_children!("uncertParameter", "uncertSpan"),
    //  The draft schema: a `drawFromDistribution` holds its inputs and the UncertML payload, and
    //  the payload is a foreign vocabulary that this table does not describe (the check skips a child
    //  of an unmodelled namespace), so the row is the container and nothing else.
    "drawFromDistribution" => extended_sbase_children!("listOfDistribInputs"),
    "distribInput" => ALLOWED_SBASE_CHILDREN,
    "listOfDistribInputs" => extended_sbase_children!("distribInput"),
    //dyn package
    //  One row per class. Rule `dyn-20205` is the container's content model ("may only contain
    //  DynElement objects") and rule `dyn-20403` the spatial one; for the two leaf classes the
    //  appendix states the core half only (`dyn-20303`, `dyn-20503`), which is why their rows are the
    //  `SBase` payloads and nothing else and `crate::dyn` says which rule a stray `dyn:` child is
    //  reported under (core 10102). A `listOfDynElements` is not required to hold anything: the
    //  schema writes `oneOrMore`, rule `dyn-20204` writes "0 or more", and the crate follows the
    //  rule.
    "listOfDynElements" => extended_sbase_children!("dynElement"),
    "dynElement" => ALLOWED_SBASE_CHILDREN,
    "listOfSpatialComponents" => extended_sbase_children!("spatialComponent"),
    "spatialComponent" => ALLOWED_SBASE_CHILDREN,
    //arrays package
    //  The two containers hold their item and the core payloads (rules `arrays-20102` and
    //  `arrays-20110`), and their rows are written out rather than built from the macro: the macro
    //  carries both container names in every row it builds, because both may hang on any object, and a
    //  container that permits itself would be a content model the specification does not give it. The
    //  two items are `SBase` objects like any other, so their rows come from the macro: a
    //  `listOfDimensions` on `dimension` or `index` is permitted by those rows and reported by rule
    //  `arrays-20108`.
    "listOfDimensions" => &["notes", "annotation", "listOfReplacedElements", "replacedBy", "listOfChangedMaths", "listOfUncertainties", "uncertainty", "dimension"],
    "dimension" => extended_sbase_children!(),
    "listOfIndices" => &["notes", "annotation", "listOfReplacedElements", "replacedBy", "listOfChangedMaths", "listOfUncertainties", "uncertainty", "index"],
    "index" => extended_sbase_children!("math"),
    //fbc package
    "objective" => extended_sbase_children!("listOfFluxObjectives"),
    "listOfFluxObjectives" => extended_sbase_children!("fluxObjective"),
    "listOfObjectives" => extended_sbase_children!("objective"),
    "listOfGeneProducts" => extended_sbase_children!("geneProduct"),
    "fluxObjective" => ALLOWED_SBASE_CHILDREN,
    "geneProductAssociation" => extended_sbase_children!("geneProductRef", "and", "or"),
    "geneProductRef" => ALLOWED_SBASE_CHILDREN,
    "and" => extended_sbase_children!("and", "or", "geneProductRef"),
    "or" => extended_sbase_children!("and", "or", "geneProductRef"),
    "geneProduct" => ALLOWED_SBASE_CHILDREN,
    //qual package
    "listOfTransitions" => extended_sbase_children!("transition"),
    "listOfQualitativeSpecies" => extended_sbase_children!("qualitativeSpecies"),
    "qualitativeSpecies" => ALLOWED_SBASE_CHILDREN,
    "transition" => extended_sbase_children!("listOfInputs", "listOfOutputs", "listOfFunctionTerms"),
    "input" => ALLOWED_SBASE_CHILDREN,
    "output" => ALLOWED_SBASE_CHILDREN,
    "defaultTerm" => ALLOWED_SBASE_CHILDREN,
    "functionTerm" => extended_sbase_children!("math"),
    "listOfFunctionTerms" => extended_sbase_children!("functionTerm", "defaultTerm"),
    "listOfInputs" => extended_sbase_children!("input"),
    "listOfOutputs" => extended_sbase_children!("output"),
    //comp package
    "modelDefinition" => model_children!(),
    "listOfModelDefinitions" => extended_sbase_children!("modelDefinition"),
    "listOfExternalModelDefinitions" => extended_sbase_children!("externalModelDefinition"),
    "externalModelDefinition" => ALLOWED_SBASE_CHILDREN,
    "listOfSubmodels" => extended_sbase_children!("submodel"),
    "submodel" => extended_sbase_children!("listOfDeletions"),
    "listOfPorts" => extended_sbase_children!("port"),
    "port" => extended_sbase_children!("sBaseRef", "sbaseRef"),
    "listOfDeletions" => extended_sbase_children!("deletion"),
    "deletion" => extended_sbase_children!("sBaseRef", "sbaseRef"),
    "listOfReplacedElements" => extended_sbase_children!("replacedElement"),
    "replacedElement" => extended_sbase_children!("sBaseRef", "sbaseRef"),
    "replacedBy" => extended_sbase_children!("sBaseRef", "sbaseRef"),
    //  The recursive child of an `sBaseRef` is another `sBaseRef`. Both spellings are permitted
    //  because both are accepted on the read side; the deprecated lower-case one is rule
    //  `comp-20711`'s subject, which is a consistency warning of the rules batch and not a reason
    //  to report the element under rule 10102 here.
    "sBaseRef" => extended_sbase_children!("sBaseRef", "sbaseRef"),
    //groups package
    "listOfGroups" => extended_sbase_children!("group"),
    "group" => extended_sbase_children!("listOfMembers"),
    "listOfMembers" => extended_sbase_children!("member"),
    "member" => ALLOWED_SBASE_CHILDREN,
    //req package
    //  Written out rather than built from `extended_sbase_children!`, because that macro carries the
    //  `listOfChangedMaths` child of every `SBase`: the container may not hold itself, and a
    //  `changedMath` may hold no `listOfChangedMaths` at all (rule `req-20202`, and the specification
    //  sentence the rule restates). The comp, distrib and arrays children stay, because those
    //  packages extend `SBase` and state no exception for these two elements (the arrays pair is
    //  permitted here and reported by the package's own document pass when the element is one of the
    //  classes rule `arrays-20106` names, which is how every macro-built row behaves).
    "listOfChangedMaths" => &[
        "notes",
        "annotation",
        "listOfReplacedElements",
        "replacedBy",
        "listOfUncertainties",
        "uncertainty",
        "listOfDimensions",
        "listOfIndices",
        "changedMath",
    ],
    "changedMath" => &[
        "notes",
        "annotation",
        "listOfReplacedElements",
        "replacedBy",
        "listOfUncertainties",
        "uncertainty",
        "listOfDimensions",
        "listOfIndices",
    ],
    //multi package
    //  The item element of each container, and the children of the two classes that own a container.
    //  A `bindingSiteSpeciesType` is given the content model of a `speciesType` on purpose: rule
    //  `multi-20501` forbids one of its four lists (`listOfSpeciesTypeInstances`), and the table is
    //  keyed by the parent element alone, so a row that omitted the name would report every stray
    //  child under that rule. The package's own pass reports the one list the class may not have.
    "listOfSpeciesTypes" => extended_sbase_children!("speciesType", "bindingSiteSpeciesType"),
    "speciesType" => extended_sbase_children!(
        "listOfSpeciesFeatureTypes",
        "listOfSpeciesTypeInstances",
        "listOfSpeciesTypeComponentIndexes",
        "listOfInSpeciesTypeBonds"
    ),
    "bindingSiteSpeciesType" => extended_sbase_children!(
        "listOfSpeciesFeatureTypes",
        "listOfSpeciesTypeInstances",
        "listOfSpeciesTypeComponentIndexes",
        "listOfInSpeciesTypeBonds"
    ),
    "listOfSpeciesFeatureTypes" => extended_sbase_children!("speciesFeatureType"),
    "speciesFeatureType" => extended_sbase_children!("listOfPossibleSpeciesFeatureValues"),
    "listOfPossibleSpeciesFeatureValues" => extended_sbase_children!("possibleSpeciesFeatureValue"),
    "possibleSpeciesFeatureValue" => ALLOWED_SBASE_CHILDREN,
    "listOfSpeciesTypeInstances" => extended_sbase_children!("speciesTypeInstance"),
    "speciesTypeInstance" => ALLOWED_SBASE_CHILDREN,
    "listOfSpeciesTypeComponentIndexes" => extended_sbase_children!("speciesTypeComponentIndex"),
    "speciesTypeComponentIndex" => ALLOWED_SBASE_CHILDREN,
    "listOfInSpeciesTypeBonds" => extended_sbase_children!("inSpeciesTypeBond"),
    "inSpeciesTypeBond" => ALLOWED_SBASE_CHILDREN,
    "listOfOutwardBindingSites" => extended_sbase_children!("outwardBindingSite"),
    "outwardBindingSite" => ALLOWED_SBASE_CHILDREN,
    "listOfSpeciesFeatures" => extended_sbase_children!("speciesFeature", "subListOfSpeciesFeatures"),
    "subListOfSpeciesFeatures" => extended_sbase_children!("speciesFeature"),
    "speciesFeature" => extended_sbase_children!("listOfSpeciesFeatureValues"),
    "listOfSpeciesFeatureValues" => extended_sbase_children!("speciesFeatureValue"),
    "speciesFeatureValue" => ALLOWED_SBASE_CHILDREN,
    "listOfCompartmentReferences" => extended_sbase_children!("compartmentReference"),
    "compartmentReference" => ALLOWED_SBASE_CHILDREN,
    "listOfSpeciesTypeComponentMapsInProduct" => extended_sbase_children!(
        "speciesTypeComponentMapInProduct"
    ),
    "speciesTypeComponentMapInProduct" => ALLOWED_SBASE_CHILDREN,
    //  An intra species reaction is a reaction, so its content model is the one of a reaction.
    "intraSpeciesReaction" => extended_sbase_children!(
        "listOfReactants",
        "listOfProducts",
        "listOfModifiers",
        "kineticLaw",
        "geneProductAssociation"
    ),
};

/// This lists the (optional) child elements that must be unique in each SBML Core element.
///
/// For the most part, this is the same as [ALLOWED_CHILDREN], except for lists, where the item
/// elements can obviously repeat.
pub(crate) const UNIQUE_CHILDREN: Map<&str, &[&str]> = phf_map! {
    // The SBML container is not derived from `SBase`, so it takes neither comp child; the model and
    // the package's two definition lists are its whole content model.
    "sbml" => &[
        "notes",
        "annotation",
        "model",
        "listOfModelDefinitions",
        "listOfExternalModelDefinitions",
    ],
    "model" => model_children!(),
    "listOfFunctionDefinitions" => extended_sbase_children!(),
    //  A function definition carries a `math` child, and the draft schema of the Distributions
    //  package adds its `drawFromDistribution` alternative to it: the two are alternatives of the
    //  same content model, and the package states no rule that forbids writing both.
    "functionDefinition" => extended_sbase_children!("math", "drawFromDistribution"),
    "listOfUnitDefinitions" => extended_sbase_children!(),
    "unitDefinition" => extended_sbase_children!("listOfUnits"),
    "listOfUnits" => extended_sbase_children!(),
    "unit" => extended_sbase_children!(),
    "listOfCompartments" => extended_sbase_children!(),
    //  The multi package adds a list of compartment references and the Dynamic Structures package a
    //  list of spatial components; the core row is otherwise its own.
    "compartment" => extended_sbase_children!("listOfCompartmentReferences", "listOfSpatialComponents"),
    "listOfSpecies" => extended_sbase_children!(),
    "species" => extended_sbase_children!("listOfOutwardBindingSites", "listOfSpeciesFeatures"),
    "listOfParameters" => extended_sbase_children!(),
    "parameter" => extended_sbase_children!(),
    "listOfInitialAssignments" => extended_sbase_children!(),
    "initialAssignment" => extended_sbase_children!("math"),
    "listOfRules" => extended_sbase_children!(),
    "algebraicRule" => extended_sbase_children!("math"),
    "assignmentRule" => extended_sbase_children!("math"),
    "rateRule" => extended_sbase_children!("math"),
    "listOfConstraints" => extended_sbase_children!(),
    "constraint" => extended_sbase_children!("math", "message"),
    "listOfReactions" => extended_sbase_children!(),
    "reaction" => extended_sbase_children!("listOfReactants", "listOfProducts", "listOfModifiers", "kineticLaw", "geneProductAssociation"),
    "listOfReactants" => extended_sbase_children!(),
    "listOfProducts" => extended_sbase_children!(),
    "speciesReference" => extended_sbase_children!("listOfSpeciesTypeComponentMapsInProduct"),
    "listOfModifiers" => extended_sbase_children!(),
    "modifierSpeciesReference" => extended_sbase_children!(),
    "kineticLaw" => extended_sbase_children!("math", "listOfLocalParameters"),
    "listOfLocalParameters" => extended_sbase_children!(),
    "localParameter" => extended_sbase_children!(),
    "listOfEvents" => extended_sbase_children!(),
    //  A Dynamic Structures event also carries the objects it applies to. Rule `dyn-20203` makes the
    //  container unique, which is the row of the uniqueness table; this row permits it.
    "event" => extended_sbase_children!("trigger", "priority", "delay", "listOfEventAssignments", "listOfDynElements"),
    "trigger" => extended_sbase_children!("math"),
    "priority" => extended_sbase_children!("math"),
    "delay" => extended_sbase_children!("math"),
    "listOfEventAssignments" => extended_sbase_children!(),
    "eventAssignment" => extended_sbase_children!("math"),
    //distrib package
    //  The container of uncertainties is unique on any object (rule `distrib-20201`), and its row is
    //  written out for the reason the req rows give: the macro carries a single `uncertainty` child,
    //  and an item of *this* container must be allowed to repeat, so the item name may not be in the
    //  row. The arrays pair is in the row like in every macro-built one, because the uniqueness of
    //  the two containers (rules `arrays-20101` and `arrays-20109`) is this table's business; the
    //  classes that may not carry them at all are the document pass's (rule `arrays-20106`). The
    //  other four rows state the uniqueness of the two containers of a statistic (rule
    //  `distrib-20304`) and of the nested list of an uncertainty (rule `distrib-20403`).
    "listOfUncertainties" => &[
        "notes",
        "annotation",
        "listOfReplacedElements",
        "replacedBy",
        "listOfChangedMaths",
        "listOfUncertainties",
        "listOfDimensions",
        "listOfIndices",
    ],
    "uncertainty" => extended_sbase_children!("listOfUncertParameters"),
    "uncertParameter" => extended_sbase_children!("math", "listOfUncertParameters"),
    "uncertSpan" => extended_sbase_children!("math", "listOfUncertParameters"),
    "listOfUncertParameters" => extended_sbase_children!(),
    "drawFromDistribution" => extended_sbase_children!("listOfDistribInputs"),
    "distribInput" => extended_sbase_children!(),
    "listOfDistribInputs" => extended_sbase_children!(),
    //dyn package
    //  Rule `dyn-20203` makes the event's container unique (the `event` row above) and rule
    //  `dyn-20401` the compartment's. The four rows below state that the classes of the package carry
    //  the core payloads and nothing else once each: `dynElement` and `spatialComponent` have no
    //  package child at all (no rule states one), and the items of the two containers repeat, which a
    //  per-name row cannot say.
    "listOfDynElements" => extended_sbase_children!(),
    "dynElement" => extended_sbase_children!(),
    "listOfSpatialComponents" => extended_sbase_children!(),
    "spatialComponent" => extended_sbase_children!(),
    //arrays package
    //  The two containers are unique on **every** object (rules `arrays-20101` and `arrays-20109`),
    //  which `extended_sbase_children!` states for every row it builds: a name appears once in a
    //  uniqueness row, so an object may carry one of each. Their own rows are written out for the
    //  reason the `ALLOWED_CHILDREN` rows are: the macro would let a container contain itself. The item
    //  of each container repeats, so those rows do not name it. An `index` carries the `math` child once
    //  and exactly once (rule `arrays-20306`), which is the `math` entry below.
    "listOfDimensions" => &["notes", "annotation", "listOfReplacedElements", "replacedBy", "listOfChangedMaths", "listOfUncertainties", "uncertainty"],
    "dimension" => extended_sbase_children!(),
    "listOfIndices" => &["notes", "annotation", "listOfReplacedElements", "replacedBy", "listOfChangedMaths", "listOfUncertainties", "uncertainty"],
    "index" => extended_sbase_children!("math"),
    //layout package
    "layout" => extended_sbase_children!("dimensions", "listOfCompartmentGlyphs", "listOfSpeciesGlyphs", "listOfReactionGlyphs", "listOfTextGlyphs", "listOfAdditionalGraphicalObjects"),
    "listOfLayouts" => extended_sbase_children!(),
    "listOfCompartmentGlyphs" => ALLOWED_SBASE_CHILDREN,
    "listOfSpeciesGlyphs" => ALLOWED_SBASE_CHILDREN,
    "listOfReactionGlyphs" => ALLOWED_SBASE_CHILDREN,
    "listOfAdditionalGraphicalObjects" => ALLOWED_SBASE_CHILDREN,
    "listOfTextGlyphs" => ALLOWED_SBASE_CHILDREN,
    "graphicalObject" => extended_sbase_children!("boundingBox"),
    "compartmentGlyph" => extended_sbase_children!("boundingBox"),
    "speciesGlyph" => extended_sbase_children!("boundingBox"),
    "generalGlyph" => extended_sbase_children!("boundingBox", "curve", "listOfReferenceGlyphs", "listOfSubGlyphs"),
    "speciesReferenceGlyph" => extended_sbase_children!("boundingBox", "curve"),
    "referenceGlyph" => extended_sbase_children!("boundingBox", "curve"),
    "reactionGlyph" => extended_sbase_children!("boundingBox", "curve", "listOfSpeciesReferenceGlyphs"),
    "textGlyph" => extended_sbase_children!("boundingBox"),
    "listOfSpeciesReferenceGlyphs" => ALLOWED_SBASE_CHILDREN,
    "listOfReferenceGlyphs" => ALLOWED_SBASE_CHILDREN,
    "listOfSubGlyphs" => ALLOWED_SBASE_CHILDREN,
    "position" => ALLOWED_SBASE_CHILDREN,
    "start" => ALLOWED_SBASE_CHILDREN,
    "end" => ALLOWED_SBASE_CHILDREN,
    "basePoint1" => ALLOWED_SBASE_CHILDREN,
    "basePoint2" => ALLOWED_SBASE_CHILDREN,
    "boundingBox" => extended_sbase_children!("position", "dimensions"),
    "curve" => extended_sbase_children!("listOfCurveSegments"),
    "listOfCurveSegments" => extended_sbase_children!(),
    // The points of a curve segment are listed in ALLOWED_CHILDREN (the union of the two variants)
    // but not marked unique here: which points a segment must have exactly once depends on its
    // `xsi:type`, so `layout::validation::curve` checks their count and reports the variant's rule
    // id (`layout-21503` or `layout-21603`).
    "dimensions" => ALLOWED_SBASE_CHILDREN,
    //fbc package
    "objective" => extended_sbase_children!("listOfFluxObjectives"),
    "listOfObjectives" => extended_sbase_children!(),
    "listOfFluxObjectives" => ALLOWED_SBASE_CHILDREN,
    "geneProductAssociation" => extended_sbase_children!("geneProductRef", "and", "or"),
    "geneProductRef" => ALLOWED_SBASE_CHILDREN,
    "and" => ALLOWED_SBASE_CHILDREN,
    "or" => ALLOWED_SBASE_CHILDREN,
    "geneProduct" => ALLOWED_SBASE_CHILDREN,
    "listOfGeneProducts" => ALLOWED_SBASE_CHILDREN,
    "fluxObjective" => ALLOWED_SBASE_CHILDREN,
    //qual package
    "listOfTransitions" => ALLOWED_SBASE_CHILDREN,
    "listOfQualitativeSpecies" => ALLOWED_SBASE_CHILDREN,
    "qualitativeSpecies" => ALLOWED_SBASE_CHILDREN,
    "transition" => extended_sbase_children!("listOfInputs", "listOfOutputs", "listOfFunctionTerms"),
    "input" => ALLOWED_SBASE_CHILDREN,
    "output" => ALLOWED_SBASE_CHILDREN,
    "defaultTerm" => ALLOWED_SBASE_CHILDREN,
    "functionTerm" => extended_sbase_children!("math"),
    "listOfFunctionTerms" => extended_sbase_children!("defaultTerm"),
    "listOfInputs" => ALLOWED_SBASE_CHILDREN,
    "listOfOutputs" => ALLOWED_SBASE_CHILDREN,
    //comp package
    "modelDefinition" => model_children!(),
    "listOfModelDefinitions" => extended_sbase_children!(),
    "listOfExternalModelDefinitions" => extended_sbase_children!(),
    "externalModelDefinition" => extended_sbase_children!(),
    "listOfSubmodels" => extended_sbase_children!(),
    "submodel" => extended_sbase_children!("listOfDeletions"),
    "listOfPorts" => extended_sbase_children!(),
    //  The recursive reference is the one child a unique row cannot count: the element has two legal
    //  spellings of it (`sBaseRef` and the deprecated `sbaseRef`), and `comp-20710` permits a single
    //  child across both. The comp validation pass owns that count, so none of the five classes
    //  derived from `SBaseRef` names them here; a per-name count would report one mistake twice
    //  (once under 10102, because no rule id is mapped for a duplicated child of these classes, and
    //  once under `comp-20710`).
    "port" => extended_sbase_children!(),
    "listOfDeletions" => extended_sbase_children!(),
    "deletion" => extended_sbase_children!(),
    "listOfReplacedElements" => extended_sbase_children!(),
    "replacedElement" => extended_sbase_children!(),
    "replacedBy" => extended_sbase_children!(),
    "sBaseRef" => extended_sbase_children!(),
    //groups package
    //  A model has at most one list of groups and a group at most one list of members; the items of
    //  the two lists repeat freely, which is why their rows carry the empty list.
    "listOfGroups" => extended_sbase_children!(),
    "group" => extended_sbase_children!("listOfMembers"),
    "listOfMembers" => extended_sbase_children!(),
    "member" => extended_sbase_children!(),
    //req package
    //  The items repeat, so neither row names an item; and neither names the `listOfChangedMaths`
    //  child that the macro carries, for the reason the allowed-children rows give. The distrib
    //  and arrays children are the ones the uniqueness check reads (rules `distrib-20201`,
    //  `arrays-20101` and `arrays-20109`), so they are in both rows like in every macro-built one.
    "listOfChangedMaths" => &[
        "notes",
        "annotation",
        "listOfReplacedElements",
        "replacedBy",
        "listOfUncertainties",
        "uncertainty",
        "listOfDimensions",
        "listOfIndices",
    ],
    "changedMath" => &[
        "notes",
        "annotation",
        "listOfReplacedElements",
        "replacedBy",
        "listOfUncertainties",
        "uncertainty",
        "listOfDimensions",
        "listOfIndices",
    ],
    //multi package
    //  A container of the package holds repeated items, so its row lists no child; every class of
    //  the package that owns a container holds at most one of it, and the rows below are the ones
    //  the unique-children check reads. The two lists a species may carry are the package's own:
    //  rule `multi-21203` states that they are optional, and the schema wraps each in a single
    //  `optional` element.
    "speciesType" => extended_sbase_children!(
        "listOfSpeciesFeatureTypes",
        "listOfSpeciesTypeInstances",
        "listOfSpeciesTypeComponentIndexes",
        "listOfInSpeciesTypeBonds"
    ),
    "bindingSiteSpeciesType" => extended_sbase_children!(
        "listOfSpeciesFeatureTypes",
        "listOfSpeciesTypeInstances",
        "listOfSpeciesTypeComponentIndexes",
        "listOfInSpeciesTypeBonds"
    ),
    "listOfSpeciesTypes" => extended_sbase_children!(),
    "listOfSpeciesFeatureTypes" => extended_sbase_children!(),
    "listOfPossibleSpeciesFeatureValues" => extended_sbase_children!(),
    "listOfSpeciesTypeInstances" => extended_sbase_children!(),
    "listOfSpeciesTypeComponentIndexes" => extended_sbase_children!(),
    "listOfInSpeciesTypeBonds" => extended_sbase_children!(),
    "listOfOutwardBindingSites" => extended_sbase_children!(),
    "listOfSpeciesFeatures" => extended_sbase_children!(),
    "listOfSpeciesFeatureValues" => extended_sbase_children!(),
    "listOfCompartmentReferences" => extended_sbase_children!(),
    "listOfSpeciesTypeComponentMapsInProduct" => extended_sbase_children!(),
    "speciesFeatureType" => extended_sbase_children!("listOfPossibleSpeciesFeatureValues"),
    "speciesFeature" => extended_sbase_children!("listOfSpeciesFeatureValues"),
    "possibleSpeciesFeatureValue" => extended_sbase_children!(),
    "speciesTypeInstance" => extended_sbase_children!(),
    "speciesTypeComponentIndex" => extended_sbase_children!(),
    "inSpeciesTypeBond" => extended_sbase_children!(),
    "outwardBindingSite" => extended_sbase_children!(),
    "subListOfSpeciesFeatures" => extended_sbase_children!(),
    "speciesFeatureValue" => extended_sbase_children!(),
    "compartmentReference" => extended_sbase_children!(),
    "speciesTypeComponentMapInProduct" => extended_sbase_children!(),
    "intraSpeciesReaction" => extended_sbase_children!(
        "listOfReactants",
        "listOfProducts",
        "listOfModifiers",
        "kineticLaw",
        "geneProductAssociation"
    ),
};

/// The MathML 2.0 elements that may appear inside a `math` element of an SBML document: the subset
/// of core rule 10202. The one row is the whole table, because the rule compares every descendant
/// of a `math` element against one flat set rather than a per-parent content model; the five
/// elements Version 2 added (`implies`, `max`, `min`, `quotient`, `rem`) are absent from a Version 1
/// document's set through [`crate::constants::deltas::MATHML_CHILD_DELTAS`], and the two elements
/// the Arrays package adds are [`MATHML_PACKAGE_PERMITTED_ELEMENTS`], a widening that only a
/// document declaring the package accepts.
pub(crate) const MATHML_ALLOWED_CHILDREN: Map<&str, &[&str]> = phf_map! {
    "math" => &["abs", "and", "annotation", "annotation-xml", "apply", "arccosh", "arccos", "arccoth",
                "arccot", "arccsch", "arccsc", "arcsech", "arcsec", "arcsinh", "arcsin", "arctanh",
                "arctan", "bvar", "ceiling", "ci", "cn", "cosh", "cos", "coth", "cot", "csch", "csc",
                "csymbol", "degree", "divide", "eq", "exponentiale", "exp", "factorial", "false",
                "floor", "geq", "gt", "implies", "infinity", "lambda", "leq", "ln", "logbase", "log",
                "lt", "max", "min", "minus", "neq", "notanumber", "not", "or", "otherwise", "piecewise",
                "piece", "pi", "plus", "power", "quotient", "rem", "root", "sech", "sec", "semantics",
                "sep", "sinh", "sin", "tanh", "tan", "times", "true", "xor"]
};

/// The MathML elements that may carry each of the four SBML attributes of rule 10202's subset, by
/// attribute name: the `encoding` of rule 10203, the `definitionURL` of rule 10204, the `type` of
/// rule 10206 and the `units` of rule 10220. A child element an attribute does not permit is
/// reported under the attribute's own rule by the math checks of
/// [`crate::core::validation`].
pub(crate) const MATHML_ALLOWED_CHILDREN_BY_ATTR: Map<&str, &[&str]> = phf_map! {
    "encoding" => &["csymbol", "annotation", "annotation-xml"],
    "definitionURL" => &["ci", "csymbol", "semantics"],
    "type" => &["cn"],
    "units" => &["cn"]
};

/// The `definitionURL` values a `csymbol` of the SBML core may carry: the four symbols of rule
/// 10205. The values the packages add are [`MATHML_PACKAGE_DEFINITION_URLS`], and a `csymbol`
/// carrying none of them is reported under the rule.
pub(crate) const MATHML_ALLOWED_DEFINITION_URLS: &[&str] = &[
    "http://www.sbml.org/sbml/symbols/time",
    "http://www.sbml.org/sbml/symbols/delay",
    "http://www.sbml.org/sbml/symbols/avogadro",
    "http://www.sbml.org/sbml/symbols/rateOf",
];

/// A package's extension of the permitted `definitionURL` values of core rule 10205.
///
/// Rule 10205 lists the four symbols of the SBML core and says that "an SBML package may allow new
/// values for the `definitionURL` attribute of a `csymbol`, and if so, the package must define
/// `required="true"` on the `<sbml>` container element". A row of this table is that permission as
/// data: the package it belongs to, and the values it adds.
///
/// The table is separate from [`MATHML_ALLOWED_DEFINITION_URLS`] on purpose: the core list is what
/// every document accepts, while a row here is accepted only by a document that declares the
/// package, and a table that mixed the two would permit every package's symbols everywhere.
pub(crate) struct DefinitionUrlExtension {
    /// The namespace of the package that publishes the extension.
    pub(crate) package: crate::constants::namespaces::Namespace,
    /// The `definitionURL` values the package adds to the permitted set.
    pub(crate) permitted: &'static [&'static str],
}

/// The `definitionURL` values that SBML packages add to the permitted set of rule 10205.
///
/// One row per package, and the values are the package's own: the Distributions row is the twelve
/// values of rule `distrib-10205` (`sbml-level-3/version-1/distrib/apdx-validation.tex`), which
/// states them as an extension of the core rule. The row is the one part of the package that a
/// document can use without any typed object, because it widens a rule of the core: the check that
/// reads it reports a violation under `10205`, which is the rule it extends, and the package's own
/// module ([`crate::distrib`]) is where the rest of the package lives.
pub(crate) const MATHML_PACKAGE_DEFINITION_URLS: &[DefinitionUrlExtension] =
    &[DefinitionUrlExtension {
        package: crate::constants::namespaces::NS_DISTRIB,
        permitted: &[
            "http://www.sbml.org/sbml/symbols/distrib/normal",
            "http://www.sbml.org/sbml/symbols/distrib/uniform",
            "http://www.sbml.org/sbml/symbols/distrib/bernoulli",
            "http://www.sbml.org/sbml/symbols/distrib/binomial",
            "http://www.sbml.org/sbml/symbols/distrib/cauchy",
            "http://www.sbml.org/sbml/symbols/distrib/chisquare",
            "http://www.sbml.org/sbml/symbols/distrib/exponential",
            "http://www.sbml.org/sbml/symbols/distrib/gamma",
            "http://www.sbml.org/sbml/symbols/distrib/laplace",
            "http://www.sbml.org/sbml/symbols/distrib/lognormal",
            "http://www.sbml.org/sbml/symbols/distrib/poisson",
            "http://www.sbml.org/sbml/symbols/distrib/rayleigh",
        ],
    }];

/// A package's extension of the permitted **element names** of core rule 10202.
///
/// Rule 10202 lists the MathML 2.0 elements that may appear inside a `math` element and says that "an
/// SBML package may allow new MathML elements to be added to this list, and if so, the package must
/// define `required="true"` on the SBML container element". A row of this table is that permission as
/// data: the package it belongs to, and the element names it adds. The crate's one row is the Arrays
/// package's, whose rule `arrays-10205` is "The following is a list of the additional MathML 2.0
/// elements permitted in the Arrays package: `vector` and `selector`".
///
/// The table is keyed by *package* rather than by parent element, unlike
/// [`MATHML_ALLOWED_CHILDREN`]: the core rule compares every descendant of a `math` element against
/// one flat set, so an extension is a widening of that set and not a per-parent content model. The
/// consequence is worth knowing before reading a report: `vector` and `selector` are accepted
/// anywhere inside a `math` of a document that declares the package, and the positions the package
/// requires are rules `arrays-10206` to `arrays-10212`, which this layer does not check: the package
/// module states which of them the crate reports.
///
/// The report of a disallowed element stays under core `10202`, not under the package's id: core
/// 10202 states the prohibition ("only the allowed subset") while the package rule states the
/// permission, and this crate reports a violation under the rule that forbids the document's content
/// (the same choice the Distributions package's `definitionURL` extension makes under core 10205).
pub(crate) struct MathmlElementExtension {
    /// The namespace of the package that publishes the extension.
    pub(crate) package: crate::constants::namespaces::Namespace,
    /// The element names the package adds to the permitted set of rule 10202.
    pub(crate) permitted: &'static [&'static str],
}

/// The element names that SBML packages add to the permitted set of core rule 10202.
///
/// One row per package. The condition for reading a row is the one core rule 10202 states and the
/// crate reads through [`Sbml::declared_package_prefix`](crate::Sbml::declared_package_prefix): the
/// document declares the package's namespace on its `<sbml>` element and carries a `required`
/// attribute in that namespace. The attribute's *value* is not part of the condition, so a document
/// that declares the package as optional is extended as well and its value mistake is reported under
/// the package's own rule about the value (`arrays-10203`), which is how the Distributions extension
/// behaves too.
pub(crate) const MATHML_PACKAGE_PERMITTED_ELEMENTS: &[MathmlElementExtension] =
    &[MathmlElementExtension {
        package: crate::constants::namespaces::NS_ARRAYS,
        permitted: &["selector", "vector"],
    }];

/// A package's contribution to the identifier set of core rule 10215.
///
/// Rule 10215 says that, outside a function definition, a `ci` element that is not the first element
/// of an `apply` may only name "the identifiers of `Species`, `Compartment`, `Parameter`,
/// `SpeciesReference` and `Reaction` objects defined in the enclosing `Model`, ... the identifiers of
/// `LocalParameter` objects that are children of the `Reaction` in which the `FunctionDefinition`
/// appears ..., and any identifiers (in the `SId` namespace of the model) belonging to an object
/// class defined by an SBML Level 3 package as having mathematical meaning". This table is that last
/// clause as data: one row per package, naming the classes whose identifiers a `ci` may carry, and
/// the scope each of them is visible in.
///
/// A class is visible in one of two scopes, which is why a row has two fields:
///
///  * the **model scope** (`model_scope`): the identifiers of every item of the named container
///    below the `<model>` element are visible in every `math` of that model, which is how a
///    `qualitativeSpecies` id behaves;
///  * the **local scope** (`local_scope`): the identifiers of the named container's items are visible
///    only inside the element that opens the scope, which is how an `input` id behaves: the Qual
///    specification's section on the Input class says "The `id` of the `Input` represents this value
///    and can be used in the `math` element of a `FunctionTerm`", and a transition's inputs are
///    meaningless outside that transition. `LocalParameter` is the core class with this shape, and
///    the crate reads it directly in `apply_rule_10215` rather than through a row, because it
///    belongs to the core namespace.
///
/// The table has one row today, and it exists as a table rather than as a branch in the rule for one
/// reason: the next package that declares a class with mathematical meaning adds a row, which is a
/// data change a reviewer can read, instead of a hunt through the validation code of a core rule for
/// the place where the package's ids are collected. `the_mathematical_identifier_rows_are_usable`
/// enumerates the rows, so a row whose names no element of its package carries fails the tests
/// rather than silently contributing nothing.
pub(crate) struct MathematicalIdentifierExtension {
    /// The namespace of the package that publishes the classes: its prefix selects the rows, and
    /// the accepted URLs of the row's elements are the ones the namespace table lists for it.
    pub(crate) package: crate::constants::namespaces::Namespace,
    /// The model-scope classes, as `(container, item)` pairs: the container is a child of `<model>`
    /// and the items are its children, whose `id` attribute carries the identifier.
    pub(crate) model_scope: &'static [(&'static str, &'static str)],
    /// The local-scope classes, as one `(owner, container, item)` triple: `owner` is the element
    /// whose subtree the identifiers are visible in, `container` is its child that holds the items,
    /// and the items are the classes.
    pub(crate) local_scope: Option<(&'static str, &'static str, &'static str)>,
}

/// The identifiers SBML packages add to the set of rule 10215. See [`MathematicalIdentifierExtension`].
pub(crate) const MATHEMATICAL_IDENTIFIER_EXTENSIONS: &[MathematicalIdentifierExtension] =
    &[MathematicalIdentifierExtension {
        package: crate::constants::namespaces::NS_QUAL,
        model_scope: &[("listOfQualitativeSpecies", "qualitativeSpecies")],
        local_scope: Some(("transition", "listOfInputs", "input")),
    }];

/// The values the `type` attribute of a `cn` element may carry: the four of rule 10207. A value
/// outside the set is reported under the rule by the math checks of
/// [`crate::core::validation`].
pub(crate) const MATHML_ALLOWED_TYPES: &[&str] = &["e-notation", "real", "integer", "rational"];

/// The operators of the MathML 2.0 subset that take one argument, per rule 10218.
///
/// The list is the specification's own table of unary operators
/// (<https://www.w3.org/TR/MathML2/chapter4.html#contm.funopqual>), and `minus` is in it *and* in
/// the binary one, because a minus is either a negation or a subtraction. The typed read of the
/// subset answers an operator's argument count from the two lists
/// ([`MathOperator::arity`](crate::math::MathOperator::arity)): an operator in neither is an
/// N-ary one (`plus`, `and`, `max`, ...), whose argument count the rule does not constrain, so
/// there is deliberately no third list of them.
pub(crate) const MATHML_UNARY_OPERATORS: &[&str] = &[
    "factorial",
    "minus",
    "abs",
    "conjugate",
    "arg",
    "real",
    "imaginary",
    "floor",
    "ceiling",
    "not",
    "inverse",
    "ident",
    "domain",
    "codomain",
    "image",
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
    "arccosh",
    "arccot",
    "arccoth",
    "arccsc",
    "arccsch",
    "arcsec",
    "arcsech",
    "arcsinh",
    "arctanh",
    "exp",
    "ln",
    "log",
    "determinant",
    "transpose",
    "divergence",
    "grad",
    "curl",
    "laplacian",
    "card",
];

/// The operators of the MathML 2.0 subset that take two arguments, per rule 10218; the source is
/// the specification's own table
/// (<https://www.w3.org/TR/MathML2/chapter4.html#contm.funopqual>). See
/// [`MATHML_UNARY_OPERATORS`] for the two names the two lists share and for how an operator in
/// neither list is classified.
pub(crate) const MATHML_BINARY_OPERATORS: &[&str] = &[
    "quotient",
    "divide",
    "minus",
    "power",
    "rem",
    "root", // special operator of which one argument (degree) is by default 2 and therefore one argument is sufficient
    "implies",
    "equivalent",
    "approx",
    "setdiff",
    "vectorproduct",
    "scalarproduct",
    "outerproduct",
];

#[cfg(test)]
mod tests {
    use super::{
        ALLOWED_ATTRIBUTES, ALLOWED_CHILDREN, ATTRIBUTE_TYPES, REQUIRED_ATTRIBUTES,
        REQUIRED_CHILDREN, UNIQUE_CHILDREN,
    };
    use crate::constants::child_namespaces::CHILD_NAMESPACES;

    /// The seven children the `SBase`-extending packages add to `SBase` itself are permitted on
    /// every `SBase`-derived element, so every row of the two child tables carries them.
    ///
    /// The rows are built from `extended_sbase_children!`, so a row that is written out by hand is
    /// the way they can go missing - and a missing name reports a legal document as an unknown
    /// child. The exceptions are decisions the rows state in place, each with the comment that says
    /// why:
    ///
    ///  * `<sbml>` is not derived from `SBase` and permits none of the seven;
    ///  * `<listOfChangedMaths>` may not contain itself (a container holds statements), and a
    ///    `<changedMath>` may carry no `<listOfChangedMaths>` at all: rule `req-20202` says so, and
    ///    the specification's prose says why (the element has no mathematics of its own, so it may
    ///    not itself have a ChangedMath child);
    ///  * `<listOfDimensions>` and `<listOfIndices>` name neither container: their content model is
    ///    their item alone (rules `arrays-20102` and `arrays-20110`), while a container standing on
    ///    *another* object is the macro's and the exceptions are the document pass's
    ///    (`arrays-20106`);
    ///  * the uniqueness row of `<listOfUncertainties>` may not name `uncertainty`, because the
    ///    item of a list is the one child that repeats.
    #[test]
    fn every_sbase_element_permits_the_package_children() {
        let package_children = [
            "listOfReplacedElements",
            "replacedBy",
            "listOfChangedMaths",
            "listOfUncertainties",
            "uncertainty",
            "listOfDimensions",
            "listOfIndices",
        ];
        // Whether `element`'s hand-written rows leave `child` out on purpose. Only the rows named
        // in the doc above are written out for this reason; every other row comes from the macro
        // and carries all seven.
        fn deliberately_absent(element: &str, child: &str) -> bool {
            if element == "sbml" {
                return true;
            }
            if child == "listOfChangedMaths"
                && matches!(element, "listOfChangedMaths" | "changedMath")
            {
                return true;
            }
            matches!(element, "listOfDimensions" | "listOfIndices")
                && matches!(child, "listOfDimensions" | "listOfIndices")
        }
        for (element, children) in ALLOWED_CHILDREN.entries() {
            for child in package_children {
                assert_eq!(
                    children.contains(&child),
                    !deliberately_absent(element, child),
                    "the allowed-children row of <{element}> {} permit <{child}>",
                    if deliberately_absent(element, child) {
                        "must not"
                    } else {
                        "must"
                    }
                );
            }
        }
        for (element, children) in UNIQUE_CHILDREN.entries() {
            for child in package_children {
                let absent = deliberately_absent(element, child)
                    || (*element == "listOfUncertainties" && child == "uncertainty");
                assert_eq!(
                    children.contains(&child),
                    !absent,
                    "the uniqueness row of <{element}> {} list <{child}>",
                    if absent { "must not" } else { "must" }
                );
            }
        }
    }

    /// The two halves of one statement must agree: a name the required table of an element lists is
    /// a name the element's own permitted row carries. The layout rows once omitted the
    /// `layout:id` their required row names, which is how the two halves drifted apart before this
    /// test existed.
    ///
    /// The same holds for the type table, and the failure it catches is a different one: a type row
    /// for an attribute the element does not permit names an attribute *no document can write* on
    /// that element, so the row is a read that never fails. The `geneProduct` row typed
    /// `fbc:geneProduct`, which is the reference attribute of a *`geneProductRef`* and not an
    /// attribute of a `geneProduct` (rule `fbc-21203` grants `fbc:id`, `fbc:label`, `fbc:name` and
    /// `fbc:associatedSpecies`), so the class's real `SId` attribute was read by nothing.
    #[test]
    fn every_typed_name_is_permitted_by_the_same_row() {
        for (element, types) in ATTRIBUTE_TYPES.entries() {
            let allowed = ALLOWED_ATTRIBUTES
                .get(*element)
                .unwrap_or_else(|| panic!("no permitted-attribute row for <{element}>"));
            for (name, _type_name) in types.iter() {
                assert!(
                    allowed.contains(name),
                    "<{element}> types the attribute `{name}` its permitted row omits"
                );
            }
        }
    }

    #[test]
    fn every_required_name_is_permitted_by_the_same_row() {
        for (element, required) in REQUIRED_ATTRIBUTES.entries() {
            let allowed = ALLOWED_ATTRIBUTES
                .get(*element)
                .unwrap_or_else(|| panic!("no permitted-attribute row for <{element}>"));
            for name in required.iter() {
                assert!(
                    allowed.contains(name),
                    "<{element}> requires the attribute `{name}` its permitted row omits"
                );
            }
        }
        for (element, required) in REQUIRED_CHILDREN.entries() {
            let allowed = ALLOWED_CHILDREN
                .get(*element)
                .unwrap_or_else(|| panic!("no permitted-children row for <{element}>"));
            for name in required.iter() {
                assert!(
                    allowed.contains(name),
                    "<{element}> requires the child <{name}> its permitted row omits"
                );
            }
        }
    }

    /// No element of the Layout package permits a core `id` or a `name`.
    ///
    /// The appendix states the attribute set of every class of the package in two rules, and the
    /// core half of the pair grants `metaid` and `sboTerm` and nothing else (`layout-20204` for a
    /// `listOfLayouts`, `layout-20302` for a `layout`, `layout-20307` `-20309` `-20311` `-20313`
    /// `-20316` for the five glyph lists, `layout-20402` `-20502` `-20602` `-20702` `-20802`
    /// `-20902` `-21002` `-21102` for the eight glyph classes, `layout-20711`, `layout-20811` and
    /// `layout-20813` for the nested glyph lists, `layout-21202` for a `point`, `layout-21302` for
    /// a `boundingBox`, `layout-21402` `-21405` for the curve and its list, `layout-21502` and
    /// `layout-21602` for the two curve segments and `layout-21702` for a `dimensions`). A Layout
    /// identifier is `layout:id`, so the rows are written out by hand rather than built from
    /// [`extended_sbase_attributes!`], which injects both core names.
    ///
    /// The rows were built from the macro until the over-permission was measured: a stray core
    /// `id` on a `<listOfLayouts>` or a `<curve>` reported nothing, and the corpus's own fail
    /// documents for `layout-20204`, `layout-20307` to `layout-20316` and `layout-21402` are
    /// exactly those attributes. This test is the pin that keeps a later row from reintroducing
    /// them, and it reads its element list from the child-namespace table rather than repeating
    /// one, so a Layout element that gains a row is covered without an edit here.
    #[test]
    fn no_layout_element_permits_a_core_id_or_name() {
        let mut elements = CHILD_NAMESPACES
            .entries()
            .filter(|(_name, namespace)| namespace.owners.contains(&"layout"))
            .map(|(name, _namespace)| *name)
            .collect::<Vec<_>>();
        // A curve segment is written as `<curveSegment>` with the shape in its `xsi:type`, so the
        // two element names of the shapes have no child-namespace row of their own; their rows are
        // in the attribute table all the same (`layout-21502` and `layout-21602` state them).
        elements.extend(["cubicBezier", "lineSegment"]);
        assert!(
            elements.len() >= 30,
            "the Layout element list has shrunk to {} names",
            elements.len()
        );
        for element in elements {
            let allowed = ALLOWED_ATTRIBUTES.get(element).unwrap_or_else(|| {
                panic!("the Layout element <{element}> has no permitted-attribute row")
            });
            for name in ["id", "name"] {
                assert!(
                    !allowed.contains(&name),
                    "the Layout element <{element}> permits the core attribute `{name}`, which no \
                     rule of the package grants it"
                );
            }
        }
    }

    /// The two child tables describe the same elements, with one deliberate exception: a
    /// `curveSegment`'s points are the union of its two `xsi:type` variants, so no child of the
    /// element is unique and the count is `layout::validation::curve`'s to check (see the comment
    /// beside the curve segment rows above).
    #[test]
    fn the_two_child_tables_describe_the_same_elements() {
        for element in ALLOWED_CHILDREN.keys() {
            assert!(
                *element == "curveSegment" || UNIQUE_CHILDREN.contains_key(element),
                "<{element}> has a permitted-children row but no uniqueness row"
            );
        }
        for element in UNIQUE_CHILDREN.keys() {
            assert!(
                ALLOWED_CHILDREN.contains_key(element),
                "<{element}> has a uniqueness row but no permitted-children row"
            );
        }
    }

    /// The sizes of the six keyed tables, pinned. The consistency tests above iterate whatever the
    /// tables happen to contain, so a row that is dropped entirely is invisible to them; the pin
    /// turns a silent narrowing into a failure. When a row is added or removed on purpose, re-measure
    /// and move the pin in the same change. (The last move of the attribute count was the
    /// `listOfFluxBounds` row, which `fbc-20205` had no way to report the core half of without.)
    #[test]
    fn the_table_sizes_are_the_measured_ones() {
        assert_eq!(ALLOWED_ATTRIBUTES.len(), 152, "allowed-attribute rows");
        assert_eq!(REQUIRED_ATTRIBUTES.len(), 93, "required-attribute rows");
        assert_eq!(ATTRIBUTE_TYPES.len(), 49, "attribute-type rows");
        assert_eq!(ALLOWED_CHILDREN.len(), 149, "allowed-children rows");
        assert_eq!(REQUIRED_CHILDREN.len(), 47, "required-children rows");
        assert_eq!(UNIQUE_CHILDREN.len(), 148, "unique-children rows");
    }
}
