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
//! [`CHILD_NAMESPACES`], the schema's namespace dimension keyed by (namespace, element), and the
//! check that reads both halves is [`crate::core::validation::type_check`]. The specification
//! rules behind the rows are cited in the comments beside them, and the table tests at the end of
//! this file pin the rows against each other so a hand-written row cannot drift from the ones the
//! macros build.
//!
//! The module also holds the rule-id tables ([`ATTRIBUTE_RULES`], [`CHILD_RULES`],
//! [`REQUIRED_CHILD_RULES`], [`UNIQUE_CHILD_RULES`]): the rule every schema violation is
//! reported under, as data, one table per kind of violation, each keeping the key structure of
//! the lookup it answers (attribute name, child namespace, child name). The five lookup
//! functions of [`crate::core::validation::type_check`] are their only readers.
//!
//! Two further families of rule rows live here, because they are schema facts about attributes:
//! [`ATTRIBUTE_TYPE_RULES`] (the data-type rule of every typed core attribute, read by
//! [`report_violation`] beside it) and [`PACKAGE_ATTRIBUTE_RULES`] (the attributes each package
//! permits on each element, with the rule and the specification sentence each report carries,
//! read by `validate_package_attributes` of [`crate::constants::package_rules`]). Adding a
//! package means adding rows to both families beside the schema rows.
use crate::constants::namespaces::{
    is_core_namespace, package_of_namespace_url, Namespace, NS_ARRAYS, NS_COMP, NS_DISTRIB, NS_DYN,
    NS_FBC, NS_GROUPS, NS_LAYOUT, NS_MULTI, NS_QUAL, NS_REQ,
};
use crate::constants::version::LevelVersion;
use crate::xml::XmlElement;
use crate::SbmlIssue;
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
    //  and the rules that police a package attribute are the rows of the `PACKAGE_ATTRIBUTE_RULES`
    //  table below.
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
    //  `listOfGeneProducts` and `listOfFluxObjectives` (below) state the same sentence in one rule
    //  each - "may have the optional attributes `metaid` and `sboTerm` defined by SBML Level 3 Core.
    //  No other attributes from the SBML Level 3 Core namespace or the Flux Balance Constraints
    //  namespace are permitted" (`fbc-20212` and `fbc-20509`) - so the Core `id` and `name` are
    //  *not* permitted on either and both rows are written out by hand rather than built from
    //  [`extended_sbase_attributes!`], whose four names include exactly the two the sentences refuse.
    //  The whitelist check is what reports a Core attribute the sentence refuses (under the
    //  element's `ATTRIBUTE_RULES` default), and the package half is the row of
    //  `PACKAGE_ATTRIBUTE_RULES`; `listOfFluxObjectives` reaches the whitelist check in every
    //  published version through `crate::constraint::validation` (see `FBC_CLASSES` there), because
    //  the typed walk only reaches it through a modelled-Version-2 `<objective>`.
    "listOfGeneProducts" => &["metaid", "sboTerm"],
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
    "listOfFluxObjectives" => &["metaid", "sboTerm"],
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
    //  A `geneProductAssociation` states its Core half in `fbc-20801` ("may have the optional
    //  SBML Level 3 Core attributes metaid and sboTerm; no other attributes from the Core
    //  namespaces are permitted"), the same sentence every published version states, so the row is
    //  written out by hand like the four classes below it: the Core `id` and `name` are *not*
    //  permitted, and the whitelist check reports them under `fbc-20801` (the `default` arm of the
    //  element's `ATTRIBUTE_RULES` row).
    "geneProductAssociation" => &["metaid", "sboTerm", "fbc:id", "fbc:name"],
    "geneProductRef" => &["metaid", "sboTerm", "fbc:id", "fbc:geneProduct"],
    //  `fbc-21001` and `fbc-21101`: a `GeneAnd` and a `GeneOr` may have the optional SBML Level 3
    //  Core attributes `metaid` and `sboTerm`, and the two operators carry no attributes of the
    //  package's own namespace at all, so the rows name the two Core attributes and nothing else.
    "and" => &["metaid", "sboTerm"],
    "or" => &["metaid", "sboTerm"],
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
    "species" => &[("initialAmount", "double"), ("initialConcentration", "double"), ("hasOnlySubstanceUnits", "boolean"), ("boundaryCondition", "boolean"), ("constant", "boolean"), ("compartment", "required_sid"), ("fbc:charge", "double")],
    "parameter" => &[("value", "double"), ("constant", "boolean")],
    //  `lowerFluxBound` and `upperFluxBound` are attributes of the *Flux Balance Constraints*
    //  package; the rows for them here spelled them without a prefix, so they could never match an
    //  attribute a document writes. The package's own value rules report a bad `fbc:lowerFluxBound`
    //  (`fbc-20703`) and a bad `fbc:upperFluxBound` (`fbc-20704`).
    "reaction" => &[("reversible", "boolean"), ("multi:isIntraSpeciesReaction", "boolean")],
    //  The `required_sid` rows are the *required* references of the core. Their accessors panic on a
    //  value that is not an `SId`, so the type check has to see it first; an optional reference
    //  reads such a value as absent instead and needs no row.
    "speciesReference" => &[("stoichiometry", "double"), ("constant", "boolean"), ("species", "required_sid")],
    "modifierSpeciesReference" => &[("species", "required_sid")],
    "initialAssignment" => &[("symbol", "required_sid")],
    "assignmentRule" => &[("variable", "required_sid")],
    "rateRule" => &[("variable", "required_sid")],
    "eventAssignment" => &[("variable", "required_sid")],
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
/// [`CHILD_NAMESPACES`], and the check reads both halves (see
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

// ============================================================================
// The rule-id tables (fix 11, stage 1 of the simplification programme).
//
// The rule each schema violation is reported under was a hand-written `match`
// function in `crate::core::validation::type_check` (five of them, 423 arms);
// the tables below hold the same answers as data, one table per former
// function, each keeping that function's key structure:
//
//   * [`ATTRIBUTE_RULES`] — keyed (tag, attribute): the exact pairs, the
//     attribute-name prefixes (`multi:`, `fbc:`, ...), and the default;
//   * [`CHILD_RULES`] — keyed (tag, child namespace): the per-package answers
//     and the core answer (the point-name guard of the former
//     `tag_to_allowed_child_rule_id` stays a guard in the lookup, on the
//     convention its `LAYOUT_POINT_NAMES` const documents);
//   * [`REQUIRED_CHILD_RULES`] — keyed (tag);
//   * [`UNIQUE_CHILD_RULES`] — ordered (tag, child) rows with `*` wildcards,
//     in the order the former `match` arms stood in (a match takes the first
//     arm that fits, and the order is part of its meaning).
//
// The rows are slices scanned linearly on purpose: these are cold paths (a
// violation, not every element), and the key structures — prefix fallbacks,
// namespace conditionals, wildcard order — are not ones a hash map of a single
// key can express. The five lookup functions of `type_check` are the only
// readers; the row counts are pinned by `the_rule_table_sizes_are_the_measured_ones`.

/// One row of [`ATTRIBUTE_RULES`]: the rule an attribute problem on one element
/// is reported under. Looked up exact-first, then by attribute-name prefix,
/// then the default; `None` everywhere means the table has no answer and the
/// caller keeps its own fallback.
pub(crate) struct ElementAttrRule {
    pub(crate) tag: &'static str,
    pub(crate) exact: &'static [(&'static str, &'static str)],
    pub(crate) prefixes: &'static [(&'static str, &'static str)],
    pub(crate) default: Option<&'static str>,
}

/// The rule of every (element, attribute) attribute problem, 128 rows,
/// in the order the former `tag_to_attribute_rule_id` arms stood in. One row per
/// line, as the rule table of `crate::validation::rules` is: the rows are data,
/// and rustfmt would expand every row into six lines.
#[rustfmt::skip]
pub(crate) const ATTRIBUTE_RULES: &[ElementAttrRule] = &[
    ElementAttrRule { tag: "sbml", exact: &[("level", "20102"), ("version", "20103")], prefixes: &[], default: Some("20108") },
    ElementAttrRule { tag: "model", exact: &[("fbc:strict", "fbc-20209")], prefixes: &[], default: Some("20222") },
    ElementAttrRule { tag: "listOfFunctionDefinitions", exact: &[], prefixes: &[], default: Some("20223") },
    ElementAttrRule { tag: "listOfUnitDefinitions", exact: &[], prefixes: &[], default: Some("20224") },
    ElementAttrRule { tag: "listOfCompartments", exact: &[], prefixes: &[], default: Some("20225") },
    ElementAttrRule { tag: "listOfSpecies", exact: &[], prefixes: &[], default: Some("20226") },
    ElementAttrRule { tag: "listOfParameters", exact: &[], prefixes: &[], default: Some("20227") },
    ElementAttrRule { tag: "listOfInitialAssignments", exact: &[], prefixes: &[], default: Some("20228") },
    ElementAttrRule { tag: "listOfRules", exact: &[], prefixes: &[], default: Some("20229") },
    ElementAttrRule { tag: "listOfConstraints", exact: &[], prefixes: &[], default: Some("20230") },
    ElementAttrRule { tag: "listOfReactions", exact: &[], prefixes: &[], default: Some("20231") },
    ElementAttrRule { tag: "listOfEvents", exact: &[], prefixes: &[], default: Some("20232") },
    ElementAttrRule { tag: "functionDefinition", exact: &[], prefixes: &[], default: Some("20307") },
    ElementAttrRule { tag: "unitDefinition", exact: &[], prefixes: &[], default: Some("20419") },
    ElementAttrRule { tag: "listOfUnits", exact: &[], prefixes: &[], default: Some("20420") },
    ElementAttrRule { tag: "unit", exact: &[], prefixes: &[], default: Some("20421") },
    ElementAttrRule { tag: "compartment", exact: &[("multi:isType", "multi-20303"), ("multi:compartmentType", "multi-20301")], prefixes: &[("multi:", "multi-20301")], default: Some("20517") },
    ElementAttrRule { tag: "species", exact: &[("compartment", "20614"), ("chemicalFormula", "fbc-20301"), ("charge", "fbc-20301")], prefixes: &[("multi:", "multi-21201")], default: Some("20623") },
    ElementAttrRule { tag: "parameter", exact: &[], prefixes: &[], default: Some("20706") },
    ElementAttrRule { tag: "initialAssignment", exact: &[], prefixes: &[], default: Some("20805") },
    ElementAttrRule { tag: "assignmentRule", exact: &[], prefixes: &[], default: Some("20908") },
    ElementAttrRule { tag: "rateRule", exact: &[], prefixes: &[], default: Some("20909") },
    ElementAttrRule { tag: "algebraicRule", exact: &[], prefixes: &[], default: Some("20910") },
    ElementAttrRule { tag: "constraint", exact: &[], prefixes: &[], default: Some("21009") },
    ElementAttrRule { tag: "reaction", exact: &[("lowerFluxBound", "fbc-20703"), ("upperFluxBound", "fbc-20704")], prefixes: &[], default: Some("21110") },
    ElementAttrRule { tag: "listOfGroups", exact: &[], prefixes: &[], default: Some("groups-20204") },
    ElementAttrRule { tag: "group", exact: &[("groups:kind", "groups-20303")], prefixes: &[], default: Some("groups-20301") },
    ElementAttrRule { tag: "listOfMembers", exact: &[], prefixes: &[], default: Some("groups-20309") },
    ElementAttrRule { tag: "member", exact: &[], prefixes: &[], default: Some("groups-20401") },
    ElementAttrRule { tag: "listOfChangedMaths", exact: &[], prefixes: &[], default: Some("req-20103") },
    ElementAttrRule { tag: "changedMath", exact: &[("req:changedBy", "req-20203"), ("req:viableWithoutChange", "req-20203")], prefixes: &[], default: Some("req-20201") },
    ElementAttrRule { tag: "dynElement", exact: &[], prefixes: &[], default: Some("dyn-20301") },
    ElementAttrRule { tag: "listOfDynElements", exact: &[], prefixes: &[], default: Some("dyn-20206") },
    ElementAttrRule { tag: "listOfSpatialComponents", exact: &[], prefixes: &[], default: Some("dyn-20404") },
    ElementAttrRule { tag: "spatialComponent", exact: &[("dyn:spatialIndex", "dyn-20501"), ("dyn:variable", "dyn-20501")], prefixes: &[], default: None },
    ElementAttrRule { tag: "speciesReference", exact: &[], prefixes: &[("multi:", "multi-21701")], default: Some("21116") },
    ElementAttrRule { tag: "modifierSpeciesReference", exact: &[], prefixes: &[("multi:", "multi-21701")], default: Some("21117") },
    ElementAttrRule { tag: "listOfLocalParameters", exact: &[], prefixes: &[], default: Some("21129") },
    ElementAttrRule { tag: "kineticLaw", exact: &[], prefixes: &[], default: Some("21132") },
    ElementAttrRule { tag: "listOfReactants", exact: &[], prefixes: &[], default: Some("21150") },
    ElementAttrRule { tag: "listOfProducts", exact: &[], prefixes: &[], default: Some("21150") },
    ElementAttrRule { tag: "listOfModifiers", exact: &[], prefixes: &[], default: Some("21151") },
    ElementAttrRule { tag: "localParameter", exact: &[], prefixes: &[], default: Some("21172") },
    ElementAttrRule { tag: "eventAssignment", exact: &[], prefixes: &[], default: Some("21214") },
    ElementAttrRule { tag: "listOfEventAssignments", exact: &[], prefixes: &[], default: Some("21224") },
    ElementAttrRule { tag: "event", exact: &[], prefixes: &[], default: Some("21225") },
    ElementAttrRule { tag: "trigger", exact: &[], prefixes: &[], default: Some("21226") },
    ElementAttrRule { tag: "delay", exact: &[], prefixes: &[], default: Some("21227") },
    ElementAttrRule { tag: "priority", exact: &[], prefixes: &[], default: Some("21232") },
    ElementAttrRule { tag: "listOfFluxObjectives", exact: &[], prefixes: &[], default: Some("fbc-20509") },
    ElementAttrRule { tag: "listOfGeneProducts", exact: &[], prefixes: &[], default: Some("fbc-20212") },
    ElementAttrRule { tag: "listOfFluxBounds", exact: &[], prefixes: &[], default: Some("fbc-20205") },
    ElementAttrRule { tag: "listOfObjectives", exact: &[], prefixes: &[], default: Some("fbc-20206") },
    ElementAttrRule { tag: "listOfLayouts", exact: &[], prefixes: &[], default: Some("layout-20204") },
    ElementAttrRule { tag: "listOfCurveSegments", exact: &[], prefixes: &[], default: Some("layout-21405") },
    ElementAttrRule { tag: "listOfSpeciesTypes", exact: &[], prefixes: &[], default: Some("multi-20203") },
    ElementAttrRule { tag: "speciesType", exact: &[], prefixes: &[("multi:", "multi-20403")], default: Some("multi-20401") },
    ElementAttrRule { tag: "bindingSiteSpeciesType", exact: &[], prefixes: &[("multi:", "multi-20403")], default: Some("multi-20401") },
    ElementAttrRule { tag: "listOfSpeciesFeatureTypes", exact: &[], prefixes: &[], default: Some("multi-20408") },
    ElementAttrRule { tag: "speciesFeatureType", exact: &[], prefixes: &[("multi:", "multi-20603")], default: Some("multi-20601") },
    ElementAttrRule { tag: "listOfPossibleSpeciesFeatureValues", exact: &[], prefixes: &[], default: Some("multi-20606") },
    ElementAttrRule { tag: "possibleSpeciesFeatureValue", exact: &[], prefixes: &[("multi:", "multi-20703")], default: Some("multi-20701") },
    ElementAttrRule { tag: "listOfSpeciesTypeInstances", exact: &[], prefixes: &[], default: Some("multi-20411") },
    ElementAttrRule { tag: "speciesTypeInstance", exact: &[], prefixes: &[("multi:", "multi-20803")], default: Some("multi-20801") },
    ElementAttrRule { tag: "listOfSpeciesTypeComponentIndexes", exact: &[], prefixes: &[], default: Some("multi-20414") },
    ElementAttrRule { tag: "speciesTypeComponentIndex", exact: &[], prefixes: &[("multi:", "multi-20903")], default: Some("multi-20901") },
    ElementAttrRule { tag: "listOfInSpeciesTypeBonds", exact: &[], prefixes: &[], default: Some("multi-20417") },
    ElementAttrRule { tag: "inSpeciesTypeBond", exact: &[], prefixes: &[("multi:", "multi-21103")], default: Some("multi-21101") },
    ElementAttrRule { tag: "listOfOutwardBindingSites", exact: &[], prefixes: &[], default: Some("multi-21204") },
    ElementAttrRule { tag: "outwardBindingSite", exact: &[], prefixes: &[("multi:", "multi-21303")], default: Some("multi-21301") },
    ElementAttrRule { tag: "listOfSpeciesFeatures", exact: &[], prefixes: &[], default: Some("multi-21206") },
    ElementAttrRule { tag: "subListOfSpeciesFeatures", exact: &[], prefixes: &[("multi:", "multi-21207")], default: Some("multi-21210") },
    ElementAttrRule { tag: "speciesFeature", exact: &[], prefixes: &[("multi:", "multi-21403")], default: Some("multi-21401") },
    ElementAttrRule { tag: "listOfSpeciesFeatureValues", exact: &[], prefixes: &[], default: Some("multi-21409") },
    ElementAttrRule { tag: "speciesFeatureValue", exact: &[], prefixes: &[("multi:", "multi-21503")], default: Some("multi-21501") },
    ElementAttrRule { tag: "listOfCompartmentReferences", exact: &[], prefixes: &[], default: Some("multi-20308") },
    ElementAttrRule { tag: "compartmentReference", exact: &[], prefixes: &[("multi:", "multi-22003")], default: Some("multi-22001") },
    ElementAttrRule { tag: "listOfSpeciesTypeComponentMapsInProduct", exact: &[], prefixes: &[], default: Some("multi-21802") },
    ElementAttrRule { tag: "speciesTypeComponentMapInProduct", exact: &[], prefixes: &[("multi:", "multi-21903")], default: Some("multi-21901") },
    ElementAttrRule { tag: "intraSpeciesReaction", exact: &[], prefixes: &[], default: Some("multi-21601") },
    ElementAttrRule { tag: "listOfUncertainties", exact: &[], prefixes: &[], default: Some("distrib-20203") },
    ElementAttrRule { tag: "listOfUncertParameters", exact: &[], prefixes: &[("distrib:", "distrib-20312")], default: Some("distrib-20311") },
    ElementAttrRule { tag: "uncertainty", exact: &[], prefixes: &[("distrib:", "distrib-20404")], default: Some("distrib-20401") },
    ElementAttrRule { tag: "uncertParameter", exact: &[], prefixes: &[("distrib:", "distrib-20303")], default: Some("distrib-20301") },
    ElementAttrRule { tag: "uncertSpan", exact: &[], prefixes: &[("distrib:", "distrib-20503")], default: Some("distrib-20501") },
    ElementAttrRule { tag: "listOfDimensions", exact: &[], prefixes: &[], default: Some("arrays-20105") },
    ElementAttrRule { tag: "dimension", exact: &[], prefixes: &[("arrays:", "arrays-20202")], default: Some("arrays-20201") },
    ElementAttrRule { tag: "listOfIndices", exact: &[], prefixes: &[], default: Some("arrays-20113") },
    ElementAttrRule { tag: "index", exact: &[], prefixes: &[("arrays:", "arrays-20302")], default: Some("arrays-20301") },
    ElementAttrRule { tag: "listOfQualitativeSpecies", exact: &[], prefixes: &[], default: Some("qual-20205") },
    ElementAttrRule { tag: "listOfTransitions", exact: &[], prefixes: &[], default: Some("qual-20206") },
    ElementAttrRule { tag: "listOfOutputs", exact: &[], prefixes: &[], default: Some("qual-20411") },
    ElementAttrRule { tag: "objective", exact: &[], prefixes: &[("fbc:", "fbc-20503")], default: Some("fbc-20501") },
    ElementAttrRule { tag: "geneProductAssociation", exact: &[], prefixes: &[("fbc:", "fbc-20803")], default: Some("fbc-20801") },
    ElementAttrRule { tag: "and", exact: &[], prefixes: &[], default: Some("fbc-21001") },
    ElementAttrRule { tag: "or", exact: &[], prefixes: &[], default: Some("fbc-21101") },
    ElementAttrRule { tag: "fluxObjective", exact: &[], prefixes: &[("fbc:", "fbc-20603")], default: Some("fbc-20601") },
    ElementAttrRule { tag: "geneProductRef", exact: &[], prefixes: &[("fbc:", "fbc-20903")], default: Some("fbc-20901") },
    ElementAttrRule { tag: "geneProduct", exact: &[], prefixes: &[("fbc:", "fbc-21203")], default: Some("fbc-21201") },
    ElementAttrRule { tag: "qualitativeSpecies", exact: &[], prefixes: &[("qual:", "qual-20303")], default: Some("qual-20301") },
    ElementAttrRule { tag: "transition", exact: &[], prefixes: &[("qual:", "qual-20403")], default: Some("qual-20401") },
    ElementAttrRule { tag: "listOfInputs", exact: &[], prefixes: &[], default: Some("qual-20410") },
    ElementAttrRule { tag: "listOfFunctionTerms", exact: &[], prefixes: &[], default: Some("qual-20412") },
    ElementAttrRule { tag: "input", exact: &[], prefixes: &[("qual:", "qual-20503")], default: Some("qual-20501") },
    ElementAttrRule { tag: "output", exact: &[], prefixes: &[("qual:", "qual-20603")], default: Some("qual-20601") },
    ElementAttrRule { tag: "defaultTerm", exact: &[], prefixes: &[("qual:", "qual-20703")], default: Some("qual-20701") },
    ElementAttrRule { tag: "functionTerm", exact: &[], prefixes: &[("qual:", "qual-20803")], default: Some("qual-20801") },
    ElementAttrRule { tag: "dimensions", exact: &[], prefixes: &[("layout:", "layout-21703")], default: Some("layout-21702") },
    ElementAttrRule { tag: "curve", exact: &[], prefixes: &[], default: Some("layout-21402") },
    ElementAttrRule { tag: "boundingBox", exact: &[], prefixes: &[], default: Some("layout-21302") },
    ElementAttrRule { tag: "position", exact: &[], prefixes: &[("layout:", "layout-21203")], default: Some("layout-21202") },
    ElementAttrRule { tag: "referenceGlyph", exact: &[], prefixes: &[("layout:", "layout-21104")], default: Some("layout-21102") },
    ElementAttrRule { tag: "speciesReferenceGlyph", exact: &[], prefixes: &[("layout:", "layout-21004")], default: Some("layout-21002") },
    ElementAttrRule { tag: "textGlyph", exact: &[], prefixes: &[("layout:", "layout-20904")], default: Some("layout-20902") },
    ElementAttrRule { tag: "listOfSubGlyphs", exact: &[], prefixes: &[], default: Some("layout-20813") },
    ElementAttrRule { tag: "listOfReferenceGlyphs", exact: &[], prefixes: &[], default: Some("layout-20811") },
    ElementAttrRule { tag: "generalGlyph", exact: &[], prefixes: &[("layout:", "layout-20804")], default: Some("layout-20802") },
    ElementAttrRule { tag: "listOfSpeciesReferenceGlyphs", exact: &[], prefixes: &[], default: Some("layout-20711") },
    ElementAttrRule { tag: "reactionGlyph", exact: &[], prefixes: &[("layout:", "layout-20704")], default: Some("layout-20702") },
    ElementAttrRule { tag: "speciesGlyph", exact: &[], prefixes: &[("layout:", "layout-20604")], default: Some("layout-20602") },
    ElementAttrRule { tag: "compartmentGlyph", exact: &[], prefixes: &[("layout:", "layout-20504")], default: Some("layout-20502") },
    ElementAttrRule { tag: "graphicalObject", exact: &[], prefixes: &[("layout:", "layout-20404")], default: Some("layout-20402") },
    ElementAttrRule { tag: "listOfTextGlyphs", exact: &[], prefixes: &[], default: Some("layout-20316") },
    ElementAttrRule { tag: "listOfAdditionalGraphicalObjects", exact: &[], prefixes: &[], default: Some("layout-20313") },
    ElementAttrRule { tag: "listOfReactionGlyphs", exact: &[], prefixes: &[], default: Some("layout-20311") },
    ElementAttrRule { tag: "listOfSpeciesGlyphs", exact: &[], prefixes: &[], default: Some("layout-20309") },
    ElementAttrRule { tag: "listOfCompartmentGlyphs", exact: &[], prefixes: &[], default: Some("layout-20307") },
    ElementAttrRule { tag: "layout", exact: &[], prefixes: &[("layout:", "layout-20305")], default: Some("layout-20302") },
];

/// One row of [`CHILD_RULES`]: the rule a stray child of one element is
/// reported under. `package` answers by the child's package namespace (a
/// `None` rule is the caller's fallback — core rule 10102 — not the core
/// answer); `core` answers for a child whose namespace is none of the listed
/// package namespaces.
pub(crate) struct ElementChildRule {
    pub(crate) tag: &'static str,
    pub(crate) package: &'static [(&'static str, Option<&'static str>)],
    pub(crate) core: Option<&'static str>,
}

/// The rule of every (element, child) content-model violation, 109 rows,
/// in the order the former `tag_to_allowed_child_rule_id` arms stood in, with
/// the package halves of the former `allowed_child_rule_id` merged in. One row
/// per line, as above.
#[rustfmt::skip]
pub(crate) const CHILD_RULES: &[ElementChildRule] = &[
    ElementChildRule { tag: "listOfFunctionDefinitions", package: &[], core: Some("20206") },
    ElementChildRule { tag: "listOfUnitDefinitions", package: &[], core: Some("20207") },
    ElementChildRule { tag: "listOfCompartments", package: &[], core: Some("20208") },
    ElementChildRule { tag: "listOfSpecies", package: &[], core: Some("20209") },
    ElementChildRule { tag: "listOfParameters", package: &[], core: Some("20210") },
    ElementChildRule { tag: "listOfInitialAssignments", package: &[], core: Some("20211") },
    ElementChildRule { tag: "listOfRules", package: &[], core: Some("20212") },
    ElementChildRule { tag: "listOfConstraints", package: &[], core: Some("20213") },
    ElementChildRule { tag: "listOfReactions", package: &[], core: Some("20214") },
    ElementChildRule { tag: "listOfEvents", package: &[], core: Some("20215") },
    ElementChildRule { tag: "listOfUnits", package: &[], core: Some("20415") },
    ElementChildRule { tag: "listOfReactants", package: &[], core: Some("21104") },
    ElementChildRule { tag: "listOfProducts", package: &[], core: Some("21104") },
    ElementChildRule { tag: "listOfModifiers", package: &[], core: Some("21105") },
    ElementChildRule { tag: "listOfEventAssignments", package: &[], core: Some("21223") },
    ElementChildRule { tag: "listOfLocalParameters", package: &[], core: Some("21128") },
    ElementChildRule { tag: "listOfFluxObjectives", package: &[], core: Some("fbc-20508") },
    ElementChildRule { tag: "listOfObjectives", package: &[], core: Some("fbc-20204") },
    ElementChildRule { tag: "listOfGeneProducts", package: &[], core: Some("fbc-20211") },
    ElementChildRule { tag: "objective", package: &[("fbc", Some("fbc-20506"))], core: Some("fbc-20502") },
    ElementChildRule { tag: "fluxObjective", package: &[("fbc", None)], core: Some("fbc-20602") },
    ElementChildRule { tag: "geneProductAssociation", package: &[("fbc", Some("fbc-20805"))], core: Some("fbc-20802") },
    ElementChildRule { tag: "geneProductRef", package: &[("fbc", None)], core: Some("fbc-20902") },
    ElementChildRule { tag: "and", package: &[("fbc", Some("fbc-21003"))], core: Some("fbc-21002") },
    ElementChildRule { tag: "or", package: &[("fbc", Some("fbc-21103"))], core: Some("fbc-21102") },
    ElementChildRule { tag: "geneProduct", package: &[("fbc", None)], core: Some("fbc-21202") },
    ElementChildRule { tag: "listOfTransitions", package: &[], core: Some("qual-20203") },
    ElementChildRule { tag: "listOfQualitativeSpecies", package: &[], core: Some("qual-20204") },
    ElementChildRule { tag: "qualitativeSpecies", package: &[("qual", None)], core: Some("qual-20302") },
    ElementChildRule { tag: "transition", package: &[("qual", Some("qual-20405"))], core: Some("qual-20402") },
    ElementChildRule { tag: "listOfInputs", package: &[], core: Some("qual-20407") },
    ElementChildRule { tag: "listOfOutputs", package: &[], core: Some("qual-20408") },
    ElementChildRule { tag: "listOfFunctionTerms", package: &[], core: Some("qual-20409") },
    ElementChildRule { tag: "input", package: &[("qual", None)], core: Some("qual-20502") },
    ElementChildRule { tag: "output", package: &[("qual", None)], core: Some("qual-20602") },
    ElementChildRule { tag: "defaultTerm", package: &[("qual", None)], core: Some("qual-20702") },
    ElementChildRule { tag: "functionTerm", package: &[("qual", Some("qual-20804"))], core: Some("qual-20802") },
    ElementChildRule { tag: "boundingBox", package: &[("layout", Some("layout-21303"))], core: Some("layout-21301") },
    ElementChildRule { tag: "layout", package: &[], core: Some("layout-20301") },
    ElementChildRule { tag: "listOfLayouts", package: &[], core: Some("layout-20203") },
    ElementChildRule { tag: "listOfCompartmentGlyphs", package: &[], core: Some("layout-20308") },
    ElementChildRule { tag: "listOfSpeciesGlyphs", package: &[], core: Some("layout-20310") },
    ElementChildRule { tag: "listOfReactionGlyphs", package: &[], core: Some("layout-20312") },
    ElementChildRule { tag: "listOfAdditionalGraphicalObjects", package: &[], core: Some("layout-20314") },
    ElementChildRule { tag: "listOfTextGlyphs", package: &[], core: Some("layout-20317") },
    ElementChildRule { tag: "listOfSpeciesReferenceGlyphs", package: &[], core: Some("layout-20710") },
    ElementChildRule { tag: "listOfReferenceGlyphs", package: &[], core: Some("layout-20810") },
    ElementChildRule { tag: "listOfSubGlyphs", package: &[], core: Some("layout-20812") },
    ElementChildRule { tag: "listOfCurveSegments", package: &[], core: Some("layout-21406") },
    ElementChildRule { tag: "graphicalObject", package: &[("layout", Some("layout-20403"))], core: Some("layout-20401") },
    ElementChildRule { tag: "compartmentGlyph", package: &[("layout", Some("layout-20503"))], core: Some("layout-20501") },
    ElementChildRule { tag: "speciesGlyph", package: &[("layout", Some("layout-20603"))], core: Some("layout-20601") },
    ElementChildRule { tag: "reactionGlyph", package: &[("layout", Some("layout-20703"))], core: Some("layout-20701") },
    ElementChildRule { tag: "generalGlyph", package: &[("layout", Some("layout-20803"))], core: Some("layout-20801") },
    ElementChildRule { tag: "textGlyph", package: &[("layout", Some("layout-20903"))], core: Some("layout-20901") },
    ElementChildRule { tag: "speciesReferenceGlyph", package: &[("layout", Some("layout-21003"))], core: Some("layout-21001") },
    ElementChildRule { tag: "referenceGlyph", package: &[("layout", Some("layout-21103"))], core: Some("layout-21101") },
    ElementChildRule { tag: "curve", package: &[("layout", Some("layout-21403"))], core: Some("layout-21401") },
    ElementChildRule { tag: "dimensions", package: &[], core: Some("layout-21701") },
    ElementChildRule { tag: "listOfReplacedElements", package: &[], core: Some("comp-20102") },
    ElementChildRule { tag: "listOfModelDefinitions", package: &[], core: Some("comp-20207") },
    ElementChildRule { tag: "listOfExternalModelDefinitions", package: &[], core: Some("comp-20208") },
    ElementChildRule { tag: "externalModelDefinition", package: &[], core: Some("comp-20302") },
    ElementChildRule { tag: "listOfSubmodels", package: &[], core: Some("comp-20503") },
    ElementChildRule { tag: "listOfPorts", package: &[], core: Some("comp-20504") },
    ElementChildRule { tag: "submodel", package: &[], core: Some("comp-20602") },
    ElementChildRule { tag: "listOfDeletions", package: &[], core: Some("comp-20605") },
    ElementChildRule { tag: "listOfGroups", package: &[], core: Some("groups-20203") },
    ElementChildRule { tag: "group", package: &[], core: Some("groups-20302") },
    ElementChildRule { tag: "listOfMembers", package: &[], core: Some("groups-20308") },
    ElementChildRule { tag: "member", package: &[], core: Some("groups-20402") },
    ElementChildRule { tag: "listOfChangedMaths", package: &[], core: Some("req-20102") },
    ElementChildRule { tag: "changedMath", package: &[], core: Some("req-20202") },
    ElementChildRule { tag: "listOfSpeciesTypes", package: &[], core: Some("multi-20204") },
    ElementChildRule { tag: "speciesType", package: &[], core: Some("multi-20402") },
    ElementChildRule { tag: "bindingSiteSpeciesType", package: &[], core: Some("multi-20402") },
    ElementChildRule { tag: "listOfSpeciesFeatureTypes", package: &[], core: Some("multi-20407") },
    ElementChildRule { tag: "speciesFeatureType", package: &[], core: Some("multi-20602") },
    ElementChildRule { tag: "listOfPossibleSpeciesFeatureValues", package: &[], core: Some("multi-20607") },
    ElementChildRule { tag: "listOfSpeciesTypeInstances", package: &[], core: Some("multi-20410") },
    ElementChildRule { tag: "listOfSpeciesTypeComponentIndexes", package: &[], core: Some("multi-20413") },
    ElementChildRule { tag: "listOfInSpeciesTypeBonds", package: &[], core: Some("multi-20416") },
    ElementChildRule { tag: "possibleSpeciesFeatureValue", package: &[], core: Some("multi-20702") },
    ElementChildRule { tag: "speciesTypeInstance", package: &[], core: Some("multi-20802") },
    ElementChildRule { tag: "speciesTypeComponentIndex", package: &[], core: Some("multi-20902") },
    ElementChildRule { tag: "inSpeciesTypeBond", package: &[], core: Some("multi-21102") },
    ElementChildRule { tag: "listOfOutwardBindingSites", package: &[], core: Some("multi-21205") },
    ElementChildRule { tag: "outwardBindingSite", package: &[], core: Some("multi-21302") },
    ElementChildRule { tag: "listOfSpeciesFeatures", package: &[], core: Some("multi-21209") },
    ElementChildRule { tag: "subListOfSpeciesFeatures", package: &[], core: Some("multi-21211") },
    ElementChildRule { tag: "speciesFeature", package: &[], core: Some("multi-21402") },
    ElementChildRule { tag: "listOfSpeciesFeatureValues", package: &[], core: Some("multi-21410") },
    ElementChildRule { tag: "speciesFeatureValue", package: &[], core: Some("multi-21502") },
    ElementChildRule { tag: "speciesTypeComponentMapInProduct", package: &[], core: Some("multi-21902") },
    ElementChildRule { tag: "intraSpeciesReaction", package: &[], core: Some("multi-21602") },
    ElementChildRule { tag: "listOfSpeciesTypeComponentMapsInProduct", package: &[], core: Some("multi-21803") },
    ElementChildRule { tag: "compartmentReference", package: &[], core: Some("multi-22002") },
    ElementChildRule { tag: "listOfCompartmentReferences", package: &[], core: Some("multi-20309") },
    ElementChildRule { tag: "listOfDynElements", package: &[], core: Some("dyn-20205") },
    ElementChildRule { tag: "dynElement", package: &[("dyn", None)], core: Some("dyn-20303") },
    ElementChildRule { tag: "listOfSpatialComponents", package: &[], core: Some("dyn-20403") },
    ElementChildRule { tag: "spatialComponent", package: &[("dyn", None)], core: Some("dyn-20503") },
    ElementChildRule { tag: "listOfDimensions", package: &[], core: Some("arrays-20102") },
    ElementChildRule { tag: "listOfIndices", package: &[], core: Some("arrays-20110") },
    ElementChildRule { tag: "listOfUncertainties", package: &[], core: Some("distrib-20202") },
    ElementChildRule { tag: "uncertainty", package: &[("distrib", Some("distrib-20403"))], core: Some("distrib-20402") },
    ElementChildRule { tag: "uncertParameter", package: &[("distrib", Some("distrib-20304"))], core: Some("distrib-20302") },
    ElementChildRule { tag: "uncertSpan", package: &[("distrib", None)], core: Some("distrib-20502") },
    ElementChildRule { tag: "listOfUncertParameters", package: &[], core: Some("distrib-20310") },
];

/// The rule of every missing required child, 57 rows keyed by the
/// parent's tag (the order of the former `tag_to_required_child_rule_id` arms).
#[rustfmt::skip]
pub(crate) const REQUIRED_CHILD_RULES: &[(&str, &str)] = &[
    ("sbml", "20201"),
    ("functionDefinition", "20306"),
    ("initialAssignment", "20804"),
    ("assignmentRule", "20907"),
    ("rateRule", "20907"),
    ("algebraicRule", "20907"),
    ("constraint", "21007"),
    ("kineticLaw", "21130"),
    ("trigger", "21209"),
    ("delay", "21210"),
    ("eventAssignment", "21213"),
    ("priority", "21231"),
    ("event", "21201"),
    ("layout", "layout-20315"),
    ("listOfLayouts", "layout-20202"),
    ("listOfCompartmentGlyphs", "layout-20304"),
    ("listOfSpeciesGlyphs", "layout-20304"),
    ("listOfReactionGlyphs", "layout-20304"),
    ("listOfTextGlyphs", "layout-20304"),
    ("listOfAdditionalGraphicalObjects", "layout-20304"),
    ("listOfSpeciesReferenceGlyphs", "layout-20712"),
    ("listOfCurveSegments", "layout-21407"),
    ("reactionGlyph", "layout-20703"),
    ("graphicalObject", "layout-20407"),
    ("textGlyph", "layout-20903"),
    ("boundingBox", "layout-21303"),
    ("curve", "layout-21403"),
    ("listOfFunctionTerms", "qual-20409"),
    ("transition", "qual-20405"),
    ("listOfQualitativeSpecies", "qual-20202"),
    ("listOfTransitions", "qual-20202"),
    ("listOfInputs", "qual-20406"),
    ("listOfOutputs", "qual-20406"),
    ("functionTerm", "qual-20804"),
    ("listOfReplacedElements", "comp-20104"),
    ("listOfModelDefinitions", "comp-20206"),
    ("listOfExternalModelDefinitions", "comp-20206"),
    ("listOfSubmodels", "comp-20502"),
    ("listOfPorts", "comp-20502"),
    ("listOfDeletions", "comp-20604"),
    ("listOfSpatialComponents", "dyn-20402"),
    ("listOfGroups", "groups-20202"),
    ("listOfMembers", "groups-20307"),
    ("listOfChangedMaths", "req-20104"),
    ("listOfSpeciesFeatureTypes", "multi-20405"),
    ("listOfSpeciesTypeInstances", "multi-20405"),
    ("listOfSpeciesTypeComponentIndexes", "multi-20405"),
    ("listOfInSpeciesTypeBonds", "multi-20405"),
    ("listOfPossibleSpeciesFeatureValues", "multi-20608"),
    ("speciesFeatureType", "multi-20605"),
    ("listOfOutwardBindingSites", "multi-21203"),
    ("listOfSpeciesFeatureValues", "multi-21408"),
    ("listOfCompartmentReferences", "multi-20307"),
    ("listOfSpeciesTypeComponentMapsInProduct", "multi-21801"),
    ("index", "arrays-20306"),
    ("objective", "fbc-20506"),
    ("listOfFluxObjectives", "fbc-20507"),
];

/// One row of [`UNIQUE_CHILD_RULES`]: `(tag, child, rule)`, where `*` is the
/// wildcard of the former match's `_`. The rows are scanned in order and the
/// first that fits wins — the order of the former `match` arms is part of
/// their meaning (the specific `model`/`reaction`/`layout` rows stand before
/// their catch-alls, the child-only rows of any tag stand before the
/// per-tag ones that could shadow them).
#[rustfmt::skip]
pub(crate) const UNIQUE_CHILD_RULES: &[(&str, &str, &str)] = &[
    ("*", "annotation", "10404"),
    ("*", "notes", "10805"),
    ("*", "listOfDimensions", "arrays-20101"),
    ("*", "listOfIndices", "arrays-20109"),
    ("index", "math", "arrays-20306"),
    ("sbml", "model", "20201"),
    ("model", "listOfLayouts", "layout-20201"),
    ("model", "listOfGeneProducts", "fbc-20201"),
    ("model", "listOfObjectives", "fbc-20201"),
    ("model", "listOfUserDefinedConstraints", "fbc-20201"),
    ("model", "listOfTransitions", "qual-20201"),
    ("model", "listOfQualitativeSpecies", "qual-20201"),
    ("objective", "listOfFluxObjectives", "fbc-20506"),
    ("geneProductAssociation", "geneProductRef", "fbc-20805"),
    ("geneProductAssociation", "and", "fbc-20805"),
    ("geneProductAssociation", "or", "fbc-20805"),
    ("model", "listOfSpeciesTypes", "multi-20201"),
    ("compartment", "listOfCompartmentReferences", "multi-20306"),
    ("speciesType", "listOfSpeciesFeatureTypes", "multi-20406"),
    ("bindingSiteSpeciesType", "listOfSpeciesFeatureTypes", "multi-20406"),
    ("speciesType", "listOfSpeciesTypeInstances", "multi-20409"),
    ("bindingSiteSpeciesType", "listOfSpeciesTypeInstances", "multi-20409"),
    ("speciesType", "listOfSpeciesTypeComponentIndexes", "multi-20412"),
    ("bindingSiteSpeciesType", "listOfSpeciesTypeComponentIndexes", "multi-20412"),
    ("speciesType", "listOfInSpeciesTypeBonds", "multi-20415"),
    ("bindingSiteSpeciesType", "listOfInSpeciesTypeBonds", "multi-20415"),
    ("speciesFeatureType", "listOfPossibleSpeciesFeatureValues", "multi-20605"),
    ("speciesFeature", "listOfSpeciesFeatureValues", "multi-21407"),
    ("event", "listOfDynElements", "dyn-20203"),
    ("compartment", "listOfSpatialComponents", "dyn-20401"),
    ("sbml", "listOfModelDefinitions", "comp-20205"),
    ("sbml", "listOfExternalModelDefinitions", "comp-20211"),
    ("model", "listOfSubmodels", "comp-20501"),
    ("model", "listOfPorts", "comp-20501"),
    ("model", "listOfGroups", "groups-20201"),
    ("group", "listOfMembers", "groups-20304"),
    ("*", "listOfChangedMaths", "req-20101"),
    ("*", "listOfUncertainties", "distrib-20201"),
    ("uncertainty", "listOfUncertParameters", "distrib-20403"),
    ("uncertParameter", "listOfUncertParameters", "distrib-20304"),
    ("uncertParameter", "math", "distrib-20304"),
    ("submodel", "listOfDeletions", "comp-20603"),
    ("*", "listOfReplacedElements", "comp-20101"),
    ("*", "replacedBy", "comp-20105"),
    ("model", "*", "20205"),
    ("functionDefinition", "math", "20306"),
    ("unitDefinition", "listOfUnits", "20414"),
    ("initialAssignment", "math", "20804"),
    ("assignmentRule", "math", "20907"),
    ("rateRule", "math", "20907"),
    ("algebraicRule", "math", "20907"),
    ("constraint", "math", "21007"),
    ("constraint", "message", "21008"),
    ("reaction", "geneProductAssociation", "fbc-20701"),
    ("reaction", "*", "21106"),
    ("kineticLaw", "listOfLocalParameters", "21127"),
    ("kineticLaw", "math", "21130"),
    ("event", "trigger", "21201"),
    ("trigger", "math", "21209"),
    ("delay", "math", "21210"),
    ("event", "delay", "21221"),
    ("event", "listOfEventAssignments", "21222"),
    ("event", "priority", "21230"),
    ("priority", "math", "21231"),
    ("eventAssignment", "math", "21213"),
    ("transition", "listOfFunctionTerms", "qual-20405"),
    ("transition", "listOfInputs", "qual-20405"),
    ("transition", "listOfOutputs", "qual-20405"),
    ("listOfFunctionTerms", "defaultTerm", "qual-20409"),
    ("functionTerm", "math", "qual-20804"),
    ("layout", "dimensions", "layout-20315"),
    ("layout", "*", "layout-20303"),
    ("boundingBox", "position", "layout-21303"),
    ("boundingBox", "dimensions", "layout-21303"),
    ("curve", "listOfCurveSegments", "layout-21403"),
    ("graphicalObject", "boundingBox", "layout-20403"),
    ("compartmentGlyph", "boundingBox", "layout-20503"),
    ("speciesGlyph", "boundingBox", "layout-20603"),
    ("reactionGlyph", "boundingBox", "layout-20703"),
    ("reactionGlyph", "curve", "layout-20703"),
    ("reactionGlyph", "listOfSpeciesReferenceGlyphs", "layout-20703"),
    ("generalGlyph", "boundingBox", "layout-20803"),
    ("generalGlyph", "curve", "layout-20803"),
    ("generalGlyph", "listOfReferenceGlyphs", "layout-20803"),
    ("generalGlyph", "listOfSubGlyphs", "layout-20803"),
    ("textGlyph", "boundingBox", "layout-20903"),
    ("speciesReferenceGlyph", "boundingBox", "layout-21003"),
    ("speciesReferenceGlyph", "curve", "layout-21003"),
    ("referenceGlyph", "boundingBox", "layout-21103"),
    ("referenceGlyph", "curve", "layout-21103"),
];
// ============================================================================
// The namespace dimension of the schema (fix 11, stage 2 of the simplification
// programme).
//
// The tables above are keyed by an element's local name alone, and a permission
// they grant is a statement about a *name*: a core `<listOfGroups>` satisfies
// the row that permits a `groups:listOfGroups`, although no Level 3 core
// namespace defines an element of that name. The table below is the missing
// half, keyed by (namespace, element): one row per namespace that defines an
// element of the name, grouped by namespace, so the check reads both halves and
// [`permits`] answers "may this name be written in this namespace in this
// version". Its only production reader is
// [`validate_allowed_children`](crate::core::validation::type_check::validate_allowed_children).
//
// The rows are derived from the schemas in the specification checkout: the core
// row from `RelaxNG/sbml-core/*.rng` (the Level 3 Version 2 grammar, the
// version the tables above describe), the package rows from
// `RelaxNG/sbml-<package>/*.rng` for the ten modelled packages. Two names are
// declared by two packages, `boundingBox` and `curve` (`layout` and `render`),
// and appear in both rows; the render package is not modelled, so its row never
// matches a document's namespace and is recorded rather than dropped. Six names
// the permitted-children tables allow have no row at all, because no grammar in
// the checkout declares them (`bindingSiteSpeciesType`, the four release-shape
// uncertainty names, and `math`, deliberately absent: rule `10201` and the
// special case in `validate_allowed_children` report a `math` outside the
// MathML namespace, and a row would make one child two reports);
// `the_exception_list_is_exact` pins the six.
//
// [`CORE_IN_LEVEL_2`] is the level half of the same fact: the two names the
// Level 2 core grammar (`sbml-level-2/version-5/schema/sbml.xsd` - the checkout
// has no Level 2 RelaxNG) also declares, which a Level 2 document may write in
// the core namespace and a Level 3 document may not.

/// The namespaces that define an element of each name the permitted-children
/// tables permit, grouped by namespace: `""` is the core namespace, the others
/// are package prefixes. The rows are the Level 3 Version 2 statement of which
/// namespace defines each name; the name lists are sorted, and a name appears in
/// two rows when two packages declare it.
#[rustfmt::skip]
pub(crate) const CHILD_NAMESPACES: &[(&str, &[&str])] = &[
    ("", &[
        "algebraicRule", "annotation", "assignmentRule", "compartment", "constraint", "delay",
        "event", "eventAssignment", "functionDefinition", "initialAssignment", "kineticLaw",
        "listOfCompartmentTypes", "listOfCompartments", "listOfConstraints",
        "listOfEventAssignments", "listOfEvents", "listOfFunctionDefinitions",
        "listOfInitialAssignments", "listOfLocalParameters", "listOfModifiers", "listOfParameters",
        "listOfProducts", "listOfReactants", "listOfReactions", "listOfRules", "listOfSpecies",
        "listOfUnitDefinitions", "listOfUnits", "localParameter", "message", "model",
        "modifierSpeciesReference", "notes", "parameter", "priority", "rateRule", "reaction",
        "species", "speciesReference", "stoichiometryMath", "trigger", "unit", "unitDefinition",
    ]),
    ("arrays", &["dimension", "index", "listOfDimensions", "listOfIndices"]),
    ("comp", &[
        "deletion", "externalModelDefinition", "listOfDeletions", "listOfExternalModelDefinitions",
        "listOfModelDefinitions", "listOfPorts", "listOfReplacedElements", "listOfSubmodels",
        "modelDefinition", "port", "replacedBy", "replacedElement", "sBaseRef", "sbaseRef",
        "submodel",
    ]),
    ("distrib", &["distribInput", "drawFromDistribution", "listOfDistribInputs", "uncertainty"]),
    ("dyn", &["dynElement", "listOfDynElements", "listOfSpatialComponents", "spatialComponent"]),
    ("fbc", &[
        "and", "fluxObjective", "geneProduct", "geneProductAssociation", "geneProductRef",
        "listOfFluxObjectives", "listOfGeneProducts", "listOfObjectives", "objective", "or",
    ]),
    ("groups", &["group", "listOfGroups", "listOfMembers", "member"]),
    ("layout", &[
        "basePoint1", "basePoint2", "boundingBox", "compartmentGlyph", "curve", "curveSegment",
        "dimensions", "end", "generalGlyph", "graphicalObject", "layout",
        "listOfAdditionalGraphicalObjects", "listOfCompartmentGlyphs", "listOfCurveSegments",
        "listOfLayouts", "listOfReactionGlyphs", "listOfReferenceGlyphs", "listOfSpeciesGlyphs",
        "listOfSpeciesReferenceGlyphs", "listOfSubGlyphs", "listOfTextGlyphs", "position",
        "reactionGlyph", "referenceGlyph", "speciesGlyph", "speciesReferenceGlyph", "start",
        "textGlyph",
    ]),
    ("multi", &[
        "compartmentReference", "inSpeciesTypeBond", "intraSpeciesReaction",
        "listOfCompartmentReferences", "listOfInSpeciesTypeBonds", "listOfOutwardBindingSites",
        "listOfPossibleSpeciesFeatureValues", "listOfSpeciesFeatureTypes",
        "listOfSpeciesFeatureValues", "listOfSpeciesFeatures", "listOfSpeciesTypeComponentIndexes",
        "listOfSpeciesTypeComponentMapsInProduct", "listOfSpeciesTypeInstances",
        "listOfSpeciesTypes", "outwardBindingSite", "possibleSpeciesFeatureValue",
        "speciesFeature", "speciesFeatureType", "speciesFeatureValue", "speciesType",
        "speciesTypeComponentIndex", "speciesTypeComponentMapInProduct", "speciesTypeInstance",
        "subListOfSpeciesFeatures",
    ]),
    ("qual", &[
        "defaultTerm", "functionTerm", "input", "listOfFunctionTerms", "listOfInputs",
        "listOfOutputs", "listOfQualitativeSpecies", "listOfTransitions", "output",
        "qualitativeSpecies", "transition",
    ]),
    ("render", &["boundingBox", "curve"]),
    ("req", &["changedMath", "listOfChangedMaths"]),
];

/// The two names the Level 2 core grammar also declares, beside the Level 3
/// `multi` package element of the same name: a Level 2 document may write them
/// in the core namespace, a Level 3 document may not. The measured pair is pinned
/// by `the_level_two_names_are_the_measured_ones`.
pub(crate) const CORE_IN_LEVEL_2: &[&str] = &["listOfSpeciesTypes", "speciesType"];

/// Whether `name` may be written in `namespace_url` in a document of `version`.
///
/// The schema's namespace dimension, keyed by (namespace, element): a document
/// may write the name in the core namespace when the core row of
/// [`CHILD_NAMESPACES`] lists it or [`CORE_IN_LEVEL_2`] does and the document is
/// Level 2, and in a package's namespace when the package's row lists it. A name
/// the schema does not know at all is accepted: the check this answers for is a
/// check on names, and a name no grammar in the specification checkout declares
/// cannot be placed.
pub(crate) fn permits(name: &str, namespace_url: &str, version: LevelVersion) -> bool {
    if !namespace_defines_anywhere(name) {
        return true;
    }
    if is_core_namespace(namespace_url) {
        namespace_defines("", name) || (CORE_IN_LEVEL_2.contains(&name) && version.level() == 2)
    } else {
        package_of_namespace_url(namespace_url)
            .is_some_and(|package| !package.is_empty() && namespace_defines(package, name))
    }
}

/// Whether the row of `namespace` lists `name`.
fn namespace_defines(namespace: &str, name: &str) -> bool {
    CHILD_NAMESPACES
        .iter()
        .any(|&(ns, names)| ns == namespace && names.contains(&name))
}

/// Whether any row lists `name`: the table knows the name at all.
fn namespace_defines_anywhere(name: &str) -> bool {
    CHILD_NAMESPACES
        .iter()
        .any(|&(_, names)| names.contains(&name))
}

// ---------------------------------------------------------------------------
// The package-attribute rows and the data-type rules of the typed core attributes
// are schema facts, and this module is where the schema lives; the pass that reads
// the package-attribute rows is `package_rules.rs`. Adding a package means adding
// rows to both.
// ---------------------------------------------------------------------------

/// The rule that states the data type of one attribute of one element.
pub(crate) struct AttributeTypeRule {
    /// The element the attribute belongs to, by its local name (`compartment`).
    pub(crate) element: &'static str,
    /// The attribute, named the way `ATTRIBUTE_TYPES` names it: without a namespace prefix.
    pub(crate) attribute: &'static str,
    /// The specification rule that states the attribute's data type.
    pub(crate) rule: &'static str,
}

/// The data-type rule of every typed core attribute the specification states one for, 24 rows.
///
/// The element tables say *which* attributes an element types and *what* type each one has
/// ([`ATTRIBUTE_TYPES`]), and the type check reads every one of them. When the read fails, the
/// report has to name a rule, and the core specification states the data type of each typed
/// attribute in a rule of its own: `20515` is "the attribute `size` on a `Compartment` object must
/// have a value of type `double`", `20622` is the same sentence for `Species@constant`. This table
/// is the row per rule that turns a failed read into a report under the specification's id, and
/// [`report_violation`] is the one evaluator that walks the rows.
///
/// Where the specification states no rule for a value, the report stays the library's own
/// `SANITY_CHECK` diagnostic. That is the case for the Level 2 attributes the element tables type
/// through a delta (`species@charge`, `unit@offset`): Level 2 states no numbered validation rules,
/// so there is no id to report under.
///
/// Two rules of the specification are deliberately absent:
///
///   * `20107` (the `xmlns` attribute of the document root must be a string) cannot fail: every
///     value the parser accepts is a string, and the root's namespace declaration is not an
///     attribute the crate reads at all.
///   * an attribute of a *package* is typed by the package's own value rules
///     ([`crate::constants::package_value_rules`]), not here.
///
/// The Level 3 Version 1 and Version 2 documents number these rules identically, with one
/// exception: `reaction@fast` exists only in Version 1, where its data-type rule is `21109`;
/// Version 2 removed both the attribute and the rule.
///
/// One row is not a lexical space but a *closed set of tokens*: `20410` states that the value of
/// `unit@kind` must be one of the base units the rule enumerates. [`report_violation`] is the same
/// for it, but the read behind it is the version-aware one
/// ([`crate::constants::deltas::ATTRIBUTE_VALUE_DELTAS`]): the enumerated set is the same 33 units
/// in both Level 3 versions and differs in Level 2, where Version 1 adds `Celsius` and every
/// version of the level lacks `avogadro`.
///
/// The order is the order of the specification (the class, then the attribute), which keeps a diff
/// of this table readable and lets a reader find the row of an element in one look. One row per
/// line, as the rule tables above are: the rows are data, and rustfmt would expand every row into
/// five lines.
#[rustfmt::skip]
pub(crate) const ATTRIBUTE_TYPE_RULES: &[AttributeTypeRule] = &[
    AttributeTypeRule { element: "sbml", attribute: "level", rule: "20105" },
    AttributeTypeRule { element: "sbml", attribute: "version", rule: "20106" },
    // The only row whose value space is a closed set of tokens rather than a lexical
    // space: `20410` enumerates the base units, and the tokens a published version
    // adds or removes are the version delta of `crate::constants::deltas::ATTRIBUTE_VALUE_DELTAS`.
    // The read behind it is the version-aware one (the enumerated set is the same 33
    // units in both Level 3 versions and differs in Level 2, where Version 1 adds
    // `Celsius` and every version of the level lacks `avogadro`).
    AttributeTypeRule { element: "unit", attribute: "kind", rule: "20410" },
    AttributeTypeRule { element: "unit", attribute: "exponent", rule: "20416" },
    AttributeTypeRule { element: "unit", attribute: "scale", rule: "20417" },
    AttributeTypeRule { element: "unit", attribute: "multiplier", rule: "20418" },
    AttributeTypeRule { element: "compartment", attribute: "spatialDimensions", rule: "20514" },
    AttributeTypeRule { element: "compartment", attribute: "size", rule: "20515" },
    AttributeTypeRule { element: "compartment", attribute: "constant", rule: "20516" },
    AttributeTypeRule { element: "species", attribute: "initialAmount", rule: "20618" },
    AttributeTypeRule { element: "species", attribute: "initialConcentration", rule: "20619" },
    AttributeTypeRule { element: "species", attribute: "hasOnlySubstanceUnits", rule: "20620" },
    AttributeTypeRule { element: "species", attribute: "boundaryCondition", rule: "20621" },
    AttributeTypeRule { element: "species", attribute: "constant", rule: "20622" },
    AttributeTypeRule { element: "parameter", attribute: "value", rule: "20703" },
    AttributeTypeRule { element: "parameter", attribute: "constant", rule: "20704" },
    AttributeTypeRule { element: "reaction", attribute: "reversible", rule: "21108" },
    // A Version 1 delta: `ATTRIBUTE_TYPE_DELTAS` adds the attribute for Level 3 Version 1
    // and for Level 2, so the row is live for a Version 1 document and never read for a
    // Version 2 one.
    AttributeTypeRule { element: "reaction", attribute: "fast", rule: "21109" },
    AttributeTypeRule { element: "speciesReference", attribute: "stoichiometry", rule: "21114" },
    AttributeTypeRule { element: "speciesReference", attribute: "constant", rule: "21115" },
    AttributeTypeRule { element: "localParameter", attribute: "value", rule: "21171" },
    AttributeTypeRule { element: "event", attribute: "useValuesFromTriggerTime", rule: "21208" },
    AttributeTypeRule { element: "trigger", attribute: "persistent", rule: "21228" },
    AttributeTypeRule { element: "trigger", attribute: "initialValue", rule: "21229" },
];

/// The rule that states the data type of `attribute` on `element`, if the specification states one.
///
/// The type check reports through [`report_violation`]; this is the question its tests ask, so it
/// is compiled with them.
#[cfg(test)]
pub(crate) fn rule_of(element: &str, attribute: &str) -> Option<&'static str> {
    ATTRIBUTE_TYPE_RULES
        .iter()
        .find(|row| row.element == element && row.attribute == attribute)
        .map(|row| row.rule)
}

/// Report the value of a core attribute that does not conform to the data type of the
/// specification, under the rule that states the data type.
///
/// Returns whether a row described the attribute: `false` means the specification states no rule
/// for this value, and the caller reports the library's own diagnostic instead.
pub(crate) fn report_violation(
    element: &XmlElement,
    attribute: &str,
    error: &str,
    issues: &mut Vec<SbmlIssue>,
) -> bool {
    let element_name = element.tag_name();
    for row in ATTRIBUTE_TYPE_RULES {
        if row.element != element_name.as_str() || row.attribute != attribute {
            continue;
        }
        let message = format!(
            "The value of the attribute [{attribute}] on the element <{element_name}> must \
             conform to the data type of the specification: {error}"
        );
        issues.push(SbmlIssue::new(row.rule, element, message));
        return true;
    }
    false
}

/// The attributes one element of a package permits, and the rule that says so.
///
/// The `permitted` list holds *local* names in the namespace of the element's package (so a row for
/// a Layout element lists `id`, not `layout:id`): the namespace is the row's `package` field, and
/// keeping the local name alone means the row does not repeat the package in every entry.
pub(crate) struct PackageAttributeRule {
    /// The rule id, which has to be a descriptor of the crate's rule table.
    pub(crate) id: &'static str,
    /// The tag name of the element the rule is about.
    pub(crate) element: &'static str,
    /// The namespace of the package that owns the element.
    pub(crate) package: Namespace,
    /// The attributes the element permits in the package's namespace, by local name.
    pub(crate) permitted: &'static [&'static str],
    /// The requirement, adapted from the specification's own sentence.
    pub(crate) message: &'static str,
}

/// Every package-attribute rule of this crate, one row per rule.
///
/// The list is grouped by package in the order the packages joined the crate (Layout, FBC, comp,
/// Groups, Required Elements, multi, distrib, dyn, arrays, Qualitative Models), and each row - or the
/// block comment that opens a package's rows - names the specification section the permitted set
/// comes from.
///
/// A row reaches the documents of every published version of its package, except the ones whose
/// version's appendix withdraws the row's rule
/// ([`crate::constants::packages::is_withdrawn_for_element`]): `fbc-20205` is the one row where that
/// applies today, because Flux Balance Constraints Version 3 retired both the rule and the element.
///
/// A row is the whole declaration of its rule:
///
///  * it is reported under its own rule id, and the id must be registered in the crate's rule table
///    ([`RuleSet::CORE`](crate::RuleSet)), which is what keeps a row from inventing a rule;
///  * its message is built from the specification sentence it carries, so the report reads as the
///    rule does rather than as a generic "unknown attribute";
///  * it is checked only for the elements it names, so a row cannot change the report of a document
///    that carries no such element - which is what makes a row's blast radius reviewable (the
///    corpus walk of the commit that adds it sees exactly that rule's documents).
///
/// ## Why the constraint is a *whitelist per element* rather than a check on every package attribute
///
/// The obvious implementation - report every attribute in a package namespace that the element's row
/// of the attribute tables does not list - was considered and rejected. The element tables are
/// the *crate's* summary of several specifications and of what the typed view reads, and their holes
/// are not defects of the documents, so the wholesale form reported valid ones:
///
///  * the tables have no row at all for `<fbc:fluxBound>`, an element without a typed class, and
///    the corpus documents that write it are legal;
///  * and a row can be one *name* out of date without anything noticing, because a prefixed
///    attribute is never compared against it: a row spelling `layout:originText` where the
///    specification's rule `layout-20904` and every other table spell `layout:originOfText` would
///    go unreported - the row is not consulted for a prefixed name - and a wholesale check would
///    have made such a name load-bearing for exactly the question it was never maintained to
///    answer.
///
/// A per-rule row cannot do that: it names the element and the attributes it permits, and it is
/// added only where the specification states the constraint and the corpus can check it.
pub(crate) const PACKAGE_ATTRIBUTE_RULES: &[PackageAttributeRule] = &[
    // Layout, appendix "Validation of SBML documents". The package states the attribute set of a
    // class in *two* rules: the core half, which is the same sentence for every class ("A <class>
    // object may have the optional attributes `metaid` and `sboTerm` defined by SBML Level 3 Core.
    // No other attributes from the SBML Level 3 Core namespace are permitted on a <class>", rules
    // `layout-20302`, `-20402`, `-20502` and so on) and which the element table's row states; and
    // the package half, which is the sentence each row below carries and which the tables cannot
    // check (see the module documentation). Each class's package half is a rule of its own -
    // `layout-20305` for a `layout`, `-20404` for a `graphicalObject` - so that is the id its row
    // reports under, and the set is transcribed from the sentence name by name: `layout-20904`
    // permits `layout:originOfText`, which the corpus writes 827 times.
    //
    // The element of every row below is visited by the walk of `crate::validation::package_rules`,
    // which visits every element of the document, so a row needs no call site of its own - not even
    // for the list containers, which have no typed class (contrast `fbc-20205`, whose *core* half
    // needs one for exactly that reason).
    //
    // The container rows first. Their sentence is the same for all eight - "No other attributes
    // from the SBML Level 3 Core namespace or the Layout namespace are permitted" - so each row
    // permits no attribute of the package, and the two core ones are checked by the element table.
    PackageAttributeRule {
        id: "layout-20204",
        element: "listOfLayouts",
        package: NS_LAYOUT,
        permitted: &[],
        message: "A <listOfLayouts> object may have the optional attributes 'metaid' and 'sboTerm' \
                  defined by SBML Level 3 Core: no attribute of the Layout namespace is permitted \
                  on it.",
    },
    PackageAttributeRule {
        id: "layout-20307",
        element: "listOfCompartmentGlyphs",
        package: NS_LAYOUT,
        permitted: &[],
        message: "A <listOfCompartmentGlyphs> object may have the optional attributes 'metaid' and \
                  'sboTerm' defined by SBML Level 3 Core: no attribute of the Layout namespace is \
                  permitted on it.",
    },
    PackageAttributeRule {
        id: "layout-20309",
        element: "listOfSpeciesGlyphs",
        package: NS_LAYOUT,
        permitted: &[],
        message: "A <listOfSpeciesGlyphs> object may have the optional attributes 'metaid' and \
                  'sboTerm' defined by SBML Level 3 Core: no attribute of the Layout namespace is \
                  permitted on it.",
    },
    PackageAttributeRule {
        id: "layout-20311",
        element: "listOfReactionGlyphs",
        package: NS_LAYOUT,
        permitted: &[],
        message: "A <listOfReactionGlyphs> object may have the optional attributes 'metaid' and \
                  'sboTerm' defined by SBML Level 3 Core: no attribute of the Layout namespace is \
                  permitted on it.",
    },
    PackageAttributeRule {
        id: "layout-20313",
        element: "listOfAdditionalGraphicalObjects",
        package: NS_LAYOUT,
        permitted: &[],
        message: "A <listOfAdditionalGraphicalObjects> object may have the optional attributes \
                  'metaid' and 'sboTerm' defined by SBML Level 3 Core: no attribute of the Layout \
                  namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "layout-20316",
        element: "listOfTextGlyphs",
        package: NS_LAYOUT,
        permitted: &[],
        message: "A <listOfTextGlyphs> object may have the optional attributes 'metaid' and \
                  'sboTerm' defined by SBML Level 3 Core: no attribute of the Layout namespace is \
                  permitted on it.",
    },
    PackageAttributeRule {
        id: "layout-20711",
        element: "listOfSpeciesReferenceGlyphs",
        package: NS_LAYOUT,
        permitted: &[],
        message: "A <listOfSpeciesReferenceGlyphs> object may have the optional attributes 'metaid' \
                  and 'sboTerm' defined by SBML Level 3 Core: no attribute of the Layout namespace \
                  is permitted on it.",
    },
    PackageAttributeRule {
        id: "layout-20811",
        element: "listOfReferenceGlyphs",
        package: NS_LAYOUT,
        permitted: &[],
        message: "A <listOfReferenceGlyphs> object may have the optional attributes 'metaid' and \
                  'sboTerm' defined by SBML Level 3 Core: no attribute of the Layout namespace is \
                  permitted on it.",
    },
    PackageAttributeRule {
        id: "layout-20813",
        element: "listOfSubGlyphs",
        package: NS_LAYOUT,
        permitted: &[],
        message: "A <listOfSubGlyphs> object may have the optional attributes 'metaid' and \
                  'sboTerm' defined by SBML Level 3 Core: no attribute of the Layout namespace is \
                  permitted on it.",
    },
    // The classes. Every one of them is a rule of its own, and the set each row permits is the
    // sentence's own list of names, required and optional alike (a row states what an element
    // *permits*; which of the names it also requires is the element table's required half).
    //
    // `layout-20305`: "A LayoutClass object must have the required attribute `layout:id` and may
    // have the optional attribute `layout:name`. No other attributes from the SBML Level 3 Layout
    // namespace are permitted on a LayoutClass object."
    PackageAttributeRule {
        id: "layout-20305",
        element: "layout",
        package: NS_LAYOUT,
        permitted: &["id", "name"],
        message: "A <layout> object (a LayoutClass) must have the required attribute 'layout:id' \
                  and may have the optional attribute 'layout:name'; no other attribute of the \
                  Layout namespace is permitted on it.",
    },
    // `layout-20404`: "must have the required attribute `layout:id` and may have the optional
    // attribute `layout:metaidRef`".
    PackageAttributeRule {
        id: "layout-20404",
        element: "graphicalObject",
        package: NS_LAYOUT,
        permitted: &["id", "metaidRef"],
        message: "A <graphicalObject> object must have the required attribute 'layout:id' and may \
                  have the optional attribute 'layout:metaidRef'; no other attribute of the Layout \
                  namespace is permitted on it.",
    },
    // `layout-20504`: "must have the required attribute `layout:id` and may have the optional
    // attributes `layout:metaidRef`, `layout:compartment` or `layout:order`".
    PackageAttributeRule {
        id: "layout-20504",
        element: "compartmentGlyph",
        package: NS_LAYOUT,
        permitted: &["id", "metaidRef", "compartment", "order"],
        message: "A <compartmentGlyph> object must have the required attribute 'layout:id' and may \
                  have the optional attributes 'layout:metaidRef', 'layout:compartment' or \
                  'layout:order'; no other attribute of the Layout namespace is permitted on it.",
    },
    // `layout-20604`: "must have the required attribute `layout:id` and may have the optional
    // attribute `layout:metaidRef` or `layout:species`".
    PackageAttributeRule {
        id: "layout-20604",
        element: "speciesGlyph",
        package: NS_LAYOUT,
        permitted: &["id", "metaidRef", "species"],
        message: "A <speciesGlyph> object must have the required attribute 'layout:id' and may have \
                  the optional attribute 'layout:metaidRef' or 'layout:species'; no other attribute \
                  of the Layout namespace is permitted on it.",
    },
    // `layout-20704`: the same sentence with `layout:reaction` for a `reactionGlyph`.
    PackageAttributeRule {
        id: "layout-20704",
        element: "reactionGlyph",
        package: NS_LAYOUT,
        permitted: &["id", "metaidRef", "reaction"],
        message: "A <reactionGlyph> object must have the required attribute 'layout:id' and may \
                  have the optional attribute 'layout:metaidRef' or 'layout:reaction'; no other \
                  attribute of the Layout namespace is permitted on it.",
    },
    // `layout-20804`: the same sentence with `layout:reference` for a `generalGlyph`.
    PackageAttributeRule {
        id: "layout-20804",
        element: "generalGlyph",
        package: NS_LAYOUT,
        permitted: &["id", "metaidRef", "reference"],
        message: "A <generalGlyph> object must have the required attribute 'layout:id' and may have \
                  the optional attribute 'layout:metaidRef' or 'layout:reference'; no other \
                  attribute of the Layout namespace is permitted on it.",
    },
    // `layout-20904`: "must have the required attribute `layout:id` and may have the optional
    // attributes `layout:metaidRef`, `layout:graphicalObject`, `layout:text` and
    // `layout:originOfText`". The last name is the one the corpus writes 827 times in 175
    // documents, and the element table's row of `textGlyph` spelled it `originText` until that row
    // was corrected alongside this one - the module documentation's example of why a row is
    // transcribed from the sentence and not from that table.
    PackageAttributeRule {
        id: "layout-20904",
        element: "textGlyph",
        package: NS_LAYOUT,
        permitted: &["id", "metaidRef", "graphicalObject", "text", "originOfText"],
        message: "A <textGlyph> object must have the required attribute 'layout:id' and may have the \
                  optional attributes 'layout:metaidRef', 'layout:graphicalObject', 'layout:text' \
                  and 'layout:originOfText'; no other attribute of the Layout namespace is \
                  permitted on it.",
    },
    // `layout-21004`: "must have the required attributes `layout:id` and `layout:speciesGlyph` and
    // may have the optional attribute `layout:metaidRef` or `layout:speciesReference` and
    // `layout:role`".
    PackageAttributeRule {
        id: "layout-21004",
        element: "speciesReferenceGlyph",
        package: NS_LAYOUT,
        permitted: &["id", "speciesGlyph", "metaidRef", "speciesReference", "role"],
        message: "A <speciesReferenceGlyph> object must have the required attributes 'layout:id' \
                  and 'layout:speciesGlyph' and may have the optional attribute \
                  'layout:metaidRef' or 'layout:speciesReference' and 'layout:role'; no other \
                  attribute of the Layout namespace is permitted on it.",
    },
    // `layout-21104`: "must have the required attributes `layout:id` and `layout:glyph` and may have
    // the optional attribute `layout:metaidRef` or `layout:reference` and `layout:role`".
    PackageAttributeRule {
        id: "layout-21104",
        element: "referenceGlyph",
        package: NS_LAYOUT,
        permitted: &["id", "glyph", "metaidRef", "reference", "role"],
        message: "A <referenceGlyph> object must have the required attributes 'layout:id' and \
                  'layout:glyph' and may have the optional attribute 'layout:metaidRef' or \
                  'layout:reference' and 'layout:role'; no other attribute of the Layout namespace \
                  is permitted on it.",
    },
    // `layout-21703`: "must have the required attributes `layout:width` and `layout:height` and may
    // have the optional attributes `layout:id` and `layout:depth`".
    PackageAttributeRule {
        id: "layout-21703",
        element: "dimensions",
        package: NS_LAYOUT,
        permitted: &["width", "height", "id", "depth"],
        message: "A <dimensions> object must have the required attributes 'layout:width' and \
                  'layout:height' and may have the optional attributes 'layout:id' and \
                  'layout:depth'; no other attribute of the Layout namespace is permitted on it.",
    },
    // The `point` class is five element names and one rule (`layout-21203`): a `position` of a
    // `boundingBox` and the `start`, `end` and two base points of a curve segment are all
    // `<point>`s, so they share the sentence "must have the required attributes `layout:x` and
    // `layout:y` and may have the optional attributes `layout:id` and `layout:z`". The table is
    // keyed by element name, so the class takes five rows - the same shape `multi-21701` has for
    // the two reference elements it covers.
    PackageAttributeRule {
        id: "layout-21203",
        element: "position",
        package: NS_LAYOUT,
        permitted: &["x", "y", "id", "z"],
        message: "A <position> object (a Point) must have the required attributes 'layout:x' and \
                  'layout:y' and may have the optional attributes 'layout:id' and 'layout:z'; no \
                  other attribute of the Layout namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "layout-21203",
        element: "start",
        package: NS_LAYOUT,
        permitted: &["x", "y", "id", "z"],
        message: "A <start> object (a Point) must have the required attributes 'layout:x' and \
                  'layout:y' and may have the optional attributes 'layout:id' and 'layout:z'; no \
                  other attribute of the Layout namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "layout-21203",
        element: "end",
        package: NS_LAYOUT,
        permitted: &["x", "y", "id", "z"],
        message: "An <end> object (a Point) must have the required attributes 'layout:x' and \
                  'layout:y' and may have the optional attributes 'layout:id' and 'layout:z'; no \
                  other attribute of the Layout namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "layout-21203",
        element: "basePoint1",
        package: NS_LAYOUT,
        permitted: &["x", "y", "id", "z"],
        message: "A <basePoint1> object (a Point) must have the required attributes 'layout:x' and \
                  'layout:y' and may have the optional attributes 'layout:id' and 'layout:z'; no \
                  other attribute of the Layout namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "layout-21203",
        element: "basePoint2",
        package: NS_LAYOUT,
        permitted: &["x", "y", "id", "z"],
        message: "A <basePoint2> object (a Point) must have the required attributes 'layout:x' and \
                  'layout:y' and may have the optional attributes 'layout:id' and 'layout:z'; no \
                  other attribute of the Layout namespace is permitted on it.",
    },
    // The bounding box and the curve state their package half in one sentence each: a boundingBox
    // may carry the optional `layout:id` and no other Layout attribute, and a curve carries no
    // Layout attribute at all. The core half of both sentences (`metaid` and `sboTerm` only) is the
    // element table's row, which grants those two and nothing else.
    PackageAttributeRule {
        id: "layout-21304",
        element: "boundingBox",
        package: NS_LAYOUT,
        permitted: &["id"],
        message: "A <boundingBox> object may have the optional attribute 'layout:id'; no other \
                  attribute of the Layout namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "layout-21404",
        element: "curve",
        package: NS_LAYOUT,
        permitted: &[],
        message: "No attribute of the Layout namespace is permitted on a <curve> object.",
    },
    // Two Layout attribute-set rules are *not* rows of this table: the curve segments, `-21504` for
    // a `LineSegment` and `-21604` for a `CubicBezier`. They are unreachable here for a structural
    // reason rather than a missing descriptor: a `<curveSegment>` is one element whose two shapes
    // the `xsi:type` discriminator names, so the rule an attribute of one breaks depends on that
    // discriminator, and a row of this table - which is keyed on the element name alone - would
    // report one id for both shapes. The crate reports them from the curve-segment check that reads
    // the discriminator (`crate::layout::validation::curve`). The ninth container, `layout-21405`
    // for a `listOfCurveSegments`, *has* a descriptor and the same sentence as the eight container
    // rows above, but no corpus document writes a Layout attribute on one, so its row would be a
    // statement the corpus cannot confirm; it is owed to the change set that can.
    // FBC, section 3.3, rule `fbc-20205`: "A `<listOfFluxBounds>` object may have the optional
    // attributes 'metaid' and 'sboTerm' defined by SBML Level 3 Core. No other attributes from the
    // SBML Level 3 Core namespace or the Flux Balance Constraints namespace are permitted on a
    // `<listOfFluxBounds>` object." The element exists in Version 1 and Version 2 only - Version 3
    // retired the rule and the construct with it - and the row is version-independent, because a
    // rule reaches every published version of its package except the ones whose appendix withdraws
    // it (`crate::constants::packages::is_withdrawn`).
    //
    // The element has no typed class in this crate, so the *core* half of the same sentence is
    // reported from somewhere else: `crate::constraint::validation` calls
    // `validate_allowed_attributes` on the element, which is the check every typed element gets
    // from the type check (see `ALLOWED_ATTRIBUTES`'s `listOfFluxBounds` row).
    PackageAttributeRule {
        id: "fbc-20205",
        element: "listOfFluxBounds",
        package: NS_FBC,
        permitted: &[],
        message: "A <listOfFluxBounds> object may have the optional attributes 'metaid' and \
                  'sboTerm' defined by SBML Level 3 Core; no attribute of the Flux Balance \
                  Constraints namespace is permitted on it.",
    },
    // FBC, section 3.8: "A `<listOfFluxObjectives>` object may have the optional 'metaid' and
    // 'sboTerm' defined by SBML Level 3 Core. No other attributes from the SBML Level 3 Core
    // namespace or the Flux Balance Constraints namespace are permitted on a
    // `<listOfFluxObjectives>` object."
    PackageAttributeRule {
        id: "fbc-20509",
        element: "listOfFluxObjectives",
        package: NS_FBC,
        permitted: &[],
        message: "A <listOfFluxObjectives> object may have the optional 'metaid' and 'sboTerm' \
                  defined by SBML Level 3 Core; no attribute of the Flux Balance Constraints \
                  namespace is permitted on it.",
    },
    // FBC, section 3.4: "A SBML `<species>` object may have the optional attributes 'fbc:charge'
    // and 'fbc:chemicalFormula'. No other attributes from the Flux Balance Constraints namespaces
    // are permitted on a `<species>`."
    PackageAttributeRule {
        id: "fbc-20301",
        element: "species",
        package: NS_FBC,
        permitted: &["charge", "chemicalFormula"],
        message: "A <species> object may carry the optional attributes 'fbc:charge' and \
                  'fbc:chemicalFormula'; no other attribute of the Flux Balance Constraints \
                  namespace is permitted on it.",
    },
    // FBC, section 3.11: "An SBML `<reaction>` object may have the optional attributes
    // 'fbc:lowerFluxBound' and 'fbc:upperFluxBound'. No other attributes from the Flux Balance
    // Constraints namespaces are permitted on a `<reaction>`."
    PackageAttributeRule {
        id: "fbc-20702",
        element: "reaction",
        package: NS_FBC,
        permitted: &["lowerFluxBound", "upperFluxBound"],
        message: "A <reaction> object may carry the optional attributes 'fbc:lowerFluxBound' and \
                  'fbc:upperFluxBound'; no other attribute of the Flux Balance Constraints \
                  namespace is permitted on it.",
    },
    // FBC, section 3.6: "A `<geneProductAssociation>` object may have the optional attributes
    // 'fbc:id' and 'fbc:name'. No other attributes from the SBML Level 3 Flux Balance Constraints
    // namespace are permitted on a `<geneProductAssociation>` object."
    PackageAttributeRule {
        id: "fbc-20803",
        element: "geneProductAssociation",
        package: NS_FBC,
        permitted: &["id", "name"],
        message: "A <geneProductAssociation> object may carry the optional attributes 'fbc:id' \
                  and 'fbc:name'; no other attribute of the Flux Balance Constraints namespace is \
                  permitted on it.",
    },
    // The rest of the package's attribute sets, in the order of the appendix the checkout holds -
    // Flux Balance Constraints **Version 3** (`sbml-level-3/version-1/fbc/spec/apdx-validation.tex`,
    // `\packageVersion{Version 3, Release 1}`), which is the only source of the package this
    // repository has. The three published versions state the same rule ids with different sets, and
    // a row below takes the *union* the corpus needs: the corpus's 66 Version 1 and 120 Version 2
    // documents write `fbc:activeObjective`, `fbc:id`, `fbc:label`, `fbc:associatedSpecies`,
    // `fbc:variableType` and the rest of the names below (measured by a whole-corpus scan of the
    // elementary FBC-namespace attributes), so a set transcribed from Version 3 alone would report
    // valid Version 1 and 2 documents. The direction of the error is the safe one where the versions
    // disagree about a *required* attribute: a name a later version requires is permitted for an
    // earlier version's document rather than reported (see `fbc-20603`). The cost of taking the
    // union is the mirror of that: a Version 1 or Version 2 document that writes a name only a later
    // version permits (`fbc:variableType` or `fbc:reaction2` on a `<fluxObjective>`) goes unreported,
    // which is accepted here because such a document is not the one the row's sentence describes and
    // because the same attribute is a Version 1 or Version 2 *error the corpus has no document for*.
    //
    // `fbc-20206`: "A ListOfObjectives object may have the optional attributes metaid and sboTerm
    // defined by SBML Level 3 Core. Additionally the ListOfObjectives must contain the attribute
    // fbc:activeObjective. No other attributes from the SBML Level 3 Core namespace or the Flux
    // Balance Constraints namespace are permitted on a ListOfObjectives object." (Version 1 and 2
    // make `fbc:activeObjective` optional; the row permits it either way.)
    PackageAttributeRule {
        id: "fbc-20206",
        element: "listOfObjectives",
        package: NS_FBC,
        permitted: &["activeObjective"],
        message: "A <listOfObjectives> object may have the optional attributes 'metaid' and \
                  'sboTerm' defined by SBML Level 3 Core and carries 'fbc:activeObjective'; no other \
                  attribute of the Flux Balance Constraints namespace is permitted on it.",
    },
    // `fbc-20212`: "A ListOfGeneProducts object may have the optional SBML Level 3 Core attributes
    // metaid and sboTerm. No other attributes from the SBML Level 3 Core namespaces are permitted on
    // a ListOfGeneProducts object." Gene products are a Version 2 construct (Version 1 has none, and
    // the row is version-agnostic like every row of this table), so the row reaches the documents
    // that have the element and says nothing about the ones that cannot. The sentence names no Flux
    // Balance Constraints attribute,
    // so the package's half of it is that the class has none - which is what the row states, and
    // what the same sentence's sibling `fbc-20214` is read as (that rule's own corpus fail document
    // writes an `fbc:` attribute). No corpus document writes one on a `listOfGeneProducts`, so the
    // row is a statement the corpus confirms only by silence.
    PackageAttributeRule {
        id: "fbc-20212",
        element: "listOfGeneProducts",
        package: NS_FBC,
        permitted: &[],
        message: "A <listOfGeneProducts> object may have the optional attributes 'metaid' and \
                  'sboTerm' defined by SBML Level 3 Core: no attribute of the Flux Balance \
                  Constraints namespace is permitted on it.",
    },
    // `fbc-20503`: "An Objective object must have the required attributes fbc:id and fbc:type, and
    // may have the optional attribute fbc:name. No other attributes from the SBML Level 3 Flux
    // Balance Constraints namespaces are permitted on an Objective object."
    PackageAttributeRule {
        id: "fbc-20503",
        element: "objective",
        package: NS_FBC,
        permitted: &["id", "type", "name"],
        message: "An <objective> object must have the required attributes 'fbc:id' and 'fbc:type' \
                  and may have the optional attribute 'fbc:name'; no other attribute of the Flux \
                  Balance Constraints namespace is permitted on it.",
    },
    // `fbc-20603`: "A FluxObjective object must have the required attributes fbc:reaction,
    // fbc:coefficient, and fbc:variableType and may have the optional attributes fbc:reaction2,
    // fbc:id, and fbc:name. No other attributes from the SBML Level 3 Flux Balance Constraints
    // namespace are permitted on a FluxObjective object." Version 1 and Version 2 do not have
    // `fbc:variableType` at all, so the row permits it without requiring it.
    PackageAttributeRule {
        id: "fbc-20603",
        element: "fluxObjective",
        package: NS_FBC,
        permitted: &["reaction", "coefficient", "variableType", "reaction2", "id", "name"],
        message: "A <fluxObjective> object must have the required attributes 'fbc:reaction' and \
                  'fbc:coefficient' - and, from Version 3, 'fbc:variableType' - and may have the \
                  optional attributes 'fbc:reaction2', 'fbc:id' and 'fbc:name'; no other attribute \
                  of the Flux Balance Constraints namespace is permitted on it.",
    },
    // `fbc-20903`: "A GeneProductRef object must have the required attributes fbc:geneProduct and
    // may have the optional attributes fbc:id and fbc:name. No other attributes from the SBML Level
    // 3 Flux Balance Constraints namespaces are permitted on a GeneProductRef object."
    PackageAttributeRule {
        id: "fbc-20903",
        element: "geneProductRef",
        package: NS_FBC,
        permitted: &["geneProduct", "id", "name"],
        message: "A <geneProductRef> object must have the required attribute 'fbc:geneProduct' and \
                  may have the optional attributes 'fbc:id' and 'fbc:name'; no other attribute of \
                  the Flux Balance Constraints namespace is permitted on it.",
    },
    // `fbc-21203`: "A GeneProduct object must have the required attributes fbc:id and fbc:label,
    // and may have the optional attributes fbc:name and fbc:associatedSpecies. No other attributes
    // from the SBML Level 3 Flux Balance Constraints namespaces are permitted on a GeneProduct
    // object."
    PackageAttributeRule {
        id: "fbc-21203",
        element: "geneProduct",
        package: NS_FBC,
        permitted: &["id", "label", "name", "associatedSpecies"],
        message: "A <geneProduct> object must have the required attributes 'fbc:id' and \
                  'fbc:label' and may have the optional attributes 'fbc:name' and \
                  'fbc:associatedSpecies'; no other attribute of the Flux Balance Constraints \
                  namespace is permitted on it.",
    },
    // `fbc-20209`: "A Model object must have the required attribute fbc:strict. No other attributes
    // from the SBML Level 3 Flux Balance Constraints namespaces are permitted on a Model object." A
    // `<model>` is a core element, so its element-table row states the core half and this row states
    // the package's; the requirement itself is the other half of the same sentence and is reported as
    // core rule 20222, which is what `docs/design/package-coverage.md` says about the id. The corpus
    // writes `fbc:strict` on 196 `<model>`s and no other attribute of the namespace there, so the row
    // can report no valid document.
    PackageAttributeRule {
        id: "fbc-20209",
        element: "model",
        package: NS_FBC,
        permitted: &["strict"],
        message: "A <model> object must have the required attribute 'fbc:strict'; no other attribute \
                  of the Flux Balance Constraints namespace is permitted on it.",
    },
    // The six elements of the Version 3 appendix that have **no element-table row and no typed
    // class** in this crate are not rows of this table either, because a type-checked element gets
    // its *core* half from its element-table row and a row here would police half a sentence while
    // the other half stayed invisible:
    //
    //  * `listOfUserDefinedConstraints` (`fbc-20214`), `userDefinedConstraint` (`fbc-21403`),
    //    `listOfUserDefinedConstraintComponents` (`fbc-21409`) and
    //    `userDefinedConstraintComponent` (`fbc-21303`), all new in Version 3;
    //  * `listOfKeyValuePairs`, whose attribute set is *two* rules: `fbc-201508` requires the
    //    `fbc:xmlns` attribute and permits no other of the namespace, and `fbc-21509` states its core
    //    half (the two optional Core attributes and nothing else). A `permitted: &[]` container row
    //    would therefore be a transcription bug - the set is `{xmlns}` from one rule and the other is
    //    the core half this table cannot state without the element row - and `keyValuePair` itself
    //    (`fbc-21503`) is in the same position ("must have the required attribute 'fbc:key', and may
    //    have the optional attributes 'fbc:id', 'fbc:name', 'fbc:value' and 'fbc:uri'");
    //  * and the Version 1 and Version 2 `fluxBound` (`fbc-20403`, whose rule sentence the corpus's
    //    own expectation file quotes: "must have the required attributes 'fbc:reaction',
    //    'fbc:operation' and 'fbc:value', and may have the optional attributes 'fbc:id' and
    //    'fbc:name'"; Version 3 retires the construct).
    //
    // None of the six has a `RuleDescriptor` in this crate either, so each needs the id registered
    // before a row can be written.
    // comp, section 3.6 (rule comp-20103): "A ListOfReplacedElements object may have the optional attributes metaid and sboTerm defined by SBML Level 3 Core. No other attributes from the SBML Level 3 Core namespace or the Hierarchical Model Composition namespace are permitted"
    PackageAttributeRule {
        id: "comp-20103",
        element: "listOfReplacedElements",
        package: NS_COMP,
        permitted: &[],
        message: "A <listOfReplacedElements> object may carry the optional 'metaid' and 'sboTerm' of SBML Level 3 Core; no attribute of the comp namespace is permitted on it.",
    },
    // comp, section 3.3 (rule comp-20209): the same sentence for ListOfModelDefinitions
    PackageAttributeRule {
        id: "comp-20209",
        element: "listOfModelDefinitions",
        package: NS_COMP,
        permitted: &[],
        message: "A <listOfModelDefinitions> object may carry the optional 'metaid' and 'sboTerm' of SBML Level 3 Core; no attribute of the comp namespace is permitted on it.",
    },
    // comp, section 3.3 (rule comp-20210): the same sentence for ListOfExternalModelDefinitions
    PackageAttributeRule {
        id: "comp-20210",
        element: "listOfExternalModelDefinitions",
        package: NS_COMP,
        permitted: &[],
        message: "A <listOfExternalModelDefinitions> object may carry the optional 'metaid' and 'sboTerm' of SBML Level 3 Core; no attribute of the comp namespace is permitted on it.",
    },
    // comp, section 3.2 (rule comp-20505): the same sentence for ListOfSubmodels
    PackageAttributeRule {
        id: "comp-20505",
        element: "listOfSubmodels",
        package: NS_COMP,
        permitted: &[],
        message: "A <listOfSubmodels> object may carry the optional 'metaid' and 'sboTerm' of SBML Level 3 Core; no attribute of the comp namespace is permitted on it.",
    },
    // comp, section 3.2 (rule comp-20506): the same sentence for ListOfPorts
    PackageAttributeRule {
        id: "comp-20506",
        element: "listOfPorts",
        package: NS_COMP,
        permitted: &[],
        message: "A <listOfPorts> object may carry the optional 'metaid' and 'sboTerm' of SBML Level 3 Core; no attribute of the comp namespace is permitted on it.",
    },
    // comp, section 3.4 (rule comp-20606): the same sentence for ListOfDeletions
    PackageAttributeRule {
        id: "comp-20606",
        element: "listOfDeletions",
        package: NS_COMP,
        permitted: &[],
        message: "A <listOfDeletions> object may carry the optional 'metaid' and 'sboTerm' of SBML Level 3 Core; no attribute of the comp namespace is permitted on it.",
    },
    // comp, section 3.2 (rule comp-20607): "A Submodel object must have the attributes comp:id and comp:modelRef because they are required, and may also have the optional attributes comp:name, comp:timeConversionFactor, and/or comp:extentConversionFactor. No other attributes from the Hierarchical Model Composition namespace are permitted on a Submodel object."
    PackageAttributeRule {
        id: "comp-20607",
        element: "submodel",
        package: NS_COMP,
        permitted: &["id", "name", "modelRef", "timeConversionFactor", "extentConversionFactor"],
        message: "A <submodel> object carries 'comp:id' and 'comp:modelRef' and may carry 'comp:name', 'comp:timeConversionFactor' and 'comp:extentConversionFactor'; no other attribute of the comp namespace is permitted on it.",
    },
    // comp, section 3.1 (rule comp-20303): "An ExternalModelDefinition object must have the attributes comp:id and comp:source because they are required, and may have the optional attributes comp:name, comp:modelRef, and comp:md5. No other attributes from the Hierarchical Model Composition namespace are permitted on an ExternalModelDefinition object."
    PackageAttributeRule {
        id: "comp-20303",
        element: "externalModelDefinition",
        package: NS_COMP,
        permitted: &["id", "name", "modelRef", "source", "md5"],
        message: "An <externalModelDefinition> object carries 'comp:id' and 'comp:source' and may carry 'comp:name', 'comp:modelRef' and 'comp:md5'; no other attribute of the comp namespace is permitted on it.",
    },
    // comp, section 3.6 (rule comp-20713): "A given SBaseRef object can only have a value for one of the attributes comp:portRef, comp:idRef, comp:unitRef, or comp:metaIdRef. No other attributes from the Hierarchical Model Composition namespace are permitted on an SBaseRef object."
    PackageAttributeRule {
        id: "comp-20713",
        element: "sBaseRef",
        package: NS_COMP,
        permitted: &["portRef", "idRef", "unitRef", "metaIdRef"],
        message: "An <sBaseRef> object points through one of 'comp:portRef', 'comp:idRef', 'comp:unitRef' and 'comp:metaIdRef'; no other attribute of the comp namespace is permitted on it.",
    },
    // comp, section 3.2 (rule comp-20803): "A Port object must have a value for the required attribute comp:id, and one, and only one, of the attributes comp:idRef, comp:unitRef, or comp:metaIdRef. It may also have the optional attribute comp:name. No other attributes from the Hierarchical Model Composition namespace are permitted on a Port object."
    PackageAttributeRule {
        id: "comp-20803",
        element: "port",
        package: NS_COMP,
        permitted: &["id", "name", "idRef", "unitRef", "metaIdRef"],
        message: "A <port> object carries 'comp:id' and one of 'comp:idRef', 'comp:unitRef' and 'comp:metaIdRef', and may carry 'comp:name'; no other attribute of the comp namespace is permitted on it.",
    },
    // comp, section 3.4 (rule comp-20903): "A Deletion object must have a value for one, and only one, of the attributes comp:portRef, comp:idRef, comp:unitRef, or comp:metaIdRef. It may also have the optional attributes comp:id and comp:name. No other attributes from the Hierarchical Model Composition namespace are permitted on a Deletion object."
    PackageAttributeRule {
        id: "comp-20903",
        element: "deletion",
        package: NS_COMP,
        permitted: &["id", "name", "portRef", "idRef", "unitRef", "metaIdRef"],
        message: "A <deletion> object points through one of 'comp:portRef', 'comp:idRef', 'comp:unitRef' and 'comp:metaIdRef' and may carry 'comp:id' and 'comp:name'; no other attribute of the comp namespace is permitted on it.",
    },
    // comp, section 3.5 (rule comp-21003): "A ReplacedElement object must have a value for the required attribute comp:submodelRef, and a value for one, and only one, of the following attributes: comp:portRef, comp:idRef, comp:unitRef, comp:metaIdRef, or comp:deletion. It may also have a value for the optional attribute comp:conversionFactor. No other attributes from the Hierarchical Model Composition namespace are permitted on a ReplacedElement object."
    PackageAttributeRule {
        id: "comp-21003",
        element: "replacedElement",
        package: NS_COMP,
        permitted: &["submodelRef", "portRef", "idRef", "unitRef", "metaIdRef", "deletion", "conversionFactor"],
        message: "A <replacedElement> object carries 'comp:submodelRef' and one of 'comp:portRef', 'comp:idRef', 'comp:unitRef', 'comp:metaIdRef' and 'comp:deletion', and may carry 'comp:conversionFactor'; no other attribute of the comp namespace is permitted on it.",
    },
    // comp, section 3.5 (rule comp-21103): "A ReplacedBy object must have a value for the required attribute comp:submodelRef, and a value for one, and only one, of the following other attributes: comp:portRef, comp:idRef, comp:unitRef, or comp:metaIdRef. No other attributes from the Hierarchical Model Composition namespace are permitted on a ReplacedBy object."
    PackageAttributeRule {
        id: "comp-21103",
        element: "replacedBy",
        package: NS_COMP,
        permitted: &["submodelRef", "portRef", "idRef", "unitRef", "metaIdRef"],
        message: "A <replacedBy> object carries 'comp:submodelRef' and one of 'comp:portRef', 'comp:idRef', 'comp:unitRef' and 'comp:metaIdRef'; no other attribute of the comp namespace is permitted on it.",
    },
    // groups, section 3.3 (rule groups-20303): "A Group object must have the required attribute
    // groups:kind, and may have the optional attributes groups:id and groups:name. No other
    // attributes from the SBML Level 3 Groups namespaces are permitted on a Group object."
    PackageAttributeRule {
        id: "groups-20303",
        element: "group",
        package: NS_GROUPS,
        permitted: &["kind", "id", "name"],
        message: "A <group> object carries 'groups:kind' and may carry 'groups:id' and \
                  'groups:name'; no other attribute of the Groups namespace is permitted on it.",
    },
    // groups, section 3.4 (rule groups-20310): "A ListOfMembers object may have the optional
    // attributes groups:id and groups:name. No other attributes from the SBML Level 3 Groups
    // namespaces are permitted on a ListOfMembers object."
    PackageAttributeRule {
        id: "groups-20310",
        element: "listOfMembers",
        package: NS_GROUPS,
        permitted: &["id", "name"],
        message: "A <listOfMembers> object may carry 'groups:id' and 'groups:name'; no other \
                  attribute of the Groups namespace is permitted on it.",
    },
    // groups, section 3.5 (rule groups-20403): "A Member object may have the optional attributes
    // groups:id and groups:name and must have a value for one (and exactly one) of the attributes
    // groups:idRef and groups:metaIdRef. No other attributes from the SBML Level 3 Groups
    // namespaces are permitted on a Member object." The "exactly one" half is not a permitted set,
    // so `crate::groups::validation` checks it; this row is the permitted set.
    PackageAttributeRule {
        id: "groups-20403",
        element: "member",
        package: NS_GROUPS,
        permitted: &["id", "name", "idRef", "metaIdRef"],
        message: "A <member> object may carry 'groups:id', 'groups:name', 'groups:idRef' and \
                  'groups:metaIdRef', of which exactly one of the two references must be present; \
                  no other attribute of the Groups namespace is permitted on it.",
    },
    // req, section 3.3 (rule req-20103): "A ListOfChangedMaths object may have the optional
    // attributes metaid and sboTerm defined by SBML Level 3 Core. No other attributes from the SBML
    // Level 3 Core namespace or the Required Elements namespace are permitted on a ListOfChangedMaths
    // object." The package defines no attribute for the class, so the permitted set is empty.
    PackageAttributeRule {
        id: "req-20103",
        element: "listOfChangedMaths",
        package: NS_REQ,
        permitted: &[],
        message: "A <listOfChangedMaths> object may carry the optional 'metaid' and 'sboTerm' of \
                  SBML Level 3 Core; no attribute of the Required Elements namespace is permitted on \
                  it.",
    },
    // req, section 3.4 (rule req-20203): "A ChangedMath object may have the optional attributes
    // req:id and req:name, and must have the required attributes req:changedBy and
    // req:viableWithoutChange. No other attributes from the Required Elements namespace are
    // permitted on a ChangedMath object." The required half is the row of `REQUIRED_ATTRIBUTES`.
    PackageAttributeRule {
        id: "req-20203",
        element: "changedMath",
        package: NS_REQ,
        permitted: &["id", "name", "changedBy", "viableWithoutChange"],
        message: "A <changedMath> object carries 'req:changedBy' and 'req:viableWithoutChange' and \
                  may carry 'req:id' and 'req:name'; no other attribute of the Required Elements \
                  namespace is permitted on it.",
    },
    // multi: the package half of each class's attribute set. Every row names the attributes the
    // class permits *in the multi namespace*; the core half (the `metaid` and `sboTerm` a container
    // permits, the two attributes a class with an identifier of its own permits) is the row of the
    // element tables and the rule `tag_to_attribute_rule_id` maps the element to. The sentences are
    // the ones of the released specification, Version 1 Release 2, Section A.
    PackageAttributeRule {
        id: "multi-10201",
        element: "ci",
        package: NS_MULTI,
        permitted: &["speciesReference", "representationType"],
        message: "A <ci> element in a Math object may carry 'multi:speciesReference' and \
                  'multi:representationType'; no other attribute of the multi namespace is \
                  permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-20203",
        element: "listOfSpeciesTypes",
        package: NS_MULTI,
        permitted: &[],
        message: "A <listOfSpeciesTypes> object may carry the core attributes 'metaid' and \
                  'sboTerm'; no attribute of the multi namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-20301",
        element: "compartment",
        package: NS_MULTI,
        permitted: &["isType", "compartmentType"],
        message: "A <compartment> object carries 'multi:isType' and may carry \
                  'multi:compartmentType'; no other attribute of the multi namespace is permitted \
                  on it.",
    },
    PackageAttributeRule {
        id: "multi-20308",
        element: "listOfCompartmentReferences",
        package: NS_MULTI,
        permitted: &[],
        message: "A <listOfCompartmentReferences> object may carry the core attributes 'metaid' \
                  and 'sboTerm'; no attribute of the multi namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-20403",
        element: "speciesType",
        package: NS_MULTI,
        permitted: &["id", "name", "compartment"],
        message: "A <speciesType> object carries 'multi:id' and may carry 'multi:name' and \
                  'multi:compartment'; no other attribute of the multi namespace is permitted on \
                  it.",
    },
    PackageAttributeRule {
        id: "multi-20408",
        element: "listOfSpeciesFeatureTypes",
        package: NS_MULTI,
        permitted: &[],
        message: "A <listOfSpeciesFeatureTypes> object may carry the core attributes 'metaid' and \
                  'sboTerm'; no attribute of the multi namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-20411",
        element: "listOfSpeciesTypeInstances",
        package: NS_MULTI,
        permitted: &[],
        message: "A <listOfSpeciesTypeInstances> object may carry the core attributes 'metaid' \
                  and 'sboTerm'; no attribute of the multi namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-20414",
        element: "listOfSpeciesTypeComponentIndexes",
        package: NS_MULTI,
        permitted: &[],
        message: "A <listOfSpeciesTypeComponentIndexes> object may carry the core attributes \
                  'metaid' and 'sboTerm'; no attribute of the multi namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-20417",
        element: "listOfInSpeciesTypeBonds",
        package: NS_MULTI,
        permitted: &[],
        message: "A <listOfInSpeciesTypeBonds> object may carry the core attributes 'metaid' and \
                  'sboTerm'; no attribute of the multi namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-20603",
        element: "speciesFeatureType",
        package: NS_MULTI,
        permitted: &["id", "name", "occur"],
        message: "A <speciesFeatureType> object carries 'multi:id' and 'multi:occur' and may carry \
                  'multi:name'; no other attribute of the multi namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-20606",
        element: "listOfPossibleSpeciesFeatureValues",
        package: NS_MULTI,
        permitted: &[],
        message: "A <listOfPossibleSpeciesFeatureValues> object may carry the core attributes \
                  'metaid' and 'sboTerm'; no attribute of the multi namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-20703",
        element: "possibleSpeciesFeatureValue",
        package: NS_MULTI,
        permitted: &["id", "name", "numericValue"],
        message: "A <possibleSpeciesFeatureValue> object carries 'multi:id' and may carry \
                  'multi:name' and 'multi:numericValue'; no other attribute of the multi namespace \
                  is permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-20803",
        element: "speciesTypeInstance",
        package: NS_MULTI,
        permitted: &["id", "name", "speciesType", "compartmentReference"],
        message: "A <speciesTypeInstance> object carries 'multi:id' and 'multi:speciesType' and \
                  may carry 'multi:name' and 'multi:compartmentReference'; no other attribute of \
                  the multi namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-20903",
        element: "speciesTypeComponentIndex",
        package: NS_MULTI,
        permitted: &["id", "name", "component", "identifyingParent"],
        message: "A <speciesTypeComponentIndex> object carries 'multi:id' and 'multi:component' \
                  and may carry 'multi:name' and 'multi:identifyingParent'; no other attribute of \
                  the multi namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-21103",
        element: "inSpeciesTypeBond",
        package: NS_MULTI,
        permitted: &["id", "name", "bindingSite1", "bindingSite2"],
        message: "An <inSpeciesTypeBond> object carries 'multi:bindingSite1' and \
                  'multi:bindingSite2' and may carry 'multi:id' and 'multi:name'; no other \
                  attribute of the multi namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-21201",
        element: "species",
        package: NS_MULTI,
        permitted: &["speciesType"],
        message: "A <species> object may carry the optional attribute 'multi:speciesType'; no \
                  other attribute of the multi namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-21204",
        element: "listOfOutwardBindingSites",
        package: NS_MULTI,
        permitted: &[],
        message: "A <listOfOutwardBindingSites> object may carry the core attributes 'metaid' and \
                  'sboTerm'; no attribute of the multi namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-21206",
        element: "listOfSpeciesFeatures",
        package: NS_MULTI,
        permitted: &[],
        message: "A <listOfSpeciesFeatures> object may carry the core attributes 'metaid' and \
                  'sboTerm'; no attribute of the multi namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-21207",
        element: "subListOfSpeciesFeatures",
        package: NS_MULTI,
        permitted: &["id", "name", "component", "relation"],
        message: "A <subListOfSpeciesFeatures> object may carry 'multi:id', 'multi:name' and \
                  'multi:component' and carries the required attribute 'multi:relation'; no other \
                  attribute of the multi namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-21303",
        element: "outwardBindingSite",
        package: NS_MULTI,
        permitted: &["id", "name", "bindingStatus", "component"],
        message: "An <outwardBindingSite> object carries 'multi:bindingStatus' and \
                  'multi:component' and may carry 'multi:id' and 'multi:name'; no other attribute \
                  of the multi namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-21403",
        element: "speciesFeature",
        package: NS_MULTI,
        permitted: &["id", "name", "speciesFeatureType", "occur", "component"],
        message: "A <speciesFeature> object carries 'multi:speciesFeatureType' and 'multi:occur' \
                  and may carry 'multi:id', 'multi:name' and 'multi:component'; no other attribute \
                  of the multi namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-21409",
        element: "listOfSpeciesFeatureValues",
        package: NS_MULTI,
        permitted: &[],
        message: "A <listOfSpeciesFeatureValues> object may carry the core attributes 'metaid' \
                  and 'sboTerm'; no attribute of the multi namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-21503",
        element: "speciesFeatureValue",
        package: NS_MULTI,
        permitted: &["value"],
        message: "A <speciesFeatureValue> object carries the required attribute 'multi:value'; no \
                  other attribute of the multi namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-21601",
        element: "intraSpeciesReaction",
        package: NS_MULTI,
        permitted: &[],
        message: "An <intraSpeciesReaction> object may carry the core attributes and subobjects \
                  of a reaction; no attribute of the multi namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-21701",
        element: "speciesReference",
        package: NS_MULTI,
        permitted: &["compartmentReference"],
        message: "A <speciesReference> object may carry the optional attribute \
                  'multi:compartmentReference'; no other attribute of the multi namespace is \
                  permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-21701",
        element: "modifierSpeciesReference",
        package: NS_MULTI,
        permitted: &["compartmentReference"],
        message: "A <modifierSpeciesReference> object may carry the optional attribute \
                  'multi:compartmentReference'; no other attribute of the multi namespace is \
                  permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-21802",
        element: "listOfSpeciesTypeComponentMapsInProduct",
        package: NS_MULTI,
        permitted: &[],
        message: "A <listOfSpeciesTypeComponentMapsInProduct> object may carry the core attributes \
                  'metaid' and 'sboTerm'; no attribute of the multi namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-21903",
        element: "speciesTypeComponentMapInProduct",
        package: NS_MULTI,
        permitted: &["id", "name", "reactant", "reactantComponent", "productComponent"],
        message: "A <speciesTypeComponentMapInProduct> object carries 'multi:reactant', \
                  'multi:reactantComponent' and 'multi:productComponent' and may carry 'multi:id' \
                  and 'multi:name'; no other attribute of the multi namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "multi-22003",
        element: "compartmentReference",
        package: NS_MULTI,
        permitted: &["id", "name", "compartment"],
        message: "A <compartmentReference> object carries 'multi:compartment' and may carry \
                  'multi:id' and 'multi:name'; no other attribute of the multi namespace is \
                  permitted on it.",
    },
    // distrib package
    //  The classes of the package state their permitted attribute set in the second half of a
    //  sentence whose first half is the core set, and the rows below are those halves. The two rules
    //  that also state a *required* attribute (`distrib-20303`, `distrib-20503`) are one row each,
    //  because a row's `permitted` list is the whole of what the class allows. The two rules about a
    //  container name the other class in their last sentence (`distrib-20312` says "on an UncertSpan
    //  object" about a `listOfUncertParameters`, and `distrib-20404` says the same about an
    //  Uncertainty); the rows state the element the rule opens with.
    //  Rule `distrib-20203` is the *Core* half of the class's attribute set ("A \ListOfUncertainties
    //  object may have the optional SBML Level~3 Core attributes \token{metaid} and
    //  \token{sboTerm}. No other attributes from the SBML Level~3 Core namespaces are permitted"),
    //  so its package half is the two identifiers the class carries: rule `distrib-10301` names the
    //  class in the sentence that adds "the `distrib:id` attribute of every `ListOfUncertainties`,
    //  `Uncertainty`, `UncertParameter` and `UncertSpan`" to the model's SId namespace, and
    //  `distrib:name` is the companion the DistribBase class gives every class of the package. A
    //  `distrib:id` or `distrib:name` on the list is therefore legal (and `distrib-10302`/`10303`
    //  are the rules about their values), while any other attribute of the package is not.
    PackageAttributeRule {
        id: "distrib-20203",
        element: "listOfUncertainties",
        package: NS_DISTRIB,
        permitted: &["id", "name"],
        message: "A <listOfUncertainties> object may carry the optional attributes 'distrib:id' and \
                  'distrib:name' and the core attributes 'metaid' and 'sboTerm'; no other attribute \
                  of the Distributions namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "distrib-20303",
        element: "uncertParameter",
        package: NS_DISTRIB,
        permitted: &[
            "id",
            "name",
            "type",
            "value",
            "var",
            "units",
            "definitionURL",
        ],
        message: "An <uncertParameter> object must carry the attribute 'distrib:type' and may \
                  carry 'distrib:id', 'distrib:name', 'distrib:value', 'distrib:var', \
                  'distrib:units' and 'distrib:definitionURL'; no other attribute of the \
                  Distributions namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "distrib-20312",
        element: "listOfUncertParameters",
        package: NS_DISTRIB,
        permitted: &["id", "name"],
        message: "A <listOfUncertParameters> object may carry the optional attributes 'distrib:id' \
                  and 'distrib:name'; no other attribute of the Distributions namespace is \
                  permitted on it.",
    },
    PackageAttributeRule {
        id: "distrib-20404",
        element: "uncertainty",
        package: NS_DISTRIB,
        permitted: &["id", "name"],
        message: "An <uncertainty> object may carry the optional attributes 'distrib:id' and \
                  'distrib:name'; no other attribute of the Distributions namespace is permitted on \
                  it.",
    },
    PackageAttributeRule {
        id: "distrib-20503",
        element: "uncertSpan",
        package: NS_DISTRIB,
        permitted: &[
            "id",
            "name",
            "type",
            "value",
            "var",
            "units",
            "definitionURL",
            "varLower",
            "valueLower",
            "varUpper",
            "valueUpper",
        ],
        message: "An <uncertSpan> object must carry the attribute 'distrib:type' and may carry the \
                  ten optional attributes the class defines; no other attribute of the Distributions \
                  namespace is permitted on it.",
    },
    // dyn package
    //  The attribute halves of the package's rules. Three of the five rules name the permitted set
    //  and the required subset in one sentence (`dyn-20201`, `dyn-20302`, `dyn-20501`), so the row is
    //  the permitted set and the required attributes are a `REQUIRED_ATTRIBUTES` row; the other two
    //  (`dyn-20206`, `dyn-20404`) state that the two core attributes are the whole set, and their row
    //  permits no attribute of the package. Every row permits `cboTerm`, because the extended `SBase`
    //  class grants it on every object and rule `dyn-20201` says so explicitly for an event.
    PackageAttributeRule {
        id: "dyn-20201",
        element: "event",
        package: NS_DYN,
        permitted: &["applyToAll", "cboTerm"],
        message: "An <event> object may carry the optional attribute 'dyn:applyToAll', and with the \
                  exception of 'dyn:cboTerm' no other attribute of the Dynamic Structures namespace \
                  is permitted on it.",
    },
    PackageAttributeRule {
        id: "dyn-20206",
        element: "listOfDynElements",
        package: NS_DYN,
        permitted: &["cboTerm"],
        message: "A <listOfDynElements> object may have the optional attributes 'metaid' and \
                  'sboTerm' defined by SBML Level 3 Core: no attribute of the Dynamic Structures \
                  namespace is permitted on it, except 'dyn:cboTerm'.",
    },
    PackageAttributeRule {
        id: "dyn-20302",
        element: "dynElement",
        package: NS_DYN,
        permitted: &["id", "name", "idRef", "metaIdRef", "cboTerm"],
        message: "A <dynElement> object must name its object with exactly one of 'dyn:idRef' and \
                  'dyn:metaIdRef' and may carry 'dyn:id' and 'dyn:name'; no other attribute of the \
                  Dynamic Structures namespace is permitted on it, except 'dyn:cboTerm'.",
    },
    PackageAttributeRule {
        id: "dyn-20404",
        element: "listOfSpatialComponents",
        package: NS_DYN,
        permitted: &["cboTerm"],
        message: "A <listOfSpatialComponents> object may have the optional attributes 'metaid' and \
                  'sboTerm' defined by SBML Level 3: no attribute of the Dynamic Structures namespace \
                  is permitted on it, except 'dyn:cboTerm'.",
    },
    PackageAttributeRule {
        id: "dyn-20501",
        element: "spatialComponent",
        package: NS_DYN,
        permitted: &["id", "name", "spatialIndex", "variable", "cboTerm"],
        message: "A <spatialComponent> object must carry the attributes 'dyn:spatialIndex' and \
                  'dyn:variable' and may carry 'dyn:id' and 'dyn:name'; no other attribute of the \
                  Dynamic Structures namespace is permitted on it, except 'dyn:cboTerm'.",
    },
    //arrays package
    //  The attribute halves of the four classes. The two containers state that the two core attributes
    //  are the whole set (`arrays-20105`, `arrays-20113`), so their rows permit no attribute of the
    //  package; the two items state their package attributes in one sentence each (`arrays-20202`,
    //  `arrays-20302`), so those rows are the permitted set and the required subset is a
    //  `REQUIRED_ATTRIBUTES` row. The core half of each class is its element-table row.
    PackageAttributeRule {
        id: "arrays-20105",
        element: "listOfDimensions",
        package: NS_ARRAYS,
        permitted: &[],
        message: "A <listOfDimensions> object may have the optional attributes 'metaid' and \
                  'sboTerm' defined by SBML Level 3 Core: no attribute of the Arrays namespace is \
                  permitted on it.",
    },
    PackageAttributeRule {
        id: "arrays-20113",
        element: "listOfIndices",
        package: NS_ARRAYS,
        permitted: &[],
        message: "A <listOfIndices> object may have the optional attributes 'metaid' and 'sboTerm' \
                  defined by SBML Level 3 Core: no attribute of the Arrays namespace is permitted on \
                  it.",
    },
    PackageAttributeRule {
        id: "arrays-20202",
        element: "dimension",
        package: NS_ARRAYS,
        permitted: &["id", "name", "size", "arrayDimension"],
        message: "A <dimension> object must carry the attributes 'arrays:size' and \
                  'arrays:arrayDimension' and may carry 'arrays:id' and 'arrays:name'; no other \
                  attribute of the Arrays namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "arrays-20302",
        element: "index",
        package: NS_ARRAYS,
        permitted: &["id", "name", "arrayDimension", "referencedAttribute"],
        message: "An <index> object must carry the attributes 'arrays:arrayDimension' and \
                  'arrays:referencedAttribute' and may carry 'arrays:id' and 'arrays:name'; no other \
                  attribute of the Arrays namespace is permitted on it.",
    },
    // Qualitative Models package. The package states an attribute set for its two containers' hosts
    // and its five classes in one sentence each, the same shape the other packages use: the core
    // half ("may have the optional SBML Level 3 Core attributes `metaid` and `sboTerm`. No other
    // attributes from the SBML Level 3 Core namespaces are permitted", rules `qual-20205`,
    // `-20301`, `-20401`, `-20501`, `-20601`, `-20701`, `-20801`) is the element table's row, and
    // the package half is the row below. The five containers' single sentence covers both halves
    // (`qual-20205`, `-20206`, `-20410`, `-20411`, `-20412`), so their rows permit no attribute of
    // the package.
    PackageAttributeRule {
        id: "qual-20205",
        element: "listOfQualitativeSpecies",
        package: NS_QUAL,
        permitted: &[],
        message: "A <listOfQualitativeSpecies> object may have the optional attributes 'metaid' and \
                  'sboTerm' defined by SBML Level 3 Core: no attribute of the Qualitative Models \
                  namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "qual-20206",
        element: "listOfTransitions",
        package: NS_QUAL,
        permitted: &[],
        message: "A <listOfTransitions> object may have the optional attributes 'metaid' and \
                  'sboTerm' defined by SBML Level 3 Core: no attribute of the Qualitative Models \
                  namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "qual-20410",
        element: "listOfInputs",
        package: NS_QUAL,
        permitted: &[],
        message: "A <listOfInputs> object may have the optional attributes 'metaid' and 'sboTerm' \
                  defined by SBML Level 3 Core: no attribute of the Qualitative Models namespace is \
                  permitted on it.",
    },
    PackageAttributeRule {
        id: "qual-20411",
        element: "listOfOutputs",
        package: NS_QUAL,
        permitted: &[],
        message: "A <listOfOutputs> object may have the optional attributes 'metaid' and 'sboTerm' \
                  defined by SBML Level 3 Core: no attribute of the Qualitative Models namespace is \
                  permitted on it.",
    },
    PackageAttributeRule {
        id: "qual-20412",
        element: "listOfFunctionTerms",
        package: NS_QUAL,
        permitted: &[],
        message: "A <listOfFunctionTerms> object may have the optional attributes 'metaid' and \
                  'sboTerm' defined by SBML Level 3 Core: no attribute of the Qualitative Models \
                  namespace is permitted on it.",
    },
    // `qual-20303`: "A QualitativeSpecies object must have the required attributes `qual:id`,
    // `qual:compartment` and `qual:constant`, and may have the optional attributes `qual:name`,
    // `qual:initialLevel` and `qual:maxLevel`."
    PackageAttributeRule {
        id: "qual-20303",
        element: "qualitativeSpecies",
        package: NS_QUAL,
        permitted: &[
            "id",
            "compartment",
            "constant",
            "name",
            "initialLevel",
            "maxLevel",
        ],
        message: "A <qualitativeSpecies> object must have the required attributes 'qual:id', \
                  'qual:compartment' and 'qual:constant' and may have the optional attributes \
                  'qual:name', 'qual:initialLevel' and 'qual:maxLevel'; no other attribute of the \
                  Qualitative Models namespace is permitted on it.",
    },
    // `qual-20403`: "A Transition object may have the optional attributes `qual:id` and
    // `qual:name`."
    PackageAttributeRule {
        id: "qual-20403",
        element: "transition",
        package: NS_QUAL,
        permitted: &["id", "name"],
        message: "A <transition> object may have the optional attributes 'qual:id' and \
                  'qual:name'; no other attribute of the Qualitative Models namespace is permitted \
                  on it.",
    },
    // `qual-20503`: "A Input object must have the required attributes `qual:qualitativeSpecies` as
    // well as `qual:transitionEffect`, and may have the optional attributes `qual:id`,
    // `qual:name`, `qual:sign` and `qual:thresholdLevel`."
    PackageAttributeRule {
        id: "qual-20503",
        element: "input",
        package: NS_QUAL,
        permitted: &[
            "qualitativeSpecies",
            "transitionEffect",
            "id",
            "name",
            "sign",
            "thresholdLevel",
        ],
        message: "An <input> object must have the required attributes 'qual:qualitativeSpecies' and \
                  'qual:transitionEffect' and may have the optional attributes 'qual:id', \
                  'qual:name', 'qual:sign' and 'qual:thresholdLevel'; no other attribute of the \
                  Qualitative Models namespace is permitted on it.",
    },
    // `qual-20603`: the same sentence for an `output`, with `qual:outputLevel` as the third
    // optional attribute.
    PackageAttributeRule {
        id: "qual-20603",
        element: "output",
        package: NS_QUAL,
        permitted: &[
            "qualitativeSpecies",
            "transitionEffect",
            "id",
            "name",
            "outputLevel",
        ],
        message: "An <output> object must have the required attributes 'qual:qualitativeSpecies' \
                  and 'qual:transitionEffect' and may have the optional attributes 'qual:id', \
                  'qual:name' and 'qual:outputLevel'; no other attribute of the Qualitative Models \
                  namespace is permitted on it.",
    },
    // `qual-20703` and `qual-20803`: "A DefaultTerm object must have the required attributes
    // `qual:resultLevel`. No other attributes from the SBML Level 3 Qualitative Models namespace
    // are permitted on a DefaultTerm object" - the same sentence for a `FunctionTerm`.
    PackageAttributeRule {
        id: "qual-20703",
        element: "defaultTerm",
        package: NS_QUAL,
        permitted: &["resultLevel"],
        message: "A <defaultTerm> object must have the required attribute 'qual:resultLevel'; no \
                  other attribute of the Qualitative Models namespace is permitted on it.",
    },
    PackageAttributeRule {
        id: "qual-20803",
        element: "functionTerm",
        package: NS_QUAL,
        permitted: &["resultLevel"],
        message: "A <functionTerm> object must have the required attribute 'qual:resultLevel'; no \
                  other attribute of the Qualitative Models namespace is permitted on it.",
    },
];

#[cfg(test)]
mod tests {
    use super::{
        rule_of, ALLOWED_ATTRIBUTES, ALLOWED_CHILDREN, ATTRIBUTE_RULES, ATTRIBUTE_TYPES,
        ATTRIBUTE_TYPE_RULES, CHILD_RULES, PACKAGE_ATTRIBUTE_RULES, REQUIRED_ATTRIBUTES,
        REQUIRED_CHILDREN, REQUIRED_CHILD_RULES, UNIQUE_CHILDREN, UNIQUE_CHILD_RULES,
    };
    use super::{CHILD_NAMESPACES, CORE_IN_LEVEL_2};
    use crate::constants::deltas;
    use std::collections::BTreeSet;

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
            .iter()
            .find(|&&(namespace, _)| namespace == "layout")
            .map(|&(_, names)| names.to_vec())
            .unwrap_or_default();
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
        assert_eq!(ATTRIBUTE_TYPES.len(), 54, "attribute-type rows");
        assert_eq!(ALLOWED_CHILDREN.len(), 149, "allowed-children rows");
        assert_eq!(REQUIRED_CHILDREN.len(), 47, "required-children rows");
        assert_eq!(UNIQUE_CHILDREN.len(), 148, "unique-children rows");
    }

    /// The row counts of the four rule-id tables of fix 11 stage 1, pinned the way
    /// [`the_table_sizes_are_the_measured_ones`] pins the six schema tables: a row
    /// dropped in the move from the `match` arms to the tables is a failure here.
    #[test]
    fn the_rule_table_sizes_are_the_measured_ones() {
        assert_eq!(ATTRIBUTE_RULES.len(), 128, "attribute-rule rows");
        assert_eq!(CHILD_RULES.len(), 109, "child-rule rows");
        assert_eq!(REQUIRED_CHILD_RULES.len(), 57, "required-child-rule rows");
        assert_eq!(UNIQUE_CHILD_RULES.len(), 90, "unique-child-rule rows");
    }

    /// Every rule id of the four rule-id tables is registered in the rule table.
    ///
    /// `SbmlIssue::new` panics for an id the table of [`crate::validation`] does not
    /// describe, and `scripts/check_emitted_ids.py` collects ids only from the
    /// call sites of the issue constructors and the literals of the bodies they
    /// reach — a lookup that resolves an id out of a table of data is beyond that
    /// collection (which is why the four tables carry no literals of their own at
    /// the call sites). This test closes the gap for exactly these tables, and it
    /// does so exhaustively rather than heuristically: every id the data can
    /// resolve, in every row, must be one the rule table describes.
    #[test]
    fn every_rule_id_of_the_rule_tables_is_registered() {
        let registered = crate::validation::RuleSet::CORE
            .rules()
            .iter()
            .map(|rule| rule.id)
            .collect::<Vec<_>>();
        let mut checked = 0usize;
        let mut check = |rule: Option<&'static str>, where_from: &str| {
            if let Some(rule) = rule {
                checked += 1;
                assert!(
                    registered.contains(&rule),
                    "the rule-id tables name `{rule}` ({where_from}), which the rule table of \
                     crate::validation does not describe"
                );
            }
        };
        for row in ATTRIBUTE_RULES {
            for (attribute, rule) in row.exact {
                check(
                    Some(rule),
                    &format!("ATTRIBUTE_RULES tag {} attribute {attribute}", row.tag),
                );
            }
            for (prefix, rule) in row.prefixes {
                check(
                    Some(rule),
                    &format!("ATTRIBUTE_RULES tag {} prefix {prefix}", row.tag),
                );
            }
            check(
                row.default,
                &format!("ATTRIBUTE_RULES tag {} default", row.tag),
            );
        }
        for row in CHILD_RULES {
            for (prefix, rule) in row.package {
                check(
                    *rule,
                    &format!("CHILD_RULES tag {} package {prefix}", row.tag),
                );
            }
            check(row.core, &format!("CHILD_RULES tag {} core", row.tag));
        }
        for (tag, rule) in REQUIRED_CHILD_RULES {
            check(Some(rule), &format!("REQUIRED_CHILD_RULES tag {tag}"));
        }
        for (tag, child, rule) in UNIQUE_CHILD_RULES {
            check(
                Some(rule),
                &format!("UNIQUE_CHILD_RULES tag {tag} child {child}"),
            );
        }
        // The scan has to have looked at the tables, not at nothing: the four
        // tables together hold several hundred ids (the move from the five `match`
        // functions reconciled 423 `Some(..)` arms into them).
        assert!(checked > 400, "the registration scan checked {checked} ids");
    }

    /// The six names the tables permit that no grammar in the specification checkout declares.
    const NAMES_WITHOUT_A_GRAMMAR: &[&str] = &[
        "bindingSiteSpeciesType",
        "listOfUncertParameters",
        "listOfUncertainties",
        "uncertParameter",
        "uncertSpan",
        "math",
    ];

    /// Every version the tables serve, so a name that only a Level 2 delta adds is included.
    fn every_version() -> [crate::constants::version::LevelVersion; 7] {
        use crate::constants::version::LevelVersion;
        [
            LevelVersion::L2V1,
            LevelVersion::L2V2,
            LevelVersion::L2V3,
            LevelVersion::L2V4,
            LevelVersion::L2V5,
            LevelVersion::L3V1,
            LevelVersion::L3V2,
        ]
    }

    /// Whether the absorbed table knows `name`: a namespace row lists it.
    fn knows(name: &str) -> bool {
        CHILD_NAMESPACES
            .iter()
            .any(|&(_, names)| names.contains(&name))
    }

    /// A name a container permits must have a namespace row, or the namespace dimension of the
    /// check silently does not apply to it. Taken over every version the tables serve, so a name
    /// that only a Level 2 delta adds is included.
    #[test]
    fn every_permitted_child_name_has_an_owner() {
        let mut missing = BTreeSet::new();
        for version in every_version() {
            for element in ALLOWED_CHILDREN.keys() {
                if let Some(children) = deltas::allowed_children(element, version) {
                    for child in children.iter() {
                        if !knows(child) && !NAMES_WITHOUT_A_GRAMMAR.contains(child) {
                            missing.insert(*child);
                        }
                    }
                }
            }
        }
        assert!(
            missing.is_empty(),
            "these permitted child names have no namespace row: {missing:?}"
        );
    }

    /// The exception list is a measurement, not a dumping ground: every name in it is really
    /// absent from the table, and nothing else is.
    #[test]
    fn the_exception_list_is_exact() {
        let actual: BTreeSet<&str> = NAMES_WITHOUT_A_GRAMMAR.iter().copied().collect();
        assert_eq!(
            actual.len(),
            NAMES_WITHOUT_A_GRAMMAR.len(),
            "duplicate entry"
        );
        for name in &actual {
            assert!(
                !knows(name),
                "{name} has a row and does not belong in the exception list"
            );
        }
    }

    /// The names that are both a Level 2 core element and a Level 3 package element.
    #[test]
    fn the_level_two_names_are_the_measured_ones() {
        assert_eq!(
            CORE_IN_LEVEL_2,
            &["listOfSpeciesTypes", "speciesType"],
            "the Level 2 core names that a Level 3 package also declares"
        );
    }

    /// Every name of the table is one some permitted-children row permits in some version (the
    /// forward direction is `every_permitted_child_name_has_an_owner`). A row whose name no
    /// table permits is dead weight that misleads a reader into thinking the name appears
    /// somewhere, and one a package drops from its content model should go with it.
    #[test]
    fn every_row_names_a_permitted_child() {
        let mut permitted: BTreeSet<&str> = BTreeSet::new();
        for version in every_version() {
            for element in ALLOWED_CHILDREN.keys() {
                if let Some(children) = deltas::allowed_children(element, version) {
                    permitted.extend(children.iter().copied());
                }
            }
        }
        for &(namespace, names) in CHILD_NAMESPACES {
            for name in names {
                assert!(
                    permitted.contains(name),
                    "`{name}` ({namespace}) has a namespace row but no permitted-children row \
                     names it in any modelled version"
                );
            }
        }
        // The size pins, for the reason the element tables' sizes are pinned: the loops above
        // iterate whatever the table contains, so a dropped row is invisible to them. The
        // re-key of fix 11 stage 2 states one slot per (namespace, name) pair: the 151 owner
        // pairs of the 149 names, in 12 namespace rows.
        let slots: usize = CHILD_NAMESPACES.iter().map(|&(_, names)| names.len()).sum();
        assert_eq!(CHILD_NAMESPACES.len(), 12, "the number of namespace rows");
        assert_eq!(slots, 151, "the number of (namespace, name) slots");
        let names: BTreeSet<&str> = CHILD_NAMESPACES
            .iter()
            .flat_map(|&(_, names)| names.iter().copied())
            .collect();
        assert_eq!(
            names.len(),
            149,
            "the number of distinct child-namespace names"
        );
    }

    /// The re-key scope of fix 11 stage 2, pinned: the six schema tables and the four rule-id
    /// tables are keyed by the local name alone, and that is unambiguous exactly when no name
    /// has two owners among the namespaces the crate models. The two names of
    /// [`CORE_IN_LEVEL_2`] are level-conditional core names - `permits` resolves the level, so
    /// they are not in the core row and are not an owner a document of the modelled level could
    /// collide with. A package that adds an element whose local name another modelled namespace
    /// already uses fails here, and the re-key question re-opens.
    #[test]
    fn no_element_name_has_two_owners_in_the_modelled_namespaces() {
        use std::collections::BTreeMap;
        let modelled: BTreeSet<&str> = crate::constants::packages::PACKAGE_VERSIONS
            .iter()
            .map(|it| it.prefix)
            .collect();
        let mut owners: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for &(namespace, names) in CHILD_NAMESPACES {
            let unconditional = namespace.is_empty() || modelled.contains(namespace);
            if unconditional {
                for name in names {
                    owners.entry(name).or_default().insert(namespace);
                }
            }
        }
        for (name, set) in owners {
            assert!(
                set.len() <= 1,
                "<{name}> is owned by several modelled namespaces ({set:?}): the name-keyed \
                 schema tables cannot tell its elements apart"
            );
        }
    }

    /// The core rows of the element tables that the specification states no rule for, or that are
    /// typed by a version delta which states none.
    ///
    /// A new row of `ATTRIBUTE_TYPES` in the core namespace therefore cannot be added without
    /// deciding what a failed read of it reports: either the rule of the specification, or a line
    /// in this list with the reason.
    const ROWS_WITHOUT_A_RULE: &[(&str, &str)] = &[
        // Level 2: `charge` and `offset` are added by the version deltas, and Level 2 states no
        // numbered validation rules, so the report is the library's `SANITY_CHECK`.
        ("species", "charge"),
        ("unit", "offset"),
        // The specification states no rule for the *syntax* of a reference, only that it names an
        // existing object (`20601`, `20801`, `20901`, `20902`, `21111`, `21211`), and this crate
        // checks none of those, so a malformed value is the library's `SANITY_CHECK`.
        ("species", "compartment"),
        ("speciesReference", "species"),
        ("modifierSpeciesReference", "species"),
        ("initialAssignment", "symbol"),
        ("assignmentRule", "variable"),
        ("rateRule", "variable"),
        ("eventAssignment", "variable"),
    ];

    #[test]
    fn every_typed_core_attribute_has_a_rule_row() {
        for (element, attributes) in ATTRIBUTE_TYPES.entries() {
            for (attribute, _type_name) in attributes.iter() {
                if attribute.contains(':') {
                    // A package attribute: its value rules are the package's own.
                    continue;
                }
                let has_rule = rule_of(element, attribute).is_some();
                let exempt = ROWS_WITHOUT_A_RULE
                    .iter()
                    .any(|(it_element, it_attribute)| {
                        *it_element == *element && *it_attribute == *attribute
                    });
                assert!(
                    has_rule || exempt,
                    "The element tables type the core attribute `{element}@{attribute}` and no rule \
                     row says what a failed read reports; add the specification's rule to \
                     `ATTRIBUTE_TYPE_RULES` or the row to `ROWS_WITHOUT_A_RULE`."
                );
            }
        }
        // The version deltas type attributes the base table does not (`reaction@fast` of Level 3
        // Version 1, `species@charge` and `unit@offset` of Level 2), and a dropped rule row for one
        // of them is invisible to the loop above, because the base table never names it.
        for (element, deltas) in crate::constants::deltas::ATTRIBUTE_TYPE_DELTAS.entries() {
            for delta in deltas.iter() {
                for (attribute, _type_name) in delta.added.iter() {
                    let has_rule = rule_of(element, attribute).is_some();
                    let exempt = ROWS_WITHOUT_A_RULE
                        .iter()
                        .any(|(it_element, it_attribute)| {
                            *it_element == *element && *it_attribute == *attribute
                        });
                    assert!(
                        has_rule || exempt,
                        "The version deltas type the core attribute `{element}@{attribute}` and no \
                         rule row says what a failed read reports; add the specification's rule \
                         to `ATTRIBUTE_TYPE_RULES` or the row to `ROWS_WITHOUT_A_RULE`."
                    );
                }
            }
        }
    }

    #[test]
    fn every_rule_row_names_a_typed_attribute_and_a_registered_rule() {
        let set = &crate::RuleSet::CORE;
        for row in ATTRIBUTE_TYPE_RULES {
            assert!(
                set.get(row.rule).is_some(),
                "The rule `{}` for `{}@{}` has no descriptor in the rule table.",
                row.rule,
                row.element,
                row.attribute
            );
            let typed = ATTRIBUTE_TYPES.get(row.element).is_some_and(|attributes| {
                attributes.iter().any(|(it, _type)| *it == row.attribute)
            });
            let delta = crate::constants::deltas::ATTRIBUTE_TYPE_DELTAS
                .get(row.element)
                .is_some_and(|rows| {
                    rows.iter()
                        .any(|delta| delta.added.iter().any(|(it, _type)| *it == row.attribute))
                });
            assert!(
                typed || delta,
                "The rule row for `{}@{}` has no typed attribute behind it: the type check would \
                 never report it.",
                row.element,
                row.attribute
            );
        }
    }

    #[test]
    fn the_rows_are_unique_and_cover_every_element_once_per_attribute() {
        // The pin first: the loops above and below iterate whatever the table happens to contain,
        // so a row dropped entirely is invisible to them. The size turns a silent narrowing into
        // a failure; move it when a row is added or removed on purpose.
        assert_eq!(
            ATTRIBUTE_TYPE_RULES.len(),
            24,
            "the number of typed-attribute rule rows"
        );
        let mut seen = std::collections::BTreeSet::new();
        for row in ATTRIBUTE_TYPE_RULES {
            assert!(
                seen.insert((row.element, row.attribute)),
                "the table has two rows for `{}@{}`",
                row.element,
                row.attribute
            );
        }
        // And the rules themselves are unique: one rule states the data type of one attribute.
        let mut rules = std::collections::BTreeSet::new();
        for row in ATTRIBUTE_TYPE_RULES {
            assert!(
                rules.insert(row.rule),
                "the rule `{}` appears twice in the table",
                row.rule
            );
        }
    }

    #[test]
    fn every_row_names_a_registered_rule_of_its_package() {
        // A row is data, so the two things it can get wrong are its id (an id the crate cannot
        // report would panic at the first document that reaches it) and its package (a row whose id
        // does not start with the package's name would misreport under another package's rule).
        for rule in PACKAGE_ATTRIBUTE_RULES {
            assert!(
                crate::RuleSet::CORE.get(rule.id).is_some(),
                "The row for {} is not in the rule table.",
                rule.id
            );
            assert!(
                rule.id.starts_with(rule.package.0),
                "The row for {} does not belong to the package {} it names.",
                rule.id,
                rule.package.0
            );
            assert!(
                !rule.message.is_empty(),
                "The row for {} carries no message.",
                rule.id
            );
        }
    }

    /// Every row names an element the crate's element tables describe, so a mistyped element name -
    /// the one mistake that would make a row dead, because the row only ever fires on the element
    /// it names - fails here instead of silently checking nothing.
    ///
    /// `ci` is the exception the row for `multi-10201` needs: it is a MathML element, not an object
    /// of the SBML class model, so the element tables have no row for it (the value-rule module
    /// documents the same exception for its `multi:representationType` row).
    #[test]
    fn every_row_names_an_element_of_the_object_model() {
        use crate::constants::deltas;
        use crate::constants::version::LevelVersion;
        for rule in PACKAGE_ATTRIBUTE_RULES {
            if rule.element == "ci" {
                continue;
            }
            assert!(
                deltas::allowed_attributes(rule.element, LevelVersion::L3V2).is_some(),
                "The element tables have no row for <{}>, so the row `{}` can never fire.",
                rule.element,
                rule.id
            );
        }
    }

    /// The table has the measured number of rows, so a row that is dropped fails a test instead of
    /// silently narrowing what the crate checks.
    ///
    /// The count is 110 rows over 105 rules, because a class of the specification can be several
    /// element names: the two reference elements of the multi package (`speciesReference` and
    /// `modifierSpeciesReference`) share its one rule `multi-21701`, and the five `<point>`s of the
    /// Layout package (`position`, `start`, `end`, `basePoint1`, `basePoint2`) share `layout-21203`.
    /// Both are one rule the table can only reach one element name at a time.
    #[test]
    fn the_table_size_is_the_measured_one() {
        assert_eq!(
            PACKAGE_ATTRIBUTE_RULES.len(),
            110,
            "A row was added to or dropped from the attribute-rule table."
        );
    }
}
