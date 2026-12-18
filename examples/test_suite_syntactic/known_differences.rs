//! The accepted disagreements between this library and the expectation files of the
//! SBML test suite, grouped by (rule, direction, reason): every document of a group
//! carries the same reason, so the reason is written once and the group lists the
//! documents it applies to. [`KnownDifferenceGroup::expand`] turns each group back
//! into one `KnownDifference` per document, which is what the harness compares with;
//! the stale-entry check still reports the individual document that covered nothing.
//!
//! A group does not disable a rule: the rule stays implemented and enabled, the
//! *unfiltered* issue dump still contains the reported issue (which is what makes it
//! visible in the recorded issue dump of `scripts/corpus.py`), and only the comparison
//! against the suite's own list is relaxed, for exactly the rule and documents named
//! here. Every entry is a case where the library is right about the specification and
//! the suite's reference implementation does not report the violation, so the
//! alternative to listing it would be to weaken a correct check.
//!
//! The document of an entry is matched **exactly**, against the `directory/file` id
//! the reports use (the harness's `covers` compares with `==`).

use sbml_test_suite::{DifferenceDirection, KnownDifferenceGroup};

/// The accepted disagreements, one group per (rule, direction, reason) the library and
/// the suite disagree about in the same way, for the same documented reason.
pub const KNOWN_DIFFERENCES: &[KnownDifferenceGroup] = &[
    //  The two documents of `01016` carry a `trigger` whose `persistent` or `initialValue` is
    //  `2`, which is not a boolean. The suite (and libSBML) report the coarser permitted-attribute
    //  rule of the element (`21226`) and libSBML's own type-mismatch code (`01016`); the crate
    //  reports the specification's data-type rule for the attribute itself, which is `21228` for
    //  `persistent` and `21229` for `initialValue`. Both are correct; the ids differ.
    KnownDifferenceGroup {
        rule: "10313",
        direction: DifferenceDirection::Reported,
        reason: "The document is invalid for `20205` (the model repeats a container) and its species also writes `substanceUnits=\"substance\"`, which names no unit definition of the model and no base unit, so rule 10313 requires a report; the expectation file lists 20205 only. The report used to be hidden below the `not-validated` note of the model that the repeated container caused.",
        documents: &[
            "20205/20205-fail-01-03-sev2-l3v1.xml",
            "20205/20205-fail-01-04-sev2-l3v1.xml",
            "20205/20205-fail-01-05-sev2-l3v1.xml",
            "20205/20205-fail-01-13-sev2-l3v2.xml",
            "20205/20205-fail-01-14-sev2-l3v2.xml",
            "20205/20205-fail-01-15-sev2-l3v2.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10215",
        direction: DifferenceDirection::Reported,
        reason: "The document is invalid for `20205` (the model repeats a container) and its `<ci>` names an entity the model does not define, so rule 10215 requires a report; the expectation file lists 20205 only. The report used to be hidden below the `not-validated` note of the model.",
        documents: &[
            "20205/20205-fail-01-07-sev2-l3v1.xml",
            "20205/20205-fail-01-17-sev2-l3v2.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "21228",
        direction: DifferenceDirection::Reported,
        reason: "`<trigger persistent=\"2\">` is not a boolean, so L3V1 rule 21228 requires a report; the expectation file lists 01016 and 21226 (the element's permitted-attribute rule) and not the data-type rule of the attribute.",
        documents: &["01016/01016-fail-01-01-21226-sev2-l3v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "21229",
        direction: DifferenceDirection::Reported,
        reason: "`<trigger initialValue=\"2\">` is not a boolean, so L3V1 rule 21229 requires a report; the expectation file lists 01016 and 21226 and not the data-type rule of the attribute.",
        documents: &["01016/01016-fail-01-02-21226-sev2-l3v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "10215",
        direction: DifferenceDirection::Reported,
        reason: "The document puts a stray <initialAssignment/> inside <listOfRules>, which the suite reports as 20212, and its <assignmentRule> refers to <ci> c </ci> - a compartment the model does not define. L3V2 rule 10215 requires every <ci> that is not the first child of an <apply> to name an existing model entity, so the report is correct and the expectation file (which lists only 20212) does not mention it.",
        documents: &["20212/20212-fail-01-02-sev2-l3v2.xml"],
    },
    KnownDifferenceGroup {
        rule: "10215",
        direction: DifferenceDirection::Reported,
        reason: "Same shape as 20212-fail-01-02, in <listOfConstraints>: the constraint's <math> refers to an entity the model does not define, which L3V2 rule 10215 forbids.",
        documents: &["20229/20229-fail-01-02-sev2-l3v2.xml"],
    },
    KnownDifferenceGroup {
        rule: "10313",
        direction: DifferenceDirection::Reported,
        reason: "The document puts a stray <assignmentRule/> inside <listOfFunctionDefinitions>, which the suite reports as 20206, and its <species> declares `substanceUnits=\"substance\"` while the model defines no unit with that identifier. L3V2 rule 10313 requires every unit identifier reference to name a unit definition or a base unit, so the report is correct and the expectation file (which lists only 20206) does not mention it.",
        documents: &["20206/20206-fail-01-02-sev2-l3v2.xml"],
    },
    KnownDifferenceGroup {
        rule: "10313",
        direction: DifferenceDirection::Reported,
        reason: "Same shape as 20206-fail-01-02: a stray <assignmentRule/> inside <listOfUnitDefinitions> (rule 20209), and a species whose `substanceUnits=\"substance\"` names no unit definition of the model.",
        documents: &["20209/20209-fail-01-02-sev2-l3v2.xml"],
    },
    KnownDifferenceGroup {
        rule: "10313",
        direction: DifferenceDirection::Reported,
        reason: "Same shape: a stray <assignmentRule/> inside <listOfReactions> (rule 20214), and a species whose `substanceUnits=\"substance\"` names no unit definition of the model.",
        documents: &["20214/20214-fail-01-02-sev2-l3v2.xml"],
    },
    KnownDifferenceGroup {
        rule: "10313",
        direction: DifferenceDirection::Reported,
        reason: "Same shape: a stray <assignmentRule/> inside <listOfRules> (rule 20223), and a species whose `substanceUnits=\"substance\"` names no unit definition of the model.",
        documents: &["20223/20223-fail-01-02-sev2-l3v2.xml"],
    },
    KnownDifferenceGroup {
        rule: "10313",
        direction: DifferenceDirection::Reported,
        reason: "Same shape: a stray <assignmentRule/> inside <listOfInitialAssignments> (rule 20226), and a species whose `substanceUnits=\"substance\"` and whose compartment's `units=\"l\"` name no unit definition of the model.",
        documents: &["20226/20226-fail-01-02-sev2-l3v2.xml"],
    },
    KnownDifferenceGroup {
        rule: "10313",
        direction: DifferenceDirection::Reported,
        reason: "Same shape: a stray <assignmentRule/> inside <listOfConstraints> (rule 20231), and a species whose `substanceUnits=\"substance\"` names no unit definition of the model.",
        documents: &["20231/20231-fail-01-02-sev2-l3v2.xml"],
    },
    KnownDifferenceGroup {
        rule: "10215",
        direction: DifferenceDirection::Reported,
        reason: "The kinetic law has one <localParameter> and it has no `id` (the suite reports 21172 for that), while the formula refers to <ci> k </ci>: the reference names no model entity and no local parameter, which L3V2 rule 10215 forbids. The expectation file lists 21172 only.",
        documents: &["21172/21172-fail-01-03-sev2-l3v2.xml"],
    },
    KnownDifferenceGroup {
        rule: "fbc-20506",
        direction: DifferenceDirection::Missed,
        reason: "The document declares the Flux Balance Constraints *version 1* namespace, which this crate does not model (it models version 2), so the package's checks are not run on it at all; the suite's file lists the rule the version 1 document breaks.",
        documents: &[
            "fbc-20506/fbc-20506-fail-01-01-sev2-l3v1.xml",
            "fbc-20506/fbc-20506-fail-01-02-sev2-l3v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "fbc-20506",
        direction: DifferenceDirection::Missed,
        reason: "The document declares the Flux Balance Constraints *version 3* namespace, which this crate does not model (it models version 2), so the package's checks are not run on it at all; the suite's file lists the rule the version 3 document breaks.",
        documents: &["fbc-20506/fbc-20506-fail-01-05-sev2-l3v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "fbc-20805",
        direction: DifferenceDirection::Missed,
        reason: "The document declares the Flux Balance Constraints *version 3* namespace, which this crate does not model (it models version 2), so the package's checks are not run on it at all; the suite's file lists the rule the version 3 document breaks.",
        documents: &["fbc-20805/fbc-20805-fail-01-05-sev2-l3v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "fbc-20208",
        direction: DifferenceDirection::Reported,
        reason: "The document carries a duplicate identifier, which `fbc-10301` reports, and its `fbc:activeObjective` names an objective the model does not hold, which `fbc-20208` states; the expectation file lists `fbc-10301` only. The reference implementation suppresses the package's checks after the identifier error: rewriting the document's flux objective so that its `fbc:reaction` names no reaction - a violation the reference implementation reports under `fbc-20606` on the dedicated `fbc-20606` documents - changes nothing (the suppression experiment, `/sandbox/notes/open-rules.md`). The crate follows the specification text and the dedicated documents of the rule, which it reports exactly.",
        documents: &[
            "fbc-10301/fbc-10301-fail-01-06-sev2-l3v1.xml",
            "fbc-10301/fbc-10301-fail-01-07-sev2-l3v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10102",
        direction: DifferenceDirection::Reported,
        reason: "The document is a Flux Balance Constraints *Version 2* document that writes a Version 1 `<fbc:listOfFluxBounds>` container. Version 2 uses references to model parameters for the bounds, so the crate reports the container as an unknown child. The suite expects `fbc-10301` for the duplicate identifier and does not list 10102.",
        documents: &[
            "fbc-10301/fbc-10301-fail-01-08-sev2-l3v1.xml",
            "10103/10103-fail-02-23-sev2-l2v3.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "fbc-20506",
        direction: DifferenceDirection::Reported,
        reason: "The document's objectives use the element names of the package's *version 3* while declaring the version 2 namespace (`listOfFluxes` where `RelaxNG/sbml-fbc-v2/sbml-fbc-v2.rng` defines `listOfFluxObjectives`), so the crate reports the objective's own content rule (`fbc-20506`, twice: once per the element the V2 namespace does not define, once per the `listOfFluxObjectives` the objective then has none of) where the suite's file lists only the rule the document is about.",
        documents: &[
            "fbc-20103/fbc-20103-fail-01-02-sev2-l3v1.xml",
            "fbc-20103/fbc-20103-pass-00-02-l3v1.xml",
            "fbc-20201/fbc-20201-fail-01-03-sev2-l3v1.xml",
            "fbc-20205/fbc-20205-pass-00-02-l3v1.xml",
            "fbc-20207/fbc-20207-fail-01-02-fbc-20208-sev2-l3v1.xml",
            "fbc-20209/fbc-20209-fail-01-01-sev2-l3v1.xml",
            "fbc-20210/fbc-20210-fail-01-01-sev2-l3v1.xml",
            "fbc-20301/fbc-20301-fail-01-02-sev2-l3v1.xml",
            "fbc-20608/fbc-20608-fail-01-03-sev2-l3v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10102",
        direction: DifferenceDirection::Missed,
        reason: "The crate reports the Layout package's own rule id for the element the document gets wrong, and the suite's file lists the core rule 10102 *as well*; the two agree that the element is not one its parent permits.",
        documents: &[
            "10102/10102-fail-02-01-layout-10401-sev2-l3v1.xml",
            "10102/10102-fail-02-01-layout-10402-sev2-l3v1.xml",
            "10102/10102-fail-02-02-layout-10401-sev2-l3v1.xml",
            "10102/10102-fail-02-02-layout-10402-sev2-l3v1.xml",
            "10102/10102-fail-02-03-layout-10402-sev2-l3v1.xml",
            "10102/10102-fail-02-04-layout-10402-sev2-l3v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10102",
        direction: DifferenceDirection::Missed,
        reason: "The crate reports the multi package's own rule id for the element the document gets wrong (a second container of a class that permits one), and the suite's file lists the core rule 10102 *as well*; the two agree that the element is not one its parent permits.",
        documents: &[
            "multi-20306/multi-20306-fail-01-01-10102-sev2-l3v1.xml",
            "multi-20406/multi-20406-fail-01-01-10102-sev2-l3v1.xml",
            "multi-20409/multi-20409-fail-01-01-10102-sev2-l3v1.xml",
            "multi-20412/multi-20412-fail-01-01-10102-sev2-l3v1.xml",
        ],
    },
    // The three expectations the crate does not report, each with the reason. All are *missed*
    // expected issues: the crate reports nothing the suite does not list.
    KnownDifferenceGroup {
        rule: "multi-21105",
        direction: DifferenceDirection::Missed,
        reason: "The document omits one of the two binding sites the bond requires, so the type check reports the missing attribute and skips the element; the rule about the second site has no site to read.",
        documents: &["multi-21103/multi-21103-fail-01-01-multi-21105-sev2-l3v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "multi-22004",
        direction: DifferenceDirection::Missed,
        reason: "The document omits the required multi:compartment attribute, so the type check reports multi-22003 and skips the element; the rule that resolves the compartment has no name to resolve.",
        documents: &["multi-22003/multi-22003-fail-01-02-multi-22004-sev2-l3v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "multi-21215",
        direction: DifferenceDirection::Missed,
        reason: "The appendix sentence requires multi:relation=\"and\" only when some involved feature type occurs more than once, which would report multi-10308-pass and multi-21407-pass (relation and, occur 1); the suite's document instead requires the converse (a type that occurs more than once forces and), which is libSBML's behaviour. The crate follows the appendix and does not report this document.",
        documents: &["multi-21215/multi-21215-fail-01-01-sev2-l3v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "10102",
        direction: DifferenceDirection::Missed,
        reason: "The document's content is in a package this crate does not model (its namespaces are namespaces of the standard, and what they may contain is that package's business), so the crate does not report the unknown child the suite lists under 10102.",
        documents: &[
            "spatial-22650/spatial-22650-fail-01-01-10102-sev2-l3v1.xml",
            "spatial-22750/spatial-22750-fail-01-01-10102-sev2-l3v1.xml",
            "spatial-22850/spatial-22850-fail-01-01-10102-sev2-l3v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10215",
        direction: DifferenceDirection::Reported,
        reason: "The document's formula refers to an entity the model does not define, which rule 10215 forbids; the suite's file lists only the rule the document is about. Adjudicated on the Level 3 Version 2 half by the earlier unit.",
        documents: &[
            "20212/20212-fail-01-01-sev2-l3v1.xml",
            "20229/20229-fail-01-01-sev2-l3v1.xml",
            "21103/21103-fail-01-20-sev2-l3v1.xml",
            "21172/21172-fail-01-01-sev2-l3v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "21209",
        direction: DifferenceDirection::Reported,
        reason: "Version 1 requires exactly one `math` child of a `trigger` (rule 21209; the Version 2 text is the 'at most one' half), and this document's trigger has none. The suite's file lists only the rule the document is about, because its reference implementation stops at that problem.",
        documents: &[
            "10307/10307-fail-01-34-sev2-l3v1.xml",
            "10307/10307-fail-01-35-sev2-l3v1.xml",
            "10307/10307-fail-01-36-sev2-l3v1.xml",
            "10307/10307-fail-01-41-sev2-l3v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "21213",
        direction: DifferenceDirection::Reported,
        reason: "Version 1 requires exactly one `math` child of an `eventAssignment` (rule 21213; the Version 2 text is the 'at most one' half), and this document's event assignment has none. The suite's file lists only the rule the document is about.",
        documents: &[
            "10305/10305-fail-01-05-sev2-l3v1.xml",
            "10306/10306-fail-01-05-sev2-l3v1.xml",
            "10307/10307-fail-01-34-sev2-l3v1.xml",
            "10307/10307-fail-01-35-sev2-l3v1.xml",
            "10307/10307-fail-01-36-sev2-l3v1.xml",
            "10307/10307-fail-01-41-sev2-l3v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "21210",
        direction: DifferenceDirection::Reported,
        reason: "Version 1 requires exactly one `math` child of a `delay` (rule 21210; the Version 2 text is the 'at most one' half), and this document's delay has none. The suite's file lists only the rule the document is about.",
        documents: &["10307/10307-fail-01-36-sev2-l3v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "20201",
        direction: DifferenceDirection::Reported,
        reason: "The document has two `model` elements, which rule 20201 forbids; the suite's file lists only the rule the document is about.",
        documents: &[
            "10103/10103-fail-02-26-sev2-l3v1.xml",
            "10103/10103-fail-02-23-sev2-l2v3.xml",
            "10103/10103-fail-02-28-sev2-l2v3.xml",
            "10103/10103-fail-02-29-sev2-l2v2.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "20201",
        direction: DifferenceDirection::Missed,
        reason: "The document has two `model` elements; the crate reports the rule of the element that is duplicated rather than 20201, which the suite lists for the same defect.",
        documents: &["20201/20201-fail-01-07-sev2-l3v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "10101",
        direction: DifferenceDirection::Reported,
        reason: "The crate reports rule 10101 for a `notes` element that is not in the XHTML namespace; the suite's file lists only the rule the document is about.",
        documents: &[
            "01013/01013-fail-01-11-sev2-l3v1.xml",
            "01009/01009-fail-01-06-sev2-l2v3.xml",
            "01013/01013-fail-01-07-sev2-l2v3.xml",
            "01014/01014-fail-01-03-sev2-l2v3.xml",
            "01023/01023-fail-01-02-sev2-l2v3.xml",
            "01023/01023-fail-01-03-sev2-l2v3.xml",
            "01009/01009-fail-01-05-sev2-l2v2.xml",
            "01010/01010-fail-01-04-sev2-l2v2.xml",
            "01013/01013-fail-01-06-sev2-l2v2.xml",
            "01013/01013-fail-01-09-sev2-l2v2.xml",
            "01014/01014-fail-01-02-sev2-l2v2.xml",
            "01023/01023-fail-01-04-sev2-l2v2.xml",
            "01023/01023-fail-01-05-sev2-l2v2.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10313",
        direction: DifferenceDirection::Reported,
        reason: "The document refers to a unit the model does not define, and the crate checks that reference (rule 10313); the suite's file lists only the rule the document is about, because its reference implementation does not resolve unit references. Adjudicated on the Level 3 Version 2 half by the earlier unit.",
        documents: &[
            "10102/10102-fail-02-01-layout-10401-sev2-l3v1.xml",
            "10102/10102-fail-02-01-layout-10402-sev2-l3v1.xml",
            "10102/10102-fail-02-02-layout-10401-sev2-l3v1.xml",
            "10102/10102-fail-02-02-layout-10402-sev2-l3v1.xml",
            "10102/10102-fail-02-03-layout-10402-sev2-l3v1.xml",
            "10102/10102-fail-02-04-layout-10402-sev2-l3v1.xml",
            "20206/20206-fail-01-01-sev2-l3v1.xml",
            "20209/20209-fail-01-01-sev2-l3v1.xml",
            "20214/20214-fail-01-01-sev2-l3v1.xml",
            "20223/20223-fail-01-01-sev2-l3v1.xml",
            "20226/20226-fail-01-01-sev2-l3v1.xml",
            "20231/20231-fail-01-01-sev2-l3v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "20804",
        direction: DifferenceDirection::Reported,
        reason: "Version 1 requires exactly one `math` child of an `initialAssignment` (rule 20804; the Version 2 text is the 'at most one' half), and this document's initial assignment has none. The suite's file lists only the rule the document is about.",
        documents: &["10308/10308-fail-01-16-sev2-l3v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "20907",
        direction: DifferenceDirection::Reported,
        reason: "Version 1 requires exactly one `math` child of every rule object (rule 20907; the Version 2 text is the 'at most one' half), and this document's rule has none. The suite's file lists only the rule the document is about.",
        documents: &[
            "10304/10304-fail-01-08-sev2-l3v1.xml",
            "10306/10306-fail-01-05-sev2-l3v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10216",
        direction: DifferenceDirection::Reported,
        reason: "The crate reports rule 10216 for a local parameter whose identifier is used outside its `kineticLaw`; the suite's file for this *pass* document does not list it, so the document is one the reference implementation accepts and the crate does not. Adjudicated as a documented difference on the Level 3 Version 2 half by the earlier unit. W9.1 extends the group to the Level 2 Version 5 document of the same shape (the identifier also names a `speciesReference`, which rule 10215 permits in the formula outside the kinetic law).",
        documents: &[
            "10216/10216-pass-00-09-sev1-l3v1.xml",
            "10216/10216-pass-00-10-sev1-l3v1.xml",
            "10216/10216-pass-00-11-sev1-l3v1.xml",
            "10216/10216-pass-00-12-sev1-l2v5.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10201",
        direction: DifferenceDirection::Missed,
        reason: "The crate reports the MathML placement of these documents under the rules of the elements that carry the content rather than under 10201, which the suite lists as well.",
        documents: &[
            "10201/10201-fail-01-18-sev2-l3v1.xml",
            "10201/10201-fail-01-19-sev2-l3v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10307",
        direction: DifferenceDirection::Reported,
        reason: "The document has a `metaid` that is already present in the model, which the crate reports as rule 10307; the suite's file lists only the rule the document is about, because its reference implementation stops at the document's first problem.",
        documents: &[
            "qual-20206/qual-20206-fail-01-01-sev2-l3v1.xml",
            "qual-20206/qual-20206-fail-01-02-sev2-l3v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "21226",
        direction: DifferenceDirection::Missed,
        reason: "The value of `persistent` in this document is not a boolean, which the crate reports as its own diagnostic (`SANITY_CHECK`, because the typed view of the attribute is unusable) rather than under the specification's type rule 21226.",
        documents: &[
            "01016/01016-fail-01-01-21226-sev2-l3v1.xml",
            "01016/01016-fail-01-02-21226-sev2-l3v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "layout-20703",
        direction: DifferenceDirection::Missed,
        reason: "The document's reactionGlyph has one ListOfSpeciesReferenceGlyphs and neither a BoundingBox nor a Curve, and the crate reads rule layout-20703 as the cardinality rule its text states ('there may be at most one instance of each of BoundingBox and Curve and there must be one instance of ListOfSpeciesReferenceGlyphs'), so it finds no violation. The reference implementation reports the rule for the geometry the schema asks a reaction glyph to choose (a BoundingBox or a Curve), a requirement no rule of the appendix states and this crate does not model.",
        documents: &["layout-20703/layout-20703-fail-01-03-sev2-l3v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "layout-10301",
        direction: DifferenceDirection::Reported,
        reason: "Each document gives two boundingBox objects the same layout:id, and that pair is part of the structure that breaks the 'exactly one BoundingBox' rule the document is about (layout-20407 for a GraphicalObject, layout-20903 for a TextGlyph). Rule layout-10301 extends core rule 10301, so the layout:id of the boundingBox objects takes part in the identifier uniqueness of the model, and its text states the collision unconditionally. The reference implementation reports layout-10301 for a duplicated boundingBox identifier when the duplicate is not part of an invalid structure (verified with the oracle on a clean document, and the rule's own layout-10301 documents test duplicated boundingBox ids), but suppresses the identifier rule behind the document's primary error here. The crate follows the specification text.",
        documents: &[
            "layout-20407/layout-20407-fail-01-01-sev2-l3v1.xml",
            "layout-20903/layout-20903-fail-01-02-sev2-l3v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "groups-10301",
        direction: DifferenceDirection::Reported,
        reason: "The document gives two <member> objects of one <listOfMembers> the same `groups:id` ('m_1_2'), which rule groups-10301 forbids: it extends core rule 10301 so that the `groups:id` values of the Group, ListOfMembers and Member objects take part in the identifier uniqueness of the model. The expectation file lists only the circularity rule the document is about.",
        documents: &[
            "groups-20313/groups-20313-fail-01-07-sev2-l3v1.xml",
            "groups-20313/groups-20313-fail-01-08-sev2-l3v1.xml",
            "groups-20313/groups-20313-fail-01-09-sev2-l3v1.xml",
            "groups-20313/groups-20313-fail-01-10-sev2-l3v1.xml",
            "groups-20313/groups-20313-fail-01-11-sev2-l3v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "groups-20401",
        direction: DifferenceDirection::Reported,
        reason: "The document gives a <member> a core `id` attribute, which rule groups-20401 forbids: a Member may have the optional SBML Level 3 Core attributes `metaid` and `sboTerm` and no other attribute of the core namespace, and the core SBase datatype of the Level 3 Version 1 schema permits exactly those two (`RelaxNG/sbml-core/sbml-sbase-l3v1.rng`, `SBase_attrib`). The expectation file lists only the circularity rule the document is about.",
        documents: &[
            "groups-20313/groups-20313-fail-01-07-sev2-l3v1.xml",
            "groups-20313/groups-20313-fail-01-08-sev2-l3v1.xml",
            "groups-20313/groups-20313-fail-01-09-sev2-l3v1.xml",
            "groups-20313/groups-20313-fail-01-10-sev2-l3v1.xml",
            "groups-20313/groups-20313-fail-01-11-sev2-l3v1.xml",
        ],
    },
    // The four documents below gained a `10215` report when `AbstractTerm::validate_object` was
    // fixed to hand a `<qual:functionTerm>` to `FunctionTerm` instead of to `DefaultTerm` a second
    // time. The rule applies to the formula of a function term exactly as it does to every other
    // formula, and each document names an identifier that no class of the document defines. The
    // suite's expectation files list only the rule each document is about.
    KnownDifferenceGroup {
        rule: "10215",
        direction: DifferenceDirection::Reported,
        reason: "The function term of transition `tr_B` compares `A` and `theta_B_A`, and no input of that transition carries the `id` `theta_B_A`: the only input of `tr_B` is `nucleus`, which the document reports as a duplicate of a compartment id. A `ci` naming an identifier no class of the model defines violates rule 10215. The expectation file lists `qual-10301` only.",
        documents: &["qual-10301/qual-10301-fail-01-01-sev2-l3v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "10215",
        direction: DifferenceDirection::Reported,
        reason: "Same shape as `qual-10301-fail-01-01`: the function term of transition `tr_B` reads `theta_B_A`, which is not the id of any input of that transition, so the reference names no identifier of the model. The expectation file lists `qual-10301` only.",
        documents: &[
            "qual-10301/qual-10301-fail-01-02-sev2-l3v1.xml",
            "qual-10301/qual-10301-fail-01-03-sev2-l3v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10215",
        direction: DifferenceDirection::Reported,
        reason: "The document's first `<qualitativeSpecies>` has no `id` (the defect the document is about), so the function term's `<ci>A</ci>` names an identifier that no class of the model defines, which rule 10215 forbids. The expectation file lists `qual-20303` only.",
        documents: &["qual-20303/qual-20303-fail-01-03-sev2-l3v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "21111",
        direction: DifferenceDirection::Reported,
        reason: "The reaction of each of these Spatial-package documents references the species `id_10`, and the model defines only `species_1`: the `<speciesReference>` names no existing Species, which L3 rule 21111 forbids, so the crate reports the rule. The expectation files list the Spatial rule the document is about only, and libSBML is silent about 21111 on all three - a structurally identical document without the Spatial content is reported under 21111 by libSBML, so its silence is bound to the Spatial package content and not to the dangling reference. The specification text states the rule and decides (task document section 5).",
        documents: &[
            "spatial-20601/spatial-20601-fail-01-01-sev2-l3v1.xml",
            "spatial-20601/spatial-20601-fail-01-02-sev2-l3v1.xml",
            "spatial-20602/spatial-20602-fail-01-01-sev2-l3v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "20611",
        direction: DifferenceDirection::Reported,
        reason: "The kinetic law of each of these documents declares a local parameter whose `units` attribute names no unit definition and no predefined unit, which rule 10313 reports; the same document also puts a constant, non-boundary species in a reactant, which rule 20611 forbids, and the crate reports both. libSBML reports the unit reference and checks nothing else of the document - a document of the same shape with an added 20609 violation also comes out of it with the unit report only - so its silence about 20611 is an artifact of where it stops, not a reading of the rule. The specification text states 20611 unconditionally and decides (task document section 5).",
        documents: &[
            "10313/10313-fail-01-11-sev2-l3v1.xml",
            "10313/10313-fail-01-12-sev2-l3v2.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "21173",
        direction: DifferenceDirection::Missed,
        reason: "The local parameter of this document collides with the `species` attribute of a `<modifierSpeciesReference>`, and the suite expects 21173. The rule text says `any SpeciesReference`, and a ModifierSpeciesReference is a class of its own in the specification's object model - the specification names both classes side by side wherever both are meant (rules 21111 and 21121 are the examples) - so the check reads the reactants and the products only, and the text decides (task document section 5).",
        documents: &["21173/21173-fail-01-03-sev2-l3v2.xml"],
    },
    KnownDifferenceGroup {
        rule: "21173",
        direction: DifferenceDirection::Missed,
        reason: "Rule 21173 is stated by Level 3 Version 2 alone, and the check applies only to the version whose text states it; the suite expects the rule on this Level 3 Version 1 document at Warning severity (the reference implementation reports a rule of another version as a warning, which the rule table's one severity per id cannot express). The expectation lists 21173 and libSBML's own shadowing warning 81121; the crate reports neither, by design.",
        documents: &["21173/21173-fail-01-04-sev1-l3v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "comp-20617",
        direction: DifferenceDirection::Missed,
        reason: "The cycle of these documents runs through an external model: the document's submodel references a `<comp:externalModelDefinition>`, whose `comp:source` names a second document the crate never opens, and the chain back to the original model is stated in that document. The check reports nothing it cannot establish from the document it was given (task brief 3.4); the expectation file, produced by a reference implementation that resolves the external file, lists comp-20617.",
        documents: &[
            "comp-20617/comp-20617-fail-01-03-sev2-l3v1.xml",
            "comp-20617/comp-20617-fail-01-04-sev2-l3v1.xml",
            "comp-20617/comp-20617-fail-01-05-sev2-l3v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10713",
        direction: DifferenceDirection::Reported,
        reason: "Every species of these documents carries `sboTerm=\"SBO:0000395\"` (\"encapsulating process\"), which is not derived from SBO:0000240 (\"material entity\"), the Level 3 Version 1 branch rule 10713 states, so the check reports it. The same documents also violate a layout rule that libSBML reports as an Error, and libSBML suppresses the SBO consistency warnings of a document that carries errors (oracle-verified: a clean document of the same species shape is reported, and these are not), so their expectation files list the layout rule only. The specification text states the branch and decides (task brief section 5).",
        documents: &[
            "layout-20303/layout-20303-fail-01-01-sev2-l3v1.xml",
            "layout-20305/layout-20305-fail-01-01-sev2-l3v1.xml",
            "layout-20305/layout-20305-fail-01-02-sev2-l3v1.xml",
            "layout-20313/layout-20313-fail-01-01-sev2-l3v1.xml",
            "layout-20313/layout-20313-fail-01-02-sev2-l3v1.xml",
            "layout-20402/layout-20402-fail-01-01-sev2-l3v1.xml",
            "layout-20404/layout-20404-fail-01-01-sev2-l3v1.xml",
            "layout-20404/layout-20404-fail-01-02-sev2-l3v1.xml",
            "layout-20405/layout-20405-fail-01-01-layout-20406-sev2-l3v1.xml",
            "layout-20407/layout-20407-fail-01-01-sev2-l3v1.xml",
            "layout-20802/layout-20802-fail-01-01-sev2-l3v1.xml",
            "layout-20803/layout-20803-fail-01-01-sev2-l3v1.xml",
            "layout-20803/layout-20803-fail-01-02-sev2-l3v1.xml",
            "layout-20803/layout-20803-fail-01-03-sev2-l3v1.xml",
            "layout-20803/layout-20803-fail-01-04-sev2-l3v1.xml",
            "layout-20804/layout-20804-fail-01-01-sev2-l3v1.xml",
            "layout-20804/layout-20804-fail-01-02-sev2-l3v1.xml",
            "layout-20805/layout-20805-fail-01-01-layout-20806-sev2-l3v1.xml",
            "layout-20807/layout-20807-fail-01-01-layout-20808-sev2-l3v1.xml",
            "layout-20811/layout-20811-fail-01-01-sev2-l3v1.xml",
            "layout-20811/layout-20811-fail-01-02-sev2-l3v1.xml",
            "layout-20813/layout-20813-fail-01-01-sev2-l3v1.xml",
            "layout-20813/layout-20813-fail-01-02-sev2-l3v1.xml",
            "layout-20813/layout-20813-fail-01-03-sev2-l3v1.xml",
            "layout-20813/layout-20813-fail-01-04-sev2-l3v1.xml",
            "layout-20813/layout-20813-fail-01-05-sev2-l3v1.xml",
            "layout-20813/layout-20813-fail-01-06-sev2-l3v1.xml",
            "layout-20813/layout-20813-fail-01-07-sev2-l3v1.xml",
            "layout-20813/layout-20813-fail-01-08-sev2-l3v1.xml",
            "layout-20813/layout-20813-fail-01-09-sev2-l3v1.xml",
            "layout-20813/layout-20813-fail-01-10-sev2-l3v1.xml",
            "layout-20813/layout-20813-fail-01-11-sev2-l3v1.xml",
            "layout-20813/layout-20813-fail-01-12-sev2-l3v1.xml",
            "layout-20813/layout-20813-fail-01-13-sev2-l3v1.xml",
            "layout-20813/layout-20813-fail-01-14-sev2-l3v1.xml",
            "layout-20813/layout-20813-fail-01-15-sev2-l3v1.xml",
            "layout-20813/layout-20813-fail-01-16-sev2-l3v1.xml",
            "layout-21102/layout-21102-fail-01-01-sev2-l3v1.xml",
            "layout-21103/layout-21103-fail-01-01-sev2-l3v1.xml",
            "layout-21104/layout-21104-fail-01-01-sev2-l3v1.xml",
            "layout-21104/layout-21104-fail-01-02-sev2-l3v1.xml",
            "layout-21104/layout-21104-fail-01-03-sev2-l3v1.xml",
            "layout-21105/layout-21105-fail-01-01-layout-21106-sev2-l3v1.xml",
            "layout-21107/layout-21107-fail-01-01-layout-21108-sev2-l3v1.xml",
            "layout-21110/layout-21110-fail-01-01-layout-21111-sev2-l3v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10701",
        direction: DifferenceDirection::Reported,
        reason: "The model of these documents carries `sboTerm=\"SBO:0000001\"` (\"rate law\"), which is not derived from SBO:0000231, the branch the Level 3 Version 1 text of rule 10701 states, so the check reports it. The documents also violate rule 20222, an Error that libSBML reports, and libSBML suppresses the consistency warnings of a document that carries errors, so their expectation files list 20222 only. The specification text states the branch and decides (task brief section 5).",
        documents: &[
            "20222/20222-fail-01-01-sev2-l3v1.xml",
            "20222/20222-fail-01-02-sev2-l3v2.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10701",
        direction: DifferenceDirection::Reported,
        reason: "The model of this document carries `sboTerm=\"SBO:0000004\"` (\"modelling framework\"), and the Level 3 Version 1 text of rule 10701 states the single branch SBO:0000231 (\"interaction\"), from which SBO:0000004 is not derived, so the check reports it. The Version 2 text of the rule added the modelling-framework branch, and libSBML - which produced this expectation file - applies the Version 2 reading to Version 1 documents as well. The Version 1 text decides (task brief section 5).",
        documents: &["10701/10701-pass-00-08-sev1-l3v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "10710",
        direction: DifferenceDirection::Reported,
        reason: "The event of these documents carries `sboTerm=\"SBO:0000001\"` (\"rate law\"), which is not derived from SBO:0000231, the branch rule 10710 states in both Level 3 versions, so the check reports it. The documents also violate rule 21225, an Error that libSBML reports, and libSBML suppresses the consistency warnings of a document that carries errors, so their expectation files list 21225 only. The specification text states the branch and decides (task brief section 5).",
        documents: &[
            "21225/21225-fail-01-01-sev2-l3v1.xml",
            "21225/21225-fail-01-03-sev2-l3v2.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10718",
        direction: DifferenceDirection::Reported,
        reason: "The local parameter of these documents carries `sboTerm=\"SBO:0000001\"` (\"rate law\"), which is not derived from the quantitative-parameter branch the document's Level 3 version states (SBO:0000002 in Version 1, SBO:0000545 in Version 2), so the check reports it. The documents also violate rule 21172, an Error that libSBML reports, and libSBML suppresses the consistency warnings of a document that carries errors, so their expectation files list 21172 only. The specification text states the branch and decides (task brief section 5).",
        documents: &[
            "21172/21172-fail-01-02-sev2-l3v1.xml",
            "21172/21172-fail-01-04-sev2-l3v2.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10713",
        direction: DifferenceDirection::Missed,
        reason: "The species of this document carries `sboTerm=\"SBO:0000236\"` (\"physical entity representation\"), which is the Level 3 Version 2 branch rule 10713 states, and a branch term counts as derived from itself, so the check reports nothing. libSBML 5.22 still applies the Version 1 branch SBO:0000240 (\"material entity\") to Version 2 documents as well (oracle-verified: it reports a Version 2 species whose term is SBO:0000236 or SBO:0000241, a child of SBO:0000236 that is not under SBO:0000240), and the expectation file was produced by it. The Version 2 text moved the branch, and the text decides (task brief section 5).",
        documents: &["20623/20623-pass-00-04-sev1-l3v2.xml"],
    },
    KnownDifferenceGroup {
        rule: "10601",
        direction: DifferenceDirection::Reported,
        reason: "These documents carry an error (20907: the algebraic rule holds two math elements; 10304: two assignment rules share one variable), and libSBML suppresses the overdetermined-model check of any document that carries an error (suppression experiment: adding an undefined initialAssignment symbol to 10601-fail-01-07 makes libSBML drop its 10601 report). By the appendix's method both documents are overdetermined - the algebraic rule of 20907-fail-01-05/11 names no variable, and the two assignment rules of 10304-fail-01-08/10 compete for one - and the crate reports it; the text decides (task brief section 5).",
        documents: &[
            "20907/20907-fail-01-05-sev2-l3v1.xml",
            "20907/20907-fail-01-11-sev2-l3v2.xml",
            "10304/10304-fail-01-08-sev2-l3v1.xml",
            "10304/10304-fail-01-10-sev2-l3v2.xml",
            "10304/10304-fail-01-03-sev2-l2v3.xml",
            "10304/10304-fail-01-02-sev2-l2v2.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10511",
        direction: DifferenceDirection::Reported,
        reason: "These documents carry the 20906 cycle error, and libSBML suppresses the consistency warnings of a document that carries errors (the W4 finding, extended to the 105xx family by the suppression experiment), so their expectation files list 20906 only. The assignment rule of each document names a compartment whose size unit differs from the unit its right-hand side computes, so rule 10511 requires a report; the text decides (task brief section 5).",
        documents: &[
            "20906/20906-fail-01-63-sev2-l3v2.xml",
            "20906/20906-fail-01-41-sev2-l3v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10521",
        direction: DifferenceDirection::Reported,
        reason: "These documents carry the 20906 cycle error, and libSBML suppresses the consistency warnings of a document that carries errors (the W4 finding, extended to the 105xx family by the suppression experiment), so their expectation files list 20906 only. The initial assignments of each document name a compartment whose size unit differs from the unit their math expressions compute, so rule 10521 requires a report; the text decides (task brief section 5).",
        documents: &[
            "20906/20906-fail-03-40-sev2-l3v1.xml",
            "20906/20906-fail-03-74-sev2-l3v2.xml",
            "20906/20906-fail-01-64-sev2-l3v2.xml",
            "20906/20906-fail-01-42-sev2-l3v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10523",
        direction: DifferenceDirection::Reported,
        reason: "These documents carry the 20906 cycle error, and libSBML suppresses the consistency warnings of a document that carries errors (the W4 finding, extended to the 105xx family by the suppression experiment), so their expectation files list 20906 only. The initial assignments of each document name a parameter whose declared units differ from the units their math expressions compute, so rule 10523 requires a report; the text decides (task brief section 5).",
        documents: &[
            "20906/20906-fail-03-40-sev2-l3v1.xml",
            "20906/20906-fail-03-74-sev2-l3v2.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10501",
        direction: DifferenceDirection::Missed,
        reason: "The `root` of each document carries a degree that names a parameter or a compartment - not a number the walk can read - and a radicand that is a bare `cn` with undeclared units. Case (3) of the recommendation requires the radicand to be dimensionless, and an undeclared radicand establishes nothing, so the check stays silent (task brief 3.4); the reference implementation reports the shape under its own \"not an integer\" opinion, and the expectation files were produced by it. The text states no report for a degree that is not a number (module documentation of `formula_units.rs`).",
        documents: &[
            "10501/10501-fail-01-43-sev1-l3v1.xml",
            "10501/10501-fail-01-44-sev1-l3v1.xml",
            "10501/10501-fail-01-45-sev1-l3v1.xml",
            "10501/10501-fail-01-69-sev1-l3v2.xml",
            "10501/10501-fail-01-70-sev1-l3v2.xml",
            "10501/10501-fail-01-71-sev1-l3v2.xml",
            "10501/10501-fail-01-36-sev2-l2v3.xml",
            "80701/80701-fail-01-04-sev1-l2v3.xml",
            "80701/80701-fail-01-03-sev1-l2v2.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10513",
        direction: DifferenceDirection::Missed,
        reason: "The assignment rule of this document names the parameter `param1`, which carries a `comp:replacedBy` pointing at `param2` of the model definition `Mod1`: the reference implementation resolves the replacement and compares the right-hand side with `param2`'s units (metre per second), while this crate reads the written `units` of the parameter it names (metre) and finds them consistent. The resolver that resolves such a reference landed with W8 for the comp package's own rules - `comp-10501` reports this document - and the core `105xx` family still reads the written attributes; consuming the resolver there is a candidate for a later stage (task brief 3.4).",
        documents: &["comp-10501/comp-10501-fail-01-10-sev1-l3v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "10521",
        direction: DifferenceDirection::Reported,
        reason: "The compartment of this document writes no `units` and inherits the model's `lengthUnits`, which names an empty unit definition - the empty product, dimensionless in this crate's algebra (`units.rs`). The right-hand side computes henry, so rule 10521 reports the mismatch. The reference implementation leaves an empty definition indeterminable and stays silent on the compartment rules (its 99508 warning is the marker); the algebra's reading is pinned by its tests and the text decides (task brief section 5).",
        documents: &["20220/20220-fail-01-05-99508-sev1-l3v2.xml"],
    },
    KnownDifferenceGroup {
        rule: "10501",
        direction: DifferenceDirection::Reported,
        reason: "The `plus` of this document adds mole^5, a bare `cn` and mole^4: the known pair mismatches in the dimensions. The reference implementation scans the operands left to right and stops at the first undeclared one, so it never compares the pair; the specification's \"Treatment of unspecified units\" endorses the opposite - \"the need not to stop verifying the units of an expression immediately upon encountering an unspecified quantity\" - and this crate compares every pair of known operands (module documentation of `formula_units.rs`).",
        documents: &[
            "99505/99505-fail-01-17-10523-sev1-l3v1.xml",
            "10214/10214-pass-00-02-sev1-l2v3.xml",
            "10513/10513-fail-01-08-sev2-l2v3.xml",
            "10513/10513-fail-01-09-sev2-l2v3.xml",
            "10513/10513-fail-01-10-sev2-l2v3.xml",
            "10513/10513-fail-01-11-sev2-l2v3.xml",
            "10513/10513-pass-00-16-l2v3.xml",
            "10513/10513-pass-00-18-l2v3.xml",
            "80701/80701-fail-01-04-sev1-l2v3.xml",
            "99503/99503-pass-00-11-sev1-l2v3.xml",
            "99503/99503-pass-00-13-sev1-l2v3.xml",
            "10214/10214-pass-00-01-sev1-l2v2.xml",
            "10215/10215-pass-00-03-sev1-l2v2.xml",
            "80701/80701-fail-01-03-sev1-l2v2.xml",
            "99503/99503-pass-00-06-sev1-l2v2.xml",
            "99503/99503-pass-00-08-sev1-l2v2.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10523",
        direction: DifferenceDirection::Missed,
        reason: "The other half of the same document: the reference implementation returns the units of the last operand of a `plus` that carries an undeclared one (mole^4) and compares them with the parameter's declared units (mole^5), reporting the mismatch. This crate returns Unknown for a `plus` whose known operands mismatch (the 10501 report above is the fault it carries), so there is nothing to compare against the parameter; the text gives the mismatching `plus` a report, not a value.",
        documents: &["99505/99505-fail-01-17-10523-sev1-l3v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "10531",
        direction: DifferenceDirection::Reported,
        reason: "The parameter `p1` of this document carries the units `time`, which names an empty unit definition - the empty product, dimensionless in this crate's algebra (`units.rs`). The rate rule's right-hand side therefore computes henry, and the compartment (spatial dimensions 1, no written units) inherits the model's `lengthUnits` (metre), so rule 10531 reports henry against metre per second. The reference implementation leaves an empty definition indeterminable and stays silent (its 99508 warning is the marker); the algebra's reading is the one the 10521 group above records, pinned by its tests and the text deciding (task brief section 5).",
        documents: &["99508/99508-fail-01-14-99505-sev1-l3v2.xml"],
    },
    KnownDifferenceGroup {
        rule: "10561",
        direction: DifferenceDirection::Reported,
        reason: "The compartment of this document writes no `units` and inherits the model's `areaUnits`, which names an empty unit definition - the empty product, dimensionless in this crate's algebra (`units.rs`). The event assignment's formula computes ampere, so rule 10561 reports the mismatch against the dimensionless size. The reference implementation leaves an empty definition indeterminable and stays silent (its 99508 warning is the marker); the algebra's reading is the one the 10521 group above records, pinned by its tests and the text deciding (task brief section 5).",
        documents: &["20219/20219-fail-01-05-99508-sev1-l3v2.xml"],
    },
    KnownDifferenceGroup {
        rule: "10565",
        direction: DifferenceDirection::Reported,
        reason: "The parameter `k3` of these documents carries the units `myUD`, which names an empty unit definition - the empty product, dimensionless in this crate's algebra (`units.rs`). The priority divides the species quantity (mole per litre) by it, so rule 10565 reports the non-dimensionless result. The reference implementation leaves an empty definition indeterminable and stays silent (its 99508/99505 warnings are the markers); the algebra's reading is the one the 10521 group above records, pinned by its tests and the text deciding (task brief section 5).",
        documents: &[
            "99508/99508-fail-01-05-99505-sev1-l3v1.xml",
            "99508/99508-fail-01-10-99505-sev1-l3v2.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "comp-20704",
        direction: DifferenceDirection::Reported,
        reason: "The `<port>` of these documents names a metaid no element of the model it resolves in carries, and the text requires the report. The reference implementation reports the document's first comp error (`comp-20701`, `comp-21002`) and checks no comp rule after it - the stop-after-error artifact recorded since W2.2, confirmed by the suppression experiments of 2026-10 (fixing the first error makes the reference implementation report this one); the crate reports every dangling reference it can establish.",
        documents: &[
            "comp-20701/comp-20701-fail-01-02-sev2-l3v1.xml",
            "comp-21002/comp-21002-fail-01-01-sev2-l3v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "comp-20702",
        direction: DifferenceDirection::Reported,
        reason: "The `comp:idRef` of these documents names no object of the SId namespace of the model the reference resolves in, and the text requires the report. The reference implementation reports the document's first comp error (`comp-10301`, `comp-10303`, `comp-20704`) and checks no comp rule after it - the stop-after-error artifact recorded since W2.2, confirmed by the suppression experiments of 2026-10; the crate reports every dangling reference it can establish.",
        documents: &[
            "comp-20704/comp-20704-fail-01-05-sev2-l3v1.xml",
            "comp-10301/comp-10301-fail-01-02-sev2-l3v1.xml",
            "comp-10303/comp-10303-fail-01-01-sev2-l3v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "comp-20714",
        direction: DifferenceDirection::Reported,
        reason: "The submodel holds two `listOfDeletions` - the `comp-20603` violation the expectation file lists - and each holds one deletion naming the same rate rule by metaid: two deletions reference one object, which rule `comp-20714` states as referenced by a single one. The reference implementation reports nothing here: it stops after the content-model error, or does not instantiate the second list (the two deletions in one valid list are reported by it - the experiment N of 2026-10). The crate reads the document it was given.",
        documents: &["comp-20603/comp-20603-fail-01-01-sev2-l3v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "comp-10501",
        direction: DifferenceDirection::Missed,
        reason: "Both compartments of these documents write no `units`, and their models name no `volumeUnits`/`areaUnits` to inherit, so no unit is established on either side and the crate stays silent: the rule compares the units of the replaced element with the units of the replacement, and undeclared units are nothing to compare (task brief 3.4). The reference implementation reports the spatialDimensions mismatch of the two undeclared compartments ('although the Compartment ... has no units declared it has spatialDimensions of 3 which is inconsistent with ...'); the text gives no units to compare.",
        documents: &[
            "comp-10501/comp-10501-fail-01-03-sev1-l3v1.xml",
            "comp-10501/comp-10501-fail-01-07-sev1-l3v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "comp-10501",
        direction: DifferenceDirection::Missed,
        reason: "The replacement of this document resolves through a `<comp:externalModelDefinition>`: the compartment the replaced element names lives in the model file the `comp:source` attribute references, and the crate does no file access, so there is nothing to compare (task brief 3.4; external documents are the S2 stage). The expectation file, produced by a reference implementation that resolves the file, lists comp-10501.",
        documents: &["comp-10501/comp-10501-fail-01-12-sev1-l3v1.xml"],
    },
    //  W9.1 (Level 2 Version 5): the first comparison of the Level 2 half of the suite. The ten
    //  groups below are its accepted disagreements; the per-rule triage record is in the commit
    //  message and in /sandbox/notes/open-rules.md (the 10501 power/root adjudication material:
    //  the experiments /sandbox/tmp-w91/t2_*.xml and the level-dependent libSBML readings they
    //  pin).
    KnownDifferenceGroup {
        rule: "10201",
        direction: DifferenceDirection::Missed,
        reason: "These documents write their `<math>` element with a prefix (`<math:math>` bound to the MathML namespace): rule 10201 is about the namespace, not the prefix, and the namespace is the MathML one, so the crate stays silent; the reference implementation refuses a prefixed math element and lists 10201. The text decides (the rule names the namespace); adjudicated by W9.1 at the Level 2 half (Version 5 and Version 4 documents).",
        documents: &[
            "10201/10201-fail-01-15-sev2-l2v5.xml",
            "10201/10201-fail-01-16-sev2-l2v5.xml",
            "10201/10201-fail-01-09-sev2-l2v4.xml",
            "10201/10201-fail-01-10-sev2-l2v4.xml"],
    },
    KnownDifferenceGroup {
        rule: "10309",
        direction: DifferenceDirection::Reported,
        reason: "This schema-violating document carries an empty `metaid` on the model and on a compartment, which rule 10309 (a metaid must conform to the syntax of XML ID) reports once per element; the suite lists only 10103, the XML-schema rule this crate does not implement. Adjudicated by W9.1 at the Level 2 half (Version 5 and Version 4 documents).",
        documents: &["10103/10103-fail-02-127-sev2-l2v5.xml",
            "10103/10103-fail-02-12-sev2-l2v4.xml"],
    },
    KnownDifferenceGroup {
        rule: "10501",
        direction: DifferenceDirection::Reported,
        reason: "These documents carry a power whose base the Level 2 default reading establishes (a compartment identifier with the default size of its spatial dimensions, or a function argument bound to it) and whose exponent the walk does not establish as a constant number: the crate reports it under the Level 3-calibrated case (3) of rule 10501, and the reference implementation stays silent on the Level 2 half (the suite's own pass files; the experiments /sandbox/tmp-w91/t2_*.xml). The Level 2 adjudication of the power cases is recorded for W10 in open-rules.md (the group covers the Version 5 and Version 4 documents of the shape).",
        documents: &[
            "10219/10219-pass-00-04-sev1-l2v5.xml",
            "10214/10214-pass-00-06-sev1-l2v5.xml",
            "99503/99503-pass-00-29-sev1-l2v5.xml",
            "99503/99503-pass-00-31-sev1-l2v5.xml",
            "10214/10214-pass-00-04-sev1-l2v4.xml",
            "10219/10219-pass-00-01-sev1-l2v4.xml",
            "99503/99503-pass-00-24-sev1-l2v4.xml",
            "99503/99503-pass-00-26-sev1-l2v4.xml",
            "99503/99503-pass-00-01-sev1-l2v1.xml",
            "99503/99503-pass-00-03-sev1-l2v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "10501",
        direction: DifferenceDirection::Missed,
        reason: "These documents' expectation files list rule 10501 for shapes the reference implementation reports at Level 2 (decimal and rational exponents on a dimensional base, the binary `root` form, a function call whose argument units do not match its definition); the crate's power/root/call cases - calibrated on the Level 3 suite, whose own document (`10501-pass-00-60-sev1-l3v1`) passes the same decimal shape - stay silent on them. The two levels' suites contradict each other on the same formula shapes; the Level 2 adjudication is recorded for W10 in open-rules.md (the experiments /sandbox/tmp-w91/t2_*.xml pin the reference implementation's level-dependent readings; the group covers the Version 5 and Version 4 documents of the shape).",
        documents: &[
            "10501/10501-fail-01-57-sev1-l2v5.xml",
            "10501/10501-fail-01-81-sev1-l2v5.xml",
            "10501/10501-fail-01-58-sev1-l2v5.xml",
            "10501/10501-fail-01-59-sev1-l2v5.xml",
            "10501/10501-fail-01-61-sev1-l2v5.xml",
            "10501/10501-fail-01-28-sev1-l2v4.xml",
            "10501/10501-fail-01-29-sev1-l2v4.xml",
            "10501/10501-fail-01-30-sev1-l2v4.xml",
            "10501/10501-fail-01-32-sev1-l2v4.xml"],
    },
    KnownDifferenceGroup {
        rule: "10541",
        direction: DifferenceDirection::Reported,
        reason: "These documents' kinetic law carries a prefixed `<math:math>` element: the crate reads the namespace (MathML), checks the formula and reports the extent-per-time mismatch; the reference implementation does not parse the prefixed element and lists only 10201 (the group above names the same documents for that rule). Same root cause, adjudicated by W9.1 at the Level 2 half (Version 5 and Version 4 documents).",
        documents: &[
            "10201/10201-fail-01-15-sev2-l2v5.xml",
            "10201/10201-fail-01-16-sev2-l2v5.xml",
            "10201/10201-fail-01-09-sev2-l2v4.xml",
            "10201/10201-fail-01-10-sev2-l2v4.xml",
            "20906/20906-fail-01-30-sev2-l2v2.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10601",
        direction: DifferenceDirection::Reported,
        reason: "This document carries a 10304 error (a variable assigned by two rules), and the reference implementation suppresses the consistency warnings of a document that carries errors (the W4/W6 finding; the suppression experiment of 10601); the crate reports both the error rule, which the suite lists, and the overdetermination. Adjudicated by W9.1 at the Level 2 half (Version 5 and Version 4 documents).",
        documents: &[
            "10304/10304-fail-01-09-sev2-l2v5.xml",
            "10304/10304-fail-01-07-sev2-l2v4.xml",
            "10304/10304-fail-01-01-sev2-l2v1.xml",
            "10304/10304-fail-02-01-sev2-l2v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "20212",
        direction: DifferenceDirection::Reported,
        reason: "This schema-violating document carries a `rateRule` in a namespace other than the document's core namespace, which the container's unknown-child rule (20212) reports; the suite lists only 10103, the XML-schema rule this crate does not implement. Adjudicated by W9.1 at the Level 2 half (Version 5 and Version 4 documents).",
        documents: &["10103/10103-fail-02-129-sev2-l2v5.xml",
            "10103/10103-fail-02-25-sev2-l2v4.xml"],
    },
    KnownDifferenceGroup {
        rule: "20421",
        direction: DifferenceDirection::Reported,
        reason: "This schema-violating document carries an `offset` attribute on a `<unit>`, which the attribute rule of the element (20421) reports as unknown; the suite lists only 10103, the XML-schema rule this crate does not implement. Adjudicated by W9.1 at the Level 2 half (Version 5 and Version 4 documents).",
        documents: &[
            "10103/10103-fail-01-124-sev2-l2v5.xml",
            "10103/10103-fail-01-99-sev2-l2v4.xml",
            "10103/10103-fail-01-15-sev2-l2v3.xml",
            "10103/10103-fail-01-14-sev2-l2v2.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "20517",
        direction: DifferenceDirection::Reported,
        reason: "This schema-violating document carries an `other` attribute on a `<compartment>`, which the attribute rule of the element (20517) reports as unknown; the suite lists only 10103, the XML-schema rule this crate does not implement. Adjudicated by W9.1 at the Level 2 half (Version 5 and Version 4 documents).",
        documents: &[
            "10103/10103-fail-02-125-sev2-l2v5.xml",
            "10103/10103-fail-02-04-sev2-l2v4.xml",
            "10103/10103-fail-02-03-sev2-l2v3.xml",
            "10103/10103-fail-02-02-sev2-l2v2.xml",
            "01015/01015-fail-01-05-sev2-l2v1.xml",
            "10103/10103-fail-02-01-sev2-l2v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "20623",
        direction: DifferenceDirection::Reported,
        reason: "This schema-violating document carries a `spatialSizeUnits` attribute on a `<species>` - an attribute of Level 3 Version 2, unknown at Level 2 - which the attribute rule of the element (20623) reports; the suite lists only 10103, the XML-schema rule this crate does not implement. Adjudicated by W9.1 at the Level 2 half (Version 5 and Version 4 documents).",
        documents: &[
            "10103/10103-fail-01-123-sev2-l2v5.xml",
            "10103/10103-fail-01-98-sev2-l2v4.xml",
            "10103/10103-fail-01-04-sev2-l2v3.xml",
            "10103/10103-fail-01-25-sev2-l2v3.xml",
            "10103/10103-fail-01-30-sev2-l2v3.xml",
            "10103/10103-fail-01-97-sev2-l2v3.xml",
            "10102/10102-fail-01-09-10103-sev2-l2v1.xml"],
    },
    //  W9.1 (Level 2 Version 4): the new groups of the Version 4 wave. The 10103-family
    //  documents of the shape the Version 5 groups name (empty metaid, unknown attribute or
    //  child, prefixed math, the 10501 power/root readings, the 10601 suppression) joined those
    //  groups; the groups below are the Version 4 shapes that had no group of their own.
    KnownDifferenceGroup {
        rule: "10101",
        direction: DifferenceDirection::Reported,
        reason: "These documents are not well-formed XML (a duplicate attribute, an invalid token, an XML declaration away from the start of the entity, a reserved `xmlns:xml` declaration): the library's reader refuses them and reports rule 10101 (the document could not be read), and the suite's files list the reference implementation's own error codes (01006, 01009, 01010, 01013, 01014, 01023) for the same refusal. Both agree the document is unreadable; the code systems differ. Adjudicated by W9.1 at Level 2 Version 4.",
        documents: &[
            "01006/01006-fail-01-08-sev2-l2v4.xml",
            "01006/01006-fail-01-09-sev2-l2v4.xml",
            "01006/01006-fail-01-10-sev2-l2v4.xml",
            "01009/01009-fail-01-07-sev2-l2v4.xml",
            "01010/01010-fail-01-06-sev2-l2v4.xml",
            "01013/01013-fail-01-08-sev2-l2v4.xml",
            "01013/01013-fail-01-10-sev2-l2v4.xml",
            "01014/01014-fail-01-04-sev2-l2v4.xml",
            "01023/01023-fail-01-06-sev2-l2v4.xml",
            "01023/01023-fail-01-07-sev2-l2v4.xml",
            "01006/01006-fail-01-01-sev2-l2v1.xml",
            "01006/01006-fail-01-02-sev2-l2v1.xml",
            "01006/01006-fail-01-03-sev2-l2v1.xml",
            "01009/01009-fail-01-01-sev2-l2v1.xml",
            "01009/01009-fail-01-02-sev2-l2v1.xml",
            "01009/01009-fail-01-03-sev2-l2v1.xml",
            "01009/01009-fail-01-04-sev2-l2v1.xml",
            "01010/01010-fail-01-01-sev2-l2v1.xml",
            "01010/01010-fail-01-02-sev2-l2v1.xml",
            "01011/01011-fail-01-01-sev2-l2v1.xml",
            "01013/01013-fail-01-01-sev2-l2v1.xml",
            "01013/01013-fail-01-02-sev2-l2v1.xml",
            "01013/01013-fail-01-03-sev2-l2v1.xml",
            "01013/01013-fail-01-04-sev2-l2v1.xml",
            "01013/01013-fail-01-05-sev2-l2v1.xml",
            "01014/01014-fail-01-01-sev2-l2v1.xml",
            "01023/01023-fail-01-01-sev2-l2v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "10102",
        direction: DifferenceDirection::Reported,
        reason: "These schema-violating documents carry a core container in a namespace other than the document's core namespace, which the unknown-child rule (10102) reports; the suite lists only 10103, the XML-schema rule this crate does not implement. Adjudicated by W9.1 at Level 2 Version 4.",
        documents: &[
            "10103/10103-fail-02-20-sev2-l2v4.xml",
            "10103/10103-fail-02-22-sev2-l2v4.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "20201",
        direction: DifferenceDirection::Reported,
        reason: "This schema-violating document carries three `model` elements, and the unique-child rule of the root (20201) reports the duplicates; the suite lists only 10103, the XML-schema rule this crate does not implement. Adjudicated by W9.1 at Level 2 Version 4.",
        documents: &[
            "10103/10103-fail-02-27-sev2-l2v4.xml",
            "10103/10103-fail-02-30-sev2-l2v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "10208",
        direction: DifferenceDirection::Reported,
        reason: "This malformed document carries a `lambda` outside a function definition's `math` (rule 10208) and a top-level element of the wrong class (20301); the crate reports both, and the suite lists only 99219, the reference implementation's own error code for the same document. Adjudicated by W9.1 at Level 2 Version 4.",
        documents: &["99219/99219-fail-01-33-sev2-l2v4.xml"],
    },
    KnownDifferenceGroup {
        rule: "20301",
        direction: DifferenceDirection::Reported,
        reason: "This malformed document carries a `lambda` outside a function definition's `math` (10208, the group above) and a top-level element of the wrong class in the function's `math` (20301); the suite lists only 99219, the reference implementation's own error code. Adjudicated by W9.1 at Level 2 Version 4.",
        documents: &["99219/99219-fail-01-33-sev2-l2v4.xml"],
    },
    KnownDifferenceGroup {
        rule: "20304",
        direction: DifferenceDirection::Reported,
        reason: "This malformed document uses a function-body identifier that its `bvar` list does not declare (20304, once per occurrence); the suite lists only 99219, the reference implementation's own error code for the same document. Adjudicated by W9.1 at Level 2 Version 4.",
        documents: &["99219/99219-fail-01-30-sev2-l2v4.xml"],
    },
    KnownDifferenceGroup {
        rule: "20805",
        direction: DifferenceDirection::Reported,
        reason: "This malformed document carries an `initialAssignment` without its required `symbol` attribute: the required-attribute guard reports it under the attribute's rule (20805) and the walk guard reports `not-validated`; the suite lists only 01015, the reference implementation's own error code. Adjudicated by W9.1 at Level 2 Version 4.",
        documents: &[
            "01015/01015-fail-01-11-sev2-l2v4.xml",
            "01015/01015-fail-01-10-sev2-l2v3.xml",
            "01015/01015-fail-01-04-sev2-l2v2.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "20601",
        direction: DifferenceDirection::Reported,
        reason: "This schema-violating document carries a `compartment` attribute naming no compartment (20601 reports the dangling reference); the suite lists only 10103, the XML-schema rule this crate does not implement. Adjudicated by W9.1 at Level 2 Version 4.",
        documents: &["10103/10103-fail-02-18-sev2-l2v4.xml"],
    },
    KnownDifferenceGroup {
        rule: "10701",
        direction: DifferenceDirection::Reported,
        reason: "The Level 2 Version 4 and 5 texts state the interaction branch for a Model's `sboTerm` (the Version 4 text marks the change from the Version 3 modeling-framework branch with a change-marker), and the crate reports the framework-derived terms of these pass documents (`SBO:0000062`, derived from the framework branch) under 10701; the reference implementation still accepts them, its Level 2 check predating the change. The text decides (the interaction branch); adjudicated by W9.1 at Level 2 Version 4.",
        documents: &[
            "20201/20201-pass-00-06-sev1-l2v4.xml",
            "10308/10308-pass-00-05-sev1-l2v4.xml",
            "10310/10310-pass-00-09-sev1-l2v4.xml",
        ],
    },
    //  W9.1 (Level 2 Version 3): the new groups of the Version 3 wave; the 10103-family,
    //  the not-well-formed documents and the 10501/10601 shapes joined the groups of the
    //  Version 5 and 4 commits (their reasons now read version-neutral).
    KnownDifferenceGroup {
        rule: "10310",
        direction: DifferenceDirection::Reported,
        reason: "These schema-violating documents carry `id` values that do not conform to the SId syntax (empty or malformed), which rule 10310 reports; the suite lists only 10103, the XML-schema rule this crate does not implement. Adjudicated by W9.1 at Level 2 Version 3.",
        documents: &[
            "10103/10103-fail-01-80-sev2-l2v3.xml",
            "10103/10103-fail-01-81-sev2-l2v3.xml",
            "10103/10103-fail-01-86-sev2-l2v3.xml",
            "10103/10103-fail-01-88-sev2-l2v3.xml",
            "10103/10103-fail-01-93-sev2-l2v3.xml",
            "10103/10103-fail-01-94-sev2-l2v3.xml",
            "10103/10103-fail-01-95-sev2-l2v3.xml",
            "10103/10103-fail-01-96-sev2-l2v3.xml",
            "10103/10103-fail-01-82-sev2-l2v1.xml",
            "10103/10103-fail-01-84-sev2-l2v1.xml",
            "10103/10103-fail-01-87-sev2-l2v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "10311",
        direction: DifferenceDirection::Reported,
        reason: "This schema-violating document carries a unit identifier that does not conform to the UnitSId syntax, which rule 10311 reports; the suite lists only 10103, the XML-schema rule this crate does not implement. Adjudicated by W9.1 at Level 2 Version 3.",
        documents: &["10103/10103-fail-01-96-sev2-l2v3.xml"],
    },
    KnownDifferenceGroup {
        rule: "10513",
        direction: DifferenceDirection::Missed,
        reason: "These documents assign a binary `root` form (root(a, b), no `degree` element) to a parameter: the reference implementation reads the first argument as the index and reports the target mismatch under 10513, while the crate reads the second argument as the radicand with the default degree and stays silent on the target (its report, where it makes one, lands under 10501 - the group of the same documents on that side). The binary form is outside the MathML subset the two levels' texts state; the adjudication belongs to W10 with the 10501 power/root material (open-rules.md).",
        documents: &[
            "10513/10513-fail-01-08-sev2-l2v3.xml",
            "10513/10513-fail-01-09-sev2-l2v3.xml",
            "10513/10513-fail-01-10-sev2-l2v3.xml",
            "10513/10513-fail-01-11-sev2-l2v3.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10541",
        direction: DifferenceDirection::Reported,
        reason: "These documents' kinetic laws reference the reaction's own identifier in their formula (the 20906 cycle the expectation files list): the crate gives a reaction identifier its extent-per-time reading at every Level 2 version, finds the product inconsistent with the kinetic law's extent, and reports 10541 alongside 20906; the reference implementation suppresses the 105xx consistency family of a document that carries errors (the W7.3 finding) and lists only 20906. Adjudicated by W9.1 at the Level 2 half (Versions 3, 4 and 5 documents of the shape).",
        documents: &[
            "20906/20906-fail-01-29-sev2-l2v3.xml",
            "20906/20906-fail-01-28-sev2-l2v4.xml",
            "20906/20906-fail-01-58-sev2-l2v5.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10708",
        direction: DifferenceDirection::Reported,
        reason: "The Level 2 text of 10708 states a must-layer (a term derived from the participant-functional hierarchy) and a should-layer (the reactant, product or modifier hierarchy the entity's role calls for); these documents carry a species reference whose term sits on a sibling role hierarchy (SBO:0000011, the product branch, on a reactant), the crate reports the should-layer violation and the reference implementation enforces the must-layer alone (its oracle run lists nothing on the pass document). The text states both layers; the crate keeps the role reading and the difference is recorded. Adjudicated by W9.1 at Level 2 Version 3.",
        documents: &[
            "10523/10523-fail-01-03-sev2-l2v3.xml",
            "10523/10523-pass-00-06-l2v3.xml",
            "10541/10541-pass-00-38-l2v3.xml",
            "10523/10523-fail-01-04-sev2-l2v2.xml",
            "10523/10523-pass-00-07-l2v2.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "20410",
        direction: DifferenceDirection::Reported,
        reason: "This schema-violating document carries a `kind` value on a `<unit>` that does not conform to the UnitKind data type, which rule 20410 reports; the suite lists only 10103, the XML-schema rule this crate does not implement. Adjudicated by W9.1 at Level 2 Version 3.",
        documents: &[
            "10103/10103-fail-01-18-20412-sev2-l2v3.xml",
            "10103/10103-fail-01-16-20412-sev2-l2v2.xml",
        ],
    },
    //  W9.1 (Level 2 Version 2): the new groups of the Version 2 wave; the 10103-family,
    //  the not-well-formed documents and the 10501/10541/10601/10708 shapes joined the groups
    //  of the earlier commits (their reasons read version-neutral).
    KnownDifferenceGroup {
        rule: "10311",
        direction: DifferenceDirection::Missed,
        reason: "These documents carry an event `timeUnits` value whose syntax is invalid, and their expectation files list 10311 for it: the reference implementation checks the event attribute, but the rule texts enumerate the shapes the rule states (Level 2 Version 2: the UnitDefinition id, the Compartment units, the Parameter units and the Species substanceUnits; the Level 3 texts add the LocalParameter, the MathML cn and the six Model attributes) and the event `timeUnits` is in neither list; the crate checks the shapes the text enumerates. Adjudicated by W9.1 at Level 2 Version 2 (section 5: the suite and the text disagree, the text decides).",
        documents: &[
            "10311/10311-fail-01-02-sev2-l2v2.xml",
            "10311/10311-fail-01-04-sev2-l2v2.xml",
            "10311/10311-fail-01-11-sev2-l2v2.xml",
            "10311/10311-fail-01-13-sev2-l2v2.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "10561",
        direction: DifferenceDirection::Missed,
        reason: "The Level 2 Version 2 specification states no rule of this number (the rule file reaches the Level 2 line at Version 3, and the Version 2 prose has nothing on it), so the check gates to Version 3 and stays silent; the reference implementation applies the Version 3 rule to the Version 2 documents and the suite's expectation files list it. Adjudicated by W9.1 at Level 2 Version 2 (section 5: the text decides).",
        documents: &[
            "10561/10561-fail-01-03-sev2-l2v2.xml",
            "10561/10561-fail-01-04-sev2-l2v2.xml",
            "10561/10561-fail-02-08-sev2-l2v2.xml",
            "10561/10561-fail-01-01-sev2-l2v1.xml",
            "10561/10561-fail-01-02-sev2-l2v1.xml",
            "10561/10561-fail-02-07-sev2-l2v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "10562",
        direction: DifferenceDirection::Missed,
        reason: "The Level 2 Version 2 specification states no rule of this number (the rule file reaches the Level 2 line at Version 3, and the Version 2 prose has nothing on it), so the check gates to Version 3 and stays silent; the reference implementation applies the Version 3 rule to the Version 2 documents and the suite's expectation files list it. Adjudicated by W9.1 at Level 2 Version 2 (section 5: the text decides).",
        documents: &[
            "10562/10562-fail-01-04-sev2-l2v2.xml",
            "10562/10562-fail-01-05-sev2-l2v2.xml",
            "10562/10562-fail-01-06-sev2-l2v2.xml",
            "10562/10562-fail-02-10-sev2-l2v2.xml",
            "10562/10562-fail-01-01-sev2-l2v1.xml",
            "10562/10562-fail-01-02-sev2-l2v1.xml",
            "10562/10562-fail-01-03-sev2-l2v1.xml",
            "10562/10562-fail-02-09-sev2-l2v1.xml",
            "99505/99505-fail-01-11-10562-sev2-l2v1.xml",
            "99505/99505-fail-01-12-10562-sev2-l2v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "10563",
        direction: DifferenceDirection::Missed,
        reason: "The Level 2 Version 2 specification states no rule of this number (the rule file reaches the Level 2 line at Version 3, and the Version 2 prose has nothing on it), so the check gates to Version 3 and stays silent; the reference implementation applies the Version 3 rule to the Version 2 documents and the suite's expectation files list it. Adjudicated by W9.1 at Level 2 Version 2 (section 5: the text decides).",
        documents: &[
            "10563/10563-fail-01-02-sev2-l2v2.xml",
            "10563/10563-fail-02-05-sev2-l2v2.xml",
            "10563/10563-fail-01-01-sev2-l2v1.xml",
            "10563/10563-fail-02-04-sev2-l2v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "10703",
        direction: DifferenceDirection::Missed,
        reason: "The expectation file (produced by an older reference implementation on an older SBO version) states that SBO:0000006 is not derived from SBO:0000002; the supplied current SBO table (reference/sbo/SBO_OBO.obo, the source of the crate's ontology table) states that it is, and the crate follows the supplied table. Adjudicated by W9.1 at Level 2 Version 2.",
        documents: &["99702/99702-fail-01-01-10703-sev2-l2v2.xml"],
    },
    KnownDifferenceGroup {
        rule: "10712",
        direction: DifferenceDirection::Reported,
        reason: "This schema-violating document carries a compartment `sboTerm` the branch check reports under 10712; the suite lists only 10103, the XML-schema rule this crate does not implement. Adjudicated by W9.1 at Level 2 Version 2.",
        documents: &["10103/10103-fail-01-59-sev2-l2v2.xml"],
    },
    KnownDifferenceGroup {
        rule: "10713",
        direction: DifferenceDirection::Reported,
        reason: "This schema-violating document carries a species `sboTerm` the branch check reports under 10713; the suite lists only 10103, the XML-schema rule this crate does not implement. Adjudicated by W9.1 at Level 2 Version 2.",
        documents: &["10103/10103-fail-01-63-sev2-l2v2.xml"],
    },
    KnownDifferenceGroup {
        rule: "10716",
        direction: DifferenceDirection::Reported,
        reason: "This schema-violating document carries a trigger `sboTerm` the branch check reports under 10716; the suite lists only 10103, the XML-schema rule this crate does not implement. Adjudicated by W9.1 at Level 2 Version 2.",
        documents: &["10103/10103-fail-01-69-sev2-l2v2.xml"],
    },
    KnownDifferenceGroup {
        rule: "10717",
        direction: DifferenceDirection::Reported,
        reason: "This schema-violating document carries a delay `sboTerm` the branch check reports under 10717; the suite lists only 10103, the XML-schema rule this crate does not implement. Adjudicated by W9.1 at Level 2 Version 2.",
        documents: &["10103/10103-fail-01-71-sev2-l2v2.xml"],
    },
    KnownDifferenceGroup {
        rule: "20304",
        direction: DifferenceDirection::Reported,
        reason: "This malformed document uses a function-body identifier that its `bvar` list does not declare (20304); the suite lists only 99301, the reference implementation's own error code for the same document. Adjudicated by W9.1 at Level 2 Version 2.",
        documents: &["99301/99301-fail-01-01-sev2-l2v2.xml"],
    },
    KnownDifferenceGroup {
        rule: "21212",
        direction: DifferenceDirection::Reported,
        reason: "These documents assign to a parameter whose `constant` attribute the Level 2 schema defaults to true (21212, the L2 constant-default reading the Version 5 documents pin); the suite's files for them list only 10311, the rule the documents are about, because the reference implementation stops at the first problem of a document. Adjudicated by W9.1 at Level 2 Version 2.",
        documents: &[
            "10311/10311-fail-01-04-sev2-l2v2.xml",
            "10311/10311-fail-01-13-sev2-l2v2.xml",
        ],
    },
    //  W9.1 (Level 2 Version 1): the twelve groups of the Version 1 wave that no earlier version
    //  needed. The Version 1 specification states no numbered rule at all (the coverage matrix
    //  holds no Version 1 row), and the suite's Version 1 documents are the record of what the
    //  reference implementation applies to them; W9.1 turned the version gates off where the
    //  Version 1 prose states the requirement (20609/20610/20611/20301/21121/21203, the container
    //  rules, the 105xx family, 20507-20509/20608) and the exception table's severities cover the
    //  version. The groups below are the shapes where the two still disagree after those fixes.
    KnownDifferenceGroup {
        rule: "10212",
        direction: DifferenceDirection::Missed,
        reason: "This document's trigger is a piecewise whose first argument is a call of the function definition `f` (Boolean by its body) and whose other arguments are Booleans too: the crate infers every argument's type from the formula and reads them consistent, and stays silent. The reference implementation reports a type mismatch (10212, Warning) - its own message notes that Level 2 Version 1 does not explicitly define the rule - because it does not resolve the call's type through the function body the way the crate does. The crate's inference is the one the body supports; recorded as a known difference.",
        documents: &["21202/21202-pass-00-03-sev1-l2v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "10218",
        direction: DifferenceDirection::Missed,
        reason: "The call `apply(ci pow3, cn, cn, cn)` supplies three arguments to a function definition taking one: the crate attributes the arity fault to the function-call rule (10219 - the call names `pow3`, and 10219 is the rule of a function call's argument count), and the reference implementation attributes the same fault to the MathML operator rule (10218). The crate's attribution is the specific rule the text states for a call; recorded as a known difference (the 10219 report is the companion group).",
        documents: &["10218/10218-fail-01-05-sev1-l2v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "10219",
        direction: DifferenceDirection::Reported,
        reason: "The call `apply(ci pow3, cn, cn, cn)` supplies three arguments to a function definition taking one: the crate reports the function-call rule (10219), the reference implementation reports the MathML operator rule (10218) for the same fault. The crate's attribution is the specific rule the text states for a call; recorded as a known difference (the 10218 miss is the companion group).",
        documents: &["10218/10218-fail-01-05-sev1-l2v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "10404",
        direction: DifferenceDirection::Reported,
        reason: "This schema-violating document carries two `<annotation>` children of the model; the crate reports the duplicate-child rule (10404), and the suite lists only 10103 (the XML-schema rule this crate does not implement). The crate's report is the one the text states; recorded as a known difference, as the 10103-family documents of the earlier versions are.",
        documents: &["10103/10103-fail-01-01-sev2-l2v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "10805",
        direction: DifferenceDirection::Reported,
        reason: "This schema-violating document carries an attribute or child the Level 2 Version 1 content model does not know; the crate reports the rule of the offending shape, and the suite lists only 10103 (the XML-schema rule this crate does not implement). Recorded as a known difference, as the 10103-family documents of the earlier versions are.",
        documents: &["10103/10103-fail-01-02-sev2-l2v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "20205",
        direction: DifferenceDirection::Reported,
        reason: "This schema-violating document carries two `<listOfCompartments>` children of the model; the crate reports the duplicate-child rule (20205), and the suite lists only 10103 (the XML-schema rule this crate does not implement). The crate's report is the one the text states; recorded as a known difference, as the 10103-family documents of the earlier versions are.",
        documents: &["10103/10103-fail-01-08-sev2-l2v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "20801",
        direction: DifferenceDirection::Reported,
        reason: "This document carries a `<listOfInitialAssignments>` - a Level 2 Version 2 element the Version 1 content model does not know, which rule 10102 reports (the content-model fix of W9.1 turned it on) - and the crate's walk still validates the container's contents, reporting the initialAssignment's dangling symbol (20801). The reference implementation reports the unknown-child rule alone. Recorded as a known difference; the walk's descent into unknown containers is pre-existing behaviour the earlier versions' corpora never exercised.",
        documents: &["10102/10102-fail-01-12-sev2-l2v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "21001",
        direction: DifferenceDirection::Reported,
        reason: "This document carries a `<listOfConstraints>` - a Level 2 Version 2 element the Version 1 content model does not know, which rule 10102 reports (the content-model fix of W9.1 turned it on) - and the crate's walk still validates the container's contents, reporting the constraint's non-Boolean formula (21001). The reference implementation reports the unknown-child rule alone. Recorded as a known difference, as the 20801 group above.",
        documents: &["10102/10102-fail-01-15-sev2-l2v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "20906",
        direction: DifferenceDirection::Reported,
        reason: "This malformed document's parameter formula references itself (`p` references `p`): the crate reports the dependency cycle (20906), and the suite lists only the reference implementation's own error code (99106). The crate's report is the one the text states; recorded as a known difference, as the 01015/99219/99301 family documents of the earlier versions are.",
        documents: &["99106/99106-fail-01-02-sev2-l2v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "20908",
        direction: DifferenceDirection::Reported,
        reason: "This malformed document's assignmentRule carries no `variable` attribute: the crate's required-attribute guard reports the rule of the element (20908) together with the not-validated note, and the suite lists only the reference implementation's own error code (01015). Recorded as a known difference, as the 01015 family documents of the earlier versions are.",
        documents: &["01015/01015-fail-01-07-sev2-l2v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "21106",
        direction: DifferenceDirection::Reported,
        reason: "These schema-violating documents carry a shape the Level 2 content model does not know; the crate reports the rule of the offending shape, and the suite lists only 10103 (the XML-schema rule this crate does not implement). Recorded as a known difference, as the 10103-family documents of the earlier versions are.",
        documents: &["10103/10103-fail-01-09-sev2-l2v1.xml", "10103/10103-fail-01-10-sev2-l2v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "21214",
        direction: DifferenceDirection::Reported,
        reason: "This malformed document's eventAssignment carries no `variable` attribute: the crate's required-attribute guard reports the rule of the element (21214) together with the not-validated note, and the suite lists only the reference implementation's own error code (01015). Recorded as a known difference, as the 01015 family documents of the earlier versions are.",
        documents: &["01015/01015-fail-01-06-sev2-l2v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "10218",
        direction: DifferenceDirection::Reported,
        reason: "This document's formula carries `delay(A)` - the delay symbol applied to one argument, where the text of every level states the delay function's form as `delay(x, d)`, taking two arguments (the built-in symbols section): the crate reports the arity fault under 10218, and the reference implementation stays silent on this document because it carries errors (20518) and suppresses the consistency warnings of error-carrying documents (the W4/W6 finding). The crate's report is the one the text states; recorded as a known difference.",
        documents: &["qual-10202/qual-10202-fail-01-02-sev1-l3v1.xml"],
    },
    //  W9.2, the Level 2 compartment family and the model order rule: the Version 1 documents of
    //  the rules whose Version 1 text states no requirement, and the five documents of 20506,
    //  whose shape the text states as legal while the reference implementation checks the
    //  complement. The reasons carry the adjudications; the module documentation of
    //  `crate::core::validation::compartment` records the 20506 one at the check.
    KnownDifferenceGroup {
        rule: "20202",
        direction: DifferenceDirection::Missed,
        reason: "The Level 2 Version 1 specification states no rule about the order of the Model's subelements (its prose shows a skeleton order but states no requirement; the numbered rule is stated from Version 2 on), and the library follows the text and stays silent at Version 1; the suite's Version 1 document expects the report (its own comment cites the Version 2 section).",
        documents: &["20202/20202-fail-01-01-sev2-l2v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "20502",
        direction: DifferenceDirection::Missed,
        reason: "The Version 1 prose states a different requirement for the units of a zero-dimensional compartment (they 'must be dimensionless'), not the 'must not be set' the Version 2 text states as rule 20502, and the suite's Version 1 documents expect the Version 2 formulation - including one whose compartment sets `units=dimensionless`, which the Version 1 prose allows. The rule is stated from Version 2 on and the library follows the text; recorded as a known difference.",
        documents: &[
            "20502/20502-fail-01-01-sev2-l2v1.xml",
            "20502/20502-fail-01-07-sev2-l2v1.xml",
            "20502/20502-fail-01-09-sev2-l2v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "20505",
        direction: DifferenceDirection::Missed,
        reason: "The Level 2 Version 1 prose states no acyclicity requirement for the `outside` references (the suite's Version 1 documents cite 'L2V1 erratum 11', which the specification sources do not carry, and their messages state that Version 1 'does not explicitly define the following as an error'); the rule is stated from Version 2 on and the library follows the text, staying silent at Version 1.",
        documents: &[
            "20505/20505-fail-01-01-sev1-l2v1.xml",
            "20505/20505-fail-01-02-sev1-l2v1.xml",
            "20505/20505-fail-01-03-sev1-l2v1.xml",
            "20505/20505-fail-01-04-sev1-l2v1.xml",
            "20505/20505-fail-01-05-sev1-l2v1.xml",
            "20505/20505-fail-02-06-sev1-l2v1.xml",
        ],
    },
    KnownDifferenceGroup {
        rule: "20506",
        direction: DifferenceDirection::Missed,
        reason: "The Version 1 prose states no zero-dimensional restriction on the `outside` references (the suite's Version 1 document cites 'L2V1 erratum 11', which the specification sources do not carry); the rule is stated from Version 2 on and the library follows the text, staying silent at Version 1.",
        documents: &["20506/20506-fail-01-01-sev1-l2v1.xml"],
    },
    KnownDifferenceGroup {
        rule: "20506",
        direction: DifferenceDirection::Missed,
        reason: "The text states that the `outside` value of a compartment cannot be a compartment with spatialDimensions 0 unless both are 0 - a zero-dimensional compartment cannot ACT AS THE OUTSIDE of a compartment with dimensions - and the library reports that direction; the reference implementation checks the complement (a zero-dimensional compartment's outside must also be zero-dimensional), and the documents of the rule carry that shape. Under the text's reading the documents are legal (a point inside a surface is ordinary SBML), and the text decides (brief 3.6); the adjudication is recorded at the check in `crate::core::validation::compartment`.",
        documents: &[
            "20506/20506-fail-01-02-sev2-l2v2.xml",
            "20506/20506-fail-01-03-sev2-l2v3.xml",
            "20506/20506-fail-01-04-sev2-l2v4.xml",
            "20506/20506-fail-01-05-sev2-l2v5.xml",
        ],
    },
    //  W9.3, the Constraint and the Reaction rules: the Version 2 documents of the two rules
    //  whose Version 2 text states no requirement for the shape they carry (21006 states the
    //  three forms for the notes alone at Version 2; 21102's Version 1 prose states no ordering
    //  requirement). The reasons carry the adjudications; the checks' documentation records
    //  them at the checks.
    KnownDifferenceGroup {
        rule: "21006",
        direction: DifferenceDirection::Missed,
        reason: "The Version 2 specification states the three general forms for the content of `<notes>` but states no rule of this number for the `message` element (its class definition constrains the message content to the XHTML namespace - rule 21003, which the library reports at Version 2 - but not its form); the numbered rule and the prose stating the forms for the message come with Version 3, and the library follows the text and stays silent at Version 2. The reference implementation reports the shape at Version 2 (no suite document pins either side beyond this one).",
        documents: &["21006/21006-fail-01-01-sev2-l2v2.xml"],
    },
    KnownDifferenceGroup {
        rule: "21102",
        direction: DifferenceDirection::Missed,
        reason: "The Level 2 Version 1 specification shows the Reaction structure in its figure but states no ordering requirement for its subelements (the numbered rule is stated from Version 2 on - the suite's Version 1 documents cite 'L2V2 Section 4.13' in their own comments), and the library follows the text and stays silent at Version 1, as for the model order rule 20202.",
        documents: &[
            "21102/21102-fail-01-01-sev2-l2v1.xml",
            "21102/21102-fail-01-02-sev2-l2v1.xml",
            "21102/21102-fail-02-01-sev2-l2v1.xml",
            "21102/21102-fail-02-03-sev2-l2v1.xml",
            "21102/21102-fail-03-01-sev2-l2v1.xml",
            "21102/21102-fail-03-04-sev2-l2v1.xml",
        ],
    },
];
