//! The package rules that constrain the *value* of an attribute, one row per rule and attribute.
//!
//! A package states a data type (or a range, or an enumeration) for the attributes it defines, and
//! this module is where those rules live as data: one row per rule and attribute, with the
//! constraint the rule states and the specification's sentence for it, evaluated **once per
//! element** by [`crate::validation::validate_package_rules`], which visits each element of the
//! document once.
//!
//! ## Why the row carries the constraint instead of reading the attribute
//!
//! The element tables name a type for most of these attributes, and the type check reads each of
//! them, so it is tempting to let that read be the detection. It cannot be, for two measured
//! reasons:
//!
//!  * the read of an identifier type does not fail. `SId::try_get` and `MetaId::try_get` map a
//!    value that does not parse to `Ok(None)`, the same answer as an absent attribute, so the typed
//!    read of `fbc:id="1bad"`, `qual:id="1bad"` or `comp:modelRef="1bad"` reports nothing at all
//!    (`src/core/sbase.rs`, `try_get` of `SId` and of `MetaId`);
//!  * the type check does not reach every element. It walks the object model, and the walk's table
//!    holds no view of a comp element, so a comp element is never type-checked: a
//!    `<submodel comp:modelRef="1bad" comp:timeConversionFactor="2also">` reports `comp-20615`
//!    (which reads the raw attribute) and no data-type report and no `SANITY_CHECK`.
//!
//! A row therefore states the syntax the rule requires, and the pass applies it to the value in the
//! attribute, whether or not any accessor reads that attribute. Where a row fires, the type check
//! stops reporting its own `SANITY_CHECK` for the attribute: one mistake, one report, under the
//! specification's id (see `crate::core::validation::type_check`).
//!
//! Two rules can constrain the same attribute where the specification states the type and the range
//! separately (`qual-20306` "must be of the data type integer" and `qual-20312` "must not be
//! negative" on `qual:initialLevel`). They are two rows, and the constraint decides which one a value
//! violates: a value that is not an integer violates the type row, a well-formed negative integer the
//! range row, and a well-formed value neither.
//!
//! ## What a row does not cover
//!
//! A rule that constrains an attribute of *any* element (`comp-10304` is about `comp:id`, which four
//! elements carry) is one row whose [`elements`](AttributeValueRule::elements) list names the
//! elements the element tables describe; the rule is counted once, not once per element. The
//! deprecated `sbaseRef` spelling of the comp element has no element-table rows and therefore no
//! rows here either (see `crate::comp`).
//!
//! ## Which versions of a package a row reaches
//!
//! A package states the same rules in every version of itself, and its appendix says so where it
//! does not: a version that drops a rule heads the rule with a sentence saying it does not apply to
//! that version. This table therefore states each rule **once** and lets the *document's own*
//! version decide whether it applies:
//!
//!  * a row reaches every published version of its package, whatever namespace URL the document
//!    writes the attribute in (a document that binds FBC Version 1 keeps `fbc:type` in the Version 1
//!    URL and is still bound by the rule);
//!  * except a rule the document's own version leaves out. comp Version 2 removes six rules and
//!    Flux Balance Constraints Version 3 retires four, and
//!    [`crate::constants::packages::is_withdrawn`] is that table: reporting a withdrawn rule would
//!    name a rule the document's own specification does not state.
//!
//! [`AttributeValueRule::package`] names the version whose text the row quotes, and that matters in
//! one case: a rule only a *later* version states reaches that version alone, because the earlier
//! versions state the same constraint in a rule of their own. `fbc-20304` ("the attribute
//! `fbc:charge` on a Species must have a value of data type double") is Flux Balance Constraints
//! **Version 3**'s sentence, and Version 1 and Version 2 state the constraint as data type
//! *integer* (`fbc-20302`, which Version 3 retires). The crate checks the Version 3 sentence only,
//! so `fbc-20302` has no row and a Version 1 or Version 2 document gets no report for a `fbc:charge`
//! that is not an integer.

use crate::constants::namespaces::{
    separate_prefix_name, Namespace, NS_ARRAYS, NS_COMP, NS_DISTRIB, NS_DYN, NS_FBC, NS_GROUPS,
    NS_LAYOUT, NS_MULTI, NS_QUAL, NS_REQ, URL_PACKAGE_FBC_V3,
};
use crate::core::validation::{
    matches_sid_pattern, matches_unit_sid_pattern, matches_xml_id_pattern,
};
use crate::xml::XmlElement;
use crate::SbmlIssue;

/// The constraint a rule states about an attribute's value.
///
/// [`satisfies`] answers "does the value stay inside what this rule allows", so the rows of one
/// attribute partition the values between them: a value that is not an integer at all belongs to the
/// type row and to no other.
pub(crate) enum ValueConstraint {
    /// The value must be an integer.
    Integer,
    /// The value must be an integer that is not negative: `0`, `1`, `2` and up.
    ///
    /// This is the constraint the four "non-negative integer" rows need (the two `multi:occur` rows
    /// and the two `arrays:arrayDimension` ones), and it is narrower than
    /// [`ValueConstraint::Integer`] on purpose. XML Schema's `positiveInteger` starts at `1`, and the
    /// bound of `1` stays unchecked because the package's own pass documents write `multi:occur="0"`
    /// (nine of them, ten occurrences; the command is in the `multi` module documentation). The sign
    /// is checked, because no document of the specification writes a negative one and a negative
    /// occurrence count is not a state a model can have.
    UnsignedInteger,
    /// The value must be an integer and negative. This is how the specification's "must not be
    /// negative" rule is expressed: the literal values the rule forbids are the negative integers.
    NegativeInteger,
    /// The value must be a floating point number.
    ///
    /// The check trims surrounding whitespace before parsing with Rust's `f64` parser. It accepts
    /// the XML Schema literals `INF`, `-INF` and `NaN`, along with Rust spellings such as `inf`.
    Double,
    /// The value must be a boolean: `true`, `false`, `1` or `0`.
    ///
    /// XML Schema's `boolean` admits the four literals, and this crate's reader accepts all four
    /// ([`XmlPropertyType`](crate::xml::XmlPropertyType) for `bool`), so a checker that accepted only
    /// the two spellings would report a document that the library itself reads without complaint.
    /// `true` and `false` are what the crate writes.
    Boolean,
    /// The value must be `true`, and a value that is not a boolean at all is left to the rule that
    /// states the data type.
    ///
    /// The partition is the one [`ValueConstraint::NegativeInteger`] makes and for the same reason:
    /// a rule that says "must be set to `true`" is about a well-formed boolean, and a document that
    /// writes `2` violates the type rule rather than this one. Reporting both would report one
    /// mistake twice, which the specification's own validator does not do either.
    BooleanTrue,
    /// The value must be `false`, and a value that is not a boolean at all is left to the rule that
    /// states the data type.
    ///
    /// The mirror image of [`ValueConstraint::BooleanTrue`], and the same partition: the rule of a
    /// package's `required` attribute that says "must be set to `false`" is about a well-formed
    /// boolean, and the data-type rule reports the values that are not booleans at all. The two
    /// values that break this constraint are therefore `true` and `1`, and a document that writes
    /// `groups:required="-3.4"` is reported under `groups-20102` only (the corpus's
    /// `groups-20102-fail-01-01` and `groups-20103-fail-01-01` are the two cases).
    BooleanFalse,
    /// The value must be one of these literals, lower-cased before the comparison.
    OneOf(&'static [&'static str]),
    /// The value must be an SBML `SId`: a letter or underscore followed by letters, digits and
    /// underscores (`matches_sid_pattern`).
    ///
    /// This is the constraint that a typed read cannot supply, which is why it is here: the read of
    /// an [`SId`](crate::core::SId) answers `None` for a value that does not parse, so no accessor
    /// can tell an invalid identifier from an absent one.
    SId,
    /// The value must be an SBML `UnitSId`, which Level 3 defines as derived from `SId` (core
    /// specification, "Type `UnitSId`"), so the syntax is the one of [`ValueConstraint::SId`]:
    /// `matches_unit_sid_pattern` is that check, and core rule 10311 applies the same one.
    UnitSId,
    /// The value must be the URL of an SBML Level 3 package namespace, or a URL that is not an SBML
    /// URL at all.
    ///
    /// This is how rule `req-20204` is expressed: "The value of the `req:changedBy` attribute on a
    /// ChangedMath object must reference the URI of an SBML Level 3 Version 1 package namespace, or the
    /// URI of a custom annotation namespace." The second half admits any URL, because a custom
    /// annotation namespace is by definition one no specification defines, so the checkable half is
    /// the first: an SBML URL that is not shaped like a package namespace is a violation. The core
    /// namespace is the case the rule exists for (it is an SBML namespace, and it is not a package),
    /// and a package namespace of a package this crate does not model is accepted, because the shape
    /// is what the rule states and the table is not the whole of the standard.
    PackageNamespaceUrl,
    /// The value must be an XML 1.0 `ID`, the type of a `metaid` (`matches_xml_id_pattern`).
    ///
    /// The read of a [`MetaId`](crate::core::MetaId) answers `None` for a value that does not parse,
    /// so this too is a syntax the typed read cannot report.
    MetaId,
}

/// One specification rule about the value of an attribute.
pub(crate) struct AttributeValueRule {
    /// The elements the rule is about, by tag name.
    ///
    /// A rule of the form "the value of a `comp:id` attribute must be an `SId`" is about every
    /// element that carries the attribute, so it is one row that names them all: the rule is counted
    /// once, and its sentence and its constraint are written once.
    pub(crate) elements: &'static [&'static str],
    /// The attribute, spelled with the package's conventional prefix (`qual:maxLevel`).
    pub(crate) attribute: &'static str,
    /// The package namespace the row's attribute lives in, as `(prefix, URL)`.
    ///
    /// The URL is the one whose specification states the rule. A rule reaches *every published
    /// version* of its package - a document that writes `fbc:type` in the Version 1 URL is checked
    /// by the row whose sentence is Version 2's - so the URL is not a filter on the document: it
    /// names the text the row quotes, and a row that quotes a version this crate does not model
    /// reaches that version alone (see `rule_applies`). Every row but `fbc-20304` names the version
    /// this crate writes with ([`NS_FBC`], [`NS_QUAL`], …).
    pub(crate) package: Namespace,
    /// The specification rule.
    pub(crate) rule: &'static str,
    /// The specification's sentence for the rule, adopted as the head of the message.
    pub(crate) requirement: &'static str,
    /// What the rule requires of the value.
    pub(crate) constraint: ValueConstraint,
}

/// Every attribute-value rule of the packages, one row per rule and attribute.
///
/// The rows outnumber the rules, because two `layout` rules cover three coordinate attributes each
/// and are written as three rows; both counts are stated, and the number of rows pinned, by the
/// table-size test of this module rather than repeated here.
pub(crate) const PACKAGE_VALUE_RULES: &[AttributeValueRule] = &[
    // comp, the data types of the attributes the package defines. The sentences are the ones of
    // comp Version 1 (`sbml-level-3/version-1/comp/spec/apdx-validation.tex`), the version whose
    // tables this crate describes. Four of them are about an attribute that several elements carry,
    // so one row names all of them (`comp-10304` is about `comp:id`, which the four elements with an
    // identifier carry) and the rule is counted once. The package's `comp:name` (`comp-10311`),
    // `comp:source` (`comp-20307`) and `comp:md5` (`comp-20309`) rules have no row: the first two
    // are `xs:string` and `xs:anyURI`, which no XML text violates, and the third is `xs:string`
    // too; see `crate::comp` for that count.
    AttributeValueRule {
        elements: &["externalModelDefinition", "submodel", "port", "deletion"],
        attribute: "comp:id",
        package: NS_COMP,
        rule: "comp-10304",
        requirement: "The value of a 'comp:id' attribute must always conform to the syntax of the \
                      SBML data type 'SId'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["replacedElement", "replacedBy"],
        attribute: "comp:submodelRef",
        package: NS_COMP,
        rule: "comp-10308",
        requirement: "The value of a 'comp:submodelRef' attribute on ReplacedElement and \
                      ReplacedBy objects must always conform to the syntax of the SBML data type \
                      'SId'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["replacedElement"],
        attribute: "comp:deletion",
        package: NS_COMP,
        rule: "comp-10309",
        requirement: "The value of a 'comp:deletion' attribute on a ReplacedElement object must \
                      always conform to the syntax of the SBML data type 'SId'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["replacedElement"],
        attribute: "comp:conversionFactor",
        package: NS_COMP,
        rule: "comp-10310",
        requirement: "The value of a 'comp:conversionFactor' attribute on a ReplacedElement \
                      object must always conform to the syntax of the SBML data type 'SId'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["externalModelDefinition"],
        attribute: "comp:modelRef",
        package: NS_COMP,
        rule: "comp-20308",
        requirement: "The value of a 'comp:modelRef' attribute on an ExternalModelDefinition \
                      object must always conform to the syntax of the SBML data type 'SId'.",
        constraint: ValueConstraint::SId,
    },
    // comp, rule comp-20202 (apdx-validation.tex, "General rules for the SBML container"): "The
    // value of attribute 'comp:required' on the <sbml> object must be of the data type boolean."
    AttributeValueRule {
        elements: &["sbml"],
        attribute: "comp:required",
        package: NS_COMP,
        rule: "comp-20202",
        requirement: "The value of the attribute 'comp:required' on the <sbml> object must be of \
                      the data type boolean.",
        constraint: ValueConstraint::Boolean,
    },
    // comp, rule comp-20212 (same section): "The value of attribute 'comp:required' on the <sbml>
    // object must be set to true." The SBML Editors removed rules comp-20203 and comp-20204 because
    // the interpretation of `required` changed, and kept this one, so the crate follows the released
    // text: a document that declares the package with `required="false"` violates it.
    AttributeValueRule {
        elements: &["sbml"],
        attribute: "comp:required",
        package: NS_COMP,
        rule: "comp-20212",
        requirement: "The value of the attribute 'comp:required' on the <sbml> object must be set \
                      to true.",
        constraint: ValueConstraint::BooleanTrue,
    },
    AttributeValueRule {
        elements: &["submodel"],
        attribute: "comp:modelRef",
        package: NS_COMP,
        rule: "comp-20608",
        requirement: "The value of a 'comp:modelRef' attribute on a Submodel object must always \
                      conform to the syntax of the SBML data type 'SId'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["submodel"],
        attribute: "comp:timeConversionFactor",
        package: NS_COMP,
        rule: "comp-20613",
        requirement: "The value of a 'comp:timeConversionFactor' attribute on a Submodel object \
                      must always conform to the syntax of the SBML data type 'SId'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["submodel"],
        attribute: "comp:extentConversionFactor",
        package: NS_COMP,
        rule: "comp-20614",
        requirement: "The value of a 'comp:extentConversionFactor' attribute on a Submodel object \
                      must always conform to the syntax of the SBML data type 'SId'.",
        constraint: ValueConstraint::SId,
    },
    // The four reference attributes are the ones an `SBaseRef` defines, so the rules are about
    // every class derived from it (`port`, `deletion`, `replacedElement`, `replacedBy`) as well.
    AttributeValueRule {
        elements: &["sBaseRef", "port", "deletion", "replacedElement", "replacedBy"],
        attribute: "comp:portRef",
        package: NS_COMP,
        rule: "comp-20706",
        requirement: "The value of a 'comp:portRef' attribute on an SBaseRef object must always \
                      conform to the syntax of the SBML data type 'SId'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["sBaseRef", "port", "deletion", "replacedElement", "replacedBy"],
        attribute: "comp:idRef",
        package: NS_COMP,
        rule: "comp-20707",
        requirement: "The value of a 'comp:idRef' attribute on an SBaseRef object must always \
                      conform to the syntax of the SBML data type 'SId'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["sBaseRef", "port", "deletion", "replacedElement", "replacedBy"],
        attribute: "comp:unitRef",
        package: NS_COMP,
        rule: "comp-20708",
        requirement: "The value of a 'comp:unitRef' attribute on an SBaseRef object must always \
                      conform to the syntax of the SBML data type 'UnitSId'.",
        constraint: ValueConstraint::UnitSId,
    },
    AttributeValueRule {
        elements: &["sBaseRef", "port", "deletion", "replacedElement", "replacedBy"],
        attribute: "comp:metaIdRef",
        package: NS_COMP,
        rule: "comp-20709",
        requirement: "The value of a 'comp:metaIdRef' attribute on an SBaseRef object must always \
                      conform to the syntax of the XML data type 'ID'.",
        constraint: ValueConstraint::MetaId,
    },
    //  The three `fbc:required` rows and `fbc-10302` are the rules about the attributes the root
    //  and the identifier-carrying classes state; the reach a row has is the one the module
    //  documentation states, and the `<sbml>` rows are about an attribute the element tables leave
    //  to the namespace-declaration rules (see the `sbml` row of `ALLOWED_ATTRIBUTES`).
    AttributeValueRule {
        elements: &[
            "objective",
            "fluxObjective",
            "fluxBound",
            "geneProduct",
            "userDefinedConstraint",
            "userDefinedConstraintComponent",
        ],
        attribute: "fbc:id",
        package: NS_FBC,
        rule: "fbc-10302",
        requirement: "The value of a 'fbc:id' attribute must always conform to the syntax of the SBML data type 'SId'.",
        constraint: ValueConstraint::SId,
    },
    //  The two `<sbml>` rows: `fbc-20101` (the attribute must be there at all) is the document
    //  pass's, because a row answers only about a value the document writes; these two are about
    //  the value it writes. The partition of `fbc-20103` is the one `ValueConstraint::BooleanFalse`
    //  documents: a value that is not a boolean at all belongs to `fbc-20102`.
    AttributeValueRule {
        elements: &["sbml"],
        attribute: "fbc:required",
        package: NS_FBC,
        rule: "fbc-20102",
        requirement: "The value of attribute 'fbc:required' on the SBML object must be of data type boolean.",
        constraint: ValueConstraint::Boolean,
    },
    AttributeValueRule {
        elements: &["sbml"],
        attribute: "fbc:required",
        package: NS_FBC,
        rule: "fbc-20103",
        requirement: "The value of attribute 'fbc:required' on the SBML object must be set to false.",
        constraint: ValueConstraint::BooleanFalse,
    },
    AttributeValueRule {
        elements: &["listOfObjectives"],
        attribute: "fbc:activeObjective",
        package: NS_FBC,
        rule: "fbc-20207",
        requirement: "The value of attribute 'fbc:activeObjective' on the <listOfObjectives> object must be of the data type SIdRef.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["model"],
        attribute: "fbc:strict",
        package: NS_FBC,
        rule: "fbc-20210",
        requirement: "The attribute 'fbc:strict' on the <model> object must have a value of data type Boolean.",
        constraint: ValueConstraint::Boolean,
    },
    AttributeValueRule {
        elements: &["objective"],
        attribute: "fbc:type",
        package: NS_FBC,
        rule: "fbc-20505",
        requirement: "The attribute 'fbc:type' on an <objective> object must be of the data type FbcType and thus its value must be one of 'minimize' or 'maximize'.",
        constraint: ValueConstraint::OneOf(&["minimize", "maximize"]),
    },
    AttributeValueRule {
        elements: &["fluxObjective"],
        attribute: "fbc:reaction",
        package: NS_FBC,
        rule: "fbc-20605",
        requirement: "The value of the attribute 'fbc:reaction' of a <fluxObjective> object must conform to the syntax of the SBML data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["fluxObjective"],
        attribute: "fbc:coefficient",
        package: NS_FBC,
        rule: "fbc-20607",
        requirement: "The value of the attribute 'fbc:coefficient' of a <fluxObjective> object must conform to the syntax of the SBML data type 'double'.",
        constraint: ValueConstraint::Double,
    },
    //  The enumeration of `fbc:variableType`, and the one rule that reads two attributes of a
    //  flux objective besides `fbc-20608`: `fbc-20650` ("if `fbc:reaction2` is defined,
    //  `fbc:variableType` must have the value quadratic") is a row's worth of condition on one
    //  attribute and a read of another, so it lives in the package's document pass instead
    //  (`crate::constraint::validation`), next to `fbc-20608`.
    AttributeValueRule {
        elements: &["fluxObjective"],
        attribute: "fbc:variableType",
        package: NS_FBC,
        rule: "fbc-20609",
        requirement: "The value of the attribute 'fbc:variableType' of a <fluxObjective> object must conform to the syntax of the SBML data type FbcVariableType and may only take on the allowed values: 'linear' or 'quadratic'.",
        constraint: ValueConstraint::OneOf(&["linear", "quadratic"]),
    },
    // Rule `fbc-20703` is the data type of one bound of a reaction: "The attribute
    // 'fbc:lowerFluxBound' of a Reaction must be of the data type SIdRef." The `SIdRef` lexical
    // space is the `SId` one (`matches_sid_pattern`), which is why the row is here and not in
    // `ATTRIBUTE_TYPE_RULES`: the typed read of an `SId` answers `None` for a value that does not
    // parse, so no accessor can tell `fbc:lowerFluxBound="64"` from an absent attribute, and the
    // corpus's `fbc-20703-fail-01-01-fbc-20705` and `-01-02-fbc-20705` are exactly that value.
    //
    // The *upper* bound states the same constraint in its own rule, `fbc-20704` ("The attribute
    // 'fbc:upperFluxBound' ... must be of the data type SIdRef"), which is the row below; the
    // corpus's `fbc-20704` directory holds the two documents that expect it, and they expect the
    // reference rule (`fbc-20706`) beside it, which the reaction's own check reports.
    AttributeValueRule {
        elements: &["reaction"],
        attribute: "fbc:lowerFluxBound",
        package: NS_FBC,
        rule: "fbc-20703",
        requirement: "The attribute 'fbc:lowerFluxBound' of a <reaction> must be of the data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["reaction"],
        attribute: "fbc:upperFluxBound",
        package: NS_FBC,
        rule: "fbc-20704",
        requirement: "The attribute 'fbc:upperFluxBound' of a <reaction> must be of the data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    // The one row of this table that names a package version other than the one the crate writes
    // with, and the reason is in the rule: `fbc-20304` ("The attribute 'fbc:charge' on a Species
    // must have a value of data type double", Version 3 appendix) is stated by Flux Balance
    // Constraints **Version 3**, while Version 1 and Version 2 state the *integer* rule instead
    // (`fbc-20302`, whose Version 3 appendix entry says "This validation rule does not apply in Flux
    // Balance Constraints Version~3"). `NS_FBC` is the Version 2 URL, so a row that named it would
    // be quoting a Version 3 sentence under a namespace whose appendix does not state it - and it
    // would report the wrong rule for a Version 2 document, where a value such as `2.5` is an
    // integer violation rather than a double one. The row names `URL_PACKAGE_FBC_V3`, so it
    // applies to the documents that bind Version 3 and to no other; see the module documentation
    // for the reach a row has.
    AttributeValueRule {
        elements: &["species"],
        attribute: "fbc:charge",
        package: ("fbc", URL_PACKAGE_FBC_V3),
        rule: "fbc-20304",
        requirement: "The attribute 'fbc:charge' on a Species must have a value of data type double.",
        constraint: ValueConstraint::Double,
    },
    //  The two identifier rules of the gene-product classes. `fbc-20804` and `fbc-20904` are the
    //  classes' own `fbc:id` rule, and `fbc-20904` states one more thing the suite and the
    //  reference implementation agree on and the Version 3 appendix does not: the syntax of the
    //  `fbc:geneProduct` reference itself. The appendix's sentence for `fbc-20904` is "The
    //  attribute `fbc:id` on a `GeneProductRef` must be of the data type `SId`", but the corpus's
    //  one document for the rule (`fbc-20904-fail-01-01-fbc-20908`, a Version 2 document) writes a
    //  well-formed `fbc:id` and a malformed `fbc:geneProduct="64"`, and expects both
    //  `fbc-20904` and `fbc-20908`; libSBML reports the same two for all three published versions
    //  (for a malformed `fbc:id` it answers with the core rule 10310 instead, which is no
    //  document's expectation). The suite is the published expectation and the reference
    //  implementation agrees with it, so the row states the reference's syntax; a document that
    //  writes a malformed `fbc:id` on a `geneProductRef` keeps the report the type check gives it
    //  (an `SId` row with no value rule behind it is the library's `SANITY_CHECK`), and the
    //  appendix's reading of the number is recorded in `open-rules.md`.
    AttributeValueRule {
        elements: &["geneProductAssociation"],
        attribute: "fbc:id",
        package: NS_FBC,
        rule: "fbc-20804",
        requirement: "The attribute 'fbc:id' on a <geneProductAssociation> must be of the data type SId.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["geneProductRef"],
        attribute: "fbc:geneProduct",
        package: NS_FBC,
        rule: "fbc-20904",
        requirement: "The value of the attribute 'fbc:geneProduct' of a <geneProductRef> object must conform to the syntax of the SBML data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    // Layout: the rule names a `<point>` element, and the schema has five of them (`Point` is the
    // abstract class of the three coordinate attributes). The rows named `point`, an element that
    // does not exist, so no document could violate them: a `<layout:position layout:x="sarah">`
    // reported nothing.
    AttributeValueRule {
        elements: &["position", "start", "end", "basePoint1", "basePoint2"],
        attribute: "layout:x",
        package: NS_LAYOUT,
        rule: "layout-21204",
        requirement: "The attributes 'layout:x', 'layout:y' and 'layout:z' of a <point> element must be of the data type 'double'.",
        constraint: ValueConstraint::Double,
    },
    AttributeValueRule {
        elements: &["position", "start", "end", "basePoint1", "basePoint2"],
        attribute: "layout:y",
        package: NS_LAYOUT,
        rule: "layout-21204",
        requirement: "The attributes 'layout:x', 'layout:y' and 'layout:z' of a <point> element must be of the data type 'double'.",
        constraint: ValueConstraint::Double,
    },
    AttributeValueRule {
        elements: &["position", "start", "end", "basePoint1", "basePoint2"],
        attribute: "layout:z",
        package: NS_LAYOUT,
        rule: "layout-21204",
        requirement: "The attributes 'layout:x', 'layout:y' and 'layout:z' of a <point> element must be of the data type 'double'.",
        constraint: ValueConstraint::Double,
    },
    AttributeValueRule {
        elements: &["dimensions"],
        attribute: "layout:width",
        package: NS_LAYOUT,
        rule: "layout-21704",
        requirement: "The attributes 'layout:width', 'layout:height' and 'layout:depth' of a <dimensions> element must be of the data type 'double'.",
        constraint: ValueConstraint::Double,
    },
    AttributeValueRule {
        elements: &["dimensions"],
        attribute: "layout:height",
        package: NS_LAYOUT,
        rule: "layout-21704",
        requirement: "The attributes 'layout:width', 'layout:height' and 'layout:depth' of a <dimensions> element must be of the data type 'double'.",
        constraint: ValueConstraint::Double,
    },
    AttributeValueRule {
        elements: &["dimensions"],
        attribute: "layout:depth",
        package: NS_LAYOUT,
        rule: "layout-21704",
        requirement: "The attributes 'layout:width', 'layout:height' and 'layout:depth' of a <dimensions> element must be of the data type 'double'.",
        constraint: ValueConstraint::Double,
    },
    //  `layout-10302` is the syntax half of the package's identifier rule: every element that
    //  carries a `layout:id` writes an SId there. The row names the ten classes the rule takes
    //  into the identifier union, plus the five names of the point class, which carry an optional
    //  `layout:id` (rule `layout-21203`); the typed read of `layout:id` answers `None` for a value
    //  that does not parse, which is why the row exists (see the module documentation).
    AttributeValueRule {
        elements: &[
            "layout",
            "boundingBox",
            "position",
            "start",
            "end",
            "basePoint1",
            "basePoint2",
            "graphicalObject",
            "compartmentGlyph",
            "generalGlyph",
            "reactionGlyph",
            "referenceGlyph",
            "speciesGlyph",
            "speciesReferenceGlyph",
            "textGlyph",
        ],
        attribute: "layout:id",
        package: NS_LAYOUT,
        rule: "layout-10302",
        requirement: "The value of the layout:id attribute must always conform to the syntax of the SBML data type SId.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["compartmentGlyph"],
        attribute: "layout:order",
        package: NS_LAYOUT,
        rule: "layout-20510",
        requirement: "The attribute 'layout:order' of a CompartmentGlyph must be of the data type 'double'.",
        constraint: ValueConstraint::Double,
    },
    AttributeValueRule {
        elements: &["speciesReferenceGlyph"],
        attribute: "layout:role",
        package: NS_LAYOUT,
        rule: "layout-21012",
        requirement: "The attribute 'layout:role' of a SpeciesReferenceGlyph must be of the data type 'SpeciesReferenceRole', i.e. it must have one of the following values: substrate, product, sidesubstrate, sideproduct, modifier, activator, inhibitor or undefined.",
        constraint: ValueConstraint::OneOf(&[
            "substrate",
            "product",
            "sidesubstrate",
            "sideproduct",
            "modifier",
            "activator",
            "inhibitor",
            "undefined",
        ]),
    },
    //  The two `<sbml>` rows of the Layout package: `layout-20101` (the attribute must be there
    //  at all) is the document pass's, because a row answers only about a value the document
    //  writes; these two are about the value it writes. The partition of `layout-20103` is the one
    //  `ValueConstraint::BooleanFalse` documents: a value that is not a boolean at all belongs to
    //  `layout-20102`.
    AttributeValueRule {
        elements: &["sbml"],
        attribute: "layout:required",
        package: NS_LAYOUT,
        rule: "layout-20102",
        requirement: "The value of attribute 'layout:required' on the SBML object must be of the data type boolean.",
        constraint: ValueConstraint::Boolean,
    },
    AttributeValueRule {
        elements: &["sbml"],
        attribute: "layout:required",
        package: NS_LAYOUT,
        rule: "layout-20103",
        requirement: "The value of attribute 'layout:required' on the SBML object must be set to false.",
        constraint: ValueConstraint::BooleanFalse,
    },
    //  The `<sbml>` row of the Qualitative Models package: `qual-20101` (the attribute must be
    //  there at all) and `qual-20103` (the value the model asks for when it has a transition) are
    //  the document pass's, because a row answers only about a value the document writes and a
    //  row cannot see the model; this one is about the value it writes.
    AttributeValueRule {
        elements: &["sbml"],
        attribute: "qual:required",
        package: NS_QUAL,
        rule: "qual-20102",
        requirement: "The value of attribute 'qual:required' on the SBML object must be of the data type boolean.",
        constraint: ValueConstraint::Boolean,
    },
    AttributeValueRule {
        elements: &["qualitativeSpecies"],
        attribute: "qual:constant",
        package: NS_QUAL,
        rule: "qual-20304",
        requirement: "The attribute 'qual:constant' in <qualitativeSpecies> must be of the data type Boolean.",
        constraint: ValueConstraint::Boolean,
    },
    AttributeValueRule {
        elements: &["qualitativeSpecies"],
        attribute: "qual:initialLevel",
        package: NS_QUAL,
        rule: "qual-20306",
        requirement: "The attribute 'qual:initialLevel' in <qualitativeSpecies> must be of the data type integer.",
        constraint: ValueConstraint::Integer,
    },
    AttributeValueRule {
        elements: &["qualitativeSpecies"],
        attribute: "qual:initialLevel",
        package: NS_QUAL,
        rule: "qual-20312",
        requirement: "The attribute 'qual:initialLevel' in <qualitativeSpecies> must not be negative.",
        constraint: ValueConstraint::NegativeInteger,
    },
    AttributeValueRule {
        elements: &["qualitativeSpecies"],
        attribute: "qual:maxLevel",
        package: NS_QUAL,
        rule: "qual-20307",
        requirement: "The attribute 'qual:maxLevel' in <qualitativeSpecies> must be of the data type integer.",
        constraint: ValueConstraint::Integer,
    },
    AttributeValueRule {
        elements: &["qualitativeSpecies"],
        attribute: "qual:maxLevel",
        package: NS_QUAL,
        rule: "qual-20313",
        requirement: "The attribute 'qual:maxLevel' in <qualitativeSpecies> must not be negative.",
        constraint: ValueConstraint::NegativeInteger,
    },
    // The three enumerations of the package. The crate's own `Sign`, `TransitionInputEffect` and
    // `TransitionOutputEffect` types match the specification's value spaces exactly, and the type
    // check could read them, but a value that does not parse has no rule to be reported under until
    // the row below exists: the type check would report its own lint.
    AttributeValueRule {
        elements: &["input"],
        attribute: "qual:sign",
        package: NS_QUAL,
        rule: "qual-20505",
        requirement: "The value of the attribute 'qual:sign' of an Input object must conform to the \
                      syntax of the SBML data type 'sign' and may only take on the allowed values of \
                      'sign' defined in SBML; that is, the value must be one of the following: \
                      'positive', 'negative', 'dual' or 'unknown'.",
        constraint: ValueConstraint::OneOf(&["positive", "negative", "dual", "unknown"]),
    },
    AttributeValueRule {
        elements: &["input"],
        attribute: "qual:transitionEffect",
        package: NS_QUAL,
        rule: "qual-20506",
        requirement: "The value of the attribute 'qual:transitionEffect' of an Input object must \
                      conform to the syntax of the SBML data type 'transitionInputEffect' and may \
                      only take on the allowed values of 'transitionInputEffect' defined in SBML; \
                      that is, the value must be one of the following: 'none' or 'consumption'.",
        constraint: ValueConstraint::OneOf(&["none", "consumption"]),
    },
    AttributeValueRule {
        elements: &["output"],
        attribute: "qual:transitionEffect",
        package: NS_QUAL,
        rule: "qual-20605",
        requirement: "The value of the attribute 'qual:transitionEffect' of an Output object must \
                      conform to the syntax of the SBML data type 'transitionOutputEffect' and may \
                      only take on the allowed values of 'transitionOutputEffect' defined in SBML; \
                      that is, the value must be one of the following: 'production' or \
                      'assignmentLevel'.",
        constraint: ValueConstraint::OneOf(&["production", "assignmentlevel"]),
    },
    AttributeValueRule {
        elements: &["input"],
        attribute: "qual:thresholdLevel",
        package: NS_QUAL,
        rule: "qual-20507",
        requirement: "The attribute 'qual:thresholdLevel' in <input> must be of the data type integer.",
        constraint: ValueConstraint::Integer,
    },
    AttributeValueRule {
        elements: &["input"],
        attribute: "qual:thresholdLevel",
        package: NS_QUAL,
        rule: "qual-20510",
        requirement: "The attribute 'qual:thresholdLevel' in <input> must not be negative.",
        constraint: ValueConstraint::NegativeInteger,
    },
    AttributeValueRule {
        elements: &["output"],
        attribute: "qual:outputLevel",
        package: NS_QUAL,
        rule: "qual-20606",
        requirement: "The attribute 'qual:outputLevel' in <output> must be of the data type integer.",
        constraint: ValueConstraint::Integer,
    },
    AttributeValueRule {
        elements: &["output"],
        attribute: "qual:outputLevel",
        package: NS_QUAL,
        rule: "qual-20610",
        requirement: "The attribute 'qual:outputLevel' in <output> must not be negative.",
        constraint: ValueConstraint::NegativeInteger,
    },
    AttributeValueRule {
        elements: &["defaultTerm"],
        attribute: "qual:resultLevel",
        package: NS_QUAL,
        rule: "qual-20704",
        requirement: "The attribute 'qual:resultLevel' in <defaultTerm> must be of the data type integer.",
        constraint: ValueConstraint::Integer,
    },
    AttributeValueRule {
        elements: &["defaultTerm"],
        attribute: "qual:resultLevel",
        package: NS_QUAL,
        rule: "qual-20705",
        requirement: "The attribute 'qual:resultLevel' in <defaultTerm> must not be negative.",
        constraint: ValueConstraint::NegativeInteger,
    },
    AttributeValueRule {
        elements: &["functionTerm"],
        attribute: "qual:resultLevel",
        package: NS_QUAL,
        rule: "qual-20805",
        requirement: "The attribute 'qual:resultLevel' in <functionTerm> must be of the data type integer.",
        constraint: ValueConstraint::Integer,
    },
    AttributeValueRule {
        elements: &["functionTerm"],
        attribute: "qual:resultLevel",
        package: NS_QUAL,
        rule: "qual-20806",
        requirement: "The attribute 'qual:resultLevel' in <functionTerm> must not be negative.",
        constraint: ValueConstraint::NegativeInteger,
    },
    // groups, rules about the attributes of the package. The sentences are the ones of the Groups
    // Version 1 appendix (`sbml-level-3/version-1/groups/specification/apdx-validation.tex`).
    // `groups-10302` is about `groups:id`, which three classes carry, so one row names all three
    // and the rule is counted once.
    AttributeValueRule {
        elements: &["group", "listOfMembers", "member"],
        attribute: "groups:id",
        package: NS_GROUPS,
        rule: "groups-10302",
        requirement: "The value of a 'groups:id' must conform to the syntax of the SBML data type \
                      'SId'.",
        constraint: ValueConstraint::SId,
    },
    // groups, rule groups-20102 (apdx-validation.tex, "Rules for the extended SBML class"): "The
    // value of attribute groups:required on the SBML object must be of data type boolean."
    AttributeValueRule {
        elements: &["sbml"],
        attribute: "groups:required",
        package: NS_GROUPS,
        rule: "groups-20102",
        requirement: "The value of attribute 'groups:required' on the <sbml> object must be of \
                      data type boolean.",
        constraint: ValueConstraint::Boolean,
    },
    // groups, rule groups-20103: "The value of attribute groups:required on the SBML object must be
    // set to false." The package cannot change the mathematics of a model, so a document that
    // declares it as required is wrong about its own content.
    AttributeValueRule {
        elements: &["sbml"],
        attribute: "groups:required",
        package: NS_GROUPS,
        rule: "groups-20103",
        requirement: "The value of attribute 'groups:required' on the <sbml> object must be set to \
                      false.",
        constraint: ValueConstraint::BooleanFalse,
    },
    // groups, rule groups-20305: "The value of the attribute groups:kind of a Group object must
    // conform to the syntax of SBML data type groupKind and may only take on the allowed values of
    // groupKind defined in SBML; that is, the value must be one of the following: 'classification',
    // 'partonomy' or 'collection'."
    AttributeValueRule {
        elements: &["group"],
        attribute: "groups:kind",
        package: NS_GROUPS,
        rule: "groups-20305",
        requirement: "The value of the attribute 'groups:kind' of a <group> object must be one of \
                      'classification', 'partonomy' and 'collection'.",
        constraint: ValueConstraint::OneOf(&["classification", "partonomy", "collection"]),
    },
    // groups, rule groups-20407: "The value of a groups:idRef attribute on Member objects must
    // conform to the syntax of the SBML data type SIdRef." The schema defines `SIdRef.simpleType`
    // as a restriction of `SId` (`RelaxNG/sbml-groups/sbml-groups.rng`, which references
    // `SIdRef.simpleType` of the core grammar), so the row uses the crate's `SId` matcher: the two
    // types have the same lexical space, and a second matcher would be a second implementation of
    // one syntax.
    AttributeValueRule {
        elements: &["member"],
        attribute: "groups:idRef",
        package: NS_GROUPS,
        rule: "groups-20407",
        requirement: "The value of the attribute 'groups:idRef' of a <member> object must conform \
                      to the syntax of the SBML data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    // groups, rule groups-20408: "The value of a groups:metaIdRef attribute on Member objects must
    // conform to the syntax of the SBML data type IDREF." The row uses the crate's XML `ID` matcher,
    // whose pattern is the XML 1.0 `Name` production: `ID` and `IDREF` share the lexical space of
    // `NCName`, which is `Name` without a colon, so the matcher accepts every value the type admits
    // and one shape it does not (a value with a colon). It therefore cannot report a valid
    // reference, which is the property a rule has to have; the under-check is a colon inside a
    // value, which no corpus document contains.
    AttributeValueRule {
        elements: &["member"],
        attribute: "groups:metaIdRef",
        package: NS_GROUPS,
        rule: "groups-20408",
        requirement: "The value of the attribute 'groups:metaIdRef' of a <member> object must \
                      conform to the syntax of the XML data type 'IDREF'.",
        constraint: ValueConstraint::MetaId,
    },
    // req, rules about the attributes of the package. The sentences are the ones of the Required
    // Elements appendix (`sbml-level-3/version-1/req/specification/apdx-validation.tex`), which is the
    // draft "Version 1 Release 0.5"; see `crate::req` for what that means for this crate.
    //
    // req, rule req-10103 (apdx-validation.tex, "General rules about the Required Elements package"):
    // "The value of attribute req:required on the SBML object must be set to false." The package
    // cannot change a model's mathematics, so a document that declares it as required is wrong about
    // its own content.
    AttributeValueRule {
        elements: &["sbml"],
        attribute: "req:required",
        package: NS_REQ,
        rule: "req-10103",
        requirement: "The value of attribute 'req:required' on the <sbml> object must be set to \
                      false.",
        constraint: ValueConstraint::BooleanFalse,
    },
    // req, rule req-10202: "The value of a req:id attribute must always conform to the syntax of the
    // SBML data type SId."
    AttributeValueRule {
        elements: &["changedMath"],
        attribute: "req:id",
        package: NS_REQ,
        rule: "req-10202",
        requirement: "The value of a 'req:id' attribute must always conform to the syntax of the \
                      SBML data type 'SId'.",
        constraint: ValueConstraint::SId,
    },
    // req, rule req-10205: "The value of a req:viableWithoutChange attribute must always conform to
    // the syntax of type boolean."
    AttributeValueRule {
        elements: &["changedMath"],
        attribute: "req:viableWithoutChange",
        package: NS_REQ,
        rule: "req-10205",
        requirement: "The value of a 'req:viableWithoutChange' attribute must always conform to the \
                      syntax of type boolean.",
        constraint: ValueConstraint::Boolean,
    },
    // req, rule req-20204: "The value of the req:changedBy attribute on a ChangedMath object must
    // reference the URI of an SBML Level 3 Version 1 package namespace, or the URI of a custom
    // annotation namespace." The second half admits any URL, so the constraint is the first half; see
    // [`ValueConstraint::PackageNamespaceUrl`].
    AttributeValueRule {
        elements: &["changedMath"],
        attribute: "req:changedBy",
        package: NS_REQ,
        rule: "req-20204",
        requirement: "The value of the 'req:changedBy' attribute on a <changedMath> object must \
                      reference the URI of an SBML Level 3 package namespace, or the URI of a custom \
                      annotation namespace.",
        constraint: ValueConstraint::PackageNamespaceUrl,
    },
    // multi package, the data types of the attributes the package defines. Every one of them is an
    // `SIdRef` (a restriction of `SId`) or an enumeration, and the specification states one rule per
    // attribute rather than one per type, so the rows are per rule: `multi-10311` to `multi-10329`
    // are nineteen rows, and three of the ids name the same attribute on a different element Class
    // (`multi:compartment` of a species type and of a compartment reference, `multi:component` of a
    // component index, of a species feature and of an outward binding site).
    AttributeValueRule {
        elements: &[
            "speciesType",
            "bindingSiteSpeciesType",
            "speciesFeatureType",
            "possibleSpeciesFeatureValue",
            "speciesTypeInstance",
            "speciesTypeComponentIndex",
            "inSpeciesTypeBond",
            "outwardBindingSite",
            "subListOfSpeciesFeatures",
            "speciesFeature",
            "compartmentReference",
            "speciesTypeComponentMapInProduct",
        ],
        attribute: "multi:id",
        package: NS_MULTI,
        rule: "multi-10302",
        requirement: "The value of a 'multi:id' attribute must always conform to the syntax of \
                      the SBML data type 'SId'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["speciesType"],
        attribute: "multi:compartment",
        package: NS_MULTI,
        rule: "multi-10311",
        requirement: "The value of a 'multi:compartment' attribute on SpeciesType objects must \
                      conform to the syntax of the SBML data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["possibleSpeciesFeatureValue"],
        attribute: "multi:numericValue",
        package: NS_MULTI,
        rule: "multi-10312",
        requirement: "The value of a 'multi:numericValue' attribute on PossibleSpeciesFeatureValue \
                      objects must conform to the syntax of the SBML data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["speciesTypeInstance"],
        attribute: "multi:speciesType",
        package: NS_MULTI,
        rule: "multi-10313",
        requirement: "The value of a 'multi:speciesType' attribute on SpeciesTypeInstance objects \
                      must conform to the syntax of the SBML data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["speciesTypeInstance"],
        attribute: "multi:compartmentReference",
        package: NS_MULTI,
        rule: "multi-10314",
        requirement: "The value of a 'multi:compartmentReference' attribute on SpeciesTypeInstance \
                      objects must conform to the syntax of the SBML data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["speciesTypeComponentIndex"],
        attribute: "multi:component",
        package: NS_MULTI,
        rule: "multi-10315",
        requirement: "The value of a 'multi:component' attribute on SpeciesTypeComponentIndex \
                      objects must conform to the syntax of the SBML data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["speciesTypeComponentIndex"],
        attribute: "multi:identifyingParent",
        package: NS_MULTI,
        rule: "multi-10316",
        requirement: "The value of a 'multi:identifyingParent' attribute on \
                      SpeciesTypeComponentIndex objects must conform to the syntax of the SBML data \
                      type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["inSpeciesTypeBond"],
        attribute: "multi:bindingSite1",
        package: NS_MULTI,
        rule: "multi-10317",
        requirement: "The value of a 'multi:bindingSite1' attribute on InSpeciesTypeBond objects \
                      must conform to the syntax of the SBML data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["inSpeciesTypeBond"],
        attribute: "multi:bindingSite2",
        package: NS_MULTI,
        rule: "multi-10318",
        requirement: "The value of a 'multi:bindingSite2' attribute on InSpeciesTypeBond objects \
                      must conform to the syntax of the SBML data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["species"],
        attribute: "multi:speciesType",
        package: NS_MULTI,
        rule: "multi-10319",
        requirement: "The value of a 'multi:speciesType' attribute on Species objects must conform \
                      to the syntax of the SBML data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["outwardBindingSite"],
        attribute: "multi:component",
        package: NS_MULTI,
        rule: "multi-10320",
        requirement: "The value of a 'multi:component' attribute on OutwardBindingSite objects \
                      must conform to the syntax of the SBML data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["speciesFeature"],
        attribute: "multi:speciesFeatureType",
        package: NS_MULTI,
        rule: "multi-10321",
        requirement: "The value of a 'multi:speciesFeatureType' attribute on SpeciesFeature \
                      objects must conform to the syntax of the SBML data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["speciesFeature"],
        attribute: "multi:component",
        package: NS_MULTI,
        rule: "multi-10322",
        requirement: "The value of a 'multi:component' attribute on SpeciesFeature objects must \
                      conform to the syntax of the SBML data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["speciesFeatureValue"],
        attribute: "multi:value",
        package: NS_MULTI,
        rule: "multi-10323",
        requirement: "The value of a 'multi:value' attribute on SpeciesFeatureValue objects must \
                      conform to the syntax of the SBML data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["speciesReference", "modifierSpeciesReference"],
        attribute: "multi:compartmentReference",
        package: NS_MULTI,
        rule: "multi-10324",
        requirement: "The value of a 'multi:compartmentReference' attribute on species reference \
                      objects must conform to the syntax of the SBML data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["speciesTypeComponentMapInProduct"],
        attribute: "multi:reactant",
        package: NS_MULTI,
        rule: "multi-10325",
        requirement: "The value of a 'multi:reactant' attribute on SpeciesTypeComponentMapInProduct \
                      objects must conform to the syntax of the SBML data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["speciesTypeComponentMapInProduct"],
        attribute: "multi:reactantComponent",
        package: NS_MULTI,
        rule: "multi-10326",
        requirement: "The value of a 'multi:reactantComponent' attribute on \
                      SpeciesTypeComponentMapInProduct objects must conform to the syntax of the \
                      SBML data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["speciesTypeComponentMapInProduct"],
        attribute: "multi:productComponent",
        package: NS_MULTI,
        rule: "multi-10327",
        requirement: "The value of a 'multi:productComponent' attribute on \
                      SpeciesTypeComponentMapInProduct objects must conform to the syntax of the \
                      SBML data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["compartment"],
        attribute: "multi:compartmentType",
        package: NS_MULTI,
        rule: "multi-10328",
        requirement: "The value of a 'multi:compartmentType' attribute on Compartment objects must \
                      conform to the syntax of the SBML data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["compartmentReference"],
        attribute: "multi:compartment",
        package: NS_MULTI,
        rule: "multi-10329",
        requirement: "The value of a 'multi:compartment' attribute on CompartmentReference objects \
                      must conform to the syntax of the SBML data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    // multi, the declaration of the package on the root and the data types of the enumerations.
    AttributeValueRule {
        elements: &["sbml"],
        attribute: "multi:required",
        package: NS_MULTI,
        rule: "multi-20102",
        requirement: "The 'multi:required' attribute on the <sbml> element must be Boolean.",
        constraint: ValueConstraint::Boolean,
    },
    AttributeValueRule {
        elements: &["sbml"],
        attribute: "multi:required",
        package: NS_MULTI,
        rule: "multi-20103",
        requirement: "The value of the 'multi:required' attribute on the <sbml> element must be \
                      'true'.",
        constraint: ValueConstraint::BooleanTrue,
    },
    AttributeValueRule {
        elements: &["compartment"],
        attribute: "multi:isType",
        package: NS_MULTI,
        rule: "multi-20302",
        requirement: "The value of a 'multi:isType' attribute on a Compartment object must always \
                      conform to the syntax of the SBML data type 'boolean'.",
        constraint: ValueConstraint::Boolean,
    },
    AttributeValueRule {
        elements: &["speciesFeatureType"],
        attribute: "multi:occur",
        package: NS_MULTI,
        rule: "multi-20604",
        requirement: "The value of the 'multi:occur' attribute on a given SpeciesFeatureType object \
                      must conform to the syntax of the SBML data type 'positiveInteger'.",
        // The lower bound stays unchecked because the package's own pass documents write
        // `multi:occur="0"` and the suite's expectation files are empty for all of them, so a rule
        // that rejected `0` would report documents the SBML test suite expects to pass. The syntax
        // and the sign are checked, because the corpus does check the syntax
        // (`multi-20604-fail-01-01` writes `one`) and no document writes a negative count.
        // `crate::multi` states the bound as unchecked.
        constraint: ValueConstraint::UnsignedInteger,
    },
    AttributeValueRule {
        elements: &["subListOfSpeciesFeatures"],
        attribute: "multi:relation",
        package: NS_MULTI,
        rule: "multi-21208",
        requirement: "The value of the 'multi:relation' attribute, when present on a \
                      SubListOfSpeciesFeatures object, must conform to the syntax of the multi data \
                      type 'RelationPTWC'.",
        constraint: ValueConstraint::OneOf(&["and", "or", "not"]),
    },
    AttributeValueRule {
        elements: &["outwardBindingSite"],
        attribute: "multi:bindingStatus",
        package: NS_MULTI,
        rule: "multi-21304",
        requirement: "The value of the 'multi:bindingStatus' attribute on a given \
                      OutwardBindingSite object must conform to the syntax of the multi data type \
                      'BindingStatusPT'.",
        constraint: ValueConstraint::OneOf(&["bound", "unbound", "either"]),
    },
    AttributeValueRule {
        elements: &["speciesFeature"],
        attribute: "multi:occur",
        package: NS_MULTI,
        rule: "multi-21405",
        requirement: "The value of the 'multi:occur' attribute on a given SpeciesFeature object \
                      must conform to the syntax of the SBML data type 'positiveInteger'.",
        // The same constraint as `multi-20604`, and for the same measured reason (nine pass
        // documents write a `0` occurrence; the command is on that row). The second half of the rule
        // (the value may not exceed the `occur` of the feature type the feature names) needs the
        // declaration the feature refers to, so it is checked by the package's document pass; see
        // `crate::multi`.
        constraint: ValueConstraint::UnsignedInteger,
    },
    AttributeValueRule {
        elements: &["ci"],
        attribute: "multi:representationType",
        package: NS_MULTI,
        rule: "multi-10203",
        requirement: "The value of the 'multi:representationType' attribute on a given 'ci' \
                      element must conform to the syntax of the multi data type \
                      'RepresentationTypePTWC'.",
        constraint: ValueConstraint::OneOf(&["sum", "numericValue"]),
    },
    // distrib, the data types and value spaces of the attributes the package defines. The sentences
    // are the appendix's (`sbml-level-3/version-1/distrib/apdx-validation.tex`). The `distrib:name`
    // rule (`distrib-10303`) and the `definitionURL` rule (`distrib-20309`) are `xs:string` and have
    // no row: no XML text violates them, and the crate's only string matcher rejects characters
    // `xs:string` admits (see `crate::distrib` for that count).
    //
    //  The elements are every class the package gives a `distrib:id`: the four the release's
    //  appendix names in rule `distrib-10301` (`ListOfUncertainties`, `Uncertainty`, `UncertParameter`,
    //  `UncertSpan`), plus `distribInput`, which is the draft schema's class and carries the same
    //  attribute in the same identifier space (the document pass already checks its uniqueness under
    //  `distrib-10301` for that reason; see `crate::distrib`). Rule `distrib-10302` itself is about
    //  the attribute and not about a class ("The value of a `distrib:id` must conform to the syntax
    //  of the SBML data type `SId`"), so a class the package types gets the syntax check.
    AttributeValueRule {
        elements: &[
            "listOfUncertainties",
            "uncertainty",
            "uncertParameter",
            "uncertSpan",
            "listOfUncertParameters",
            "distribInput",
        ],
        attribute: "distrib:id",
        package: NS_DISTRIB,
        rule: "distrib-10302",
        requirement: "The value of a 'distrib:id' must conform to the syntax of the SBML data type \
                      'SId'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["sbml"],
        attribute: "distrib:required",
        package: NS_DISTRIB,
        rule: "distrib-20102",
        requirement: "The value of the attribute 'distrib:required' on the <sbml> object must be of \
                      data type boolean.",
        constraint: ValueConstraint::Boolean,
    },
    AttributeValueRule {
        elements: &["sbml"],
        attribute: "distrib:required",
        package: NS_DISTRIB,
        rule: "distrib-20103",
        requirement: "The value of the attribute 'distrib:required' on the <sbml> object must be set \
                      to true.",
        constraint: ValueConstraint::BooleanTrue,
    },
    // The eleven kinds rule distrib-20305 lists, with both spellings of the coefficient of variation:
    // the rule writes `coeffientOfVariation` and the normative list of `UncertKind` values writes
    // `coefficientOfVariation`, and a report on either spelling would name a value the package
    // itself documents. The cases are lower-cased before the comparison, so the list is lower case.
    AttributeValueRule {
        elements: &["uncertParameter"],
        attribute: "distrib:type",
        package: NS_DISTRIB,
        rule: "distrib-20305",
        requirement: "The value of the attribute 'distrib:type' of an UncertParameter object may only \
                      be a subset of the values allowed in the SBML data type 'UncertType'.",
        constraint: ValueConstraint::OneOf(&[
            "distribution",
            "externalparameter",
            "coefficientofvariation",
            "coeffientofvariation",
            "kurtosis",
            "mean",
            "median",
            "mode",
            "samplesize",
            "skewness",
            "standarddeviation",
            "standarderror",
            "variance",
        ]),
    },
    AttributeValueRule {
        elements: &["uncertParameter"],
        attribute: "distrib:value",
        package: NS_DISTRIB,
        rule: "distrib-20306",
        requirement: "The attribute 'distrib:value' on an UncertParameter must have a value of data \
                      type double.",
        constraint: ValueConstraint::Double,
    },
    AttributeValueRule {
        elements: &["uncertSpan"],
        attribute: "distrib:type",
        package: NS_DISTRIB,
        rule: "distrib-20552",
        requirement: "The value of the attribute 'distrib:type' of an UncertSpan object must be a \
                      subset of the allowed values of the SBML data type 'UncertType'.",
        constraint: ValueConstraint::OneOf(&[
            "externalparameter",
            "confidenceinterval",
            "credibleinterval",
            "interquartilerange",
            "range",
        ]),
    },
    AttributeValueRule {
        elements: &["uncertSpan"],
        attribute: "distrib:valueLower",
        package: NS_DISTRIB,
        rule: "distrib-20505",
        requirement: "The attribute 'distrib:valueLower' on an UncertSpan must have a value of data \
                      type double.",
        constraint: ValueConstraint::Double,
    },
    AttributeValueRule {
        elements: &["uncertSpan"],
        attribute: "distrib:valueUpper",
        package: NS_DISTRIB,
        rule: "distrib-20507",
        requirement: "The attribute 'distrib:valueUpper' on an UncertSpan must have a value of data \
                      type double.",
        constraint: ValueConstraint::Double,
    },
    // dyn, the data types and value spaces of the attributes the package defines. The sentences are
    // the appendix's (`sbml-level-3/version-1/dyn/apdx-validation.tex`). The package's `dyn:cboTerm`
    // rule (`dyn-20102`) is `xs:anyURI` and has no row: no XML text violates it, and the
    // specification's own examples write full URIs there (`crate::dyn` has that count).
    AttributeValueRule {
        elements: &["sbml"],
        attribute: "dyn:required",
        package: NS_DYN,
        rule: "dyn-10202",
        requirement: "The value of attribute 'dyn:required' on the <sbml> object must be of the data \
                      type boolean.",
        constraint: ValueConstraint::Boolean,
    },
    AttributeValueRule {
        elements: &["sbml"],
        attribute: "dyn:required",
        package: NS_DYN,
        rule: "dyn-10203",
        requirement: "The value of attribute 'dyn:required' on the <sbml> object must be set to \
                      true.",
        constraint: ValueConstraint::BooleanTrue,
    },
    AttributeValueRule {
        elements: &["event"],
        attribute: "dyn:applyToAll",
        package: NS_DYN,
        rule: "dyn-20202",
        requirement: "The value of a 'dyn:applyToAll' attribute on an Event object must be of the \
                      data type boolean.",
        constraint: ValueConstraint::Boolean,
    },
    AttributeValueRule {
        elements: &["dynElement"],
        attribute: "dyn:idRef",
        package: NS_DYN,
        rule: "dyn-20304",
        requirement: "The value of a 'dyn:idRef' attribute on a DynElement object must always \
                      conform to the syntax of the SBML data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["dynElement"],
        attribute: "dyn:metaIdRef",
        package: NS_DYN,
        rule: "dyn-20305",
        requirement: "The value of a 'dyn:metaIdRef' attribute on a DynElement object must always \
                      conform to the syntax of the SBML data type 'IDREF'.",
        constraint: ValueConstraint::MetaId,
    },
    // The nine values rule dyn-20504 lists. The appendix writes the underscores of the force values
    // as `\textunderscore`, so the literals are `F_x`, `F_y` and `F_z`; the comparison lower-cases
    // the document's value (see `satisfies`), which is why the list is lower case.
    AttributeValueRule {
        elements: &["spatialComponent"],
        attribute: "dyn:spatialIndex",
        package: NS_DYN,
        rule: "dyn-20504",
        requirement: "The value of a 'dyn:spatialIndex' attribute on a SpatialComponent object must \
                      always conform to the syntax and allowed values of the SpatialKind data \
                      type: cartesianX, cartesianY, cartesianZ, alpha, beta, gamma, F_x, F_y and \
                      F_z.",
        constraint: ValueConstraint::OneOf(&[
            "cartesianx",
            "cartesiany",
            "cartesianz",
            "alpha",
            "beta",
            "gamma",
            "f_x",
            "f_y",
            "f_z",
        ]),
    },
    AttributeValueRule {
        elements: &["spatialComponent"],
        attribute: "dyn:variable",
        package: NS_DYN,
        rule: "dyn-20506",
        requirement: "The value of a 'dyn:variable' attribute on a SpatialComponent object must \
                      always conform to the syntax of the SBML data type 'SIdRef'.",
        constraint: ValueConstraint::SId,
    },
    // arrays, the data types and value spaces of the attributes the package defines. The sentences are
    // the appendix's. The two rules about a `dimension`'s target (`arrays-20204`'s resolution and
    // `arrays-20205`) are the document pass's, because they need the model; the syntax of the same
    // attribute is the row below.
    AttributeValueRule {
        elements: &["sbml"],
        attribute: "arrays:required",
        package: NS_ARRAYS,
        rule: "arrays-10202",
        requirement: "The value of attribute 'arrays:required' on the <sbml> object must be of the \
                      data type boolean.",
        constraint: ValueConstraint::Boolean,
    },
    AttributeValueRule {
        elements: &["sbml"],
        attribute: "arrays:required",
        package: NS_ARRAYS,
        rule: "arrays-10203",
        requirement: "The value of attribute 'arrays:required' on the <sbml> object must be set to \
                      true.",
        constraint: ValueConstraint::BooleanTrue,
    },
    AttributeValueRule {
        elements: &["dimension"],
        attribute: "arrays:arrayDimension",
        package: NS_ARRAYS,
        rule: "arrays-20203",
        requirement: "The value of the 'arrays:arrayDimension' attribute on a given <dimension> \
                      object must be a non-negative integer value.",
        constraint: ValueConstraint::UnsignedInteger,
    },
    AttributeValueRule {
        elements: &["dimension"],
        attribute: "arrays:size",
        package: NS_ARRAYS,
        rule: "arrays-20204",
        requirement: "The value of the 'arrays:size' attribute on a given <dimension> object must be \
                      a valid SIdRef to an object of type Parameter.",
        constraint: ValueConstraint::SId,
    },
    AttributeValueRule {
        elements: &["index"],
        attribute: "arrays:arrayDimension",
        package: NS_ARRAYS,
        rule: "arrays-20304",
        requirement: "The value of the 'arrays:arrayDimension' attribute on a given <index> object \
                      must be a non-negative integer value.",
        constraint: ValueConstraint::UnsignedInteger,
    },
];

/// Whether `value` satisfies `constraint`.
fn satisfies(constraint: &ValueConstraint, value: &str) -> bool {
    // XML Schema collapses the whitespace around a number, a boolean and an enumeration literal
    // before it reads the value, and core's typed accessors do the same, so a padded `" 2 "` is
    // the integer 2 here as well. Identifiers and URLs are compared as written.
    let trimmed = value.trim();
    match constraint {
        ValueConstraint::Integer => trimmed.parse::<i64>().is_ok(),
        ValueConstraint::UnsignedInteger => trimmed.parse::<i64>().is_ok_and(|it| it >= 0),
        // "Must not be negative" is violated by the values that *are* integers and are negative;
        // a value that is not an integer at all belongs to the type rule, which is why this is a
        // negative test rather than a positive one.
        ValueConstraint::NegativeInteger => !trimmed.parse::<i64>().is_ok_and(|it| it < 0),
        // See the variant: Rust's parser takes the three literals of XML Schema's `double`
        // (`INF`, `-INF`, `NaN`) along with the rest, so the one call is the whole check.
        ValueConstraint::Double => trimmed.parse::<f64>().is_ok(),
        ValueConstraint::Boolean => matches!(trimmed, "true" | "false" | "1" | "0"),
        // See the variants: a non-boolean belongs to the type rule, so each of these two is
        // violated by exactly the well-formed booleans that are the wrong one.
        ValueConstraint::BooleanTrue => !matches!(trimmed, "false" | "0"),
        ValueConstraint::BooleanFalse => !matches!(trimmed, "true" | "1"),
        ValueConstraint::OneOf(literals) => {
            let value = trimmed.to_lowercase();
            literals.iter().any(|it| *it == value)
        }
        ValueConstraint::SId => matches_sid_pattern(Some(value)),
        ValueConstraint::UnitSId => matches_unit_sid_pattern(Some(value)),
        ValueConstraint::MetaId => matches_xml_id_pattern(Some(value)),
        ValueConstraint::PackageNamespaceUrl => {
            !is_sbml_namespace_url(value) || is_package_namespace_url(value)
        }
    }
}

/// Whether `value` is a URL under the SBML namespace tree, at any level.
fn is_sbml_namespace_url(value: &str) -> bool {
    value.starts_with("http://www.sbml.org/sbml/")
}

/// Whether `value` is the URL of a package namespace: one of the shape
/// `.../levelN/versionM/<package>/versionK`, including the packages this crate does not model.
///
/// The shape is what the rule states, so the answer is the shape: `is_well_formed_sbml_namespace` is
/// the predicate the crate uses for "a namespace of the standard" (rules 10102 and 20204 need the
/// same one), and a core namespace - the level's own, which is well formed as well - is not a
/// package's.
fn is_package_namespace_url(value: &str) -> bool {
    crate::constants::namespaces::is_well_formed_sbml_namespace(value)
        && !crate::constants::namespaces::is_core_namespace(value)
}

/// Whether the document that owns `element` is bound by `rule`.
///
/// A package's rules reach every published version of the package, because the versions of a
/// package state the same rules with the exception of the ones an appendix leaves out. Two things
/// narrow that:
///
///  * the version the document binds can *leave the rule out*: comp Version 2 removes six rules and
///    Flux Balance Constraints Version 3 retires four, and each states so in its appendix
///    ([`crate::constants::packages::is_withdrawn`]). A document of such a version is not bound by
///    the rule, so reporting it would name a rule the document's own specification does not state;
///  * a row whose sentence comes from a version this crate does not model states *that* version's
///    text and reaches that version alone. `fbc-20304` is the case the rule table has: it is Flux
///    Balance Constraints Version 3's "must have a value of data type double", where Version 1 and
///    Version 2 state the same constraint as "data type integer" (`fbc-20302`, which Version 3
///    retires). Applying the later sentence to an earlier version's document would report a rule
///    that version does not have, which is the same mistake in the other direction.
fn rule_applies(element: &XmlElement, rule: &AttributeValueRule) -> bool {
    let (prefix, url) = rule.package;
    if crate::constants::packages::is_withdrawn_for_element(element, rule.package, rule.rule) {
        return false;
    }
    // A row whose URL is the modelled one states the modelled version's text, and the modelled
    // version's text is the crate's reading of the package as a whole, so it reaches every published
    // version of the package that does not leave the rule out. A document that declares no version
    // of the package at all is bound by no appendix of it either, and such a document is still
    // reported as it always was.
    crate::constants::namespaces::written_url_of(prefix) == Some(url)
        || crate::constants::namespaces::canonical_package_url(
            crate::constants::namespaces::document_package_namespace_for(
                element.element(),
                rule.package,
            )
            .1,
        ) == url
}

/// The message of `rule` for `element`, or `None` when the rule does not reach the document that
/// owns `element`, when the element does not carry the rule's attribute, or when the attribute's
/// value satisfies the rule.
///
/// The attribute is the one `rule` names, in any published namespace of the package the row belongs
/// to, so a document that writes the attribute under another prefix or in another published version
/// of the package's namespace is still checked. No declaration of the package is required: the row
/// is about a value that is in the package's namespace, and a document that writes such a value
/// without declaring the package is that package's document as far as the value is concerned. Which
/// version's appendix binds the document - and therefore which of these rules it leaves out - is
/// [`rule_applies`].
fn row_violation(element: &XmlElement, rule: &AttributeValueRule) -> Option<String> {
    let (prefix, name) = separate_prefix_name(rule.attribute);
    if rule.package.0 != prefix {
        return None;
    }
    let attributes = element.attributes();
    let value = attributes.iter().find_map(|(attribute, value)| {
        (attribute.local_name_str() == name
            && attribute.namespace().is_some_and(|it| {
                crate::constants::namespaces::is_package_namespace_of(it.uri(), prefix)
            }))
        .then(|| value.as_str())
    })?;
    if !rule_applies(element, rule) {
        return None;
    }
    if satisfies(&rule.constraint, value) {
        return None;
    }
    Some(format!(
        "{requirement} The value is [{value}].",
        requirement = rule.requirement
    ))
}

/// Report every attribute of `element` whose value violates a rule of [`PACKAGE_VALUE_RULES`].
///
/// The caller is the document-wide pass of [`crate::validation::validate_package_rules`], which
/// visits each element once, so a rule is reported once per element however many accessors read the
/// attribute.
pub(crate) fn value_violations(element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let tag_name = element.tag_name();
    for rule in PACKAGE_VALUE_RULES {
        if !rule.elements.contains(&tag_name.as_str()) {
            continue;
        }
        if let Some(message) = row_violation(element, rule) {
            issues.push(SbmlIssue::new(rule.rule, element, message));
        }
    }
}

/// Whether a row of [`PACKAGE_VALUE_RULES`] states a rule for `attribute` of `element` and the value
/// violates it.
///
/// This is the question the type check asks before it reports its own `SANITY_CHECK` for the same
/// attribute: the document pass reports the specification's rule, so the type check reports the
/// lint only where no rule exists (see `crate::core::validation::type_check`). The attribute is
/// spelled the way the element tables spell it (`qual:maxLevel`, or `initialConcentration` for a
/// core attribute without a prefix).
pub(crate) fn violation_of(element: &XmlElement, attribute: &str) -> bool {
    let tag_name = element.tag_name();
    PACKAGE_VALUE_RULES
        .iter()
        .filter(|rule| rule.elements.contains(&tag_name.as_str()) && rule.attribute == attribute)
        .any(|rule| row_violation(element, rule).is_some())
}

/// Report the rule of [`PACKAGE_VALUE_RULES`] that covers `attribute` of `element`, if its value
/// violates it, and answer whether one did.
///
/// The caller is the walk guard, which needs the finding - under the specification's own rule id -
/// to know that the typed view of the element is unusable.
pub(crate) fn report_violation(
    element: &XmlElement,
    attribute: &str,
    issues: &mut Vec<SbmlIssue>,
) -> bool {
    let tag_name = element.tag_name();
    for rule in PACKAGE_VALUE_RULES {
        if !rule.elements.contains(&tag_name.as_str()) || rule.attribute != attribute {
            continue;
        }
        if let Some(message) = row_violation(element, rule) {
            issues.push(SbmlIssue::new(rule.rule, element, message));
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RuleSet;
    use crate::Sbml;

    #[test]
    fn every_value_row_names_a_registered_rule_and_a_published_package_namespace() {
        let set = &RuleSet::CORE;
        for rule in PACKAGE_VALUE_RULES {
            assert!(
                set.get(rule.rule).is_some(),
                "The rule `{}` has no descriptor in the rule table.",
                rule.rule
            );
            let (prefix, name) = separate_prefix_name(rule.attribute);
            assert!(!prefix.is_empty(), "`{}` names no package", rule.attribute);
            assert!(!name.is_empty(), "`{}` names no attribute", rule.attribute);
            assert_eq!(
                rule.package.0, prefix,
                "`{}` is not an attribute of the package it names",
                rule.attribute
            );
            // The URL the row names is a *published* namespace of that package: a mistyped URL would
            // make the row inert, because the pass matches the attribute's namespace against it.
            assert!(
                crate::constants::namespaces::is_package_namespace_of(
                    rule.package.1,
                    rule.package.0
                ),
                "`{}` names the namespace `{}`, which is no published namespace of the package `{}`",
                rule.attribute,
                rule.package.1,
                rule.package.0
            );
        }
    }

    /// A data-type violation is reported under the package's own rule, on the element that carries
    /// the bad value, exactly once - for each of the three packages whose attributes are typed.
    ///
    /// The three are the three ways a value can be wrong: a type the crate's own read rejects (fbc),
    /// a type the value rules state themselves (qual), and an identifier, which no typed read can
    /// reject because the read of an `SId` answers `None` for a value that does not parse (comp).
    #[test]
    fn a_data_type_violation_is_reported_under_the_rule_of_its_package() {
        assert_one("fbc-20607", "fluxObjective", &fbc_document());
        assert_one("qual-20307", "qualitativeSpecies", &qual_document());
        assert_one("comp-20608", "submodel", &comp_document());
    }

    #[test]
    fn the_double_constraint_accepts_the_xml_schema_special_literals() {
        for literal in ["INF", "-INF", "NaN"] {
            assert!(satisfies(&ValueConstraint::Double, literal), "{literal}");
        }
    }

    #[test]
    fn a_flux_coefficient_accepts_surrounding_whitespace() {
        let document = fbc_document().replace("not a number", " 1.0 ");
        assert!(!rules_of(&document).contains("fbc-20607"));
    }

    /// XML Schema collapses the whitespace around an integer and a boolean too, not only around a
    /// double: a padded `qual:maxLevel` and `qual:constant` are the values they spell.
    #[test]
    fn a_padded_integer_and_boolean_are_the_values_they_spell() {
        let document = qual_document()
            .replace(r#"qual:maxLevel="2.5""#, r#"qual:maxLevel=" 2 ""#)
            .replace(r#"qual:constant="false""#, r#"qual:constant=" false ""#);
        let rules = rules_of(&document);
        assert!(!rules.contains("qual-20307"), "{rules:?}");
        assert!(!rules.contains("qual-20304"), "{rules:?}");
        for (constraint, value) in [
            (ValueConstraint::Integer, " 2 "),
            (ValueConstraint::UnsignedInteger, "\t0\n"),
            (ValueConstraint::Boolean, " true "),
            (ValueConstraint::BooleanTrue, " 1 "),
        ] {
            assert!(satisfies(&constraint, value), "{value:?}");
        }
        assert!(!satisfies(&ValueConstraint::NegativeInteger, " -1 "));
        assert!(!satisfies(&ValueConstraint::BooleanFalse, " true "));
    }

    /// A rule reaches every published version of its package except the ones whose appendix
    /// withdraws it, and the comp package is the case the corpus cannot show.
    ///
    /// No comp Version 2 document exists in the corpus (zero of them bind the `comp/version2` URL),
    /// so comp Version 2's six withdrawals are pinned here instead: the same document reports
    /// `comp-10304` when it binds Version 1 and nothing when it binds Version 2, while a rule
    /// Version 2 keeps is reported on both - so the silence is the withdrawal and not a package the
    /// checks never reach.
    #[test]
    fn a_withdrawn_rule_does_not_reach_the_version_that_removed_it() {
        let comp_v1 = "http://www.sbml.org/sbml/level3/version1/comp/version1";
        let comp_v2 = "http://www.sbml.org/sbml/level3/version2/comp/version2";
        // A submodel whose `comp:id` is no `SId` (rule `comp-10304` in Version 1, removed in
        // Version 2) and whose `comp:modelRef` is no `SId` either (`comp-20608`, which both versions
        // state).
        let document = |version: &str| {
            format!(
                r#"<sbml xmlns="{core}" level="3" version="1"
                         xmlns:comp="{version}" comp:required="true">
                     <model id="m">
                       <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                       <comp:listOfSubmodels>
                         <comp:submodel comp:id="1not an identifier"
                                        comp:modelRef="also not an identifier"/>
                       </comp:listOfSubmodels>
                     </model>
                   </sbml>"#,
                core = crate::URL_SBML_CORE,
            )
        };
        for (version, withdrawn) in [(comp_v1, false), (comp_v2, true)] {
            let reported = rules_of(&document(version));
            assert_eq!(
                reported.contains("comp-10304"),
                !withdrawn,
                "`comp-10304` of a document that binds {version}: {reported:?}"
            );
            assert!(
                reported.contains("comp-20608"),
                "the rule Version 2 keeps must be reported in both versions ({version}):                  {reported:?}"
            );
        }
    }

    /// `fbc-20304` is stated by Flux Balance Constraints **Version 3**, so its row applies to the
    /// documents that bind Version 3 and to no other.
    ///
    /// The same attribute is an *integer* in Version 1 and Version 2 (`fbc-20302`, which the Version
    /// 3 appendix retires), and the crate does not check that rule, so a Version 1 or Version 2
    /// document gets no `fbc-20304` report - reporting one would name a rule its own version of the
    /// package does not state, which is the boundary `crate::constants::package_value_rules` states
    /// in its module documentation.
    #[test]
    fn fbc_20304_applies_to_the_version_of_the_package_that_states_it() {
        assert_one(
            "fbc-20304",
            "species",
            &fbc_charge_document(crate::constants::namespaces::URL_PACKAGE_FBC_V3, "abc"),
        );
        for version in crate::constants::namespaces::FBC_NAMESPACE_URLS
            .iter()
            .filter(|it| **it != crate::constants::namespaces::URL_PACKAGE_FBC_V3)
        {
            let reported = rules_of(&fbc_charge_document(version, "abc"));
            assert!(
                !reported.contains("fbc-20304"),
                "a document that binds {version} must not report the Version 3 rule: {reported:?}"
            );
        }
        // Every value the rule admits - a fraction, a whole number and a negative one - is clean in
        // the version that states the rule.
        for value in ["2.5", "2", "-3.25"] {
            let reported = rules_of(&fbc_charge_document(
                crate::constants::namespaces::URL_PACKAGE_FBC_V3,
                value,
            ));
            assert!(
                reported.is_empty(),
                "`fbc:charge=\"{value}\"` is a double and must not be reported: {reported:?}"
            );
        }
    }

    /// Every row of the identifier syntaxes fires on a document that breaks it.
    ///
    /// The rows are the ones a typed read cannot supply (see the module documentation), so a row
    /// that nothing exercises would be a rule the crate claims to check and does not.
    #[test]
    fn every_identifier_rule_fires() {
        let reported: std::collections::BTreeSet<String> = IDENTIFIER_DOCUMENTS
            .iter()
            .flat_map(|document| rules_of(document))
            .collect();
        let identifier_rows = PACKAGE_VALUE_RULES.iter().filter(|rule| {
            matches!(
                rule.constraint,
                ValueConstraint::SId | ValueConstraint::UnitSId | ValueConstraint::MetaId
            )
        });
        for rule in identifier_rows {
            assert!(
                reported.contains(rule.rule),
                "no document makes `{}` fire ({} on <{}>)",
                rule.rule,
                rule.attribute,
                rule.elements.join(">, <")
            );
        }
    }

    /// Every row that states a constraint no other test of the crate exercises fires on one of the
    /// documents below, once per row it has.
    ///
    /// The `multi`, `arrays`, `distrib` and `dyn` rows are not here: the test module of each of
    /// those packages keeps a firing document per rule of its own, so their rows are pinned there
    /// and a second copy here would double the maintenance. The packages below have no such table -
    /// `comp` checks content models and resolution, `qual` has no validation module at all, `fbc`,
    /// `groups`, `layout` and `req` pin their own rules but not these value rows - so the firing
    /// documents live with the rows they exercise, like the identifier documents above.
    #[test]
    fn every_row_without_a_firing_document_elsewhere_fires() {
        // `rules_of` collects a set, which would collapse the three reports of one rule into one;
        // this test is about how many rows of a rule fire, so it counts the reports.
        let reports_of = |document: &str| {
            Sbml::read_str(document)
                .expect("well-formed XML")
                .validate()
                .expect("validation cannot be cancelled")
                .into_iter()
                .map(|issue| issue.rule())
                .collect::<Vec<_>>()
        };
        for &(document, expected) in FIRING_DOCUMENTS {
            let reported = reports_of(document);
            for (rule, count) in expected {
                assert_eq!(
                    reported.iter().filter(|it| *it == rule).count(),
                    *count,
                    "`{rule}` on the document\n{document}"
                );
            }
        }
    }

    /// One row per (rule, document) the test above asserts: the rule, how many times it is
    /// reported (three for the `layout` rules, whose three rows are one per attribute), and the
    /// document that breaks it.
    const FIRING_DOCUMENTS: &[(&str, &[(&str, usize)])] = &[
        // comp: the data type of the declaration, and the value the released rule demands.
        (
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                 xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                 level="3" version="1" comp:required="yes">
               <model id="m"/>
             </sbml>"#,
            &[("comp-20202", 1)],
        ),
        (
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                 xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                 level="3" version="1" comp:required="false">
               <model id="m"/>
             </sbml>"#,
            &[("comp-20212", 1)],
        ),
        // fbc: the three value rules of the package in one document.
        (
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                 xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
                 level="3" version="1" fbc:required="false">
               <model id="m" fbc:strict="yes">
                 <fbc:listOfObjectives fbc:activeObjective="o">
                   <fbc:objective fbc:id="o" fbc:type="nope">
                     <fbc:listOfFluxObjectives>
                       <fbc:fluxObjective fbc:reaction="r" fbc:coefficient="x"/>
                     </fbc:listOfFluxObjectives>
                   </fbc:objective>
                 </fbc:listOfObjectives>
               </model>
             </sbml>"#,
            &[("fbc-20210", 1), ("fbc-20505", 1), ("fbc-20607", 1)],
        ),
        // fbc: the one value rule the package states in Version 3 alone, in a document that binds
        // Version 3 (the other two versions state the integer rule instead; see the test above).
        (
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                 xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version3"
                 level="3" version="1" fbc:required="false">
               <model id="m" fbc:strict="false">
                 <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                 <listOfSpecies>
                   <species id="s" compartment="c" initialAmount="1" constant="false"
                            hasOnlySubstanceUnits="false" boundaryCondition="false"
                            fbc:charge="two"/>
                 </listOfSpecies>
               </model>
             </sbml>"#,
            &[("fbc-20304", 1)],
        ),
        // groups: the data type of the declaration and the enumeration of a group's kind.
        (
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                 xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1"
                 level="3" version="1" groups:required="yes">
               <model id="m">
                 <groups:listOfGroups>
                   <groups:group groups:id="g" groups:kind="clustering"/>
                 </groups:listOfGroups>
               </model>
             </sbml>"#,
            &[("groups-20102", 1), ("groups-20305", 1)],
        ),
        (
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                 xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1"
                 level="3" version="1" groups:required="true">
               <model id="m"/>
             </sbml>"#,
            &[("groups-20103", 1)],
        ),
        // layout: the two double rules, each of them one row per attribute, so a position and a
        // dimensions element that break all six values fire all six rows.
        (
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                 xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
                 level="3" version="1" layout:required="false">
               <model id="m">
                 <layout:listOfLayouts>
                   <layout:layout layout:id="l">
                     <layout:dimensions layout:width="1" layout:height="1"/>
                     <layout:listOfCompartmentGlyphs>
                       <layout:compartmentGlyph layout:id="cg">
                         <layout:boundingBox>
                           <layout:position layout:x="sarah" layout:y="sarah" layout:z="sarah"/>
                           <layout:dimensions layout:width="w" layout:height="h" layout:depth="d"/>
                         </layout:boundingBox>
                       </layout:compartmentGlyph>
                     </layout:listOfCompartmentGlyphs>
                   </layout:layout>
                 </layout:listOfLayouts>
               </model>
             </sbml>"#,
            &[("layout-21204", 3), ("layout-21704", 3)],
        ),
        // layout: the order of a compartment glyph is a double, and the role of a species
        // reference glyph is one of the eight literals of `SpeciesReferenceRole`.
        (
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                 xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
                 level="3" version="1" layout:required="false">
               <model id="m">
                 <layout:listOfLayouts>
                   <layout:layout layout:id="l">
                     <layout:dimensions layout:width="1" layout:height="1"/>
                     <layout:listOfCompartmentGlyphs>
                       <layout:compartmentGlyph layout:id="cg" layout:order="true">
                         <layout:boundingBox>
                           <layout:position layout:x="0" layout:y="0"/>
                           <layout:dimensions layout:width="1" layout:height="1"/>
                         </layout:boundingBox>
                       </layout:compartmentGlyph>
                     </layout:listOfCompartmentGlyphs>
                     <layout:listOfReactionGlyphs>
                       <layout:reactionGlyph layout:id="rg">
                         <layout:listOfSpeciesReferenceGlyphs>
                           <layout:speciesReferenceGlyph layout:id="srg"
                                                         layout:role="normalsubstrate"/>
                         </layout:listOfSpeciesReferenceGlyphs>
                       </layout:reactionGlyph>
                     </layout:listOfReactionGlyphs>
                   </layout:layout>
                 </layout:listOfLayouts>
               </model>
             </sbml>"#,
            &[("layout-20510", 1), ("layout-21012", 1)],
        ),
        // layout: the two halves of the `layout:required` partition on the root - a value that is
        // not a boolean at all, and the well-formed boolean the rule forbids.
        (
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                 xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
                 level="3" version="1" layout:required="string">
               <model id="m"/>
             </sbml>"#,
            &[("layout-20102", 1)],
        ),
        (
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                 xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
                 level="3" version="1" layout:required="true">
               <model id="m"/>
             </sbml>"#,
            &[("layout-20103", 1)],
        ),
        // qual: the type rows first - a boolean that is not one, two levels that are not
        // integers, the three enumerations, and the level attributes of a transition's terms.
        (
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                 xmlns:qual="http://www.sbml.org/sbml/level3/version1/qual/version1"
                 level="3" version="1" qual:required="false">
               <model id="m">
                 <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                 <qual:listOfQualitativeSpecies>
                   <qual:qualitativeSpecies qual:id="s" qual:compartment="c" qual:constant="maybe"
                                            qual:initialLevel="2.5" qual:maxLevel="2.5"/>
                 </qual:listOfQualitativeSpecies>
                 <qual:listOfTransitions>
                   <qual:transition qual:id="t">
                     <qual:listOfInputs>
                       <qual:input qual:id="i" qual:qualitativeSpecies="s" qual:sign="plus"
                                   qual:transitionEffect="production" qual:thresholdLevel="2.5"/>
                     </qual:listOfInputs>
                     <qual:listOfOutputs>
                       <qual:output qual:id="o" qual:qualitativeSpecies="s"
                                    qual:transitionEffect="consumption" qual:outputLevel="2.5"/>
                     </qual:listOfOutputs>
                     <qual:listOfFunctionTerms>
                       <qual:defaultTerm qual:resultLevel="2.5"/>
                       <qual:functionTerm qual:resultLevel="2.5">
                         <math xmlns="http://www.w3.org/1998/Math/MathML"><true/></math>
                       </qual:functionTerm>
                     </qual:listOfFunctionTerms>
                   </qual:transition>
                 </qual:listOfTransitions>
               </model>
             </sbml>"#,
            &[
                ("qual-20304", 1),
                ("qual-20306", 1),
                ("qual-20307", 1),
                ("qual-20505", 1),
                ("qual-20506", 1),
                ("qual-20507", 1),
                ("qual-20605", 1),
                ("qual-20606", 1),
                ("qual-20704", 1),
                ("qual-20805", 1),
            ],
        ),
        // qual again: the six "must not be negative" rows, which a negative integer fires and a
        // value that is not an integer at all leaves to the type rows above.
        (
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                 xmlns:qual="http://www.sbml.org/sbml/level3/version1/qual/version1"
                 level="3" version="1" qual:required="false">
               <model id="m">
                 <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                 <qual:listOfQualitativeSpecies>
                   <qual:qualitativeSpecies qual:id="s" qual:compartment="c" qual:constant="false"
                                            qual:initialLevel="-1" qual:maxLevel="-1"/>
                 </qual:listOfQualitativeSpecies>
                 <qual:listOfTransitions>
                   <qual:transition qual:id="t">
                     <qual:listOfInputs>
                       <qual:input qual:id="i" qual:qualitativeSpecies="s"
                                   qual:transitionEffect="none" qual:thresholdLevel="-1"/>
                     </qual:listOfInputs>
                     <qual:listOfOutputs>
                       <qual:output qual:id="o" qual:qualitativeSpecies="s"
                                    qual:transitionEffect="production" qual:outputLevel="-1"/>
                     </qual:listOfOutputs>
                     <qual:listOfFunctionTerms>
                       <qual:defaultTerm qual:resultLevel="-1"/>
                       <qual:functionTerm qual:resultLevel="-1">
                         <math xmlns="http://www.w3.org/1998/Math/MathML"><true/></math>
                       </qual:functionTerm>
                     </qual:listOfFunctionTerms>
                   </qual:transition>
                 </qual:listOfTransitions>
               </model>
             </sbml>"#,
            &[
                ("qual-20312", 1),
                ("qual-20313", 1),
                ("qual-20510", 1),
                ("qual-20610", 1),
                ("qual-20705", 1),
                ("qual-20806", 1),
            ],
        ),
        // req: the value the package's declaration must have, the data type of
        // viableWithoutChange, and the namespace shape changedBy demands.
        (
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                 xmlns:req="http://www.sbml.org/sbml/level3/version1/req/version1"
                 level="3" version="1" req:required="true">
               <model id="m">
                 <listOfSpecies>
                   <species id="s" compartment="c" constant="false" hasOnlySubstanceUnits="false"
                            boundaryCondition="false">
                     <req:listOfChangedMaths>
                       <req:changedMath req:id="cm" req:viableWithoutChange="maybe"
                                        req:changedBy="http://www.sbml.org/sbml/level3/version1/core"/>
                     </req:listOfChangedMaths>
                   </species>
                 </listOfSpecies>
               </model>
             </sbml>"#,
            &[("req-10103", 1), ("req-10205", 1), ("req-20204", 1)],
        ),
    ];

    /// The table has the measured number of rows, so a row that is dropped fails a test instead of
    /// silently narrowing what the crate checks.
    ///
    /// The count is four more than the number of rules the table states, because two of the
    /// `layout` rules are one row per attribute (`layout-21204` and `layout-21704` three times each,
    /// one row per `x`, `y` and `z` and per `width`, `height` and `depth`): 114 rows over 110 rules.
    #[test]
    fn the_table_size_is_the_measured_one() {
        assert_eq!(
            PACKAGE_VALUE_RULES.len(),
            114,
            "A row was added to or dropped from the value-rule table."
        );
    }

    /// Every requirement is one line of prose, because it becomes the head of the report's message.
    ///
    /// The regression this pins: the `multi-10326` and `multi-10327` rows carried a stray backslash
    /// and a raw newline in their requirement (a doubled line-continuation backslash), which the
    /// report printed verbatim between "attribute on" and the class name.
    #[test]
    fn every_requirement_is_one_line_of_prose() {
        for rule in PACKAGE_VALUE_RULES {
            assert!(
                !rule.requirement.contains('\\'),
                "The requirement of `{}` contains a backslash.",
                rule.rule
            );
            assert!(
                !rule.requirement.contains('\n'),
                "The requirement of `{}` contains a line break.",
                rule.rule
            );
        }
    }

    /// The elements a value row is about that the element tables do not describe.
    ///
    /// `ci` is the one: it is a MathML element, not an object of the SBML class model, and the
    /// element tables are the tables of that model (`MATHML_ALLOWED_CHILDREN` describes the MathML
    /// subset's children, not its attributes). The multi package adds two attributes to it, which is
    /// why its value rule exists although the element has no row. The other four are the elements
    /// the FBC rows name that the tables leave out on purpose: `fluxBound` is a Version 1 construct
    /// with no typed class and no table row (`crate::constraint`'s gaps state it), the two
    /// `userDefinedConstraint` elements exist in the Version 3 sources only, and the `<sbml>` root
    /// is outside the attribute whitelist altogether - `validate_allowed_attributes` skips the
    /// root's attributes, and `fbc:required` on it is left to the namespace-declaration rules (the
    /// `sbml` row of `ALLOWED_ATTRIBUTES` says so).
    const ELEMENTS_OUTSIDE_THE_OBJECT_MODEL: &[&str] = &[
        "ci",
        "fluxBound",
        "userDefinedConstraint",
        "userDefinedConstraintComponent",
        "sbml",
    ];

    /// Every row names an element and an attribute that the element tables permit, so a row cannot
    /// describe an attribute of a class the package does not put it on.
    ///
    /// "The tables permit" is two declarations: the attribute whitelist (`ALLOWED_ATTRIBUTES`, what
    /// the prefixed half of the value rows is written against) and the package-attribute rules
    /// (`PACKAGE_ATTRIBUTE_RULES`, which states a class's *package* attributes - a `fluxObjective`
    /// permits `fbc:id` and `fbc:variableType` through its `fbc-20603` row although its whitelist
    /// row, which the prefixed attributes never reach, does not name them).
    #[test]
    fn every_row_names_a_permitted_attribute() {
        use crate::constants::deltas;
        use crate::constants::element::PACKAGE_ATTRIBUTE_RULES;
        use crate::constants::version::LevelVersion;
        for rule in PACKAGE_VALUE_RULES {
            for element in rule.elements {
                if ELEMENTS_OUTSIDE_THE_OBJECT_MODEL.contains(element) {
                    continue;
                }
                let permitted = deltas::allowed_attributes(element, LevelVersion::L3V2)
                    .unwrap_or_else(|| panic!("the element tables have no row for <{element}>"));
                let (prefix, name) = separate_prefix_name(rule.attribute);
                let in_rules = PACKAGE_ATTRIBUTE_RULES.iter().any(|row| {
                    row.element == *element
                        && row.package.0 == prefix
                        && row.permitted.contains(&name)
                });
                assert!(
                    permitted.contains(&rule.attribute) || in_rules,
                    "`{}` is not an attribute of <{element}> in the element tables",
                    rule.attribute
                );
            }
        }
    }

    /// `rule` is reported once for `document`, on `element`.
    fn assert_one(rule: &str, element: &str, document: &str) {
        let issues = Sbml::read_str(document)
            .expect("well-formed XML")
            .validate()
            .expect("validation cannot be cancelled");
        let reported: Vec<&crate::SbmlIssue> =
            issues.iter().filter(|issue| issue.rule() == rule).collect();
        assert_eq!(reported.len(), 1, "{rule} on {document}: {issues:?}");
        assert_eq!(reported[0].element().local_name().as_str(), element);
    }

    use crate::test_support::rules_of;

    /// A model with a flux objective whose `fbc:coefficient` is not a double.
    fn fbc_document() -> String {
        format!(
            r#"<sbml xmlns="{core}" level="3" version="1"
                     xmlns:fbc="{fbc}" fbc:required="false">
                 <model id="m" fbc:strict="false">
                   <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <fbc:listOfObjectives fbc:activeObjective="o">
                     <fbc:objective fbc:id="o" fbc:type="maximize">
                       <fbc:listOfFluxObjectives>
                         <fbc:fluxObjective fbc:reaction="r" fbc:coefficient="not a number"/>
                       </fbc:listOfFluxObjectives>
                     </fbc:objective>
                   </fbc:listOfObjectives>
                 </model>
               </sbml>"#,
            core = crate::URL_SBML_CORE,
            fbc = crate::URL_PACKAGE_FBC,
        )
    }

    /// A model with a qualitative species whose `qual:maxLevel` is not an integer.
    fn qual_document() -> String {
        format!(
            r#"<sbml xmlns="{core}" level="3" version="1"
                     xmlns:qual="{qual}" qual:required="false">
                 <model id="m">
                   <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <qual:listOfQualitativeSpecies>
                     <qual:qualitativeSpecies qual:id="s" qual:compartment="c"
                                              qual:constant="false" qual:maxLevel="2.5"/>
                   </qual:listOfQualitativeSpecies>
                 </model>
               </sbml>"#,
            core = crate::URL_SBML_CORE,
            qual = crate::URL_PACKAGE_QUAL,
        )
    }

    /// A model with a submodel whose `comp:modelRef` is not an `SId`.
    fn comp_document() -> String {
        format!(
            r#"<sbml xmlns="{core}" level="3" version="1"
                     xmlns:comp="{comp}" comp:required="true">
                 <comp:listOfModelDefinitions>
                   <comp:modelDefinition id="d"/>
                 </comp:listOfModelDefinitions>
                 <model id="m">
                   <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <comp:listOfSubmodels>
                     <comp:submodel comp:id="s" comp:modelRef="1not an identifier"/>
                   </comp:listOfSubmodels>
                 </model>
               </sbml>"#,
            core = crate::URL_SBML_CORE,
            comp = crate::URL_PACKAGE_COMP,
        )
    }

    /// A model with one species whose `fbc:charge` is `value`, in the FBC version `version` (an URL
    /// of [`FBC_NAMESPACE_URLS`]).
    fn fbc_charge_document(version: &str, value: &str) -> String {
        let strict = if version == crate::constants::namespaces::FBC_NAMESPACE_URLS[0] {
            ""
        } else {
            r#"fbc:strict="false""#
        };
        // The root's `fbc:required` is `false`, the value the rule requires: the test is about the
        // charge of a species, and a document that breaks `fbc-20103` on the side would make the
        // "must not be reported" assertions below about two rules at once.
        format!(
            r#"<sbml xmlns="{core}" level="3" version="2"
                     xmlns:fbc="{version}" fbc:required="false">
                 <model id="m" {strict}>
                   <listOfCompartments><compartment id="c" constant="true" units="dimensionless"/></listOfCompartments>
                   <listOfSpecies>
                     <species id="s" compartment="c" initialAmount="1" constant="false"
                              hasOnlySubstanceUnits="false" boundaryCondition="false"
                              substanceUnits="mole" fbc:charge="{value}"/>
                   </listOfSpecies>
                 </model>
               </sbml>"#,
            core = crate::URL_SBML_CORE,
        )
    }

    /// One document per element that carries an attribute whose syntax is an identifier.
    ///
    /// Between them they exercise every identifier row of the table; the documents are not valid
    /// documents (a submodel refers to a definition that is not there, a port to an object that does
    /// not exist, a group identifier that is no `SId`), and no rule other than the data types is
    /// asserted about them.
    const IDENTIFIER_DOCUMENTS: &[&str] = &[
        // the multi package: one document that breaks every identifier row of the package at once.
        // The package's own module has a firing document per rule (`crate::multi::tests`), and this
        // one is here so that the table's own coverage test sees every row of it.
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                 xmlns:multi="http://www.sbml.org/sbml/level3/version1/multi/version1"
                 multi:required="true">
             <model id="m">
               <listOfCompartments>
                 <compartment id="c" constant="true" multi:isType="false" multi:compartmentType="1bad">
                   <multi:listOfCompartmentReferences>
                     <multi:compartmentReference multi:compartment="2bad"/>
                   </multi:listOfCompartmentReferences>
                 </compartment>
               </listOfCompartments>
               <listOfSpecies>
                 <species id="s" compartment="c" constant="false"
                          hasOnlySubstanceUnits="false" boundaryCondition="false"
                          multi:speciesType="3bad">
                   <multi:listOfOutwardBindingSites>
                     <multi:outwardBindingSite multi:component="4bad" multi:bindingStatus="unbound"/>
                   </multi:listOfOutwardBindingSites>
                   <multi:listOfSpeciesFeatures>
                     <multi:speciesFeature multi:speciesFeatureType="5bad" multi:occur="1"
                                           multi:component="6bad">
                       <multi:listOfSpeciesFeatureValues>
                         <multi:speciesFeatureValue multi:value="7bad"/>
                       </multi:listOfSpeciesFeatureValues>
                     </multi:speciesFeature>
                   </multi:listOfSpeciesFeatures>
                 </species>
               </listOfSpecies>
               <listOfReactions>
                 <reaction id="r" reversible="false" fast="false">
                   <listOfReactants>
                     <speciesReference species="s" constant="true" multi:compartmentReference="8bad"/>
                   </listOfReactants>
                   <listOfProducts>
                     <speciesReference id="p" species="s" constant="true">
                       <multi:listOfSpeciesTypeComponentMapsInProduct>
                         <multi:speciesTypeComponentMapInProduct multi:reactant="9bad"
                                                                multi:reactantComponent="10bad"
                                                                multi:productComponent="11bad"/>
                       </multi:listOfSpeciesTypeComponentMapsInProduct>
                     </speciesReference>
                   </listOfProducts>
                 </reaction>
               </listOfReactions>
               <multi:listOfSpeciesTypes>
                 <multi:speciesType multi:id="1bad" multi:compartment="12bad">
                   <multi:listOfSpeciesFeatureTypes>
                     <multi:speciesFeatureType multi:id="2bad" multi:occur="1">
                       <multi:listOfPossibleSpeciesFeatureValues>
                         <multi:possibleSpeciesFeatureValue multi:id="3bad" multi:numericValue="13bad"/>
                       </multi:listOfPossibleSpeciesFeatureValues>
                     </multi:speciesFeatureType>
                   </multi:listOfSpeciesFeatureTypes>
                   <multi:listOfSpeciesTypeInstances>
                     <multi:speciesTypeInstance multi:id="4bad" multi:speciesType="14bad"
                                                multi:compartmentReference="15bad"/>
                   </multi:listOfSpeciesTypeInstances>
                   <multi:listOfSpeciesTypeComponentIndexes>
                     <multi:speciesTypeComponentIndex multi:id="5bad" multi:component="16bad"
                                                     multi:identifyingParent="17bad"/>
                   </multi:listOfSpeciesTypeComponentIndexes>
                   <multi:listOfInSpeciesTypeBonds>
                     <multi:inSpeciesTypeBond multi:bindingSite1="18bad" multi:bindingSite2="19bad"/>
                   </multi:listOfInSpeciesTypeBonds>
                 </multi:speciesType>
               </multi:listOfSpeciesTypes>
             </model>
           </sbml>"#,
        // the two flux bounds of a reaction, which must be `SIdRef`s (rules `fbc-20703` and
        // `fbc-20704`); the value rules are the only check of them, because the typed read of an
        // `SId` answers "no value" for a value that does not parse
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                 xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version1"
                 fbc:required="false">
             <model id="m">
               <listOfReactions>
                 <reaction id="r" reversible="false"
                           fbc:lowerFluxBound="64" fbc:upperFluxBound="65"/>
               </listOfReactions>
             </model>
           </sbml>"#,
        // the `fbc:id` of the classes that carry one outside a rule of their own (rule
        // `fbc-10302`): an objective and a flux objective of one model, both no `SId`, the
        // `fbc:activeObjective` of their container no `SIdRef` (`fbc-20207`), and the
        // `fbc:reaction` reference of the flux objective no `SIdRef` (`fbc-20605`)
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                 xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
                 fbc:required="false">
             <model id="m" fbc:strict="false">
               <fbc:listOfObjectives fbc:activeObjective="1obj">
                 <fbc:objective fbc:id="2obj" fbc:type="maximize">
                   <fbc:listOfFluxObjectives>
                     <fbc:fluxObjective fbc:id="2flux" fbc:reaction="8" fbc:coefficient="1"/>
                   </fbc:listOfFluxObjectives>
                 </fbc:objective>
               </fbc:listOfObjectives>
             </model>
           </sbml>"#,
        // the two identifier rows of the gene-product classes: a `fbc:id` that is no `SId` on a
        // gene-product association (`fbc-20804`), and a `fbc:geneProduct` reference that is no
        // `SIdRef` on a gene-product reference (`fbc-20904`)
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                 xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
                 fbc:required="false">
             <model id="m" fbc:strict="false">
               <listOfReactions>
                 <reaction id="r" reversible="false">
                   <fbc:geneProductAssociation fbc:id="2gg">
                     <fbc:geneProductRef fbc:geneProduct="64"/>
                   </fbc:geneProductAssociation>
                 </reaction>
               </listOfReactions>
             </model>
           </sbml>"#,
        // a dimension whose arrays:size is no SIdRef (the package's one identifier row)
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                 xmlns:arrays="http://www.sbml.org/sbml/level3/version1/arrays/version1"
                 arrays:required="true">
             <model id="m">
               <listOfSpecies>
                 <species id="s" compartment="c" constant="false"
                          hasOnlySubstanceUnits="false" boundaryCondition="false">
                   <arrays:listOfDimensions>
                     <arrays:dimension arrays:size="1bad" arrays:arrayDimension="0"/>
                   </arrays:listOfDimensions>
                 </species>
               </listOfSpecies>
             </model>
           </sbml>"#,
        // a changedMath whose req:id is no SId
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                 xmlns:req="http://www.sbml.org/sbml/level3/version1/req/version1"
                 req:required="false">
             <model>
               <listOfSpecies>
                 <species id="s" compartment="c" constant="false"
                          hasOnlySubstanceUnits="false" boundaryCondition="false">
                   <req:listOfChangedMaths>
                     <req:changedMath req:id="1bad"
                                      req:changedBy="http://www.sbml.org/sbml/level3/version1/distrib/version1"
                                      req:viableWithoutChange="true"/>
                   </req:listOfChangedMaths>
                 </species>
               </listOfSpecies>
             </model>
           </sbml>"#,
        // the two references of a dyn element and the variable of a spatial component
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                 xmlns:dyn="http://www.sbml.org/sbml/level3/version1/dyn/version1"
                 dyn:required="true">
             <model id="m">
               <listOfCompartments>
                 <compartment id="c" constant="true">
                   <dyn:listOfSpatialComponents>
                     <dyn:spatialComponent dyn:spatialIndex="cartesianX" dyn:variable="1bad"/>
                   </dyn:listOfSpatialComponents>
                 </compartment>
               </listOfCompartments>
               <listOfEvents>
                 <event useValuesFromTriggerTime="true">
                   <trigger initialValue="false" persistent="true">
                     <math xmlns="http://www.w3.org/1998/Math/MathML">
                       <apply><lt/><ci> c </ci><cn> 2 </cn></apply>
                     </math>
                   </trigger>
                   <dyn:listOfDynElements>
                     <dyn:dynElement dyn:idRef="2bad"/>
                     <dyn:dynElement dyn:metaIdRef="3 bad"/>
                   </dyn:listOfDynElements>
                 </event>
               </listOfEvents>
             </model>
           </sbml>"#,
        // the three groups classes that carry a groups:id, and both references of a member
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                 xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1"
                 groups:required="false">
             <model>
               <groups:listOfGroups>
                 <groups:group groups:id="1bad" groups:kind="collection">
                   <groups:listOfMembers groups:id="2bad">
                     <groups:member groups:id="3bad" groups:idRef="4 bad" groups:metaIdRef="5 bad"/>
                   </groups:listOfMembers>
                 </groups:group>
               </groups:listOfGroups>
             </model>
           </sbml>"#,
        // an external model definition: comp:id, comp:modelRef
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                 xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                 comp:required="true">
             <comp:listOfExternalModelDefinitions>
               <comp:externalModelDefinition comp:id="1bad" comp:source="a.xml" comp:modelRef="2bad"/>
             </comp:listOfExternalModelDefinitions>
           </sbml>"#,
        // a submodel: comp:id, comp:modelRef, comp:timeConversionFactor, comp:extentConversionFactor
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                 xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                 comp:required="true">
             <model id="m">
               <comp:listOfSubmodels>
                 <comp:submodel comp:id="1bad" comp:modelRef="2bad"
                                comp:timeConversionFactor="3bad"
                                comp:extentConversionFactor="4bad"/>
               </comp:listOfSubmodels>
             </model>
           </sbml>"#,
        // a port, which carries all four reference attributes
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                 xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                 comp:required="true">
             <model id="m">
               <comp:listOfPorts>
                 <comp:port comp:id="1bad" comp:idRef="2bad" comp:unitRef="3bad"
                            comp:metaIdRef="4 bad"/>
               </comp:listOfPorts>
             </model>
           </sbml>"#,
        // a deletion, which carries comp:id and comp:portRef
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                 xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                 comp:required="true">
             <model id="m">
               <comp:listOfSubmodels>
                 <comp:submodel comp:id="s" comp:modelRef="m">
                   <comp:listOfDeletions>
                     <comp:deletion comp:id="1bad" comp:portRef="2bad"/>
                   </comp:listOfDeletions>
                 </comp:submodel>
               </comp:listOfSubmodels>
             </model>
           </sbml>"#,
        // a replaced element and a replaced by, which carry the replacement attributes
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                 xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                 comp:required="true">
             <model id="m">
               <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
               <listOfSpecies>
                 <species id="sp" compartment="c">
                   <comp:listOfReplacedElements>
                     <comp:replacedElement comp:submodelRef="1bad" comp:deletion="2bad"
                                           comp:conversionFactor="3bad" comp:portRef="4bad"/>
                   </comp:listOfReplacedElements>
                   <comp:replacedBy comp:submodelRef="5bad" comp:portRef="6bad"/>
                 </species>
               </listOfSpecies>
             </model>
           </sbml>"#,
        // the recursive sBaseRef child
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                 xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                 comp:required="true">
             <model id="m">
               <comp:listOfPorts>
                 <comp:port comp:id="p" comp:idRef="sp">
                   <comp:sBaseRef comp:portRef="1bad" comp:unitRef="2bad"
                                  comp:metaIdRef="3 bad"/>
                 </comp:port>
               </comp:listOfPorts>
             </model>
           </sbml>"#,
        // the four Distributions classes that carry a `distrib:id`, in one document: the rule is one
        // row that names all four, so one document that breaks it on all four is what the coverage
        // test of the table needs.
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                 xmlns:distrib="http://www.sbml.org/sbml/level3/version1/distrib/version1"
                 distrib:required="true">
             <model id="m">
               <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
               <listOfParameters><parameter id="p" value="1" constant="true">
                 <distrib:listOfUncertainties distrib:id="1bad">
                   <distrib:uncertainty distrib:id="2bad">
                     <distrib:uncertParameter distrib:id="3bad" distrib:type="distribution">
                       <distrib:listOfUncertParameters distrib:id="4bad">
                         <distrib:uncertParameter distrib:type="externalParameter"
                                                  distrib:value="1"/>
                       </distrib:listOfUncertParameters>
                     </distrib:uncertParameter>
                     <distrib:uncertSpan distrib:id="5bad" distrib:type="range"
                                         distrib:valueLower="1" distrib:valueUpper="2"/>
                   </distrib:uncertainty>
                 </distrib:listOfUncertainties>
               </parameter></listOfParameters>
             </model>
           </sbml>"#,
        // layout: the identifier syntax half (`layout-10302`), one document that breaks it on the
        // layout class and on a glyph at once, so the row is pinned on both an identifier-bearing
        // class the union names and one of the glyph classes.
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                 xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
                 layout:required="false">
             <model id="m">
               <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
               <listOfSpecies>
                 <species id="s" compartment="c" constant="false" hasOnlySubstanceUnits="false"
                          boundaryCondition="false"/>
               </listOfSpecies>
               <layout:listOfLayouts>
                 <layout:layout layout:id="1bad">
                   <layout:dimensions layout:width="1" layout:height="1"/>
                   <layout:listOfSpeciesGlyphs>
                     <layout:speciesGlyph layout:id="2bad" layout:species="s">
                       <layout:boundingBox>
                         <layout:position layout:x="0" layout:y="0"/>
                         <layout:dimensions layout:width="1" layout:height="1"/>
                       </layout:boundingBox>
                     </layout:speciesGlyph>
                   </layout:listOfSpeciesGlyphs>
                 </layout:layout>
               </layout:listOfLayouts>
             </model>
           </sbml>"#,
    ];

    #[test]
    fn the_type_row_and_the_range_row_part_the_values_between_them() {
        // The same attribute carries two rules; the value decides which one is reported.
        let rules = |value: &str| {
            let document = Sbml::read_str(&document(value)).expect("well-formed XML");
            let mut reported = document
                .validate()
                .expect("validation runs")
                .into_iter()
                .map(|issue| issue.rule().to_string())
                .filter(|rule| rule.starts_with("qual-"))
                .collect::<Vec<_>>();
            reported.sort();
            reported
        };
        // A value that is not an integer violates the type rule, and only it.
        assert_eq!(rules("2.5"), vec!["qual-20307".to_string()]);
        assert_eq!(rules("string"), vec!["qual-20307".to_string()]);
        // A negative integer violates the range rule, and only it.
        assert_eq!(rules("-1"), vec!["qual-20313".to_string()]);
        // A well-formed value violates neither.
        assert!(rules("2").is_empty());
    }

    /// The four lexical forms of XML Schema's `boolean` are accepted, because the crate's own
    /// reader accepts them; anything else is reported.
    ///
    /// The regression this pins: before it, `fbc:strict="1"` (a valid document) was reported as a
    /// violation of the boolean rule of the FBC package, and `comp:required="1"` as one of the comp
    /// package's.
    #[test]
    fn the_boolean_rows_accept_the_four_lexical_forms() {
        let rules = |attribute: &str, value: &str| {
            let document =
                Sbml::read_str(&boolean_document(attribute, value)).expect("well-formed XML");
            document
                .validate()
                .expect("validation runs")
                .into_iter()
                .map(|issue| issue.rule().to_string())
                // The two rules the two attributes belong to, by the package of the rule: a rule
                // id is not spelled out here because the coverage matrix derives a rule's status
                // from the ids the sources mention, and a test must not look like an implementation.
                .filter(|rule| rule.starts_with("fbc-") || rule.starts_with("qual-"))
                .collect::<Vec<_>>()
        };
        for value in ["true", "false", "1", "0"] {
            assert!(rules("fbc:strict", value).is_empty(), "fbc:strict={value}");
            assert!(
                rules("qual:constant", value).is_empty(),
                "qual:constant={value}"
            );
        }
        for value in ["2", "yes", ""] {
            assert_eq!(rules("fbc:strict", value).len(), 1, "fbc:strict={value}");
            assert_eq!(
                rules("qual:constant", value).len(),
                1,
                "qual:constant={value}"
            );
        }
    }

    /// A Level 3 Version 1 document with one `<model>` and one qualitative species, whose
    /// `fbc:strict` (for `"fbc:strict"`) or `qual:constant` (for `"qual:constant"`) is `value` and
    /// whose other boolean is the valid `"true"`/`"false"`.
    fn boolean_document(attribute: &str, value: &str) -> String {
        let (strict, constant) = if attribute == "fbc:strict" {
            (value, "true")
        } else {
            ("false", value)
        };
        format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                     xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
                     xmlns:qual="http://www.sbml.org/sbml/level3/version1/qual/version1"
                     level="3" version="1" fbc:required="false" qual:required="false">
                 <model id="m" fbc:strict="{strict}">
                   <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <qual:listOfQualitativeSpecies>
                     <qual:qualitativeSpecies qual:id="s" qual:compartment="c"
                                              qual:constant="{constant}"/>
                   </qual:listOfQualitativeSpecies>
                 </model>
               </sbml>"#
        )
    }

    #[test]
    fn a_value_is_reported_once_per_element() {
        // The property read that detects the same problem runs once per accessor; the rule must be
        // reported once per element or the comparison sees duplicates.
        let document = Sbml::read_str(&document("2.5")).expect("well-formed XML");
        let reported = document
            .validate()
            .expect("validation runs")
            .into_iter()
            .filter(|issue| issue.rule() == "qual-20307")
            .count();
        assert_eq!(reported, 1);
    }

    /// A document whose qualitative species carries `maxLevel="{value}"`.
    fn document(value: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
               <sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1" xmlns:qual="http://www.sbml.org/sbml/level3/version1/qual/version1" qual:required="false">
                 <model id="m">
                   <listOfCompartments><compartment id="c" size="1" constant="true"/></listOfCompartments>
                   <listOfQualitativeSpecies>
                     <qualitativeSpecies qual:id="s" compartment="c" qual:maxLevel="{value}"/>
                   </listOfQualitativeSpecies>
                 </model>
               </sbml>"#
        )
    }
}
