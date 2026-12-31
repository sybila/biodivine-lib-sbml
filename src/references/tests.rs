//! The tests of the `references` module.
//!
//! Six groups, one per acceptance criterion of the task and one for the scopes:
//!
//!  * **the table's shape**: the pairs are unique, every `Checked` rule is in the rule table, and
//!    the coverage figures the module page states are re-derived from the table;
//!  * **the agreement with the validator**: the mapping the test states (which validator rule
//!    covers which table pair, each row citing the source that resolves it) is compared with the
//!    table in both directions, the core `SIdRef` pairs are compared with the Arrays pass's own
//!    list, and per package family a document that breaks every reference and one that keeps them
//!    prove the cited rules fire and do not;
//!  * **the independent enumeration**: for three fixtures, a walker written here - its own pair
//!    list, its own namespace reads, its own `ci` handling - enumerates the sites, and the sets
//!    of sites equal the ones [`references_to`] answers;
//!  * **the rename**: round trips on six fixtures followed by validation that reports the same
//!    (rule, element path) multiset as before, the error cases with the document left byte-identical,
//!    the metaid pair, the `comp` scope (listed, not rewritten) and the `ci` text of a flagged
//!    formula;
//!  * **the identifier spaces**: the unit space renames unit references and refuses predefined
//!    unit names, and the `SId` space does not count unit identifiers as taken;
//!  * **the scopes**: a local parameter and a `lambda`'s bound variable shadow the model's object,
//!    a rename a nearer declaration would capture is refused, a value shared by an `SId` object
//!    and a unit definition renames the `SId` object only, and a `metaid` rename reads the whole
//!    document.
//!  * **the identifier syntax and use**: the public predicates of [`is_sid`], [`is_unit_sid`],
//!    [`is_xml_id`] and [`is_sbo_term`] (and [`is_known_sbo_term`]), and the free checks and
//!    suggestions, which keep the `SId`, unit and `metaid` spaces apart the way the rename does
//!    and scope `SId` use to the model (or model definition) asked about.

use std::collections::BTreeMap;

use crate::arrays::validation::SIDREF_ATTRIBUTES;
use crate::core::Model;
use crate::layout::validation::GLYPH_TAGS;
use crate::references::{
    find_entry, is_known_sbo_term, is_metaid_free, is_sbo_term, is_sid, is_sid_free, is_unit_sid,
    is_unit_sid_free, is_xml_id, references_to, references_to_metaid, rename_metaid, rename_sid,
    suggest_free_sid, suggest_free_unit_sid, ReferenceBasis, ReferenceKind, ReferenceSiteKind,
    RenameError, RenameSiteKind, REFERENCE_TABLE,
};
use crate::test_support::{rules_of, rules_of_sbml};
use crate::validation::RuleSet;
use crate::xml::{OptionalXmlChild, XmlWrapper};
use crate::{Sbml, SbmlIssue};

// ------------------------------------------------------------------------------------------
// The helpers
// ------------------------------------------------------------------------------------------

fn fixture(path: &str) -> Sbml {
    Sbml::read_path(&format!("test-inputs/{path}"))
        .unwrap_or_else(|error| panic!("The fixture {path} is a readable document: {error}"))
}

fn model_of(document: &Sbml) -> Model {
    document
        .model()
        .get()
        .unwrap_or_else(|| panic!("The fixture holds a model"))
}

/// The structural path of an element: `tag[index]` segments from the document root, the way the
/// workbench's handles address elements. Two elements are the same site exactly when their paths
/// are equal strings, which is what the site-set comparisons below rely on.
fn structural_path(element: &crate::xml::XmlElement) -> String {
    let mut segments: Vec<String> = Vec::new();
    let mut current = Some(element.clone());
    while let Some(candidate) = current {
        let index = candidate.element().node().index_in_parent();
        segments.push(match index {
            Some(index) => format!("{}[{index}]", candidate.tag_name()),
            None => candidate.tag_name().to_string(),
        });
        current = candidate.parent();
    }
    segments.reverse();
    segments.join("/")
}

/// The key one site contributes to a set comparison: the path of the carrying element and the
/// attribute it is (or `#ci` for the text of a `ci`).
fn site_key(element: &crate::xml::XmlElement, attribute: Option<&str>) -> String {
    match attribute {
        Some(attribute) => format!("{}@{attribute}", structural_path(element)),
        None => format!("{}#ci", structural_path(element)),
    }
}

fn site_keys(sites: &[crate::references::ReferenceSite]) -> std::collections::BTreeSet<String> {
    sites
        .iter()
        .map(|site| site_key(&site.element, site.attribute.as_deref()))
        .collect()
}

/// The (rule, element path) multiset a document's validation reports. The rename round trips
/// compare this: the identity of a finding does not depend on the message, and the message is
/// the part that names the renamed identifier.
fn issue_identity(document: &Sbml) -> BTreeMap<(String, String), usize> {
    let mut counts: BTreeMap<(String, String), usize> = BTreeMap::new();
    for issue in document
        .validate()
        .expect("Validation of a fixture cannot be cancelled.")
    {
        *counts
            .entry((issue.rule().to_string(), path_of_issue(&issue)))
            .or_default() += 1;
    }
    counts
}

fn path_of_issue(issue: &SbmlIssue) -> String {
    structural_path(issue.element())
}

// ------------------------------------------------------------------------------------------
// The independent walker: the enumeration the `references_to` assertions compare against.
//
// METHOD (the independence the task's first acceptance criterion asks for): the walker below is
// written against the XML layer only - `recursive_child_elements_outside_payload` for the walk,
// `attributes()` for the attribute reads, `text_content` for the `ci` texts - and against a pair
// list each test states *by hand* from the specification of the package the fixture uses. It
// shares no code, no data and no lookup structure with the `references` module: it does not read
// `REFERENCE_TABLE`, does not call `find_entry`, does not use `scan::collect`, and its pair lists
// are literal in each test body. The namespaces are read the plain way (the local name of the
// attribute and the namespace URL of the element), which is how a reader of the fixture would
// enumerate the sites with a text editor. The `ci` scoping is the walker's own too: it marks
// every `ci` under a `lambda` whose `bvar` spells the identifier, and under a kinetic law whose
// local parameter list declares it, as naming that nearer declaration - a top-down marking, where
// the module asks each `ci` for its ancestors.
// ------------------------------------------------------------------------------------------

/// The walker's input: the pair list stated by hand, as (element local tag, attribute local
/// name). An empty attribute name asks for the `ci` text sites.
fn independent_scan(
    document: &Sbml,
    sid: &str,
    pairs: &[(&str, &str)],
) -> std::collections::BTreeSet<String> {
    let mut sites = std::collections::BTreeSet::new();
    let root = document.root();
    let model = model_of(document);
    let mut elements = vec![model.xml_element().clone()];
    elements.extend(root.recursive_child_elements_outside_payload());
    // The `ci` elements a nearer declaration of `sid` shadows, marked top-down.
    let mut shadowed = std::collections::BTreeSet::new();
    for element in &elements {
        let binds = match element.tag_name().as_str() {
            "lambda" => element
                .child_elements()
                .iter()
                .any(|child| child.tag_name() == "bvar" && child.text_content().trim() == sid),
            "kineticLaw" => element.child_elements().iter().any(|list| {
                list.child_elements().iter().any(|local| {
                    matches!(local.tag_name().as_str(), "localParameter" | "parameter")
                        && local.get_attribute("id").as_deref() == Some(sid)
                })
            }),
            _ => false,
        };
        if binds {
            for inner in element.recursive_child_elements() {
                if inner.tag_name() == "ci" {
                    shadowed.insert(structural_path(&inner));
                }
            }
        }
    }
    for element in elements {
        let tag = element.tag_name();
        if tag == "ci"
            && element.namespace_url() == crate::constants::namespaces::URL_MATHML
            && element.interpreted_text() == sid
            && !shadowed.contains(&structural_path(&element))
        {
            sites.insert(site_key(&element, None));
        }
        for (name, text) in element.attributes() {
            let local = name.local_name_str();
            if pairs
                .iter()
                .any(|(pair_tag, pair_attr)| *pair_tag == tag.as_str() && *pair_attr == local)
                && text.as_str() == sid
            {
                sites.insert(site_key(&element, Some(local)));
            }
        }
    }
    sites
}

// ------------------------------------------------------------------------------------------
// 1. The shape of the table.
// ------------------------------------------------------------------------------------------

/// The (class, attribute) pair locates a row: no two rows share one, so `find_entry` is total
/// over the pairs the table states.
#[test]
fn the_pairs_of_the_table_are_unique() {
    let mut seen: Vec<(&str, &str)> = Vec::new();
    for entry in REFERENCE_TABLE {
        assert!(
            !seen.contains(&(entry.class, entry.attribute)),
            "Two rows describe {}.{}: the pair must be unique for find_entry",
            entry.class,
            entry.attribute
        );
        seen.push((entry.class, entry.attribute));
    }
}

/// Every rule a `Checked` row cites is in the crate's rule table: the validator can report it,
/// and the severity and kind the app shows come from the same table.
#[test]
fn every_checked_rule_is_in_the_rule_table() {
    for entry in REFERENCE_TABLE {
        if let ReferenceBasis::Checked(rules) = entry.basis {
            assert!(
                !rules.is_empty(),
                "{}.{} cites no rule",
                entry.class,
                entry.attribute
            );
            for rule in rules {
                assert!(
                    RuleSet::CORE.get(rule).is_some(),
                    "The row {}.{} cites {rule}, which the rule table does not describe",
                    entry.class,
                    entry.attribute
                );
            }
        }
    }
}

/// The coverage figures the module page states, re-derived from the table: 104 rows, the
/// per-package split, the kind split, the basis split and the 17 chain rows the rename lists
/// without rewriting. A table change fails here until the page is updated with it.
#[test]
fn the_coverage_figures_are_the_tables_figures() {
    fn package_of(entry: &crate::references::ReferenceEntry) -> &'static str {
        if !entry.class_package.is_empty() && entry.class_package != "mathml" {
            return entry.class_package;
        }
        if !entry.attribute_package.is_empty() && entry.attribute_package != "core" {
            return entry.attribute_package;
        }
        "core"
    }
    let mut per_package: BTreeMap<&str, usize> = BTreeMap::new();
    let mut per_kind: BTreeMap<ReferenceKind, usize> = BTreeMap::new();
    let mut per_basis: BTreeMap<&str, usize> = BTreeMap::new();
    let mut not_rewritten = 0;
    for entry in REFERENCE_TABLE {
        *per_package.entry(package_of(entry)).or_default() += 1;
        *per_kind.entry(entry.kind).or_default() += 1;
        let basis = match entry.basis {
            ReferenceBasis::Checked(_) => "Checked",
            ReferenceBasis::SpecRule(_) => "SpecRule",
            ReferenceBasis::SpecRequirement(_) => "SpecRequirement",
        };
        *per_basis.entry(basis).or_default() += 1;
        if !entry.rewritten {
            not_rewritten += 1;
        }
    }
    assert_eq!(
        REFERENCE_TABLE.len(),
        104,
        "The module page states 104 rows"
    );
    assert_eq!(per_package.get("core"), Some(&23), "core: {per_package:?}");
    assert_eq!(per_package.get("comp"), Some(&24));
    assert_eq!(per_package.get("multi"), Some(&18));
    assert_eq!(per_package.get("layout"), Some(&17));
    assert_eq!(per_package.get("fbc"), Some(&7));
    assert_eq!(per_package.get("distrib"), Some(&6));
    assert_eq!(per_package.get("dyn"), Some(&3));
    assert_eq!(per_package.get("qual"), Some(&3));
    assert_eq!(per_package.get("groups"), Some(&2));
    assert_eq!(per_package.get("arrays"), Some(&1));
    assert_eq!(per_kind.get(&ReferenceKind::SId), Some(&73));
    assert_eq!(per_kind.get(&ReferenceKind::UnitSId), Some(&18));
    assert_eq!(per_kind.get(&ReferenceKind::MetaId), Some(&13));
    assert_eq!(per_basis.get("Checked"), Some(&71));
    assert_eq!(per_basis.get("SpecRule"), Some(&7));
    assert_eq!(per_basis.get("SpecRequirement"), Some(&26));
    assert_eq!(
        not_rewritten, 17,
        "The comp chain rows are the only ones not rewritten"
    );
    // Every row that is not rewritten belongs to comp, and every comp chain row is not rewritten.
    for entry in REFERENCE_TABLE {
        if !entry.rewritten {
            assert_eq!(
                entry.class_package, "comp",
                "{} is listed but not rewritten",
                entry.class
            );
        }
    }
}

// ------------------------------------------------------------------------------------------
// 2. The agreement with the validator.
// ------------------------------------------------------------------------------------------

/// One validator reference check, as the agreement test states it: the rule the crate reports
/// under, the class and attribute it resolves, and the target local names it permits (`None`
/// asking only that the value name some object - or, for a metaid row, some `metaid`).
///
/// SCOPE - the rows below are every reference check of the crate that resolves a reference
/// attribute to a target, read from the sources named per group:
///
///  * `src/core/validation/reference_rules.rs` - the core `SIdRef` pairs (rules `20216`,
///    `20601`, `20617`, `20801`, `20901`, `20902`, `21107`, `21111`, `21211`); the variable
///    targets are stated in their Level 3 set, as the table states them, and the
///    constant-target companions (`20705`, `20903`, `20904`, `21212`) are not listed, as
///    `Checked` cites the rule that resolves the reference;
///  * `src/qual/validation/{qualitative_species,qual_input,qual_output}.rs` - the `check_reference`
///    family for the Qualitative Models package;
///  * `src/layout/validation/mod.rs` - the same family for the Layout package, its glyph
///    references and its per-class `metaidRef` rules;
///  * `src/constraint/validation/{fbc_reaction,gene_product,association}.rs` - the Flux Balance
///    Constraints references (the flux bounds behind the `fbc:strict` gate);
///  * `src/distrib/validation/mod.rs` - `check_distrib_reference` and `check_units`;
///  * `src/dyn/validation/mod.rs` - the dyn element references and the spatial component's
///    variable;
///  * `src/arrays/validation/mod.rs` - the dimension's size;
///  * `src/multi/validation/pass.rs` - the Multi pass's reference resolutions;
///  * `src/core/validation/{mod,parameter,species,reaction,compartment,model,math}.rs` - the unit
///    identifier references of rule 10313.
///
/// The rows *not* listed are the pairs the crate's validator does not resolve; the table states
/// them with a `SpecRule` or `SpecRequirement` basis, and the test below asserts that no `Checked`
/// row is missing from this list (the no-orphans direction) and that this list matches the table
/// row for row (the both-directions direction).
struct ValidatorRefCheck {
    rule: &'static str,
    class: &'static str,
    attribute: &'static str,
    targets: Option<&'static [&'static str]>,
}

const VALIDATOR_REFERENCE_CHECKS: &[ValidatorRefCheck] = &[
    // --- the core SIdRef pairs (src/core/validation/reference_rules.rs) ---
    ValidatorRefCheck {
        rule: "20216",
        class: "model",
        attribute: "conversionFactor",
        targets: Some(&["parameter"]),
    },
    ValidatorRefCheck {
        rule: "20601",
        class: "species",
        attribute: "compartment",
        targets: Some(&["compartment"]),
    },
    ValidatorRefCheck {
        rule: "20617",
        class: "species",
        attribute: "conversionFactor",
        targets: Some(&["parameter"]),
    },
    ValidatorRefCheck {
        rule: "20801",
        class: "initialAssignment",
        attribute: "symbol",
        targets: Some(&["compartment", "species", "parameter", "speciesReference"]),
    },
    ValidatorRefCheck {
        rule: "20901",
        class: "assignmentRule",
        attribute: "variable",
        targets: Some(&["compartment", "species", "parameter", "speciesReference"]),
    },
    ValidatorRefCheck {
        rule: "20902",
        class: "rateRule",
        attribute: "variable",
        targets: Some(&["compartment", "species", "parameter", "speciesReference"]),
    },
    ValidatorRefCheck {
        rule: "21107",
        class: "reaction",
        attribute: "compartment",
        targets: Some(&["compartment"]),
    },
    ValidatorRefCheck {
        rule: "21111",
        class: "speciesReference",
        attribute: "species",
        targets: Some(&["species"]),
    },
    ValidatorRefCheck {
        rule: "21111",
        class: "modifierSpeciesReference",
        attribute: "species",
        targets: Some(&["species"]),
    },
    ValidatorRefCheck {
        rule: "21211",
        class: "eventAssignment",
        attribute: "variable",
        targets: Some(&["compartment", "species", "parameter", "speciesReference"]),
    },
    // --- the core unit-identifier references (rule 10313) ---
    ValidatorRefCheck {
        rule: "10313",
        class: "compartment",
        attribute: "units",
        targets: Some(&["unitDefinition"]),
    },
    ValidatorRefCheck {
        rule: "10313",
        class: "parameter",
        attribute: "units",
        targets: Some(&["unitDefinition"]),
    },
    ValidatorRefCheck {
        rule: "10313",
        class: "localParameter",
        attribute: "units",
        targets: Some(&["unitDefinition"]),
    },
    ValidatorRefCheck {
        rule: "10313",
        class: "species",
        attribute: "substanceUnits",
        targets: Some(&["unitDefinition"]),
    },
    ValidatorRefCheck {
        rule: "10313",
        class: "reaction",
        attribute: "units",
        targets: Some(&["unitDefinition"]),
    },
    ValidatorRefCheck {
        rule: "10313",
        class: "model",
        attribute: "substanceUnits",
        targets: Some(&["unitDefinition"]),
    },
    ValidatorRefCheck {
        rule: "10313",
        class: "model",
        attribute: "volumeUnits",
        targets: Some(&["unitDefinition"]),
    },
    ValidatorRefCheck {
        rule: "10313",
        class: "model",
        attribute: "areaUnits",
        targets: Some(&["unitDefinition"]),
    },
    ValidatorRefCheck {
        rule: "10313",
        class: "model",
        attribute: "lengthUnits",
        targets: Some(&["unitDefinition"]),
    },
    ValidatorRefCheck {
        rule: "10313",
        class: "model",
        attribute: "timeUnits",
        targets: Some(&["unitDefinition"]),
    },
    ValidatorRefCheck {
        rule: "10313",
        class: "model",
        attribute: "extentUnits",
        targets: Some(&["unitDefinition"]),
    },
    ValidatorRefCheck {
        rule: "10313",
        class: "ci",
        attribute: "units",
        targets: Some(&["unitDefinition"]),
    },
    // --- arrays ---
    ValidatorRefCheck {
        rule: "arrays-20204",
        class: "dimension",
        attribute: "size",
        targets: Some(&["parameter"]),
    },
    // --- distrib ---
    ValidatorRefCheck {
        rule: "distrib-20307",
        class: "uncertParameter",
        attribute: "var",
        targets: None,
    },
    ValidatorRefCheck {
        rule: "distrib-20504",
        class: "uncertSpan",
        attribute: "varLower",
        targets: None,
    },
    ValidatorRefCheck {
        rule: "distrib-20506",
        class: "uncertSpan",
        attribute: "varUpper",
        targets: None,
    },
    ValidatorRefCheck {
        rule: "distrib-20308",
        class: "uncertParameter",
        attribute: "units",
        targets: Some(&["unitDefinition"]),
    },
    ValidatorRefCheck {
        rule: "distrib-20308",
        class: "uncertSpan",
        attribute: "units",
        targets: Some(&["unitDefinition"]),
    },
    // --- dyn ---
    ValidatorRefCheck {
        rule: "dyn-20306",
        class: "dynElement",
        attribute: "idRef",
        targets: None,
    },
    ValidatorRefCheck {
        rule: "dyn-20307",
        class: "dynElement",
        attribute: "metaIdRef",
        targets: None,
    },
    ValidatorRefCheck {
        rule: "dyn-20508",
        class: "spatialComponent",
        attribute: "variable",
        targets: Some(&["parameter"]),
    },
    // --- fbc ---
    ValidatorRefCheck {
        rule: "fbc-20705",
        class: "reaction",
        attribute: "lowerFluxBound",
        targets: Some(&["parameter"]),
    },
    ValidatorRefCheck {
        rule: "fbc-20706",
        class: "reaction",
        attribute: "upperFluxBound",
        targets: Some(&["parameter"]),
    },
    ValidatorRefCheck {
        rule: "fbc-20908",
        class: "geneProductRef",
        attribute: "geneProduct",
        targets: Some(&["geneProduct"]),
    },
    ValidatorRefCheck {
        rule: "fbc-21207",
        class: "geneProduct",
        attribute: "associatedSpecies",
        targets: Some(&["species"]),
    },
    // --- groups: the validator does not resolve them (its check is the presence rule
    //     groups-20403), so the table cites them as SpecRule rows and they are not here. ---
    // --- layout ---
    ValidatorRefCheck {
        rule: "layout-20508",
        class: "compartmentGlyph",
        attribute: "compartment",
        targets: Some(&["compartment"]),
    },
    ValidatorRefCheck {
        rule: "layout-20608",
        class: "speciesGlyph",
        attribute: "species",
        targets: Some(&["species"]),
    },
    ValidatorRefCheck {
        rule: "layout-20708",
        class: "reactionGlyph",
        attribute: "reaction",
        targets: Some(&["reaction"]),
    },
    ValidatorRefCheck {
        rule: "layout-20808",
        class: "generalGlyph",
        attribute: "reference",
        targets: None,
    },
    ValidatorRefCheck {
        rule: "layout-20908",
        class: "textGlyph",
        attribute: "originOfText",
        targets: None,
    },
    ValidatorRefCheck {
        rule: "layout-20911",
        class: "textGlyph",
        attribute: "graphicalObject",
        targets: Some(GLYPH_TAGS),
    },
    ValidatorRefCheck {
        rule: "layout-21008",
        class: "speciesReferenceGlyph",
        attribute: "speciesReference",
        targets: Some(&["speciesReference", "modifierSpeciesReference"]),
    },
    ValidatorRefCheck {
        rule: "layout-21011",
        class: "speciesReferenceGlyph",
        attribute: "speciesGlyph",
        targets: Some(&["speciesGlyph"]),
    },
    ValidatorRefCheck {
        rule: "layout-21108",
        class: "referenceGlyph",
        attribute: "reference",
        targets: None,
    },
    ValidatorRefCheck {
        rule: "layout-21111",
        class: "referenceGlyph",
        attribute: "glyph",
        targets: Some(GLYPH_TAGS),
    },
    ValidatorRefCheck {
        rule: "layout-20506",
        class: "compartmentGlyph",
        attribute: "metaidRef",
        targets: None,
    },
    ValidatorRefCheck {
        rule: "layout-20606",
        class: "speciesGlyph",
        attribute: "metaidRef",
        targets: None,
    },
    ValidatorRefCheck {
        rule: "layout-20706",
        class: "reactionGlyph",
        attribute: "metaidRef",
        targets: None,
    },
    ValidatorRefCheck {
        rule: "layout-20806",
        class: "generalGlyph",
        attribute: "metaidRef",
        targets: None,
    },
    ValidatorRefCheck {
        rule: "layout-20906",
        class: "textGlyph",
        attribute: "metaidRef",
        targets: None,
    },
    ValidatorRefCheck {
        rule: "layout-21006",
        class: "speciesReferenceGlyph",
        attribute: "metaidRef",
        targets: None,
    },
    ValidatorRefCheck {
        rule: "layout-21106",
        class: "referenceGlyph",
        attribute: "metaidRef",
        targets: None,
    },
    // --- multi ---
    ValidatorRefCheck {
        rule: "multi-10202",
        class: "ci",
        attribute: "speciesReference",
        targets: Some(&["speciesReference", "modifierSpeciesReference"]),
    },
    ValidatorRefCheck {
        rule: "multi-20404",
        class: "speciesType",
        attribute: "compartment",
        targets: Some(&["compartment"]),
    },
    ValidatorRefCheck {
        rule: "multi-22004",
        class: "compartmentReference",
        attribute: "compartment",
        targets: Some(&["compartment"]),
    },
    ValidatorRefCheck {
        rule: "multi-21202",
        class: "species",
        attribute: "speciesType",
        targets: Some(&["speciesType"]),
    },
    ValidatorRefCheck {
        rule: "multi-20805",
        class: "speciesTypeInstance",
        attribute: "speciesType",
        targets: Some(&["speciesType"]),
    },
    ValidatorRefCheck {
        rule: "multi-20806",
        class: "speciesTypeInstance",
        attribute: "compartmentReference",
        targets: Some(&["compartmentReference"]),
    },
    ValidatorRefCheck {
        rule: "multi-20904",
        class: "speciesTypeComponentIndex",
        attribute: "component",
        targets: Some(&[
            "speciesTypeInstance",
            "speciesTypeComponentIndex",
            "speciesType",
        ]),
    },
    ValidatorRefCheck {
        rule: "multi-20907",
        class: "speciesTypeComponentIndex",
        attribute: "identifyingParent",
        targets: Some(&[
            "speciesTypeInstance",
            "speciesTypeComponentIndex",
            "speciesType",
        ]),
    },
    ValidatorRefCheck {
        rule: "multi-21104",
        class: "inSpeciesTypeBond",
        attribute: "bindingSite1",
        targets: Some(&[
            "speciesTypeInstance",
            "speciesTypeComponentIndex",
            "speciesType",
        ]),
    },
    ValidatorRefCheck {
        rule: "multi-21105",
        class: "inSpeciesTypeBond",
        attribute: "bindingSite2",
        targets: Some(&[
            "speciesTypeInstance",
            "speciesTypeComponentIndex",
            "speciesType",
        ]),
    },
    ValidatorRefCheck {
        rule: "multi-21212",
        class: "subListOfSpeciesFeatures",
        attribute: "component",
        targets: Some(&[
            "speciesTypeInstance",
            "speciesTypeComponentIndex",
            "speciesType",
        ]),
    },
    ValidatorRefCheck {
        rule: "multi-21305",
        class: "outwardBindingSite",
        attribute: "component",
        targets: Some(&[
            "speciesTypeInstance",
            "speciesTypeComponentIndex",
            "speciesType",
        ]),
    },
    ValidatorRefCheck {
        rule: "multi-21404",
        class: "speciesFeature",
        attribute: "speciesFeatureType",
        targets: Some(&["speciesFeatureType"]),
    },
    ValidatorRefCheck {
        rule: "multi-21406",
        class: "speciesFeature",
        attribute: "component",
        targets: Some(&[
            "speciesTypeInstance",
            "speciesTypeComponentIndex",
            "speciesType",
        ]),
    },
    ValidatorRefCheck {
        rule: "multi-20704",
        class: "possibleSpeciesFeatureValue",
        attribute: "numericValue",
        targets: Some(&["parameter"]),
    },
    ValidatorRefCheck {
        rule: "multi-21504",
        class: "speciesFeatureValue",
        attribute: "value",
        targets: Some(&["possibleSpeciesFeatureValue"]),
    },
    // --- qual ---
    ValidatorRefCheck {
        rule: "qual-20308",
        class: "qualitativeSpecies",
        attribute: "compartment",
        targets: Some(&["compartment"]),
    },
    ValidatorRefCheck {
        rule: "qual-20508",
        class: "input",
        attribute: "qualitativeSpecies",
        targets: Some(&["qualitativeSpecies"]),
    },
    ValidatorRefCheck {
        rule: "qual-20607",
        class: "output",
        attribute: "qualitativeSpecies",
        targets: Some(&["qualitativeSpecies"]),
    },
];

/// The agreement, in both directions: every row the test states about the validator matches a
/// table row (same class and attribute, same targets, the rule cited in a `Checked` basis), and
/// every `Checked` rule the table cites is stated here. The two sources cannot drift apart
/// without this test failing.
#[test]
fn the_table_and_the_validator_agree_on_every_cited_pair() {
    for check in VALIDATOR_REFERENCE_CHECKS {
        let entry = find_entry(check.class, check.attribute).unwrap_or_else(|| {
            panic!(
                "The validator resolves {}.{} under {}, and the table has no row for the pair",
                check.class, check.attribute, check.rule
            )
        });
        assert!(
            matches!(entry.basis, ReferenceBasis::Checked(rules) if rules.contains(&check.rule)),
            "The row {}.{} cites {:?}, not {} which the validator resolves under",
            entry.class,
            entry.attribute,
            entry.basis,
            check.rule
        );
        // The target comparison, plainly: `None` on both sides, or the same list on both.
        let table_targets = entry.targets;
        let validator_targets = check.targets;
        assert_eq!(
            table_targets.is_none(),
            validator_targets.is_none(),
            "{}.{}: the table and the validator disagree about whether the target is any object",
            check.class,
            check.attribute
        );
        if let (Some(table), Some(validator)) = (table_targets, validator_targets) {
            let table: Vec<&str> = table.to_vec();
            let validator: Vec<&str> = validator.to_vec();
            assert_eq!(
                table, validator,
                "{}.{}: the table and the validator disagree about the target classes",
                check.class, check.attribute
            );
        }
    }

    // The no-orphans direction: every Checked rule the table cites is stated for the pair.
    for entry in REFERENCE_TABLE {
        if let ReferenceBasis::Checked(rules) = entry.basis {
            for rule in rules {
                assert!(
                    VALIDATOR_REFERENCE_CHECKS
                        .iter()
                        .any(|check| check.rule == *rule
                            && check.class == entry.class
                            && check.attribute == entry.attribute),
                    "The row {}.{} cites {rule}, and the agreement table does not state it",
                    entry.class,
                    entry.attribute
                );
            }
        }
    }
}

/// The core `SIdRef` pairs: the Arrays pass reads the list the specification's `arrays-20114`
/// names (`SIDREF_ATTRIBUTES`) and resolves the values of those pairs for its own rules; every
/// pair of that list is a `Checked` row of the table, resolved by the core reference family
/// under its own rule, and the table's only core `SId` row beyond the list is the
/// `modifierSpeciesReference` pair the appendix leaves out (also `Checked` under `21111`).
#[test]
fn the_core_sid_pairs_agree_with_the_arrays_appendix_list() {
    for (class, attributes) in SIDREF_ATTRIBUTES {
        for attribute in attributes.iter() {
            let entry = find_entry(class, attribute).unwrap_or_else(|| {
                panic!("The arrays appendix names {class}.{attribute}, and the table has no row")
            });
            assert_eq!(
                entry.kind,
                ReferenceKind::SId,
                "{}.{attribute} is an SIdRef pair",
                class
            );
            assert!(
                matches!(entry.basis, ReferenceBasis::Checked(_)),
                "{}.{attribute} is a core pair: the core reference family resolves it",
                class
            );
        }
    }
    // The other direction: the core SId rows beyond the appendix list are the documented
    // addition, and only it.
    let listed: Vec<(&str, &str)> = SIDREF_ATTRIBUTES
        .iter()
        .flat_map(|(class, attributes)| {
            attributes.iter().map(move |attribute| (*class, *attribute))
        })
        .collect();
    let core_sid_rows: Vec<(&str, &str)> = REFERENCE_TABLE
        .iter()
        .filter(|entry| {
            entry.kind == ReferenceKind::SId
                && entry.class_package.is_empty()
                && entry.attribute_package.is_empty()
        })
        .map(|entry| (entry.class, entry.attribute))
        .collect();
    let beyond: Vec<(&str, &str)> = core_sid_rows
        .into_iter()
        .filter(|pair| !listed.contains(pair))
        .collect();
    assert_eq!(
        beyond,
        vec![("modifierSpeciesReference", "species")],
        "The table's core SId rows beyond the arrays appendix list"
    );
}

// ------------------------------------------------------------------------------------------
// The behavioral probes: a document that breaks every reference of a family is reported under
// the cited rules, and the document that keeps them is not.
// ------------------------------------------------------------------------------------------

const CORE_NS: &str = r#"xmlns="http://www.sbml.org/sbml/level3/version2/core""#;

fn assert_rules_fire(document: &str, rules: &[&str]) {
    let reported = rules_of(document);
    for rule in rules {
        assert!(
            reported.contains(*rule),
            "The broken document is not reported under {rule}: {reported:?}"
        );
    }
}

fn assert_rules_silent(document: &str, rules: &[&str]) {
    let reported = rules_of(document);
    for rule in rules {
        assert!(
            !reported.contains(*rule),
            "The kept document is reported under {rule}: {reported:?}"
        );
    }
}

/// Rule 10313 over the core unit references: a dangling `units` is reported, a kept one is not.
#[test]
fn the_core_unit_reference_rules_fire_and_keep() {
    let broken = format!(
        r#"<sbml {CORE_NS} level="3" version="2">
             <model id="m" substanceUnits="nope" timeUnits="nope">
               <listOfCompartments>
                 <compartment id="c" constant="true" units="nope"/>
               </listOfCompartments>
               <listOfParameters>
                 <parameter id="p" value="1" constant="true" units="nope"/>
               </listOfParameters>
             </model>
           </sbml>"#
    );
    assert_rules_fire(&broken, &["10313"]);
    let kept = broken.replace("nope", "second");
    // `second` is not a unit definition of the model either; add one so the kept document keeps.
    let kept = kept.replace(
        r#"<listOfParameters>"#,
        r#"<listOfUnitDefinitions><unitDefinition id="second" name="second"><listOfUnits><unit kind="second" exponent="1" scale="0" multiplier="1"/></listOfUnits></unitDefinition></listOfUnitDefinitions><listOfParameters>"#,
    );
    assert_rules_silent(&kept, &["10313"]);
}

/// The core `SIdRef` family: 20216, 20601, 20617, 20801, 20901, 20902, 21107, 21111 and 21211.
/// Every reference of the family dangles in the broken document and names a permitted target
/// in the kept one (the constant `parameter` `p` for the two `conversionFactor` attributes,
/// the `compartment` `c` for the two `compartment` attributes, and one class per variable
/// target: the `initialAssignment` names the compartment `c`, the `assignmentRule` the
/// non-constant parameter `q`, the `rateRule` the species `s` and the `eventAssignment` the
/// non-constant species reference `sr`, so each class of the widened variable-target set is
/// exercised). The constant-target companions (`20705`, `20903`, `20904`, `21212`) stay
/// silent in both documents, and the test asserts it: the broken references name nothing,
/// and the kept targets have the `constant` value their rules require. The document is
/// Level 3 Version 1: `fast` is a Version 1 reaction attribute, and the dangling values are
/// letter-only SIds, so the type check leaves every typed view usable and the reference
/// family is the walk that answers.
#[test]
fn the_core_sid_reference_rules_fire_and_keep() {
    let broken = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1">
             <model id="m" conversionFactor="ghostmodel">
               <listOfCompartments>
                 <compartment id="c" constant="true"/>
               </listOfCompartments>
               <listOfParameters>
                 <parameter id="p" value="1" constant="true"/>
                 <parameter id="q" value="1" constant="false"/>
               </listOfParameters>
               <listOfSpecies>
                 <species id="s" compartment="ghostspecies" conversionFactor="ghostfactor"
                          hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/>
               </listOfSpecies>
               <listOfReactions>
                 <reaction id="r" reversible="true" fast="false" compartment="ghostreaction">
                   <listOfReactants>
                     <speciesReference id="sr" species="ghostreactant" constant="false"/>
                   </listOfReactants>
                   <listOfModifiers>
                     <modifierSpeciesReference species="ghostmodifier"/>
                   </listOfModifiers>
                 </reaction>
               </listOfReactions>
               <listOfInitialAssignments>
                 <initialAssignment symbol="ghostinitial"><math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math></initialAssignment>
               </listOfInitialAssignments>
               <listOfRules>
                 <assignmentRule variable="ghostassignment"><math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math></assignmentRule>
                 <rateRule variable="ghostrate"><math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math></rateRule>
               </listOfRules>
               <listOfEvents>
                 <event id="e" useValuesFromTriggerTime="true">
                   <trigger persistent="true" initialValue="true"><math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math></trigger>
                   <listOfEventAssignments>
                     <eventAssignment variable="ghostevent"><math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math></eventAssignment>
                   </listOfEventAssignments>
                 </event>
               </listOfEvents>
             </model>
           </sbml>"#;
    let rules = [
        "20216", "20601", "20617", "20801", "20901", "20902", "21107", "21111", "21211",
    ];
    let companions = ["20705", "20903", "20904", "21212"];
    assert_rules_fire(broken, &rules);
    assert_rules_silent(broken, &companions);
    let kept = broken
        .replace(
            r#"conversionFactor="ghostmodel""#,
            r#"conversionFactor="p""#,
        )
        .replace(r#"compartment="ghostspecies""#, r#"compartment="c""#)
        .replace(
            r#"conversionFactor="ghostfactor""#,
            r#"conversionFactor="p""#,
        )
        .replace(r#"compartment="ghostreaction""#, r#"compartment="c""#)
        .replace(r#"species="ghostreactant""#, r#"species="s""#)
        .replace(r#"species="ghostmodifier""#, r#"species="s""#)
        .replace(r#"symbol="ghostinitial""#, r#"symbol="c""#)
        .replace(r#"variable="ghostassignment""#, r#"variable="q""#)
        .replace(r#"variable="ghostrate""#, r#"variable="s""#)
        .replace(r#"variable="ghostevent""#, r#"variable="sr""#);
    assert_rules_silent(&kept, &rules);
    assert_rules_silent(&kept, &companions);
}

/// The Qualitative Models family: qual-20308, qual-20508 and qual-20607.
#[test]
fn the_qual_reference_rules_fire_and_keep() {
    let broken = format!(
        r#"<sbml {CORE_NS} xmlns:qual="http://www.sbml.org/sbml/level3/version1/qual/version1"
               level="3" version="2" qual:required="true">
             <model id="m">
               <listOfCompartments>
                 <compartment id="c" constant="true"/>
               </listOfCompartments>
               <qual:listOfQualitativeSpecies>
                 <qual:qualitativeSpecies qual:id="qs" qual:compartment="nope"
                                          qual:initialLevel="0" qual:constant="false"/>
               </qual:listOfQualitativeSpecies>
               <qual:listOfTransitions>
                 <qual:transition>
                   <qual:listOfInputs>
                     <qual:input qual:qualitativeSpecies="nope" qual:transitionEffect="none"/>
                   </qual:listOfInputs>
                   <qual:listOfOutputs>
                     <qual:output qual:qualitativeSpecies="nope"
                                  qual:transitionEffect="assignmentLevel" qual:outputLevel="1"/>
                   </qual:listOfOutputs>
                   <qual:listOfFunctionTerms>
                     <qual:defaultTerm qual:resultLevel="1"/>
                   </qual:listOfFunctionTerms>
                 </qual:transition>
               </qual:listOfTransitions>
             </model>
           </sbml>"#
    );
    assert_rules_fire(&broken, &["qual-20308", "qual-20508", "qual-20607"]);
    let kept = broken
        .replace(r#"qual:compartment="nope""#, r#"qual:compartment="c""#)
        .replace(
            r#"qual:qualitativeSpecies="nope""#,
            r#"qual:qualitativeSpecies="qs""#,
        );
    assert_rules_silent(&kept, &["qual-20308", "qual-20508", "qual-20607"]);
}

/// Issue #103: a `<parameter>` carrying the same `id` as a `<qualitativeSpecies>`, earlier in
/// document order, must not shadow the species for `qual-20508`/`qual-20607`. The duplicate
/// itself is still reported (`qual-10301`); only the reference reports disappear.
#[test]
fn the_qual_reference_rules_resolve_past_a_duplicate_id_of_another_class() {
    let document = format!(
        r#"<sbml {CORE_NS} xmlns:qual="http://www.sbml.org/sbml/level3/version1/qual/version1"
               level="3" version="2" qual:required="true">
             <model id="m">
               <listOfCompartments>
                 <compartment id="c" constant="true"/>
               </listOfCompartments>
               <listOfParameters>
                 <parameter id="qs" value="1" constant="true"/>
               </listOfParameters>
               <qual:listOfQualitativeSpecies>
                 <qual:qualitativeSpecies qual:id="qs" qual:compartment="c"
                                          qual:initialLevel="0" qual:constant="false"/>
               </qual:listOfQualitativeSpecies>
               <qual:listOfTransitions>
                 <qual:transition>
                   <qual:listOfInputs>
                     <qual:input qual:qualitativeSpecies="qs" qual:transitionEffect="none"/>
                   </qual:listOfInputs>
                   <qual:listOfOutputs>
                     <qual:output qual:qualitativeSpecies="qs"
                                  qual:transitionEffect="assignmentLevel" qual:outputLevel="1"/>
                   </qual:listOfOutputs>
                   <qual:listOfFunctionTerms>
                     <qual:defaultTerm qual:resultLevel="1"/>
                   </qual:listOfFunctionTerms>
                 </qual:transition>
               </qual:listOfTransitions>
             </model>
           </sbml>"#
    );
    assert_rules_silent(&document, &["qual-20308", "qual-20508", "qual-20607"]);
    assert_rules_fire(&document, &["qual-10301"]);
}

/// The Layout family: the ten `SIdRef` attributes of the glyphs and the seven per-class
/// `metaidRef` rules.
#[test]
fn the_layout_reference_rules_fire_and_keep() {
    let broken = format!(
        r#"<sbml {CORE_NS} xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
               level="3" version="2" layout:required="true">
             <model id="m">
               <listOfCompartments>
                 <compartment id="c" constant="true" metaid="meta-one"/>
               </listOfCompartments>
               <listOfSpecies>
                 <species id="s" compartment="c" metaid="meta-two" initialAmount="1"
                          hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true"/>
               </listOfSpecies>
               <listOfParameters>
                 <parameter id="p" value="1" constant="true"/>
               </listOfParameters>
               <listOfReactions>
                 <reaction id="r" reversible="false" metaid="meta-three">
                   <listOfReactants>
                     <speciesReference id="sr1" species="s" constant="false"/>
                   </listOfReactants>
                 </reaction>
               </listOfReactions>
               <layout:listOfLayouts>
                 <layout:layout layout:id="l1">
                   <layout:dimensions layout:width="100" layout:height="100"/>
                   <layout:listOfCompartmentGlyphs>
                     <layout:compartmentGlyph layout:id="g1" layout:compartment="nope"
                                              layout:metaidRef="nope">
                       <layout:boundingBox><layout:position layout:x="0" layout:y="0"/><layout:dimensions layout:width="1" layout:height="1"/></layout:boundingBox>
                     </layout:compartmentGlyph>
                   </layout:listOfCompartmentGlyphs>
                   <layout:listOfSpeciesGlyphs>
                     <layout:speciesGlyph layout:id="g2" layout:species="nope"
                                          layout:metaidRef="nope">
                       <layout:boundingBox><layout:position layout:x="0" layout:y="0"/><layout:dimensions layout:width="1" layout:height="1"/></layout:boundingBox>
                     </layout:speciesGlyph>
                   </layout:listOfSpeciesGlyphs>
                   <layout:listOfReactionGlyphs>
                     <layout:reactionGlyph layout:id="g3" layout:reaction="nope"
                                           layout:metaidRef="nope">
                       <layout:boundingBox><layout:position layout:x="0" layout:y="0"/><layout:dimensions layout:width="1" layout:height="1"/></layout:boundingBox>
                       <layout:listOfSpeciesReferenceGlyphs>
                         <layout:speciesReferenceGlyph layout:id="g6"
                                                       layout:speciesGlyph="nope"
                                                       layout:speciesReference="nope"
                                                       layout:metaidRef="nope">
                           <layout:boundingBox><layout:position layout:x="0" layout:y="0"/><layout:dimensions layout:width="1" layout:height="1"/></layout:boundingBox>
                         </layout:speciesReferenceGlyph>
                       </layout:listOfSpeciesReferenceGlyphs>
                     </layout:reactionGlyph>
                   </layout:listOfReactionGlyphs>
                   <layout:listOfTextGlyphs>
                     <layout:textGlyph layout:id="g5" layout:originOfText="nope"
                                       layout:graphicalObject="nope" layout:metaidRef="nope">
                       <layout:boundingBox><layout:position layout:x="0" layout:y="0"/><layout:dimensions layout:width="1" layout:height="1"/></layout:boundingBox>
                     </layout:textGlyph>
                   </layout:listOfTextGlyphs>
                   <layout:listOfAdditionalGraphicalObjects>
                     <layout:generalGlyph layout:id="g4" layout:reference="nope"
                                          layout:metaidRef="nope">
                       <layout:boundingBox><layout:position layout:x="0" layout:y="0"/><layout:dimensions layout:width="1" layout:height="1"/></layout:boundingBox>
                       <layout:listOfReferenceGlyphs>
                         <layout:referenceGlyph layout:id="g7" layout:reference="nope"
                                                layout:glyph="nope" layout:metaidRef="nope">
                           <layout:boundingBox><layout:position layout:x="0" layout:y="0"/><layout:dimensions layout:width="1" layout:height="1"/></layout:boundingBox>
                         </layout:referenceGlyph>
                       </layout:listOfReferenceGlyphs>
                     </layout:generalGlyph>
                   </layout:listOfAdditionalGraphicalObjects>
                 </layout:layout>
               </layout:listOfLayouts>
             </model>
           </sbml>"#
    );
    assert_rules_fire(
        &broken,
        &[
            "layout-20508",
            "layout-20608",
            "layout-20708",
            "layout-20808",
            "layout-20908",
            "layout-20911",
            "layout-21008",
            "layout-21011",
            "layout-21108",
            "layout-21111",
            "layout-20506",
            "layout-20606",
            "layout-20706",
            "layout-20806",
            "layout-20906",
            "layout-21006",
            "layout-21106",
        ],
    );
    let kept = broken
        .replace(r#"layout:compartment="nope""#, r#"layout:compartment="c""#)
        .replace(r#"layout:species="nope""#, r#"layout:species="s""#)
        .replace(r#"layout:reaction="nope""#, r#"layout:reaction="r""#)
        .replace(r#"layout:reference="nope""#, r#"layout:reference="s""#)
        .replace(
            r#"layout:originOfText="nope""#,
            r#"layout:originOfText="s""#,
        )
        .replace(
            r#"layout:graphicalObject="nope""#,
            r#"layout:graphicalObject="g2""#,
        )
        .replace(
            r#"layout:speciesReference="nope""#,
            r#"layout:speciesReference="sr1""#,
        )
        .replace(
            r#"layout:speciesGlyph="nope""#,
            r#"layout:speciesGlyph="g2""#,
        )
        .replace(r#"layout:glyph="nope""#, r#"layout:glyph="g2""#)
        .replace(
            r#"layout:metaidRef="nope""#,
            r#"layout:metaidRef="meta-one""#,
        );
    assert_rules_silent(
        &kept,
        &[
            "layout-20508",
            "layout-20608",
            "layout-20708",
            "layout-20808",
            "layout-20908",
            "layout-20911",
            "layout-21008",
            "layout-21011",
            "layout-21108",
            "layout-21111",
            "layout-20506",
            "layout-20606",
            "layout-20706",
            "layout-20806",
            "layout-20906",
            "layout-21006",
            "layout-21106",
        ],
    );
}

/// The Flux Balance Constraints family: the two flux bounds (behind the `fbc:strict` gate), the
/// gene product reference and the associated species.
#[test]
fn the_fbc_reference_rules_fire_and_keep() {
    let broken = format!(
        r#"<sbml {CORE_NS} xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
               level="3" version="2" fbc:required="true">
             <model id="m" fbc:strict="true">
               <listOfCompartments>
                 <compartment id="c" constant="true"/>
               </listOfCompartments>
               <listOfSpecies>
                 <species id="s" compartment="c" initialAmount="1"
                          hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true"/>
               </listOfSpecies>
               <listOfParameters>
                 <parameter id="lb" value="-1" constant="true"/>
                 <parameter id="ub" value="1" constant="true"/>
               </listOfParameters>
               <listOfReactions>
                 <reaction id="r" reversible="false" fbc:lowerFluxBound="nope"
                           fbc:upperFluxBound="nope">
                   <listOfReactants>
                     <speciesReference species="s" constant="true" stoichiometry="1"/>
                   </listOfReactants>
                   <fbc:geneProductAssociation>
                     <fbc:geneProductRef fbc:geneProduct="nope"/>
                   </fbc:geneProductAssociation>
                 </reaction>
               </listOfReactions>
               <fbc:listOfGeneProducts>
                 <fbc:geneProduct fbc:id="g1" fbc:label="g1 label"
                                  fbc:associatedSpecies="nope"/>
               </fbc:listOfGeneProducts>
             </model>
           </sbml>"#
    );
    assert_rules_fire(
        &broken,
        &["fbc-20705", "fbc-20706", "fbc-20908", "fbc-21207"],
    );
    let kept = broken
        .replace(r#"fbc:lowerFluxBound="nope""#, r#"fbc:lowerFluxBound="lb""#)
        .replace(r#"fbc:upperFluxBound="nope""#, r#"fbc:upperFluxBound="ub""#)
        .replace(r#"fbc:geneProduct="nope""#, r#"fbc:geneProduct="g1""#)
        .replace(
            r#"fbc:associatedSpecies="nope""#,
            r#"fbc:associatedSpecies="s""#,
        );
    assert_rules_silent(&kept, &["fbc-20705", "fbc-20706", "fbc-20908", "fbc-21207"]);
}

/// The Distributions family: the `var` references and the two `units` references.
#[test]
fn the_distrib_reference_rules_fire_and_keep() {
    let broken = format!(
        r#"<sbml {CORE_NS} xmlns:distrib="http://www.sbml.org/sbml/level3/version1/distrib/version1"
               level="3" version="2" distrib:required="true">
             <model id="m">
               <listOfParameters>
                 <parameter id="p" value="1" constant="true">
                   <distrib:uncertainty>
                     <distrib:uncertParameter distrib:type="normal" distrib:var="nope"
                                              distrib:units="nope"/>
                     <distrib:uncertSpan distrib:type="confidenceInterval" distrib:varLower="nope"
                                         distrib:varUpper="nope" distrib:units="nope"/>
                   </distrib:uncertainty>
                 </parameter>
               </listOfParameters>
             </model>
           </sbml>"#
    );
    assert_rules_fire(
        &broken,
        &[
            "distrib-20307",
            "distrib-20308",
            "distrib-20504",
            "distrib-20506",
        ],
    );
    let kept = format!(
        r#"<sbml {CORE_NS} xmlns:distrib="http://www.sbml.org/sbml/level3/version1/distrib/version1"
               level="3" version="2" distrib:required="true">
             <model id="m">
               <listOfUnitDefinitions>
                 <unitDefinition id="second" name="second">
                   <listOfUnits><unit kind="second" exponent="1" scale="0" multiplier="1"/></listOfUnits>
                 </unitDefinition>
               </listOfUnitDefinitions>
               <listOfParameters>
                 <parameter id="q" value="2" constant="false"/>
                 <parameter id="p" value="1" constant="true">
                   <distrib:uncertainty>
                     <distrib:uncertParameter distrib:type="normal" distrib:var="q"
                                              distrib:units="second"/>
                     <distrib:uncertSpan distrib:type="confidenceInterval" distrib:varLower="q"
                                         distrib:varUpper="q" distrib:units="second"/>
                   </distrib:uncertainty>
                 </parameter>
               </listOfParameters>
             </model>
           </sbml>"#
    );
    assert_rules_silent(
        &kept,
        &[
            "distrib-20307",
            "distrib-20308",
            "distrib-20504",
            "distrib-20506",
        ],
    );
}

/// The dynamic structures family: the dyn element's two references and the spatial component's
/// variable.
#[test]
fn the_dyn_reference_rules_fire_and_keep() {
    let broken = format!(
        r#"<sbml {CORE_NS} xmlns:dyn="http://www.sbml.org/sbml/level3/version1/dyn/version1"
               level="3" version="2" dyn:required="true">
             <model id="m">
               <listOfParameters>
                 <parameter id="x" value="1" constant="false"/>
               </listOfParameters>
               <listOfCompartments>
                 <compartment id="c" constant="true" spatialDimensions="3" size="1"/>
               </listOfCompartments>
               <listOfSpecies>
                 <species id="s" compartment="c" initialAmount="1"
                          hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true"/>
               </listOfSpecies>
               <dyn:listOfSpatialComponents>
                 <dyn:spatialComponent dyn:id="sc" dyn:spatialIndex="0" dyn:variable="nope">
                   <dyn:dynElement dyn:id="de1" dyn:idRef="nope"/>
                   <dyn:dynElement dyn:id="de2" dyn:metaIdRef="nope"/>
                 </dyn:spatialComponent>
               </dyn:listOfSpatialComponents>
             </model>
           </sbml>"#
    );
    assert_rules_fire(&broken, &["dyn-20306", "dyn-20307", "dyn-20508"]);
    // The kept document: the species gets a metaid, and the three references name it, the
    // species and the non-constant parameter.
    let kept = broken
        .replace(
            r#"<species id="s" compartment="c""#,
            r#"<species id="s" compartment="c" metaid="meta-one""#,
        )
        .replace(r#"dyn:variable="nope""#, r#"dyn:variable="x""#)
        .replace(r#"dyn:idRef="nope""#, r#"dyn:idRef="s""#)
        .replace(r#"dyn:metaIdRef="nope""#, r#"dyn:metaIdRef="meta-one""#);
    assert_rules_silent(&kept, &["dyn-20306", "dyn-20307", "dyn-20508"]);
}

/// The Arrays package's size reference: arrays-20204.
#[test]
fn the_arrays_size_rule_fires_and_keeps() {
    let broken = format!(
        r#"<sbml {CORE_NS} xmlns:arrays="http://www.sbml.org/sbml/level3/version1/arrays/version1"
               level="3" version="2" arrays:required="true">
             <model id="m">
               <listOfCompartments>
                 <compartment id="c" constant="true" spatialDimensions="1" size="1">
                   <arrays:listOfDimensions>
                     <arrays:dimension arrays:id="d1" arrays:size="nope"/>
                   </arrays:listOfDimensions>
                 </compartment>
               </listOfCompartments>
             </model>
           </sbml>"#
    );
    assert_rules_fire(&broken, &["arrays-20204"]);
    let kept = format!(
        r#"<sbml {CORE_NS} xmlns:arrays="http://www.sbml.org/sbml/level3/version1/arrays/version1"
               level="3" version="2" arrays:required="true">
             <model id="m">
               <listOfParameters>
                 <parameter id="n" value="3" constant="true"/>
               </listOfParameters>
               <listOfCompartments>
                 <compartment id="c" constant="true" spatialDimensions="1" size="1">
                   <arrays:listOfDimensions>
                     <arrays:dimension arrays:id="d1" arrays:size="n"/>
                   </arrays:listOfDimensions>
                 </compartment>
               </listOfCompartments>
             </model>
           </sbml>"#
    );
    assert_rules_silent(&kept, &["arrays-20204"]);
}

/// The Multi package's flat references: the compartment of a species type (multi-20404), the
/// compartment of a compartment reference (multi-22004) and the species type a species names
/// (multi-21202). The context-dependent Multi rules (the component references, the bonds, the
/// feature checks) resolve against the species type's structure; their validator counterparts are
/// cited per row in the agreement table and checked by the rule-table assertion above, and the
/// break probe below proves the flat three fire.
#[test]
fn the_multi_flat_reference_rules_fire_and_keep() {
    let broken = format!(
        r#"<sbml {CORE_NS} xmlns:multi="http://www.sbml.org/sbml/level3/version1/multi/version1"
               level="3" version="2" multi:required="true">
             <model id="m">
               <listOfCompartments>
                 <compartment id="c" constant="true" multi:isType="false">
                   <multi:listOfCompartmentReferences>
                     <multi:compartmentReference multi:id="cr1" multi:compartment="nope"/>
                   </multi:listOfCompartmentReferences>
                 </compartment>
               </listOfCompartments>
               <listOfSpecies>
                 <species id="s" compartment="c" multi:speciesType="nope" initialAmount="1"
                          hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true"/>
               </listOfSpecies>
               <multi:listOfSpeciesTypes>
                 <multi:speciesType multi:id="st1" multi:compartment="nope"/>
               </multi:listOfSpeciesTypes>
             </model>
           </sbml>"#
    );
    assert_rules_fire(&broken, &["multi-20404", "multi-22004", "multi-21202"]);
    let kept = broken
        .replace(r#"multi:speciesType="nope""#, r#"multi:speciesType="st1""#)
        .replace(r#"multi:compartment="nope""#, r#"multi:compartment="c""#);
    assert_rules_silent(&kept, &["multi-20404", "multi-22004", "multi-21202"]);
}

// ------------------------------------------------------------------------------------------
// 3. The independent enumeration on the fixtures.
// ------------------------------------------------------------------------------------------

/// Cholesterol: a core-only model with 731 `ci` elements. The pair list below is the core
/// `SIdRef` list the specification's arrays appendix names plus the modifier pair, stated by
/// hand; the `ci` texts are enumerated by the walker. `species_7` is referenced from reactions
/// and from formulas, so the comparison covers both families of site.
#[test]
fn cholesterol_sites_are_found_by_an_independent_walk() {
    let document = fixture("cholesterol_metabolism_and_atherosclerosis.xml");
    let model = model_of(&document);
    let sid = "species_7";
    let pairs = [
        ("species", "compartment"),
        ("speciesReference", "species"),
        ("modifierSpeciesReference", "species"),
        ("assignmentRule", "variable"),
        ("rateRule", "variable"),
        ("eventAssignment", "variable"),
        ("initialAssignment", "symbol"),
    ];
    let expected = independent_scan(&document, sid, &pairs);
    let found = site_keys(&references_to(&model, sid));
    assert!(
        !expected.is_empty(),
        "The fixture references {sid} somewhere: the enumeration is empty, which would make \
         the comparison vacuous"
    );
    assert_eq!(
        found, expected,
        "The sites of {sid} differ between the independent walk and references_to"
    );
    // The comparison is not vacuous: both families are present.
    assert!(
        found.iter().any(|key| key.ends_with("#ci")),
        "The fixture references {sid} from formulas: no ci site was found"
    );
    assert!(
        found.iter().any(|key| key.contains("@species")),
        "The fixture references {sid} from reactions: no speciesReference site was found"
    );
}

/// The Qualitative Models fixture: the `qual:qualitativeSpecies` references of the inputs and
/// outputs, the `qual:compartment` reference of the species, and the `qual:id` declaration (not
/// a site). The pair list is stated by hand for the qual package.
#[test]
fn qual_sites_are_found_by_an_independent_walk() {
    let document = fixture("test-qual/basic_example.xml");
    let model = model_of(&document);
    let sid = "s_Cl";
    let pairs = [
        ("input", "qualitativeSpecies"),
        ("output", "qualitativeSpecies"),
        ("qualitativeSpecies", "compartment"),
    ];
    let expected = independent_scan(&document, sid, &pairs);
    let found = site_keys(&references_to(&model, sid));
    assert_eq!(
        found, expected,
        "The sites of {sid} differ between the independent walk and references_to"
    );
    // The composition: the four `qual:qualitativeSpecies` references of the inputs and outputs,
    // and the `ci` texts of the function terms that name the species (the set comparison above
    // is the assertion; this one says the comparison is not vacuous in either family).
    assert!(
        found.iter().any(|key| key.ends_with("@qualitativeSpecies")),
        "The fixture references s_Cl from its inputs and outputs"
    );
    assert!(
        found.iter().any(|key| key.ends_with("#ci")),
        "The fixture references s_Cl from its function terms"
    );
    // The declaration is not a site: the walker never matches the `qual:id` attribute, and the
    // scan must not either.
    assert!(
        !found.iter().any(|key| key.ends_with("@id")),
        "The qual:id declaration of {sid} must not be a reference site"
    );
}

/// The Layout fixture: the glyph references to the model's species and compartment. The pair
/// list is stated by hand for the layout package.
#[test]
fn layout_sites_are_found_by_an_independent_walk() {
    let document = fixture("test-layout/layout_example.xml");
    let model = model_of(&document);
    let sid = "__s0";
    let pairs = [
        ("speciesGlyph", "species"),
        ("speciesReferenceGlyph", "speciesReference"),
        ("compartmentGlyph", "compartment"),
        ("referenceGlyph", "reference"),
        ("generalGlyph", "reference"),
        ("speciesReference", "species"),
    ];
    let expected = independent_scan(&document, sid, &pairs);
    let found = site_keys(&references_to(&model, sid));
    assert_eq!(
        found, expected,
        "The sites of {sid} differ between the independent walk and references_to"
    );
    assert!(
        !found.is_empty(),
        "The fixture references {sid} from its glyphs"
    );
}

// ------------------------------------------------------------------------------------------
// 4. The rename: round trips on the fixtures.
// ------------------------------------------------------------------------------------------

/// Renames `old` to `new` in a fixture, then checks the round trip: the renamed document reads
/// again, validates with the same (rule, element path) multiset as before - no new finding, and
/// no finding lost - and serialises identically when written a second time. The site count the
/// rename reports equals the number of sites `references_to` found before the rename.
fn rename_round_trip(path: &str, old: &str, new: &str, expect_listed_not_rewritten: usize) {
    rename_round_trip_in(path, None, old, new, expect_listed_not_rewritten);
}

/// The `comp` model definition `id` of a document, as the model a rename is called on.
fn model_definition(document: &Sbml, id: &str) -> Model {
    let element = document
        .root()
        .recursive_child_elements()
        .into_iter()
        .find(|it| {
            it.tag_name() == "modelDefinition" && it.get_attribute("id").as_deref() == Some(id)
        })
        .unwrap_or_else(|| panic!("The fixture declares the model definition {id}"));
    Model::from(element)
}

/// [`rename_round_trip`] in the model definition `definition` (the main model when `None`).
fn rename_round_trip_in(
    path: &str,
    definition: Option<&str>,
    old: &str,
    new: &str,
    expect_listed_not_rewritten: usize,
) {
    rename_round_trip_in_with_findings(path, definition, old, new, expect_listed_not_rewritten, &[])
}

/// As [`rename_round_trip_in`], with the findings the renamed document gains beyond the original
/// one: a rename that severs a reference the document makes changes the report, and the severed
/// reference is a finding the rule says so (the comp fixture's chain reference keeps the old
/// value by the scope semantics the case documents, and `comp-20702` reports what it leaves).
fn rename_round_trip_in_with_findings(
    path: &str,
    definition: Option<&str>,
    old: &str,
    new: &str,
    expect_listed_not_rewritten: usize,
    extra_after: &[(&str, &str)],
) {
    let document = fixture(path);
    let pick = |document: &Sbml| match definition {
        Some(id) => model_definition(document, id),
        None => model_of(document),
    };
    let model = pick(&document);
    let before = issue_identity(&document);
    let before_sites = references_to(&model, old).len();
    let xml_before = document.to_xml_string().expect("a fixture serialises");

    let sites = rename_sid(&model, old, new)
        .unwrap_or_else(|error| panic!("The rename {old} -> {new} of {path} succeeds: {error}"));
    let rewritten = sites.iter().filter(|site| site.rewritten).count();
    let listed = sites.len() - rewritten;
    assert_eq!(
        listed, expect_listed_not_rewritten,
        "{path}: the sites listed but not rewritten"
    );
    // The value each site reports is the one it holds after the rename (the field contract of
    // `RenameSite::new`): the new identifier where the rename wrote, the old one where it only
    // listed the comp chain reference.
    for site in &sites {
        assert_eq!(
            site.new,
            if site.rewritten { new } else { old },
            "{path}: every site reports the value it holds after the rename"
        );
    }
    assert_eq!(
        before_sites,
        sites
            .iter()
            .filter(|site| site.kind != RenameSiteKind::Declaration)
            .count(),
        "{path}: the sites the rename lists are the sites the scan found"
    );

    let xml_after = document
        .to_xml_string()
        .expect("the renamed document serialises");
    assert_ne!(xml_before, xml_after, "{path}: the rename changed nothing");
    if expect_listed_not_rewritten == 0 {
        assert!(
            !xml_after.contains(&format!(r#""{old}""#)),
            "{path}: the old identifier survives somewhere in the document"
        );
    }
    let renamed = Sbml::read_str(&xml_after).expect("the renamed document reads again");
    let after = issue_identity(&renamed);
    let mut expected = before;
    for (rule, at) in extra_after {
        *expected
            .entry((rule.to_string(), at.to_string()))
            .or_default() += 1;
    }
    assert_eq!(
        expected, after,
        "{path}: the rename {old} -> {new} changed the validation report beyond the documented \
         delta"
    );
    let second = renamed.to_xml_string().expect("it serialises again");
    assert_eq!(
        xml_after, second,
        "{path}: the renamed document is not stable"
    );
    // The new identifier is now the one the scan finds, in the number of sites the rename
    // rewrote: the listed-but-not-rewritten chain references keep the old value (the comp scope
    // of the version 1 rename), so they are not sites of the new identifier.
    let model_after = pick(&renamed);
    assert_eq!(
        references_to(&model_after, new).len(),
        before_sites - expect_listed_not_rewritten,
        "{path}: the sites of the new identifier"
    );
}

#[test]
fn rename_round_trips_on_the_fixtures() {
    // A core model: the declaration, the reaction references and the formula texts move together.
    rename_round_trip(
        "cholesterol_metabolism_and_atherosclerosis.xml",
        "species_7",
        "renamed_species_7",
        0,
    );
    // The qual package: the declaration is a `qual:id`, the references are `qual:qualitativeSpecies`.
    rename_round_trip("test-qual/basic_example.xml", "s_Cl", "renamed_s_Cl", 0);
    // The layout package: the declaration is a core species id, the reference is `layout:species`.
    rename_round_trip("test-layout/layout_example.xml", "__s0", "renamed___s0", 0);
    // The comp fixture: the parameter is declared in the model definition, so the rename is a
    // call on the definition; the main model's chain reference `comp:idRef` that spells it is
    // listed and not rewritten - and the rewrite leaves it dangling, which `comp-20702` reports:
    // the one finding the rename gains, on the replaced element that spells the old identifier.
    rename_round_trip_in_with_findings(
        "comp/comp-21001-pass-00-01-sev1-l3v1.xml",
        Some("moddef1"),
        "p80",
        "p80_renamed",
        1,
        &[(
            "comp-20702",
            "sbml/model[1]/listOfParameters[1]/parameter[1]/listOfReplacedElements[1]/replacedElement[1]",
        )],
    );
    // The groups fixture: the member's `groups:idRef` names a species.
    rename_round_trip("groups/groups_example1.xml", "ATPc", "renamed_ATPc", 0);
    // The multi fixture: the `multi:speciesReference` attribute of a flagged `ci` moves with the
    // species reference's identifier.
    rename_round_trip(
        "multi/multi_example4.xml",
        "Cis_Association_r1",
        "renamed_Cis_Association_r1",
        0,
    );
}

/// The error cases: every refusal leaves the document byte-identical, because the rename
/// functions check before they write.
#[test]
fn a_refused_rename_leaves_the_document_unchanged() {
    let source = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
    <listOfUnitDefinitions>
      <unitDefinition id="u1" name="u1"><listOfUnits><unit kind="second" exponent="1" scale="0" multiplier="1"/></listOfUnits></unitDefinition>
      <unitDefinition id="u2" name="u2"><listOfUnits><unit kind="metre" exponent="1" scale="0" multiplier="1"/></listOfUnits></unitDefinition>
    </listOfUnitDefinitions>
    <listOfCompartments>
      <compartment id="c" constant="true" units="u1"/>
    </listOfCompartments>
    <listOfSpecies>
      <species id="s" compartment="c" initialAmount="1"
               hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true"/>
    </listOfSpecies>
    <listOfParameters>
      <parameter id="p" value="1" constant="true" units="u1"/>
    </listOfParameters>
  </model>
</sbml>"#;
    let document = Sbml::read_str(source).expect("well-formed");
    let model = model_of(&document);
    let before = document.to_xml_string().expect("serialises");

    // An invalid new identifier: the message is the SId syntax error.
    assert!(matches!(
        rename_sid(&model, "c", "9bad"),
        Err(RenameError::InvalidNewId { .. })
    ));
    assert!(matches!(
        rename_sid(&model, "c", "has space"),
        Err(RenameError::InvalidNewId { .. })
    ));
    // A taken identifier: the document-global space, not the declaration's list.
    assert!(matches!(
        rename_sid(&model, "c", "s"),
        Err(RenameError::AlreadyTaken { .. })
    ));
    assert!(matches!(
        rename_sid(&model, "c", "m"),
        Err(RenameError::AlreadyTaken { .. })
    ));
    // An unknown old identifier.
    assert!(matches!(
        rename_sid(&model, "nope", "other"),
        Err(RenameError::Unknown { .. })
    ));
    // The unit space: a predefined unit name is taken (rule 20401's space), another unit
    // definition's id is taken, and a unit rename does not touch the SId space.
    assert!(matches!(
        rename_sid(&model, "u1", "litre"),
        Err(RenameError::AlreadyTaken { .. })
    ));
    assert!(matches!(
        rename_sid(&model, "u1", "u2"),
        Err(RenameError::AlreadyTaken { .. })
    ));
    // The SId space does not count unit identifiers as taken: `c` may become `u1`... no: `u1`
    // is a unit definition's id, and the SId space excludes it - so the rename succeeds.
    rename_sid(&model, "c", "u1").expect("a unit identifier is not in the SId space");

    let after = document.to_xml_string().expect("serialises");
    // The one successful rename above changed the document; everything before it did not, which
    // the fresh-document half of this test proves line by line.
    assert_ne!(before, after);

    // The metaid pair, on a document with two metaids.
    let with_metaids = Sbml::read_str(
        &source
            .replace(
                r#"id="c" constant="true""#,
                r#"id="c" constant="true" metaid="meta-one""#,
            )
            .replace(
                r#"id="s" compartment="c" initialAmount="1""#,
                r#"id="s" compartment="c" metaid="meta-two" initialAmount="1""#,
            ),
    )
    .expect("well-formed");
    let meta_model = model_of(&with_metaids);
    let meta_before = with_metaids.to_xml_string().expect("serialises");
    assert!(matches!(
        rename_metaid(&meta_model, "meta-one", "9bad"),
        Err(RenameError::InvalidNewId { .. })
    ));
    assert!(matches!(
        rename_metaid(&meta_model, "meta-one", "meta-two"),
        Err(RenameError::AlreadyTaken { .. })
    ));
    assert!(matches!(
        rename_metaid(&meta_model, "nope", "other"),
        Err(RenameError::Unknown { .. })
    ));
    assert_eq!(
        meta_before,
        with_metaids.to_xml_string().expect("serialises")
    );

    // A fresh document per refusal, so the "unchanged" assertion is per refusal.
    for (old, new) in [
        ("c", "9bad"),
        ("c", "s"),
        ("c", "nope-declaration"),
        ("u1", "litre"),
    ] {
        let fresh = Sbml::read_str(source).expect("well-formed");
        let fresh_model = model_of(&fresh);
        let fresh_before = fresh.to_xml_string().expect("serialises");
        let _ = rename_sid(&fresh_model, old, new);
        assert_eq!(
            fresh_before,
            fresh.to_xml_string().expect("serialises"),
            "The refused rename {old} -> {new} changed the document"
        );
    }
}

/// Renaming an identifier to itself is a no-op with an empty site list (once the declaration is
/// known to exist).
#[test]
fn renaming_an_identifier_to_itself_is_a_no_op() {
    let document = Sbml::read_str(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
             <model id="m">
               <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
             </model>
           </sbml>"#,
    )
    .expect("well-formed");
    let model = model_of(&document);
    assert!(rename_sid(&model, "c", "c").expect("a no-op").is_empty());
    // An unknown identifier renamed to itself is still unknown.
    assert!(matches!(
        rename_sid(&model, "nope", "nope"),
        Err(RenameError::Unknown { .. })
    ));
}

// ------------------------------------------------------------------------------------------
// 5. The identifier spaces, the metaid pair, the comp scope and the flagged formulas.
// ------------------------------------------------------------------------------------------

/// The unit space: renaming a unit definition's identifier rewrites the unit references and
/// leaves the `SId` space alone.
#[test]
fn a_unit_rename_rewrites_the_unit_references() {
    let document = Sbml::read_str(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
             <model id="m">
               <listOfUnitDefinitions>
                 <unitDefinition id="sec" name="second">
                   <listOfUnits><unit kind="second" exponent="1" scale="0" multiplier="1"/></listOfUnits>
                 </unitDefinition>
               </listOfUnitDefinitions>
               <listOfCompartments><compartment id="c" constant="true" units="sec"/></listOfCompartments>
               <listOfSpecies>
                 <species id="s" compartment="c" initialAmount="1" substanceUnits="sec"
                          hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true"/>
               </listOfSpecies>
               <listOfParameters><parameter id="p" value="1" constant="true" units="sec"/></listOfParameters>
             </model>
           </sbml>"#,
    )
    .expect("well-formed");
    let model = model_of(&document);
    let sites = rename_sid(&model, "sec", "seconds").expect("the rename succeeds");
    // The declaration plus the three unit references; no ci text (the unit space has none).
    assert_eq!(sites.len(), 4, "{sites:#?}");
    assert!(sites
        .iter()
        .all(|site| site.kind != RenameSiteKind::MathIdentifier));
    let xml = document.to_xml_string().expect("serialises");
    assert!(xml.contains(r#"id="seconds""#));
    assert!(xml.contains(r#"units="seconds""#));
    assert!(xml.contains(r#"substanceUnits="seconds""#));
    // The document still validates without new findings.
    assert_rules_silent(&xml, &["10313"]);
}

/// The metaid pair: the declaration and the `metaidRef` references move in one call, and the
/// layout's consistency rules (the `metaidRef` must name the same object as the companion
/// reference) keep holding because both sides move together.
#[test]
fn rename_metaid_moves_the_declaration_and_the_refs() {
    let document = Sbml::read_str(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
               xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
               level="3" version="2" layout:required="false">
             <model id="m">
               <listOfCompartments>
                 <compartment id="c" constant="true" metaid="meta-one"/>
               </listOfCompartments>
               <listOfSpecies>
                 <species id="s" compartment="c" initialAmount="1" metaid="meta-two"
                          hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true"/>
               </listOfSpecies>
               <layout:listOfCompartmentGlyphs>
                 <layout:compartmentGlyph layout:id="g1" layout:compartment="c"
                                          layout:metaidRef="meta-one"/>
               </layout:listOfCompartmentGlyphs>
               <layout:listOfSpeciesGlyphs>
                 <layout:speciesGlyph layout:id="g2" layout:species="s"
                                      layout:metaidRef="meta-two"/>
               </layout:listOfSpeciesGlyphs>
             </model>
           </sbml>"#,
    )
    .expect("well-formed");
    let model = model_of(&document);
    let before = rules_of_sbml(&document);

    let sites = rename_metaid(&model, "meta-one", "meta-uno").expect("the rename succeeds");
    assert_eq!(sites.len(), 2, "{sites:#?}");
    assert!(sites.iter().all(|site| site.rewritten));
    let xml = document.to_xml_string().expect("serialises");
    assert!(xml.contains(r#"metaid="meta-uno""#));
    assert!(xml.contains(r#"layout:metaidRef="meta-uno""#));
    assert!(!xml.contains("meta-one"));

    let renamed = Sbml::read_str(&xml).expect("reads again");
    let after = rules_of_sbml(&renamed);
    assert_eq!(before, after, "The metaid rename changed the report");

    // The sites of a metaid: the metaidRef attributes, and nothing else.
    let model_renamed = model_of(&renamed);
    let sites = references_to_metaid(&model_renamed, "meta-uno");
    assert_eq!(sites.len(), 1);
    assert_eq!(sites[0].attribute.as_deref(), Some("metaidRef"));
    assert!(matches!(
        sites[0].kind,
        ReferenceSiteKind::Attribute(ReferenceKind::MetaId)
    ));
    // The comp chain's metaIdRef is a site too (the fixture below proves the rewrite side); on
    // this document there is none, and the SId scan must not answer for a metaid.
    assert!(references_to(&model_renamed, "meta-uno").is_empty());
}

/// The comp scope: the chain references are listed with `rewritten: false` and left in the
/// document, while the references whose target lives in the enclosing model are rewritten. The
/// fixture carries a `comp:idRef` chain reference to the model definition's parameter `p80`, a
/// `comp:metaIdRef` chain reference, a `rateRule` whose `variable` is `p80`, a `ci` whose text is
/// ` p80 ` (with whitespace), and a `comp:submodelRef` naming a submodel of the same model.
#[test]
fn the_comp_chain_references_are_listed_not_rewritten() {
    let document = fixture("comp/comp-21001-pass-00-01-sev1-l3v1.xml");
    // The main model declares no `p80`: the parameter belongs to the model definition, whose
    // `SId` namespace is its own, so a rename in the main model finds nothing and changes
    // nothing.
    let main = model_of(&document);
    let xml_before = document.to_xml_string().expect("serialises");
    assert_eq!(
        rename_sid(&main, "p80", "p80_renamed").unwrap_err(),
        RenameError::Unknown {
            value: "p80".to_string()
        }
    );
    assert!(references_to(&main, "p80")
        .iter()
        .all(|site| site.attribute.as_deref() == Some("idRef")));
    assert_eq!(document.to_xml_string().expect("serialises"), xml_before);

    let model = model_definition(&document, "moddef1");
    let sites = rename_sid(&model, "p80", "p80_renamed").expect("the rename succeeds");

    // The declaration (the model definition's parameter), the rule's variable and the ci text
    // are rewritten; the replacedElement's chain reference is listed, not rewritten.
    let rewritten: Vec<_> = sites.iter().filter(|site| site.rewritten).collect();
    let listed: Vec<_> = sites.iter().filter(|site| !site.rewritten).collect();
    assert_eq!(listed.len(), 1, "{listed:#?}");
    assert_eq!(listed[0].attribute.as_deref(), Some("idRef"));
    assert_eq!(listed[0].element.tag_name(), "replacedElement");
    assert!(rewritten
        .iter()
        .any(|site| site.kind == RenameSiteKind::Declaration));
    assert!(rewritten
        .iter()
        .any(|site| site.attribute.as_deref() == Some("variable")));
    assert!(rewritten
        .iter()
        .any(|site| site.kind == RenameSiteKind::MathIdentifier));

    let xml = document.to_xml_string().expect("serialises");
    // The chain reference keeps the old value; the rewritten sites carry the new one.
    assert!(xml.contains(r#"comp:idRef="p80""#), "{xml}");
    assert!(xml.contains(r#"variable="p80_renamed""#), "{xml}");
    // The ci text keeps its surrounding whitespace.
    assert!(xml.contains("<ci> p80_renamed </ci>"), "{xml}");

    // The metaid pair on the same fixture: the deletion's chain `comp:metaIdRef` is listed and
    // not rewritten, and the rule's metaid declaration is rewritten.
    let sites = rename_metaid(&model, "p80_raterule", "p80_raterule_two").expect("succeeds");
    assert!(sites
        .iter()
        .all(|site| site.rewritten || site.attribute.as_deref() == Some("metaIdRef")));
    // The listing is real, not vacuous: the deletion's chain reference is one of the sites.
    let listed: Vec<_> = sites.iter().filter(|site| !site.rewritten).collect();
    assert_eq!(listed.len(), 1, "{listed:#?}");
    assert_eq!(listed[0].element.tag_name(), "deletion");
    assert_eq!(listed[0].attribute.as_deref(), Some("metaIdRef"));
    let xml = document.to_xml_string().expect("serialises");
    assert!(xml.contains(r#"metaid="p80_raterule_two""#), "{xml}");
    assert!(xml.contains(r#"comp:metaIdRef="p80_raterule""#), "{xml}");
}

/// The flagged formulas: the `ci` text of a formula the infix layer flags is rewritten like any
/// other (whitespace preserved), and the `multi:speciesReference` attribute of a flagged `ci` is
/// a table row the rename rewrites. The fixture is the one the infix census flags.
#[test]
fn the_ci_of_a_flagged_formula_is_rewritten() {
    // The ci text side: `sp_Ecad_6` is the text of a flagged ci (`multi_example4.xml` carries
    // `ci` elements with `multi:` attributes, which the infix layer flags).
    let document = fixture("multi/multi_example4.xml");
    let model = model_of(&document);
    let sites = rename_sid(&model, "sp_Ecad_6", "renamed_sp").expect("succeeds");
    assert!(
        sites
            .iter()
            .any(|site| site.kind == RenameSiteKind::MathIdentifier && site.rewritten),
        "The ci text of the flagged formula is a site: {sites:#?}"
    );
    let xml = document.to_xml_string().expect("serialises");
    // The whitespace around the ci text is preserved.
    assert!(
        xml.contains("<ci multi:speciesReference=\"Cis_Association_r1\"> renamed_sp </ci>"),
        "{xml}"
    );
    // The document reads again and validates with the same report.
    let renamed = Sbml::read_str(&xml).expect("reads again");
    assert_eq!(
        issue_identity(&document),
        issue_identity(&renamed),
        "The rename of the species referenced from a flagged formula changed the report"
    );
}

/// The `multi:speciesReference` attribute of a `ci`: renaming the species reference's identifier
/// rewrites the declaration and the attribute (the row of the table), and the validation report
/// is unchanged - `multi-10202` keeps holding because both sides move together.
#[test]
fn the_multi_species_reference_attribute_is_rewritten() {
    let document = fixture("multi/multi_example4.xml");
    let model = model_of(&document);
    let sites = rename_sid(&model, "Cis_Association_r1", "renamed_sr").expect("succeeds");
    assert!(
        sites
            .iter()
            .any(|site| site.attribute.as_deref() == Some("speciesReference")
                && site.element.tag_name() == "ci"
                && site.rewritten),
        "The ci attribute of the table is a site: {sites:#?}"
    );
    let xml = document.to_xml_string().expect("serialises");
    assert!(
        xml.contains(r#"multi:speciesReference="renamed_sr""#),
        "{xml}"
    );
    assert!(xml.contains(r#"id="renamed_sr""#), "{xml}");
    let renamed = Sbml::read_str(&xml).expect("reads again");
    assert_eq!(
        issue_identity(&document),
        issue_identity(&renamed),
        "The rename of the species reference changed the report"
    );
}

/// A rename site says which namespace its attribute is written in, the same way the scan does:
/// a core attribute (and a `ci` text site) carries `None`, a package attribute carries its
/// package URL - so a `comp:idRef` is not reported as a bare `idRef`, and a `qual:id`
/// declaration is not reported as a core `id`.
#[test]
fn rename_sites_carry_the_attribute_namespace() {
    use crate::constants::namespaces::{URL_PACKAGE_COMP, URL_PACKAGE_LAYOUT, URL_PACKAGE_QUAL};

    // Core attributes are in no namespace, and neither is a `ci` text site.
    let document = Sbml::read_str(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
             <model id="m">
               <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
               <listOfSpecies>
                 <species id="s" compartment="c" initialAmount="1"
                          hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true"/>
               </listOfSpecies>
               <listOfReactions>
                 <reaction id="r" reversible="false">
                   <listOfReactants><speciesReference species="s" stoichiometry="1" constant="true"/></listOfReactants>
                   <kineticLaw><math xmlns="http://www.w3.org/1998/Math/MathML"><ci>s</ci></math></kineticLaw>
                 </reaction>
               </listOfReactions>
             </model>
           </sbml>"#,
    )
    .expect("well-formed");
    let model = model_of(&document);
    let sites = rename_sid(&model, "s", "s_renamed").expect("the rename succeeds");
    assert_eq!(sites.len(), 3, "{sites:#?}");
    assert!(
        sites.iter().all(|site| site.namespace.is_none()),
        "core attributes and `ci` text carry no namespace: {sites:#?}"
    );
    assert!(sites
        .iter()
        .any(|site| site.kind == RenameSiteKind::MathIdentifier && site.namespace.is_none()));

    // A package attribute carries its package URL: the layout `metaidRef` next to the core
    // `metaid` declaration of the same rename.
    let document = Sbml::read_str(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
               xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
               level="3" version="2" layout:required="false">
             <model id="m">
               <listOfCompartments>
                 <compartment id="c" constant="true" metaid="meta-one"/>
               </listOfCompartments>
               <layout:listOfCompartmentGlyphs>
                 <layout:compartmentGlyph layout:id="g1" layout:compartment="c"
                                          layout:metaidRef="meta-one"/>
               </layout:listOfCompartmentGlyphs>
             </model>
           </sbml>"#,
    )
    .expect("well-formed");
    let model = model_of(&document);
    let sites = rename_metaid(&model, "meta-one", "meta-uno").expect("the rename succeeds");
    assert_eq!(sites.len(), 2, "{sites:#?}");
    let declaration = sites
        .iter()
        .find(|site| site.kind == RenameSiteKind::Declaration)
        .expect("a declaration site");
    assert_eq!(declaration.attribute.as_deref(), Some("metaid"));
    assert_eq!(declaration.namespace, None, "the declaration is core");
    let reference = sites
        .iter()
        .find(|site| site.kind == RenameSiteKind::Attribute)
        .expect("a reference site");
    assert_eq!(reference.attribute.as_deref(), Some("metaidRef"));
    assert_eq!(
        reference.namespace.as_deref(),
        Some(URL_PACKAGE_LAYOUT),
        "the `metaidRef` is a layout attribute"
    );

    // The `comp` chain reference the rename lists but does not rewrite says the `comp`
    // namespace; the declaration and the core reference of the same rename do not.
    let document = fixture("comp/comp-21001-pass-00-01-sev1-l3v1.xml");
    let model = model_definition(&document, "moddef1");
    let sites = rename_sid(&model, "p80", "p80_renamed").expect("the rename succeeds");
    let listed: Vec<_> = sites.iter().filter(|site| !site.rewritten).collect();
    assert_eq!(listed.len(), 1, "{listed:#?}");
    assert_eq!(listed[0].attribute.as_deref(), Some("idRef"));
    assert_eq!(
        listed[0].namespace.as_deref(),
        Some(URL_PACKAGE_COMP),
        "the listed `idRef` is a `comp:idRef`"
    );
    assert!(sites
        .iter()
        .filter(|site| site.rewritten)
        .all(|site| site.namespace.is_none()));

    // A namespaced declaration: every attribute site of a `qual` rename carries the `qual`
    // namespace, declaration (`qual:id`) and references (`qual:qualitativeSpecies`) alike;
    // the `ci` text sites of the same rename carry none.
    let document = fixture("test-qual/basic_example.xml");
    let model = model_of(&document);
    let sites = rename_sid(&model, "s_Cl", "renamed_s_Cl").expect("the rename succeeds");
    assert!(!sites.is_empty(), "{sites:#?}");
    assert!(
        sites.iter().all(|site| match site.kind {
            RenameSiteKind::MathIdentifier => site.namespace.is_none(),
            _ => site.namespace.as_deref() == Some(URL_PACKAGE_QUAL),
        }),
        "every `qual` attribute site says the qual namespace: {sites:#?}"
    );
    assert!(sites.iter().any(|site| {
        site.kind == RenameSiteKind::Declaration && site.attribute.as_deref() == Some("id")
    }));
}

/// `find_entry` answers the pair the manifest of the WASM layer will ask for, and the answer
/// carries the target classes the picker of workbench task C6 will list.
#[test]
fn find_entry_answers_the_pairs_the_manifest_needs() {
    let entry = find_entry("species", "compartment").expect("the core pair");
    assert_eq!(entry.targets.map(|t| t.to_vec()), Some(vec!["compartment"]));
    assert_eq!(entry.kind, ReferenceKind::SId);
    let entry = find_entry("speciesReference", "species").expect("the reaction pair");
    assert_eq!(entry.targets.map(|t| t.to_vec()), Some(vec!["species"]));
    let entry = find_entry("qualitativeSpecies", "compartment").expect("the qual pair");
    assert_eq!(entry.targets.map(|t| t.to_vec()), Some(vec!["compartment"]));
    assert!(
        find_entry("species", "name").is_none(),
        "A non-reference pair has no row"
    );
    assert!(find_entry("nope", "nope").is_none());
}

// ------------------------------------------------------------------------------------------
// 6. The scopes: what a nearer declaration shadows, and the spaces a rename keeps to.
// ------------------------------------------------------------------------------------------

/// A model whose global `k` is shadowed twice: by a local parameter `k` of the second kinetic law
/// and by the bound variable `k` of a function definition. The first kinetic law uses the global.
const SHADOWED_K: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
    <listOfFunctionDefinitions>
      <functionDefinition id="f">
        <math xmlns="http://www.w3.org/1998/Math/MathML">
          <lambda><bvar><ci>k</ci></bvar><apply><times/><ci>k</ci><cn>2</cn></apply></lambda>
        </math>
      </functionDefinition>
    </listOfFunctionDefinitions>
    <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
    <listOfSpecies>
      <species id="s" compartment="c" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/>
    </listOfSpecies>
    <listOfParameters><parameter id="k" value="1" constant="true"/></listOfParameters>
    <listOfReactions>
      <reaction id="r1" reversible="false">
        <listOfReactants><speciesReference species="s" stoichiometry="1" constant="true"/></listOfReactants>
        <kineticLaw>
          <math xmlns="http://www.w3.org/1998/Math/MathML"><apply><times/><ci>k</ci><ci>s</ci></apply></math>
        </kineticLaw>
      </reaction>
      <reaction id="r2" reversible="false">
        <listOfReactants><speciesReference species="s" stoichiometry="1" constant="true"/></listOfReactants>
        <kineticLaw>
          <math xmlns="http://www.w3.org/1998/Math/MathML"><apply><times/><ci>k</ci><ci>s</ci></apply></math>
          <listOfLocalParameters><localParameter id="k" value="5"/></listOfLocalParameters>
        </kineticLaw>
      </reaction>
    </listOfReactions>
  </model>
</sbml>"#;

#[test]
fn a_local_parameter_and_a_bound_variable_shadow_the_global() {
    let document = Sbml::read_str(SHADOWED_K).expect("reads");
    let model = model_of(&document);
    // Only the first kinetic law's `ci` names the global `k`.
    let sites = references_to(&model, "k");
    assert_eq!(sites.len(), 1, "{sites:#?}");
    assert_eq!(sites[0].kind, ReferenceSiteKind::MathIdentifier);

    let renamed = rename_sid(&model, "k", "k_global").expect("the rename succeeds");
    assert_eq!(renamed.len(), 2, "the declaration and one ci: {renamed:#?}");
    let xml = document.to_xml_string().expect("serialises");
    // The serialiser orders attributes its own way, so the checks read single attributes.
    assert_eq!(xml.matches(r#"id="k_global""#).count(), 1, "{xml}");
    // The local parameter, its use, and the function's bound variable keep `k`.
    assert_eq!(
        xml.matches(r#"id="k""#).count(),
        1,
        "the local parameter: {xml}"
    );
    assert_eq!(xml.matches("<ci>k</ci>").count(), 3, "{xml}");
    assert_eq!(xml.matches("<ci>k_global</ci>").count(), 1, "{xml}");
}

#[test]
fn a_rename_that_a_nearer_declaration_would_capture_is_refused() {
    // The second kinetic law declares a local parameter `q` and uses the species `s`. Renaming
    // `s` to `q` would make that law's `ci` name its local parameter: refused, and the document
    // is unchanged. The local parameter is not "taken" in the model's space, so the refusal is
    // the capture check's.
    let source = SHADOWED_K
        .replace(r#"<localParameter id="k""#, r#"<localParameter id="q""#)
        .replace(
            "<ci>k</ci><ci>s</ci></apply></math>\n          <listOfLocalParameters>",
            "<ci>q</ci><ci>s</ci></apply></math>\n          <listOfLocalParameters>",
        );
    let document = Sbml::read_str(&source).expect("reads");
    let model = model_of(&document);
    let before = document.to_xml_string().expect("serialises");
    assert_eq!(
        rename_sid(&model, "s", "q").unwrap_err(),
        RenameError::AlreadyTaken {
            value: "q".to_string()
        }
    );
    assert_eq!(document.to_xml_string().expect("serialises"), before);
    // A name nothing declares goes through.
    rename_sid(&model, "s", "x").expect("nothing captures `x`");
}

#[test]
fn a_shared_value_renames_the_sid_object_and_leaves_the_unit_definition() {
    // `u` is both a parameter and a unit definition: two spaces (rules 10302, 10311). The rename
    // renames the parameter and its references only; the unit definition and the unit
    // references keep `u`.
    let document = Sbml::read_str(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
    <listOfUnitDefinitions>
      <unitDefinition id="u"><listOfUnits><unit kind="second" exponent="1" scale="0" multiplier="1"/></listOfUnits></unitDefinition>
    </listOfUnitDefinitions>
    <listOfParameters>
      <parameter id="u" value="1" constant="true" units="u"/>
      <parameter id="p" value="1" constant="false"/>
    </listOfParameters>
    <listOfRules>
      <assignmentRule variable="p"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci>u</ci></math></assignmentRule>
    </listOfRules>
  </model>
</sbml>"#,
    )
    .expect("reads");
    let model = model_of(&document);
    let sites = rename_sid(&model, "u", "v").expect("the rename succeeds");
    assert_eq!(sites.len(), 2, "{sites:#?}");
    let xml = document.to_xml_string().expect("serialises");
    assert!(
        xml.contains(r#"id="v""#) && xml.contains(r#"units="u""#),
        "{xml}"
    );
    assert!(xml.contains(r#"<unitDefinition id="u">"#), "{xml}");
    assert!(xml.contains("<ci>v</ci>"), "{xml}");
}

#[test]
fn a_metaid_is_renamed_and_checked_across_the_whole_document() {
    // The `<sbml>` root and a model definition carry metaids outside the main model: a rename
    // to either is taken (rule 10307 is document-wide), and a metaid declared outside the main
    // model is found from it.
    let document = Sbml::read_str(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"
      xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1" comp:required="true"
      metaid="root_meta">
  <model id="m" metaid="model_meta"/>
  <comp:listOfModelDefinitions>
    <comp:modelDefinition id="d" metaid="definition_meta"/>
  </comp:listOfModelDefinitions>
</sbml>"#,
    )
    .expect("reads");
    let model = model_of(&document);
    let before = document.to_xml_string().expect("serialises");
    for taken in ["root_meta", "definition_meta"] {
        assert_eq!(
            rename_metaid(&model, "model_meta", taken).unwrap_err(),
            RenameError::AlreadyTaken {
                value: taken.to_string()
            }
        );
    }
    assert_eq!(document.to_xml_string().expect("serialises"), before);
    rename_metaid(&model, "definition_meta", "definition_meta_two").expect("found from the model");
    let xml = document.to_xml_string().expect("serialises");
    assert!(xml.contains(r#"metaid="definition_meta_two""#), "{xml}");
}

/// A model definition whose parameter carries the metaid `pm` and whose group names it through a
/// `groups:metaIdRef`: both sit outside the main `<model>`.
const METAID_IN_A_DEFINITION: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"
      xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1" comp:required="true"
      xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1" groups:required="false">
  <model id="m"/>
  <comp:listOfModelDefinitions>
    <comp:modelDefinition id="d">
      <listOfParameters><parameter id="p" metaid="pm" value="1" constant="true"/></listOfParameters>
      <groups:listOfGroups>
        <groups:group groups:id="g" groups:kind="collection">
          <groups:listOfMembers><groups:member groups:metaIdRef="pm"/></groups:listOfMembers>
        </groups:group>
      </groups:listOfGroups>
    </comp:modelDefinition>
  </comp:listOfModelDefinitions>
</sbml>"#;

#[test]
fn a_metaid_reference_outside_the_main_model_is_found_and_renamed_from_it() {
    let document = Sbml::read_str(METAID_IN_A_DEFINITION).expect("reads");
    let model = model_of(&document);
    // The scan walks the whole document: the main model is only how it finds the document.
    let sites = references_to_metaid(&model, "pm");
    assert_eq!(sites.len(), 1, "{sites:#?}");
    assert_eq!(sites[0].attribute.as_deref(), Some("metaIdRef"));

    let renamed = rename_metaid(&model, "pm", "pm_two").expect("the rename succeeds");
    assert_eq!(
        renamed.len(),
        2,
        "the declaration and the member: {renamed:#?}"
    );
    assert!(renamed.iter().all(|site| site.rewritten), "{renamed:#?}");
    let xml = document.to_xml_string().expect("serialises");
    assert!(xml.contains(r#"metaid="pm_two""#), "{xml}");
    assert!(xml.contains(r#"groups:metaIdRef="pm_two""#), "{xml}");
    assert!(!xml.contains(r#""pm""#), "{xml}");
}

// ------------------------------------------------------------------------------------------
// 7. The identifier syntax and use: the predicates, the free checks and the suggestions.
// ------------------------------------------------------------------------------------------

/// The syntax predicates read the validator's patterns: `SId` and `UnitSId` are the ASCII
/// identifier, the `ID` of a `metaid` is wider (hyphens and colons, Unicode letters), and an
/// SBO term is a shape, not a membership.
#[test]
fn the_identifier_syntax_predicates_read_the_validator_patterns() {
    for valid in ["a", "_a", "a1", "species_7", "_"] {
        assert!(is_sid(valid), "{valid:?} is an SId");
        assert!(is_unit_sid(valid), "{valid:?} is a UnitSId");
    }
    for invalid in ["", "1a", "a b", "a-b", "a:b", "a.b", "é"] {
        assert!(!is_sid(invalid), "{invalid:?} is not an SId");
        assert!(!is_unit_sid(invalid), "{invalid:?} is not a UnitSId");
    }
    for valid in ["a", "_a", "a-1", "a:b", "meta.1", "é"] {
        assert!(is_xml_id(valid), "{valid:?} is an XML ID");
    }
    for invalid in ["", "1a", "a b", "-a", ".a"] {
        assert!(!is_xml_id(invalid), "{invalid:?} is not an XML ID");
    }
    assert!(is_sbo_term("SBO:0000000"));
    assert!(is_sbo_term("SBO:9999999"), "syntax, not membership");
    for invalid in [
        "",
        "SBO:000000",
        "SBO:00000000",
        "sbo:0000000",
        "SBML:0000000",
    ] {
        assert!(!is_sbo_term(invalid), "{invalid:?} is not an SBO term");
    }
    assert!(is_known_sbo_term("SBO:0000241"));
    assert!(
        !is_known_sbo_term("SBO:9999999"),
        "well-formed but outside the bundled table"
    );
    assert!(!is_known_sbo_term("SBO:000000"));
}

/// A model that declares the same value in both model-wide spaces and a value in a space of
/// its own, so the free checks can be told apart.
const TWO_SPACES: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
    <listOfUnitDefinitions>
      <unitDefinition id="u"/>
      <unitDefinition id="only_unit"/>
    </listOfUnitDefinitions>
    <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
    <listOfParameters>
      <parameter id="u" value="1" constant="true"/>
      <parameter id="p" value="1" constant="true"/>
    </listOfParameters>
    <listOfReactions>
      <reaction id="r" reversible="false">
        <listOfReactants/><listOfProducts/>
        <kineticLaw>
          <math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math>
          <listOfLocalParameters><localParameter id="only_local" value="1"/></listOfLocalParameters>
        </kineticLaw>
      </reaction>
    </listOfReactions>
    <notes><body xmlns="http://www.w3.org/1999/xhtml"><span id="payload_id">text</span></body></notes>
  </model>
</sbml>"#;

#[test]
fn the_free_checks_keep_the_sid_and_unit_spaces_apart() {
    let document = Sbml::read_str(TWO_SPACES).expect("reads");
    let model = model_of(&document);
    // Declared in the SId space, the model id included.
    for taken in ["c", "p", "u", "m"] {
        assert!(!is_sid_free(&model, taken), "{taken} is taken as an SId");
    }
    // Declared only in the unit space, or only in a kinetic law: free as an SId.
    for free in ["only_unit", "only_local", "payload_id"] {
        assert!(is_sid_free(&model, free), "{free} is free as an SId");
    }
    // Declared in the unit space, or reserved as a predefined unit.
    for taken in ["u", "only_unit", "second", "litre"] {
        assert!(
            !is_unit_sid_free(&model, taken),
            "{taken} is taken as a UnitSId"
        );
    }
    // Declared only as an SId: free as a UnitSId.
    for free in ["c", "p", "only_local"] {
        assert!(
            is_unit_sid_free(&model, free),
            "{free} is free as a UnitSId"
        );
    }
    // A syntactically invalid value is never free, in either space.
    assert!(!is_sid_free(&model, "1bad"));
    assert!(!is_unit_sid_free(&model, "1bad"));
    assert!(!is_sid_free(&model, ""));
}

/// A `metaid` is document-wide: the root, the model and a model definition all hold one, and
/// a hyphenated value is syntactically valid.
#[test]
fn the_metaid_free_check_reads_the_whole_document() {
    let document = Sbml::read_str(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"
      xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1" comp:required="true"
      metaid="root_meta">
  <model id="m" metaid="model_meta"/>
  <comp:listOfModelDefinitions>
    <comp:modelDefinition id="d" metaid="definition_meta"/>
  </comp:listOfModelDefinitions>
</sbml>"#,
    )
    .expect("reads");
    let model = model_of(&document);
    for taken in ["root_meta", "model_meta", "definition_meta"] {
        assert!(!is_metaid_free(&model, taken), "{taken} is taken");
    }
    assert!(is_metaid_free(&model, "new-meta"));
    assert!(!is_metaid_free(&model, "1bad"));
}

/// The `SId` namespace of a model definition is its own: a value taken there is free in the
/// main model, and a suggestion in one does not see the other's identifiers.
#[test]
fn the_free_checks_scope_to_the_model_definition_asked_about() {
    let document = Sbml::read_str(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"
      xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1" comp:required="true">
  <model id="m">
    <listOfParameters><parameter id="p" value="1" constant="true"/></listOfParameters>
  </model>
  <comp:listOfModelDefinitions>
    <comp:modelDefinition id="d">
      <listOfParameters>
        <parameter id="p" value="1" constant="true"/>
        <parameter id="q" value="1" constant="true"/>
      </listOfParameters>
    </comp:modelDefinition>
  </comp:listOfModelDefinitions>
</sbml>"#,
    )
    .expect("reads");
    let main = model_of(&document);
    let definition = model_definition(&document, "d");
    assert!(!is_sid_free(&main, "p"));
    assert!(!is_sid_free(&definition, "p"));
    assert!(
        is_sid_free(&main, "q"),
        "the definition's identifier is free in the main model"
    );
    assert!(!is_sid_free(&definition, "q"));
    assert_eq!(suggest_free_sid(&main, "q").as_str(), "q");
    assert_eq!(suggest_free_sid(&definition, "q").as_str(), "q_2");
}

/// The suggestion is the base itself when free, the first suffixed name when taken, and a
/// sanitised base when the base is not an `SId`; every answer is free in the space asked for.
#[test]
fn the_suggestions_propose_the_first_free_name() {
    let document = Sbml::read_str(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
    <listOfUnitDefinitions><unitDefinition id="per_second"/></listOfUnitDefinitions>
    <listOfCompartments>
      <compartment id="c" constant="true"/>
      <compartment id="c_2" constant="true"/>
    </listOfCompartments>
    <listOfParameters><parameter id="p" value="1" constant="true"/></listOfParameters>
  </model>
</sbml>"#,
    )
    .expect("reads");
    let model = model_of(&document);
    assert_eq!(suggest_free_sid(&model, "fresh").as_str(), "fresh");
    assert_eq!(suggest_free_sid(&model, "c").as_str(), "c_3");
    assert_eq!(suggest_free_sid(&model, "c_2").as_str(), "c_2_2");
    assert_eq!(
        suggest_free_sid(&model, "1st compartment!").as_str(),
        "_1st_compartment_"
    );
    assert_eq!(suggest_free_sid(&model, "").as_str(), "id");
    for base in ["fresh", "c", "1st compartment!", "", "p"] {
        let suggested = suggest_free_sid(&model, base);
        assert!(is_sid(suggested.as_str()), "{suggested}");
        assert!(
            is_sid_free(&model, suggested.as_str()),
            "{suggested} is free"
        );
    }
    // The unit suggestion reads the unit space: `p` is an SId, not a unit, and `second` is
    // reserved without a declaration.
    assert_eq!(suggest_free_unit_sid(&model, "p").as_str(), "p");
    assert_eq!(
        suggest_free_unit_sid(&model, "per_second").as_str(),
        "per_second_2"
    );
    assert_eq!(suggest_free_unit_sid(&model, "second").as_str(), "second_2");
    assert!(is_unit_sid_free(
        &model,
        suggest_free_unit_sid(&model, "per_second").as_str()
    ));
}

/// The free check and the rename agree: a suggested name renames through, and a taken one is
/// refused as `AlreadyTaken`, which is the same set the free check reads.
#[test]
fn the_free_check_agrees_with_the_rename_taken_check() {
    let document = Sbml::read_str(TWO_SPACES).expect("reads");
    let model = model_of(&document);
    assert_eq!(
        rename_sid(&model, "c", "u").unwrap_err(),
        RenameError::AlreadyTaken {
            value: "u".to_string()
        },
        "a value taken in the SId space is refused"
    );
    let suggested = suggest_free_sid(&model, "c");
    assert!(is_sid_free(&model, suggested.as_str()));
    rename_sid(&model, "c", suggested.as_str()).expect("a free suggestion renames through");
    assert!(!is_sid_free(&model, suggested.as_str()));
}

/// A package identifier counts as taken in the `SId` space: the attribute's local name `id`
/// puts it there, whatever prefix writes it, so a `groups:id` and an `fbc:id` are taken
/// exactly like a core `id`, and a suggestion does not propose either.
#[test]
fn a_package_prefixed_id_is_taken_in_the_sid_space() {
    let document = Sbml::read_str(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"
      xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1" groups:required="false"
      xmlns:fbc="http://www.sbml.org/sbml/level3/version2/fbc/version2" fbc:required="false">
  <model id="m">
    <listOfParameters>
      <parameter groups:id="by_package" groups:kind="partOf" constant="true"/>
    </listOfParameters>
    <fbc:listOfGeneProducts>
      <fbc:geneProduct fbc:id="gene_1" fbc:label="gene 1"/>
    </fbc:listOfGeneProducts>
  </model>
</sbml>"#,
    )
    .expect("reads");
    let model = model_of(&document);
    assert!(
        !is_sid_free(&model, "by_package"),
        "a `groups:id` is in the SId namespace"
    );
    assert!(
        !is_sid_free(&model, "gene_1"),
        "an `fbc:id` is in the SId namespace"
    );
    assert_eq!(suggest_free_sid(&model, "gene_1").as_str(), "gene_1_2");
    assert_eq!(
        rename_sid(&model, "m", "gene_1").unwrap_err(),
        RenameError::AlreadyTaken {
            value: "gene_1".to_string()
        },
        "the rename reads the same taken set"
    );
}
