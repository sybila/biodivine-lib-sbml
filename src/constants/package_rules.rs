//! The package rules that constrain the *attributes* of an element.
//!
//! An SBML package adds attributes to elements of the core (an `fbc:strict` on `<model>`) and
//! defines elements of its own with attributes in its own namespace (a `layout:compartment` on a
//! `<layout:compartmentGlyph>`). The specification states the permitted set per element, and the
//! crate's element tables express most of it; what they cannot express is the *absence* of an
//! attribute a package version defines but the element does not permit, because the tables are a
//! whitelist consulted by name and the type check does not look at a package attribute that no
//! accessor reads.
//!
//! This module is that missing half, as data: one row per rule, naming the element, the package
//! namespace, the attributes the element permits *in that namespace*, and the sentence of the
//! specification the report quotes. A row is the whole declaration of its rule:
//!
//!  * it is reported under its own rule id, and the id must be registered in the crate's rule table
//!    ([`RuleSet::CORE`](crate::RuleSet)), which is what keeps a row from inventing a rule;
//!  * its message is built from the specification sentence it carries, so the report reads as the
//!    rule does rather than as a generic "unknown attribute";
//!  * it is checked only for the elements it names, so a row cannot change the report of a document
//!    that carries no such element - which is what makes a row's blast radius reviewable (the
//!    corpus walk of the commit that adds it sees exactly that rule's documents).
//!
//! ## Why the constraint is a *whitelist per element* rather than a check on every package attribute
//!
//! The obvious implementation - report every attribute in a package namespace that the element's row
//! of the attribute tables does not list - was built, measured and removed. The element tables are
//! the *crate's* summary of several specifications and of what the typed view reads, and their holes
//! are not defects of the documents, so the wholesale form reported valid ones:
//!
//!  * the tables have no row at all for `<fbc:fluxBound>`, an element without a typed class: 64
//!    corpus documents write it, every one of them legally
//!    (`grep -rl '<fbc:fluxBound ' syntactic --include='*.xml' | wc -l`);
//!  * and a row can be one *name* out of date without anything noticing, because a prefixed
//!    attribute is never compared against it: the `textGlyph` row carried `layout:originText` where
//!    the specification's rule `layout-20904` and every other table spell `layout:originOfText`, the
//!    spelling of 827 attributes in 175 corpus documents
//!    (`grep -rho layout:originOfText syntactic --include='*.xml' | wc -l`). No report said so -
//!    the row is not consulted for a prefixed name - and a wholesale check would have made it
//!    load-bearing for exactly the question it was never maintained to answer.
//!
//! A per-rule row cannot do that: it names the element and the attributes it permits, and it is
//! added only where the specification states the constraint and the corpus can check it.
use crate::constants::namespaces::{
    Namespace, NS_ARRAYS, NS_COMP, NS_DISTRIB, NS_DYN, NS_FBC, NS_GROUPS, NS_LAYOUT, NS_MULTI,
    NS_QUAL, NS_REQ,
};
use crate::xml::XmlElement;
use crate::SbmlIssue;
use std::collections::BTreeSet;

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
    // Four Layout attribute-set rules are *not* rows of this table. `layout-21304` ("A BoundingBox
    // object may have the optional attribute `layout:id`. No other attributes from the SBML Level 3
    // Layout namespace are permitted"), `-21404` (no Layout attribute on a `Curve`), and the two
    // curve segments (`-21504` for a `LineSegment`, `-21604` for a `CubicBezier`) are rules the
    // crate has no `RuleDescriptor` for, so a row would panic on the first document that reached it;
    // they belong to the change set that registers the id. `-21504` and `-21604` are unreachable for
    // a second reason as well, because a curve segment's rules depend on its `xsi:type` (#135). The
    // ninth container, `layout-21405` for a `listOfCurveSegments`, *has* a descriptor and the same
    // sentence as the eight above, but no corpus document writes a Layout attribute on one, so its
    // row would be a statement the corpus cannot confirm; it is owed to the change set that can.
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
    // the other half stayed invisible (pass-up #144 and #147):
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

/// Reports the package attributes of `element` that its rules do not permit.
///
/// The check is one pass over the element's own attributes with no recursion, so it does not need a
/// cancellation check of its own: the caller
/// ([`validate_package_rules`](crate::validation::validate_package_rules)) runs inside the
/// cancellable walk of [`Sbml::validate`](crate::Sbml::validate), which checks the trigger at every
/// element it visits.
///
/// The attribute view lists a namespaced attribute once per spelling the document gives it, so the
/// check collapses the spellings first: what the specification constrains is the `(namespace, local
/// name)` pair, and that pair is what the rule reports about.
pub(crate) fn validate_package_attributes(element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let tag_name = element.tag_name();
    let raw = element.element();
    let mut seen = BTreeSet::new();
    for rule in PACKAGE_ATTRIBUTE_RULES {
        if rule.element != tag_name.as_str() {
            continue;
        }
        // A rule the document's own version of the package leaves out is not one the document has
        // to satisfy: the appendix of that version says so, and the withdrawal table is where that
        // is recorded (Flux Balance Constraints Version 3 retires `fbc-20205`, which is the one row
        // of this table that is version-dependent today).
        if crate::constants::packages::is_withdrawn_for_element(element, rule.package, rule.id) {
            continue;
        }
        for (name, _value) in raw.attributes() {
            let Some(namespace) = name.namespace() else {
                continue;
            };
            // Any *published version* of the package the row names: a document that uses FBC
            // Version 1 keeps the same attribute in the Version 1 URL, and the row states the
            // attribute set of the element, not of one version of it.
            if !crate::constants::namespaces::is_package_namespace_of(
                namespace.uri(),
                rule.package.0,
            ) {
                continue;
            }
            let local = name.local_name_str();
            if rule.permitted.contains(&local)
                || !seen.insert((namespace.uri().to_string(), local.to_string()))
            {
                continue;
            }
            let message = format!(
                "The attribute [{}:{}] of the element <{tag_name}> is not permitted here. {}",
                rule.package.0, local, rule.message
            );
            issues.push(SbmlIssue::new(rule.id, element, message));
        }
    }
}

/// Whether `formula` is a chemical formula as the FBC specification defines the attribute's value.
///
/// ### Rule `fbc-20303`
/// "The attribute `fbc:chemicalFormula` on a `Species` must have a value of data type `string`", and
/// the attribute's own section of the specification says what that string is: a formula "consists
/// only of atomic names (as in the Periodic Table) ... and their occurrence", the generic components
/// are the symbols `R` and `X`, and "the undefined parenthesised group index `(…)n` may also be
/// used ... a parenthesized group may only be followed by the subscript `n`; integer values, for
/// example `(…)2`, and expressions such as `(…)n-1` are considered invalid chemical formula".
///
/// The grammar that sentence describes is therefore
///
/// ```text
/// formula := part+
/// part    := symbol count? | '(' formula ')' 'n'
/// symbol  := [A-Z][a-z]*
/// count   := [0-9]+
/// ```
///
/// and it is what this function implements, with the two lexical details the specification's
/// examples settle: a symbol has to begin with a capital letter (`S2o1`, `a0` and `asC1` are
/// invalid), and the only character a parenthesised group may be followed by is a lower-case `n`
/// (`(N2)4` is invalid, `(CH2)n` - the specification's own example - is valid).
///
/// The check applies to the `chemicalFormula` attribute in *any* published FBC namespace, so it
/// reaches the Version 1 and Version 3 documents too: the syntax of the attribute is the same in
/// all three, which is why this rule is version-independent and sits on the declaration gate rather
/// than behind the modelled version.
fn chemical_formula_is_valid(formula: &str) -> bool {
    let bytes = formula.as_bytes();
    if bytes.is_empty() {
        return false;
    }
    let mut index = 0;
    let mut parser = FormulaParser {
        bytes,
        index: &mut index,
    };
    parser.formula().is_some() && index == bytes.len()
}

/// The position of the parser in [`chemical_formula_is_valid`].
///
/// A tiny recursive-descent parser, so that the grammar above is the code rather than a comment
/// about the code. `None` means "the input does not continue as a formula from here", which is the
/// only failure the grammar has.
struct FormulaParser<'a> {
    bytes: &'a [u8],
    index: &'a mut usize,
}

impl FormulaParser<'_> {
    /// `formula := part+`.
    fn formula(&mut self) -> Option<()> {
        self.part()?;
        while self
            .peek()
            .is_some_and(|it| it.is_ascii_uppercase() || it == b'(')
        {
            self.part()?;
        }
        Some(())
    }

    /// `part := symbol count? | '(' formula ')' 'n'`.
    fn part(&mut self) -> Option<()> {
        if self.peek() == Some(b'(') {
            self.advance(1);
            self.formula()?;
            if self.peek() != Some(b')') {
                return None;
            }
            self.advance(1);
            // "a parenthesized group may only be followed by the subscript n": the whole token is
            // `(…)n`, so a group that is not followed by the `n` is not a part.
            if self.peek() != Some(b'n') {
                return None;
            }
            self.advance(1);
            return Some(());
        }
        let symbol = self.peek()?;
        if !symbol.is_ascii_uppercase() {
            return None;
        }
        self.advance(1);
        while self.peek().is_some_and(|it| it.is_ascii_lowercase()) {
            self.advance(1);
        }
        while self.peek().is_some_and(|it| it.is_ascii_digit()) {
            self.advance(1);
        }
        Some(())
    }

    /// The byte at the current position, if the input has not ended.
    fn peek(&self) -> Option<u8> {
        self.bytes.get(*self.index).copied()
    }

    /// Moves the position forward by `count` bytes.
    fn advance(&mut self, count: usize) {
        *self.index += count;
    }
}

/// Reports every `fbc:chemicalFormula` of `element` that is not a formula, under rule `fbc-20303`.
///
/// The attribute is looked up in every published FBC namespace, so the rule reaches a document that
/// declares any of them; the check is one attribute read per element and needs no cancellation of
/// its own (see [`validate_package_attributes`]).
pub(crate) fn validate_chemical_formula(element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    if element.tag_name() != "species" {
        return;
    }
    let raw = element.element();
    // The attribute view lists a namespaced attribute once per spelling the document gives it, so a
    // check that reports per attribute has to collapse the spellings: the `(namespace, local name)`
    // pair is what the specification constrains, and it is what the rule reports about.
    let mut seen = BTreeSet::new();
    for (name, value) in raw.attributes() {
        let Some(namespace) = name.namespace() else {
            continue;
        };
        if name.local_name_str() != "chemicalFormula"
            || !crate::constants::namespaces::is_package_namespace_of(namespace.uri(), "fbc")
            || !seen.insert((
                namespace.uri().to_string(),
                name.local_name_str().to_string(),
            ))
        {
            continue;
        }
        if chemical_formula_is_valid(value.as_str()) {
            continue;
        }
        let message = format!(
            "The value '{}' of the attribute [fbc:chemicalFormula] of <species> is not a chemical \
             formula. A formula consists of the atomic names of the periodic table (and the generic \
             symbols R and X) followed by their occurrence, and a parenthesised group may only be \
             followed by the subscript 'n'.",
            value.as_str()
        );
        issues.push(SbmlIssue::new("fbc-20303", element, message));
    }
}

#[cfg(test)]
mod tests {
    use crate::constants::namespaces::{URL_PACKAGE_LAYOUT, URL_PACKAGE_QUAL};
    use crate::{RuleSet, Sbml};

    /// The rule ids of a document's issues, for the tests that ask about a rule.
    fn issues_of(document: &str) -> Vec<String> {
        Sbml::read_str(document)
            .expect("The test document is well formed.")
            .validate()
            .expect("The tests register no cancellation trigger.")
            .into_iter()
            .map(|issue| issue.rule().to_string())
            .collect()
    }

    /// A document with one `<layout:listOfSubGlyphs>` carrying `attributes`.
    fn document_with_sub_glyphs(attributes: &str) -> String {
        format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                     xmlns:layout="{URL_PACKAGE_LAYOUT}" level="3" version="1"
                     layout:required="false">
                 <model id="m">
                   <layout:listOfLayouts>
                     <layout:layout layout:id="l">
                       <layout:dimensions layout:width="1" layout:height="1"/>
                       <layout:listOfAdditionalGraphicalObjects>
                         <layout:generalGlyph layout:id="g">
                           <layout:boundingBox>
                             <layout:position layout:x="0" layout:y="0"/>
                             <layout:dimensions layout:width="1" layout:height="1"/>
                           </layout:boundingBox>
                           <layout:listOfSubGlyphs {attributes}/>
                         </layout:generalGlyph>
                       </layout:listOfAdditionalGraphicalObjects>
                     </layout:layout>
                   </layout:listOfLayouts>
                 </model>
               </sbml>"#
        )
    }

    #[test]
    fn a_layout_attribute_the_element_does_not_permit_is_reported_under_its_rule() {
        let issues = issues_of(&document_with_sub_glyphs(r#"layout:compartment="c""#));

        assert!(
            issues.contains(&"layout-20813".to_string()),
            "The Layout attribute must be reported under its rule: {issues:?}"
        );
    }

    /// A document in which every Layout class carries `layout:bogus`, an attribute none of them
    /// permits, and every class carries the children the package requires of it.
    ///
    /// A row of this table fires only on the element it names, so the two mistakes that would make
    /// one dead - a mistyped element name, or an element the document walk does not reach - are
    /// invisible on the corpus, where a rule's own fail documents are filed under the rule's
    /// directory and a dead row simply leaves them counted as misses. This document is the
    /// reachability proof for the Layout rows, one element of every class at a time, and its
    /// permitted twin below is the proof of the other direction.
    const LAYOUT_DOCUMENT_WITH_A_BOGUS_ATTRIBUTE: &str = r#"<sbml
            xmlns="http://www.sbml.org/sbml/level3/version1/core"
            xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
            xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
            level="3" version="1" layout:required="false">
          <model id="m">
            <layout:listOfLayouts layout:bogus="x">
              <layout:layout layout:id="l" layout:bogus="x">
                <layout:dimensions layout:width="1" layout:height="1" layout:bogus="x"/>
                <layout:listOfCompartmentGlyphs layout:bogus="x">
                  <layout:compartmentGlyph layout:id="cg" layout:bogus="x">
                    <layout:boundingBox>
                      <layout:position layout:x="0" layout:y="0" layout:bogus="x"/>
                      <layout:dimensions layout:width="1" layout:height="1"/>
                    </layout:boundingBox>
                  </layout:compartmentGlyph>
                </layout:listOfCompartmentGlyphs>
                <layout:listOfSpeciesGlyphs layout:bogus="x">
                  <layout:speciesGlyph layout:id="sg" layout:bogus="x">
                    <layout:boundingBox>
                      <layout:position layout:x="0" layout:y="0"/>
                      <layout:dimensions layout:width="1" layout:height="1"/>
                    </layout:boundingBox>
                  </layout:speciesGlyph>
                </layout:listOfSpeciesGlyphs>
                <layout:listOfReactionGlyphs layout:bogus="x">
                  <layout:reactionGlyph layout:id="rg" layout:bogus="x">
                    <layout:boundingBox>
                      <layout:position layout:x="0" layout:y="0"/>
                      <layout:dimensions layout:width="1" layout:height="1"/>
                    </layout:boundingBox>
                    <layout:curve>
                      <layout:listOfCurveSegments>
                        <layout:curveSegment xsi:type="CubicBezier">
                          <layout:start layout:x="0" layout:y="0" layout:bogus="x"/>
                          <layout:basePoint1 layout:x="1" layout:y="1" layout:bogus="x"/>
                          <layout:basePoint2 layout:x="2" layout:y="2" layout:bogus="x"/>
                          <layout:end layout:x="3" layout:y="3" layout:bogus="x"/>
                        </layout:curveSegment>
                      </layout:listOfCurveSegments>
                    </layout:curve>
                    <layout:listOfSpeciesReferenceGlyphs layout:bogus="x">
                      <layout:speciesReferenceGlyph layout:id="srg" layout:speciesGlyph="sg"
                                                   layout:bogus="x"/>
                    </layout:listOfSpeciesReferenceGlyphs>
                  </layout:reactionGlyph>
                </layout:listOfReactionGlyphs>
                <layout:listOfAdditionalGraphicalObjects layout:bogus="x">
                  <layout:generalGlyph layout:id="gg" layout:bogus="x">
                    <layout:boundingBox>
                      <layout:position layout:x="0" layout:y="0"/>
                      <layout:dimensions layout:width="1" layout:height="1"/>
                    </layout:boundingBox>
                    <layout:listOfReferenceGlyphs layout:bogus="x">
                      <layout:referenceGlyph layout:id="rg2" layout:glyph="cg" layout:bogus="x"/>
                    </layout:listOfReferenceGlyphs>
                    <layout:listOfSubGlyphs layout:bogus="x"/>
                  </layout:generalGlyph>
                  <layout:graphicalObject layout:id="go" layout:bogus="x">
                    <layout:boundingBox>
                      <layout:position layout:x="0" layout:y="0"/>
                      <layout:dimensions layout:width="1" layout:height="1"/>
                    </layout:boundingBox>
                  </layout:graphicalObject>
                </layout:listOfAdditionalGraphicalObjects>
                <layout:listOfTextGlyphs layout:bogus="x">
                  <layout:textGlyph layout:id="tg" layout:bogus="x">
                    <layout:boundingBox>
                      <layout:position layout:x="0" layout:y="0"/>
                      <layout:dimensions layout:width="1" layout:height="1"/>
                    </layout:boundingBox>
                  </layout:textGlyph>
                </layout:listOfTextGlyphs>
              </layout:layout>
            </layout:listOfLayouts>
          </model>
        </sbml>"#;

    /// The rule ids the document above must report, and how many elements of each there are (the
    /// five `<point>`s of the curve are one rule, `layout-21203`, and one report each).
    const LAYOUT_ATTRIBUTE_RULES: &[(&str, usize)] = &[
        ("layout-20204", 1),
        ("layout-20305", 1),
        ("layout-20307", 1),
        ("layout-20309", 1),
        ("layout-20311", 1),
        ("layout-20313", 1),
        ("layout-20316", 1),
        ("layout-20404", 1),
        ("layout-20504", 1),
        ("layout-20604", 1),
        ("layout-20704", 1),
        ("layout-20711", 1),
        ("layout-20804", 1),
        ("layout-20811", 1),
        ("layout-20813", 1),
        ("layout-20904", 1),
        ("layout-21004", 1),
        ("layout-21104", 1),
        ("layout-21203", 5),
        ("layout-21703", 1),
    ];

    #[test]
    fn every_layout_attribute_set_rule_reaches_its_own_element() {
        let issues = issues_of(LAYOUT_DOCUMENT_WITH_A_BOGUS_ATTRIBUTE);
        for &(id, count) in LAYOUT_ATTRIBUTE_RULES {
            assert_eq!(
                issues.iter().filter(|it| it.as_str() == id).count(),
                count,
                "`{id}` must be reported by every element of its class: {issues:?}"
            );
        }
    }

    /// The same document with every class carrying the attributes the specification permits for it -
    /// the required ones and the optional ones, because a row states what an element *permits*.
    const PERMITTED_LAYOUT_ATTRIBUTES_DOCUMENT: &str = r#"<sbml
            xmlns="http://www.sbml.org/sbml/level3/version1/core"
            xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
            xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
            level="3" version="1" layout:required="false">
          <model id="m">
            <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
            <listOfSpecies>
              <species id="s" compartment="c" constant="false" hasOnlySubstanceUnits="false"
                       boundaryCondition="false"/>
            </listOfSpecies>
            <layout:listOfLayouts>
              <layout:layout layout:id="l" layout:name="the layout">
                <layout:dimensions layout:width="1" layout:height="1" layout:id="d1"
                                   layout:depth="0"/>
                <layout:listOfCompartmentGlyphs>
                  <layout:compartmentGlyph layout:id="cg" layout:compartment="c"
                                           layout:order="0">
                    <layout:boundingBox layout:id="bb">
                      <layout:position layout:x="0" layout:y="0" layout:id="p0" layout:z="0"/>
                      <layout:dimensions layout:width="1" layout:height="1"/>
                    </layout:boundingBox>
                  </layout:compartmentGlyph>
                </layout:listOfCompartmentGlyphs>
                <layout:listOfSpeciesGlyphs>
                  <layout:speciesGlyph layout:id="sg" layout:species="s">
                    <layout:boundingBox>
                      <layout:position layout:x="0" layout:y="0"/>
                      <layout:dimensions layout:width="1" layout:height="1"/>
                    </layout:boundingBox>
                  </layout:speciesGlyph>
                </layout:listOfSpeciesGlyphs>
                <layout:listOfReactionGlyphs>
                  <layout:reactionGlyph layout:id="rg">
                    <layout:boundingBox>
                      <layout:position layout:x="0" layout:y="0"/>
                      <layout:dimensions layout:width="1" layout:height="1"/>
                    </layout:boundingBox>
                    <layout:curve>
                      <layout:listOfCurveSegments>
                        <layout:curveSegment xsi:type="CubicBezier">
                          <layout:start layout:x="0" layout:y="0" layout:id="q0"
                                        layout:z="0"/>
                          <layout:basePoint1 layout:x="1" layout:y="1" layout:id="q1"/>
                          <layout:basePoint2 layout:x="2" layout:y="2" layout:id="q2"/>
                          <layout:end layout:x="3" layout:y="3" layout:id="q3"/>
                        </layout:curveSegment>
                      </layout:listOfCurveSegments>
                    </layout:curve>
                    <layout:listOfSpeciesReferenceGlyphs>
                      <layout:speciesReferenceGlyph layout:id="srg" layout:speciesGlyph="sg"
                                                   layout:role="substrate"/>
                    </layout:listOfSpeciesReferenceGlyphs>
                  </layout:reactionGlyph>
                </layout:listOfReactionGlyphs>
                <layout:listOfAdditionalGraphicalObjects>
                  <layout:generalGlyph layout:id="gg" layout:reference="s">
                    <layout:boundingBox>
                      <layout:position layout:x="0" layout:y="0"/>
                      <layout:dimensions layout:width="1" layout:height="1"/>
                    </layout:boundingBox>
                    <layout:listOfReferenceGlyphs>
                      <layout:referenceGlyph layout:id="gref" layout:glyph="cg"
                                            layout:reference="s" layout:role="substrate"/>
                    </layout:listOfReferenceGlyphs>
                  </layout:generalGlyph>
                  <layout:graphicalObject layout:id="go">
                    <layout:boundingBox>
                      <layout:position layout:x="0" layout:y="0"/>
                      <layout:dimensions layout:width="1" layout:height="1"/>
                    </layout:boundingBox>
                  </layout:graphicalObject>
                </layout:listOfAdditionalGraphicalObjects>
                <layout:listOfTextGlyphs>
                  <layout:textGlyph layout:id="tg" layout:graphicalObject="sg"
                                   layout:text="S" layout:originOfText="s">
                    <layout:boundingBox>
                      <layout:position layout:x="0" layout:y="0"/>
                      <layout:dimensions layout:width="1" layout:height="1"/>
                    </layout:boundingBox>
                  </layout:textGlyph>
                </layout:listOfTextGlyphs>
              </layout:layout>
            </layout:listOfLayouts>
          </model>
        </sbml>"#;

    #[test]
    fn the_permitted_layout_attributes_of_every_class_are_not_reported() {
        // The corpus is the real oracle for this direction (7825 documents, 175 of which write
        // `layout:originOfText`), but a corpus comparison of a rule's *own* documents cannot say
        // whether a row permits too little: that shows up as a report no expectation file lists, on
        // a document filed under another rule. This document states each class's full permitted set
        // once, by hand, including the names the corpus writes most often.
        let issues = issues_of(PERMITTED_LAYOUT_ATTRIBUTES_DOCUMENT);
        for &(id, _) in LAYOUT_ATTRIBUTE_RULES {
            assert!(
                !issues.contains(&id.to_string()),
                "`{id}` must accept the attributes the specification permits: {issues:?}"
            );
        }
    }

    /// A document in which every Qualitative Models class and container carries `qual:bogus`, which
    /// none of them permits, and the second half of the pair: the same document with the attributes
    /// each class permits.
    ///
    /// The package's attribute-set rules are read by the suite's documents as *value-level* reports
    /// (`qual-20303` on a `qual:maxLevel` of the wrong type, say), so no corpus document says whether
    /// the package half of a class's attribute set is checked at all; a row of this table is the only
    /// thing that can report it, and it fires only on the element it names. These two documents are
    /// the proof that each row reaches its element and that each permitted set is wide enough.
    fn qual_document(bogus: bool) -> String {
        let extra = if bogus { r#" qual:bogus="x""# } else { "" };
        format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                     xmlns:qual="{URL_PACKAGE_QUAL}" level="3" version="1" qual:required="false">
                 <model id="m">
                   <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <qual:listOfQualitativeSpecies{extra}>
                     <qual:qualitativeSpecies qual:id="q" qual:compartment="c"
                                              qual:constant="false" qual:name="q"
                                              qual:initialLevel="0" qual:maxLevel="1"{extra}/>
                   </qual:listOfQualitativeSpecies>
                   <qual:listOfTransitions{extra}>
                     <qual:transition qual:id="t" qual:name="t"{extra}>
                       <qual:listOfInputs{extra}>
                         <qual:input qual:id="i" qual:name="i" qual:qualitativeSpecies="q"
                                     qual:transitionEffect="consumption" qual:sign="positive"
                                     qual:thresholdLevel="0"{extra}/>
                       </qual:listOfInputs>
                       <qual:listOfOutputs{extra}>
                         <qual:output qual:id="o" qual:name="o" qual:qualitativeSpecies="q"
                                      qual:transitionEffect="production" qual:outputLevel="1"{extra}/>
                       </qual:listOfOutputs>
                       <qual:listOfFunctionTerms{extra}>
                         <qual:defaultTerm qual:resultLevel="0"{extra}/>
                         <qual:functionTerm qual:resultLevel="1"{extra}>
                           <math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math>
                         </qual:functionTerm>
                       </qual:listOfFunctionTerms>
                     </qual:transition>
                   </qual:listOfTransitions>
                 </model>
               </sbml>"#
        )
    }

    /// The rule ids the bogus document must report, and how many elements of each class the document
    /// has (the five containers and the six classes are one element each).
    const QUAL_ATTRIBUTE_RULES: &[&str] = &[
        "qual-20205",
        "qual-20206",
        "qual-20303",
        "qual-20403",
        "qual-20410",
        "qual-20411",
        "qual-20412",
        "qual-20503",
        "qual-20603",
        "qual-20703",
        "qual-20803",
    ];

    #[test]
    fn every_qual_attribute_set_rule_reaches_its_own_element() {
        let issues = issues_of(&qual_document(true));
        for &id in QUAL_ATTRIBUTE_RULES {
            assert_eq!(
                issues.iter().filter(|it| it.as_str() == id).count(),
                1,
                "`{id}` must be reported by the one element of its class: {issues:?}"
            );
        }
    }

    /// A document in which every FBC class the crate models carries `fbc:bogus`, which none of them
    /// permits: the reachability proof for the package's attribute-set rows, one element of each
    /// class per document (the corpus is the proof for the other direction, but it cannot see a row
    /// that never fires - `fbc-20212`'s element carries no FBC attribute in any corpus document).
    #[test]
    fn every_fbc_attribute_set_rule_reaches_its_own_element() {
        let document = format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                     xmlns:fbc="{}" fbc:required="false">
                 <model id="m" fbc:bogus="x">
                   <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <fbc:listOfObjectives fbc:activeObjective="o1" fbc:bogus="x">
                     <fbc:objective fbc:id="o1" fbc:type="maximize" fbc:bogus="x">
                       <fbc:listOfFluxObjectives>
                         <fbc:fluxObjective fbc:reaction="r1" fbc:coefficient="1" fbc:bogus="x"/>
                       </fbc:listOfFluxObjectives>
                     </fbc:objective>
                   </fbc:listOfObjectives>
                   <fbc:listOfGeneProducts fbc:bogus="x">
                     <fbc:geneProduct fbc:id="g1" fbc:label="G1" fbc:bogus="x"/>
                   </fbc:listOfGeneProducts>
                   <listOfReactions>
                     <reaction id="r1" reversible="false">
                       <fbc:geneProductAssociation fbc:id="a1" fbc:bogus="x">
                         <fbc:geneProductRef fbc:geneProduct="g1" fbc:bogus="x"/>
                       </fbc:geneProductAssociation>
                     </reaction>
                   </listOfReactions>
                 </model>
               </sbml>"#,
            crate::FBC_NAMESPACE_URLS[0]
        );
        let issues = issues_of(&document);
        for id in [
            "fbc-20206",
            "fbc-20209",
            "fbc-20212",
            "fbc-20503",
            "fbc-20603",
            "fbc-20803",
            "fbc-20903",
            "fbc-21203",
        ] {
            assert_eq!(
                issues.iter().filter(|it| it.as_str() == id).count(),
                1,
                "`{id}` must be reported by the one element of its class: {issues:?}"
            );
        }
    }

    #[test]
    fn the_permitted_qual_attributes_of_every_class_are_not_reported() {
        // The same document with each class's full permitted set, required and optional names
        // alike: nothing here may be reported, which is the direction a corpus comparison cannot
        // measure (a row that permits too little reports a document filed under another rule).
        let issues = issues_of(&qual_document(false));
        for &id in QUAL_ATTRIBUTE_RULES {
            assert!(
                !issues.contains(&id.to_string()),
                "`{id}` must accept the attributes the specification permits: {issues:?}"
            );
        }
    }

    #[test]
    fn a_bad_chemical_formula_is_reported_under_fbc_20303_and_a_good_one_is_not() {
        // The rule has to reach a document of *any* published FBC version, because the syntax of the
        // attribute is the same in all of them; the corpus's 17 failing documents are spread over the
        // three published versions (eight bind Version 1, eight Version 2 and one Version 3) and its
        // 3 passing ones are one per version.
        for formula in ["S2o1", "(N2)4", "H 2 O", "_H2O", "a0"] {
            let issues = issues_of(&species_document(formula, 0));
            assert!(
                issues.contains(&"fbc-20303".to_string()),
                "'{formula}' must be reported: {issues:?}"
            );
        }
        for formula in ["AsC1", "C2H4O2(CH2)n", "H2O"] {
            let issues = issues_of(&species_document(formula, 0));
            assert!(
                !issues.contains(&"fbc-20303".to_string()),
                "'{formula}' must not be reported: {issues:?}"
            );
        }
    }

    /// Each rule is reported once per element.
    ///
    /// The attribute view lists a namespaced attribute once per spelling, and the walk of the type
    /// check visits an element once per accessor that reaches it, so both halves of the pass have a
    /// way to produce the same report twice. The comparison of the suite is per `(document, rule)`
    /// *set*, so a duplicated report moves no census number - which is exactly why it needs its own
    /// test rather than a metric.
    #[test]
    fn each_package_rule_is_reported_once_per_element() {
        let formula = issues_of(&species_document("0", 0));
        assert_eq!(
            formula.iter().filter(|rule| *rule == "fbc-20303").count(),
            1,
            "The bad formula is reported once: {formula:?}"
        );
        let attribute = issues_of(&document_with_sub_glyphs("layout:compartment=\"c\""));
        assert_eq!(
            attribute
                .iter()
                .filter(|rule| *rule == "layout-20813")
                .count(),
            1,
            "The unpermitted attribute is reported once: {attribute:?}"
        );
    }

    /// A Level 3 Version 1 document with one species carrying `fbc:chemicalFormula="formula"`, in
    /// the FBC version the corpus uses (`version` is the index into `FBC_NAMESPACE_URLS`).
    fn species_document(formula: &str, version: usize) -> String {
        format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                     xmlns:fbc="{}" fbc:required="false">
                 <model id="m">
                   <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <listOfSpecies>
                     <species id="s" compartment="c" constant="false"
                              fbc:chemicalFormula="{formula}"/>
                   </listOfSpecies>
                 </model>
               </sbml>"#,
            crate::FBC_NAMESPACE_URLS[version]
        )
    }

    #[test]
    fn the_formula_rule_reaches_every_published_fbc_version() {
        for version in 0..crate::FBC_NAMESPACE_URLS.len() {
            let issues = issues_of(&species_document("S2o1", version));
            assert!(
                issues.contains(&"fbc-20303".to_string()),
                "The rule must reach version {}: {issues:?}",
                crate::FBC_NAMESPACE_URLS[version]
            );
        }
    }

    #[test]
    fn the_core_attributes_the_element_permits_are_not_reported() {
        let issues = issues_of(&document_with_sub_glyphs(
            r#"metaid="m1" sboTerm="SBO:0000001""#,
        ));

        assert!(
            !issues.contains(&"layout-20813".to_string()),
            "The row permits the two core attributes: {issues:?}"
        );
    }

    #[test]
    fn the_formula_grammar_accepts_the_specifications_own_examples() {
        // The specification's section on the attribute lists these as formulas (`C10H12N5O13P3`,
        // `RCONH2` and `COX` are Hill-system and generic-symbol examples, `C2H4O2(CH2)n` is the
        // parenthesised group), and the corpus's passing documents use `AsC1` and `S20`.
        for formula in [
            "C10H12N5O13P3",
            "RCONH2",
            "COX",
            "C2H4O2(CH2)n",
            "AsC1",
            "S20",
            "H2O",
        ] {
            assert!(
                super::chemical_formula_is_valid(formula),
                "'{formula}' is a chemical formula."
            );
        }
    }

    #[test]
    fn the_formula_grammar_rejects_what_the_specification_calls_invalid() {
        // "Integer values, for example (…)2, and expressions such as (…)n-1 are considered invalid
        // chemical formula", and a symbol has to begin with a capital letter.
        for formula in [
            "(N2)4", "(N2)n-1", "H 2 O", "a0", "_H2O", "S2o1", "0", "asC1", "aS2o1", "", "()n",
            "(H2O)",
        ] {
            assert!(
                !super::chemical_formula_is_valid(formula),
                "'{formula}' is not a chemical formula."
            );
        }
    }

    #[test]
    fn every_row_names_a_registered_rule_of_its_package() {
        // A row is data, so the two things it can get wrong are its id (an id the crate cannot
        // report would panic at the first document that reaches it) and its package (a row whose id
        // does not start with the package's name would misreport under another package's rule).
        for rule in super::PACKAGE_ATTRIBUTE_RULES {
            assert!(
                RuleSet::CORE.get(rule.id).is_some(),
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
        for rule in super::PACKAGE_ATTRIBUTE_RULES {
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
    /// The count is 108 rows over 103 rules, because a class of the specification can be several
    /// element names: the two reference elements of the multi package (`speciesReference` and
    /// `modifierSpeciesReference`) share its one rule `multi-21701`, and the five `<point>`s of the
    /// Layout package (`position`, `start`, `end`, `basePoint1`, `basePoint2`) share `layout-21203`.
    /// Both are one rule the table can only reach one element name at a time.
    #[test]
    fn the_table_size_is_the_measured_one() {
        assert_eq!(
            super::PACKAGE_ATTRIBUTE_RULES.len(),
            108,
            "A row was added to or dropped from the attribute-rule table."
        );
    }

    /// The comp and Required Elements rows fire on one document each: every element the rows name
    /// carries an attribute its package does not permit.
    ///
    /// The rows of the other packages are pinned where their elements live - the `multi`, `arrays`,
    /// `distrib` and `dyn` test modules keep a firing document per rule, and the corpus has a case
    /// for every Layout, FBC and Groups row - but the comp module checks content models and
    /// resolution rather than attribute sets, and `req` pins its two item rules elsewhere, so the
    /// rows of the two packages that no other test exercises fire here.
    #[test]
    fn the_comp_and_req_rows_fire_on_a_planted_attribute() {
        let reports_of = |document: &str| {
            Sbml::read_str(document)
                .expect("The test document is well formed.")
                .validate()
                .expect("The tests register no cancellation trigger.")
                .into_iter()
                .map(|issue| issue.rule())
                .collect::<Vec<_>>()
        };
        for &(document, expected) in COMP_AND_REQ_FIRING_DOCUMENTS {
            let reported = reports_of(document);
            for rule in expected {
                assert_eq!(
                    reported.iter().filter(|it| *it == rule).count(),
                    1,
                    "`{rule}` on the document\n{document}"
                );
            }
        }
    }

    /// One document per package for the firing test above: the rules each document's planted
    /// attributes must fire, once each.
    const COMP_AND_REQ_FIRING_DOCUMENTS: &[(&str, &[&str])] = &[
        // The comp rows: one planted `comp:bogus` on every element the rows name.
        (
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                 xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                 level="3" version="1" comp:required="true">
               <comp:listOfModelDefinitions comp:bogus="x">
                 <comp:modelDefinition id="d"/>
               </comp:listOfModelDefinitions>
               <comp:listOfExternalModelDefinitions comp:bogus="x">
                 <comp:externalModelDefinition comp:id="e" comp:source="d.xml" comp:bogus="x"/>
               </comp:listOfExternalModelDefinitions>
               <model id="m">
                 <comp:listOfSubmodels comp:bogus="x">
                   <comp:submodel comp:id="s" comp:modelRef="d" comp:bogus="x">
                     <comp:listOfDeletions comp:bogus="x">
                       <comp:deletion comp:id="dd" comp:portRef="p" comp:bogus="x"/>
                     </comp:listOfDeletions>
                   </comp:submodel>
                 </comp:listOfSubmodels>
                 <comp:listOfPorts comp:bogus="x">
                   <comp:port comp:id="p" comp:idRef="m" comp:bogus="x">
                     <comp:sBaseRef comp:portRef="p" comp:bogus="x"/>
                   </comp:port>
                 </comp:listOfPorts>
                 <listOfSpecies>
                   <species id="sp" compartment="c" constant="false" hasOnlySubstanceUnits="false"
                            boundaryCondition="false">
                     <comp:listOfReplacedElements comp:bogus="x">
                       <comp:replacedElement comp:submodelRef="s" comp:idRef="sp" comp:bogus="x"/>
                     </comp:listOfReplacedElements>
                     <comp:replacedBy comp:submodelRef="s" comp:idRef="sp" comp:bogus="x"/>
                   </species>
                 </listOfSpecies>
               </model>
             </sbml>"#,
            &[
                "comp-20103",
                "comp-20209",
                "comp-20210",
                "comp-20303",
                "comp-20505",
                "comp-20506",
                "comp-20606",
                "comp-20607",
                "comp-20713",
                "comp-20803",
                "comp-20903",
                "comp-21003",
                "comp-21103",
            ],
        ),
        // The one Required Elements row: a planted `req:bogus` on the list the rule is about.
        (
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                 xmlns:req="http://www.sbml.org/sbml/level3/version1/req/version1"
                 level="3" version="1" req:required="false">
               <model id="m">
                 <listOfSpecies>
                   <species id="s" compartment="c" constant="false" hasOnlySubstanceUnits="false"
                            boundaryCondition="false">
                     <req:listOfChangedMaths req:bogus="x">
                       <req:changedMath req:id="cm" req:viableWithoutChange="true"
                                        req:changedBy="http://www.sbml.org/sbml/level3/version1/distrib/version1"/>
                     </req:listOfChangedMaths>
                   </species>
                 </listOfSpecies>
               </model>
             </sbml>"#,
            &["req-20103"],
        ),
    ];
}
