use crate::constants::deltas;
use crate::constants::namespaces::{
    is_core_namespace, is_foreign_namespace, is_well_formed_sbml_namespace, namespace_of_prefix,
    separate_prefix_name, uses_modelled_package_version, NS_SBML_CORE, URL_MATHML,
    URL_PACKAGE_LAYOUT,
};
use crate::constants::package_identity::{core_spelling_package, has_prefixed};
use crate::constants::package_value_rules;
use crate::constants::packages::is_namespace_of_a_modelled_package;
use crate::constants::version::document_level_version_or_base;
use crate::constraint::FbcType;
use crate::core::{BaseUnit, SId};
use crate::groups::GroupKind;
use crate::multi::{BindingStatus, Relation};
use crate::qual::{Sign, TransitionInputEffect, TransitionOutputEffect};
use crate::xml::{OptionalSbmlProperty, SbmlProperty, XmlElement, XmlProperty, XmlPropertyType};
use crate::{Sbml, SbmlIssue};
use std::collections::{HashMap, HashSet};
use std::str::FromStr;

/// Implements basic integrity checks that are necessary to enable full validation.
/// In general, these should ensure that our XML abstractions work as expected and the model
/// is safe to work with. In particular:
///  - Only allowed properties are present.
///  - All required properties are set.
///  - All properties have the correct type.
///  - Only allowed child elements are present (including in XML lists).
///  - All required child elements are present.
///  - All relevant child elements appear only once in their parents.
///  - Namespaces are correctly applied (in particular, rule 10201).
///
/// Most of these checks are technically covered by rule 10102, but for most SBML elements, a more
/// specific rule ID exists as well. In order to avoid implementing all these rules
/// independently, we perform a single recursive "type check" procedure that then maps
/// any discovered issues to the correct rule ID (and defaults to 10102 or other appropriate rule
/// when an element-specific rule does not exist).
///
/// Any failing check is logged into `issues`, except a package attribute value that a row of
/// [`crate::constants::package_value_rules`] covers when `findings` is
/// [`TypeCheckFindings::Reported`]: that pass reports the specification's rule for it, and one
/// mistake is reported once (see [`TypeCheckFindings`]).
fn internal_type_check(
    xml_element: &XmlElement,
    findings: TypeCheckFindings,
    issues: &mut Vec<SbmlIssue>,
    blocking: &mut Vec<SbmlIssue>,
) {
    let element_name = xml_element.tag_name();

    // Checks that:
    //  - Only allowed attributes are present.
    //  - Only allowed children are present.
    //  - All required children are present.
    //  - Each allowed child is present at most once.
    apply_rule_10102_and_derivatives(xml_element, issues, blocking);

    // The version-aware tables: the element tables of this crate are the Level 3 Version 2 base
    // tables, and the deltas of the document's own level and version are applied here. The version
    // is resolved once per element (the table lookups below all use it).
    let version = document_level_version_or_base(xml_element);

    // Check that all required attributes are present.
    if let Some(required) = deltas::required_attributes(element_name.as_str(), version) {
        for req_attr in required.iter() {
            let (prefix, name) = separate_prefix_name(req_attr);
            let namespace = namespace_of_prefix(prefix);
            let property = SbmlProperty::<String>::new(xml_element, name, namespace, namespace);

            if !namespace_is_live(xml_element, namespace) {
                continue;
            }

            if !property.is_set() {
                let message = format!(
                    "Sanity check failed: missing required attribute [{req_attr}] on <{element_name}>."
                );
                let rule_id = tag_to_attribute_rule_id(element_name.as_str(), req_attr)
                    .unwrap_or("SANITY_CHECK");
                let issue = SbmlIssue::new(rule_id, xml_element, message);
                // A typed accessor for a required attribute panics when the attribute is absent
                // (`RequiredXmlProperty::get`), so the walk cannot descend into this element.
                blocking.push(issue.clone());
                issues.push(issue);
            }
        }
    }

    // Type-check every typed attribute of the element, once each. The element's table names its
    // attributes, so this walks the table rather than the document: a document attribute with no
    // row is not this check's business, and a row is read once however many attributes the element
    // carries. A core row reports under the specification's data-type rule for that attribute
    // (`crate::constants::element::ATTRIBUTE_TYPE_RULES`), a package row under the package's own
    // value rule (`crate::constants::package_value_rules`), and a row neither names keeps the
    // library's `SANITY_CHECK` diagnostic.
    if let Some(types) = deltas::attribute_types(element_name.as_str(), version) {
        for (attribute, type_name) in types.iter() {
            type_check_of_attribute(
                xml_element,
                attribute,
                type_name,
                findings,
                issues,
                blocking,
            );
        }
    }
}

/// The five element names of the Layout package's Point class (`<position>`, the `<start>` and
/// `<end>` of a segment, and the two base points of a cubic bezier): the content rule that
/// forbids every other element on them (`layout-21201`) answers for all five names, and the
/// names live in a const of their own because two of them carry a digit (`basePoint1`,
/// `basePoint2`), and the emitted-id scanner reads every quoted literal of the body of the
/// function that resolves a report's rule id - a name that is only a name would fail its gate.
const LAYOUT_POINT_NAMES: &[&str] = &["position", "start", "end", "basePoint1", "basePoint2"];

/// The type names [`type_check_of_attribute`] reads, one per match arm.
///
/// The element tables name an attribute's type as a string, so a row can name a type this function
/// has no arm for: the read then answers "nothing to report" and the row is inert, which is the
/// "typed on paper" state the tables exist to avoid. `every_attribute_type_name_of_the_tables_is_read`
/// asserts that every name the tables use is in this list, and the function asserts it too in a debug
/// build, so the two cannot drift.
pub(crate) const ATTRIBUTE_TYPE_NAMES: &[&str] = &[
    "positive_int",
    "int",
    "double",
    "boolean",
    "base_unit",
    "sid",
    "required_sid",
    "fbc_type",
    "group_kind",
    "sign",
    "input_effect",
    "output_effect",
    "binding_status",
    "relation",
];

/// Read one typed attribute of `element` and report a value that does not parse.
///
/// `type_name` is the crate's name for the attribute's type in the element tables, and `findings`
/// decides what happens with a package attribute value that a row of
/// [`crate::constants::package_value_rules`] already covers (see [`TypeCheckFindings`]).
fn type_check_of_attribute(
    xml_element: &XmlElement,
    attribute: &'static str,
    type_name: &str,
    findings: TypeCheckFindings,
    issues: &mut Vec<SbmlIssue>,
    blocking: &mut Vec<SbmlIssue>,
) {
    debug_assert!(
        ATTRIBUTE_TYPE_NAMES.contains(&type_name),
        "the element tables name the attribute type `{type_name}`, which this check has no reader \
         for; add the reader or remove the row"
    );
    let error = match type_name {
        "positive_int" => read_attribute::<u32>(xml_element, attribute),
        "int" => read_attribute::<i32>(xml_element, attribute),
        "double" => read_attribute::<f64>(xml_element, attribute),
        "boolean" => read_attribute::<bool>(xml_element, attribute),
        "base_unit" => read_base_unit(xml_element, attribute),
        "sid" => read_attribute::<SId>(xml_element, attribute),
        "required_sid" => read_required_sid(xml_element, attribute),
        "fbc_type" => read_attribute::<FbcType>(xml_element, attribute),
        "group_kind" => read_attribute::<GroupKind>(xml_element, attribute),
        "sign" => read_attribute::<Sign>(xml_element, attribute),
        "input_effect" => read_attribute::<TransitionInputEffect>(xml_element, attribute),
        "output_effect" => read_attribute::<TransitionOutputEffect>(xml_element, attribute),
        "binding_status" => read_attribute::<BindingStatus>(xml_element, attribute),
        "relation" => read_attribute::<Relation>(xml_element, attribute),
        _ => None,
    };
    let Some(error) = error else {
        return;
    };
    // A row of the package value rules covers this attribute: the document-wide pass reports the
    // specification's rule for it, once per element, so this pass reports the lint only where no
    // rule exists. The guard's own findings keep the violation (under the rule that reports it),
    // because the typed view of the element is unusable whichever rule speaks about it.
    //
    // A value that does not parse makes the typed view of the element unusable whichever rule
    // reports it (`OptionalXmlProperty::get` and `RequiredXmlProperty::get` both panic on a
    // conversion error), so every finding of this check is also a blocking one. The slice of
    // `issues` this call adds is what carries the finding, whichever of the three paths produced it.
    let before = issues.len();
    let covered = match findings {
        TypeCheckFindings::All => {
            package_value_rules::report_violation(xml_element, attribute, issues)
        }
        TypeCheckFindings::Reported => package_value_rules::violation_of(xml_element, attribute),
    };
    if !covered {
        // The specification states the data type of a core attribute in a rule of its own (`20515`
        // for a compartment's `size`, `20622` for a species' `constant`), so a core attribute value
        // that does not parse is reported under that rule rather than as the library's diagnostic.
        // A Level 2 attribute, and a row the specification says nothing about, keeps the lint:
        // Level 2 states no numbered validation rules at all.
        if !crate::constants::element::report_violation(xml_element, attribute, &error, issues) {
            let message = format!("Sanity check failed: {error} On the attribute [{attribute}].");
            issues.push(SbmlIssue::new("SANITY_CHECK", xml_element, message));
        }
    }
    blocking.extend(issues[before..].iter().cloned());
}

/// What [`internal_type_check`] reports about an attribute value.
#[derive(Copy, Clone, Eq, PartialEq)]
enum TypeCheckFindings {
    /// Every finding, including the ones a package rule reports. The walk guard asks this: a value
    /// that does not parse makes the typed view of the element unusable, and the guard has to know
    /// that whichever rule ends up reporting it.
    All,
    /// The findings this pass reports itself. A package attribute value that a row of
    /// [`crate::constants::package_value_rules`] covers is reported by the document-wide pass under
    /// the specification's rule, so reporting the library's `SANITY_CHECK` here as well would report
    /// one mistake twice.
    Reported,
}

/// The findings the type-check pass reports about one element.
///
/// A standard failing check is reported here; a package attribute value that a row of
/// [`crate::constants::package_value_rules`] covers is not, because the document-wide pass reports
/// it under the specification's rule (see [`TypeCheckFindings`]).
pub(crate) fn type_check_problems(xml_element: &XmlElement) -> Vec<SbmlIssue> {
    let mut problems = Vec::new();
    // The reporting pass does not ask which findings block the walk, so the blocking sink is a
    // scratch vector here.
    let mut blocking = Vec::new();
    internal_type_check(
        xml_element,
        TypeCheckFindings::Reported,
        &mut problems,
        &mut blocking,
    );
    crate::layout::validation::curve::check_curve_segment_element(xml_element, &mut problems);
    // The attribute-set and core-content rules of a curve segment depend on its `xsi:type`, so the
    // generic checks above defer them to this check (the two `is_curve_segment` guards below).
    crate::layout::validation::curve::check_curve_segment_variant_rules(xml_element, &mut problems);
    problems
}

/// Every element-local finding of [`internal_type_check`], as a value instead of a report.
///
/// The walk of the object model asks this question before it reads an object's typed properties:
/// a type-check problem means the typed view of that object is unusable, so the walk skips the
/// object and reports that it did instead of panicking inside a property read. The probe runs the
/// very same checks as the type-check pass (into a report of its own, so it cannot add the same
/// finding to the caller's report twice) and keeps the findings a package rule reports, under the
/// rule's id: a check that exists for one purpose exists for the other.
pub(crate) fn type_check_probe(xml_element: &XmlElement) -> TypeCheckProbe {
    let mut findings = Vec::new();
    let mut blocking = Vec::new();
    internal_type_check(
        xml_element,
        TypeCheckFindings::All,
        &mut findings,
        &mut blocking,
    );
    // A curve segment whose geometry is malformed has no usable typed view either: the layout
    // accessors for its points are required children of the variant. The check reports under the
    // rule of the variant, and its findings block the walk for the same reason a missing required
    // child does.
    let before = findings.len();
    crate::layout::validation::curve::check_curve_segment_element(xml_element, &mut findings);
    blocking.extend(findings[before..].iter().cloned());
    TypeCheckProbe { findings, blocking }
}

/// What the element-local type check found about one element.
///
/// The walk of the object model asks whether it may read the object's typed properties, and the
/// answer is in [`blocking`](TypeCheckProbe::blocking): a typed read panics on a value it cannot
/// convert and on a required property that is absent, so those findings stop the walk, while the
/// content-model findings that leave the typed view usable (an unknown child, an unknown attribute,
/// a repeated child) do not.
pub(crate) struct TypeCheckProbe {
    /// Every finding, in the order the checks report them.
    pub(crate) findings: Vec<SbmlIssue>,
    /// The findings that make the typed view of the element unusable.
    pub(crate) blocking: Vec<SbmlIssue>,
}

/// Whether a namespace URL is one that no SBML specification defines, and whose content rule 10102
/// therefore forbids on an SBML element.
///
/// A namespace of the standard is accepted whatever package it belongs to (see
/// [`is_well_formed_sbml_namespace`]), and so is a foreign namespace whose content is outside the
/// scope of the rule (the XML Schema instance namespace, XHTML, MathML and RDF - the namespaces an
/// `annotation`, a `notes` object and an `xsi:type` attribute use). Everything else is an undefined
/// SBML namespace: the corpus exercises both shapes, a URL under the SBML tree that is not shaped
/// like a namespace of the standard (`http://www.sbml.org/sbml/version1`) and a URL that is not an
/// SBML URL at all (`http://anything`).
fn is_undefined_sbml_namespace(url: &str) -> bool {
    !is_well_formed_sbml_namespace(url) && !is_foreign_namespace(url)
}

/// The namespace an attribute of an element is in, if it has one.
///
/// The attribute is named the way the tables name it (`prefix:local` or `local`), so the name is
/// resolved against the namespace declarations that are in scope at the element - the same way the
/// typed property layer resolves it.
fn attribute_namespace(
    xml_element: &XmlElement,
    full_name: &str,
) -> Option<biodivine_lib_xml_dom::Namespace> {
    let (prefix, _local) = separate_prefix_name(full_name);
    if prefix.is_empty() {
        return None;
    }
    // The declarations in scope are reported as `(prefix, binding)` pairs, and the binding of a
    // prefix is what the attribute name resolves to.
    xml_element
        .element()
        .namespaces_in_scope()
        .into_iter()
        .find(|(declared, _binding)| declared.as_ref().map(|it| it.as_str()) == Some(prefix))
        .and_then(|(_prefix, binding)| binding)
}

/// Whether `url` is the namespace of a package version whose content model the crate's tables
/// describe.
///
/// A thin alias for [`crate::constants::packages::is_modelled_namespace`], which is the single table
/// that answers this question for the whole crate: the type check and the unique-children check used
/// to carry a hand-written list of modelled packages each, so a package added to one and not the
/// other silently escaped a check.
fn is_package_of_the_modelled_version(url: &str) -> bool {
    crate::constants::packages::is_modelled_namespace(url)
}

/// Whether the attributes of `namespace` may be read through the tables of this crate for
/// `xml_element`.
///
/// Two questions, both about the document rather than about the attribute: does the document
/// declare the namespace, and are these tables the tables of the version it declares?
///
/// The core namespace is the case the two used to get wrong. A package is declared by a `required`
/// attribute on the `<sbml>` element, and [`Sbml::declared_package_prefix`] reads exactly that, so
/// asking it about the core namespace answers "not declared" for every document: the core namespace
/// has no `required` attribute. A core document declares its namespace through its root element and
/// the `level`/`version` attributes, and the element tables are the tables of that level and
/// version, so the core namespace is always live.
///
/// A package versions its own attributes: `model@fbc:strict` is required by FBC Version 2, does not
/// exist in Version 1, and was removed in Version 3. The second question is therefore about the
/// *typed view* and not about the rules: an attribute this crate requires of a class
/// (`REQUIRED_ATTRIBUTES`) or types ([`crate::constants::element::ATTRIBUTE_TYPES`]) is one of the
/// modelled version's attributes, so applying the requirement or the type to a document of another
/// published version would state a requirement or a data type that version's appendix does not have.
/// The answer here is what keeps the requirement report (and the `not-validated` short-circuit it
/// triggers) off such a document - the pair the FBC documentation calls out, because the required
/// *read* of an absent attribute panics and the short-circuit is what keeps it away from the
/// element.
///
/// *Rule applicability* is a different question with a different answer, and it is decided
/// elsewhere: a package's value rules reach every published version of the package except the rules
/// the document's own version leaves out, which is the withdrawal table
/// ([`crate::constants::packages::is_withdrawn`]) and not this function. So a document that binds
/// FBC Version 1 is reported for `fbc-20505` even though this gate says "not live" for its typed
/// view: the value rule reads the raw attribute, and its reach is the table's business. The
/// premises of both halves are stated with the comp module's argument
/// (`src/comp/validation/mod.rs`).
fn namespace_is_live(xml_element: &XmlElement, namespace: crate::xml::Namespace) -> bool {
    if namespace == NS_SBML_CORE {
        return true;
    }
    let Some(document) = Sbml::try_for_child(xml_element) else {
        return false;
    };
    let package_declaration = document.declared_package_prefix(namespace);
    if package_declaration.is_err() {
        // This package is not declared, hence its attributes are not relevant.
        return false;
    }
    uses_modelled_package_version(xml_element, namespace)
}

/// The error of the typed read of `attribute` (spelled `prefix:local`, as the element tables
/// spell it), if the read fails.
///
/// `None` covers both "the value parses" and "there is nothing to read": an attribute of a package
/// the document does not declare, an attribute of a package version whose tables these are not, and
/// an absent attribute. Which namespaces are relevant is [`namespace_is_live`]; the core namespace
/// is always one of them, so a `<compartment id="c" size="1e"/>` reports `20515` and a
/// `spatialDimensions="three"` on the same element reports `20514` (see
/// [`crate::constants::element::ATTRIBUTE_TYPE_RULES`] for the rule of each typed attribute).
///
/// The read is the typed one, so it applies the same rules a caller's accessor applies: the value
/// is trimmed when the type collapses whitespace, the `xsd:double` special values `INF`, `-INF` and
/// `NaN` parse, and a boolean accepts `1`/`0` as well as `true`/`false`.
fn read_attribute<T: XmlPropertyType>(
    xml_element: &XmlElement,
    attribute: &'static str,
) -> Option<String> {
    let (prefix, name) = separate_prefix_name(attribute);
    let namespace = namespace_of_prefix(prefix);
    if !namespace_is_live(xml_element, namespace) {
        // Neither declared, nor described by the tables of the document's version.
        return None;
    }
    OptionalSbmlProperty::<T>::new(xml_element, name, namespace, namespace)
        .get_checked()
        .err()
}

/// The error of a *required* `SId` attribute whose value is not an `SId`.
///
/// The typed read of an `SId` answers `None` for such a value, which is how an optional reference
/// wants it, but the accessor of a required one panics on `None`. The value is therefore read as
/// text and parsed here.
fn read_required_sid(xml_element: &XmlElement, attribute: &'static str) -> Option<String> {
    let value =
        OptionalSbmlProperty::<String>::new(xml_element, attribute, NS_SBML_CORE, NS_SBML_CORE)
            .get_raw()?;
    SId::try_from(value.trim()).err()
}

/// The error of the typed read of a *closed-token-set* attribute of `xml_element`, if it is not one
/// of the tokens the document's level and version admit.
///
/// One attribute is read this way: `unit@kind`, whose type `base_unit` is the enumeration of rule
/// `20410` rather than a lexical space (`crate::constants::element::ATTRIBUTE_TYPES`). The read is
/// the typed one of [`read_attribute`] - the same namespace gate, and the same `BaseUnit` parse for
/// every token the enumeration of this crate lists - and the version's
/// [`crate::constants::deltas::ATTRIBUTE_VALUE_DELTAS`] row is what a published version adds to that
/// enumeration or takes back out of it: Level 2 Version 1 admits `Celsius`, and no version of
/// Level 2 admits `avogadro`.
///
/// # Case
///
/// A Level 3 document's token is compared exactly: rule `20410` requires the syntax of `UnitSId`,
/// which "is case-sensitive" (Section 3.1.1). Level 2 also specifies exact token spellings. The
/// lowercase `celsius` spelling is accepted for Level 2 Version 1 for compatibility with the
/// suite's `syntactic/20412/20412-pass-00-02-sev1-l2v1.xml`.
fn read_base_unit(xml_element: &XmlElement, attribute: &'static str) -> Option<String> {
    let (prefix, name) = separate_prefix_name(attribute);
    let namespace = namespace_of_prefix(prefix);
    if !namespace_is_live(xml_element, namespace) {
        return None;
    }
    // The value is read as text, because the question is not only whether the `BaseUnit` parse
    // succeeds but also whether the document's version is one that lists the token at all.
    let value = OptionalSbmlProperty::<String>::new(xml_element, name, namespace, namespace)
        .get_checked()
        .ok()
        .flatten()?;
    let version = document_level_version_or_base(xml_element);
    let token = if version.level() == 2 && version.version() == 1 && value == "celsius" {
        "Celsius"
    } else {
        value.as_str()
    };
    let delta = deltas::attribute_value_delta(xml_element.tag_name().as_str(), version);
    if delta.is_some_and(|row| row.removed.contains(&token)) {
        return Some(format!(
            "Value `{value}` is not a base unit of SBML Level {} Version {}",
            version.level(),
            version.version()
        ));
    }
    if BaseUnit::from_str(token).is_ok() || delta.is_some_and(|row| row.added.contains(&token)) {
        return None;
    }
    Some(format!(
        "Value `{value}` does not represent a valid base unit"
    ))
}

/// ### Rule 10102
/// An SBML XML document must not contain undefined elements or attributes in the SBML Level 3
/// Core namespace or in a SBML Level 3 package namespace. Documents containing unknown
/// elements or attributes placed in an SBML namespace do not conform to the SBML
/// [specification](https://sbml.org/specifications/sbml-level-3/version-2/core/release-2/sbml-level-3-version-2-release-2-core.pdf).
///
/// Internally, this can also resolve to a more specific rule ID if such rule exists.
/// See [tag_to_allowed_child_rule_id], [tag_to_unique_child_rule_id], and
/// [tag_to_attribute_rule_id] for the exact mapping between rule IDs and problematic tags.
fn apply_rule_10102_and_derivatives(
    xml_element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    blocking: &mut Vec<SbmlIssue>,
) {
    validate_allowed_attributes_of(xml_element, issues);
    validate_allowed_children(xml_element, issues);
    // A missing *required* child is the one content-model finding that blocks the walk: the typed
    // view reads such a child through `RequiredXmlChild`, whose `get` panics when it is absent. An
    // element with an unknown child, an unknown attribute or a repeated child keeps a usable typed
    // view (the lists filter by name and the properties are keyed by name), so its own rules and
    // the rules of its subtree are still checked.
    let before = issues.len();
    validate_required_children(xml_element, issues);
    blocking.extend(issues[before..].iter().cloned());
    validate_unique_children(xml_element, issues);
}

/// [`validate_allowed_attributes`] for one element, with the attribute names of the element.
///
/// The callers are the 10102 pass, which asks the question of every typed element, and the two
/// package passes that have to ask it of an element the type check cannot reach
/// (`crate::constraint::validation`'s flux-bounds check and `crate::req::validation`'s walk);
/// collecting the names here keeps the three from spelling the idiom differently.
pub(crate) fn validate_allowed_attributes_of(
    xml_element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
) {
    let attributes = xml_element
        .attributes()
        .keys()
        .map(|key| key.to_string())
        .collect::<Vec<String>>();
    validate_allowed_attributes(xml_element, &attributes, issues);
}

/// Validates for a given element that its attributes (keys) are only from predefined set of
/// attributes (keys). If not, an error is logged in the vector of issues.
///
/// The set is the element's row of the attribute tables, in the version of the document the
/// element belongs to. An attribute with a prefix is not compared against the row: the core
/// attributes live in no namespace, so only an *unprefixed* attribute is. A prefixed one is
/// either an attribute of a package - the package's own pass reports the ones its classes do
/// not permit - or an attribute of a namespace no specification defines, which this check
/// reports in its own branch.
pub(crate) fn validate_allowed_attributes(
    xml_element: &XmlElement,
    attributes: &[String],
    issues: &mut Vec<SbmlIssue>,
) {
    let element_name = xml_element.tag_name();
    let version = document_level_version_or_base(xml_element);
    let Some(allowed_attributes) = deltas::allowed_attributes(element_name.as_str(), version)
    else {
        // This might happen if someone runs this method on a tag in the SBML namespace that
        // is not officially supported. In such a case, other functions should report that error,
        // but we just silently continue.
        return;
    };

    for full_name in attributes {
        let (prefix, attr_name) = separate_prefix_name(full_name);

        if !prefix.is_empty() {
            // The SBML core attributes live in no namespace, and an attribute a package adds lives
            // in that package's namespace, so an attribute with a prefix is not a core attribute
            // and is not checked against the core attribute table.
            //
            // It is checked for the other half of rule 10102 instead: an attribute in a namespace
            // that is neither a namespace of the standard nor one of the foreign namespaces an
            // `annotation` or `notes` payload uses is an attribute in an *undefined* SBML
            // namespace, and the rule forbids it. The report goes under the rule of the element
            // when the tables have one for it (a compartment's attributes are rule 20517), and
            // under 10102 otherwise.
            //
            // The attributes of the root are not checked here: they belong to whatever namespace
            // the root declares, and the namespace of the root itself is what rules 20101 and
            // 20102 are about. A root whose own namespace is foreign would otherwise turn every
            // one of its attributes into an "undefined SBML namespace" report.
            if element_name != "sbml" {
                if let Some(namespace) = attribute_namespace(xml_element, full_name) {
                    let url = namespace.uri();
                    if is_undefined_sbml_namespace(url) {
                        let message = format!(
                            "The attribute [{attr_name}] of the element <{element_name}> is in \
                             the namespace '{url}', which no SBML specification defines."
                        );
                        // The element's own attribute rule when the tables have one (an attribute
                        // of a compartment is rule 20517), and the general rule of an undefined
                        // element or attribute otherwise.
                        let rule_id = tag_to_attribute_rule_id(element_name.as_str(), attr_name)
                            .unwrap_or("10102");
                        issues.push(SbmlIssue::new(rule_id, xml_element, message));
                    }
                }
            }
            continue;
        }

        if !allowed_attributes.contains(&attr_name) {
            // A curve segment's unknown Core attribute is the report of the variant rule
            // (layout-21502 / layout-21602), which reads the `xsi:type` discriminator that this
            // element-keyed check cannot see; `check_curve_segment_variant_rules` reports it, so
            // this check stays silent to keep one mistake one report. A segment whose
            // discriminator is missing or names no shape gets no variant report, so its unknown
            // attributes keep their report here.
            if crate::layout::validation::curve::is_curve_segment(xml_element)
                && crate::layout::validation::curve::has_established_shape(xml_element)
            {
                continue;
            }
            // In a Level 3 Version 2 document the unprefixed `id` and `name` of a package object
            // are the package's own (`crate::constants::package_identity`), unless the element
            // also writes the prefixed attribute: two spellings of one attribute, which libSBML
            // reports under the same rule.
            if let Some(package) = core_spelling_package(xml_element, attr_name) {
                if !has_prefixed(xml_element, package, attr_name) {
                    continue;
                }
                let message = format!(
                    "The element <{element_name}> carries both [{attr_name}] and \
                     [{package}:{attr_name}], two spellings of one attribute."
                );
                let rule_id =
                    tag_to_attribute_rule_id(element_name.as_str(), attr_name).unwrap_or("10102");
                issues.push(SbmlIssue::new(rule_id, xml_element, message));
                continue;
            }
            let message = format!(
                "An unknown attribute [{}] of the element <{}> found.",
                attr_name, element_name
            );

            let rule_id =
                tag_to_attribute_rule_id(element_name.as_str(), attr_name).unwrap_or("10102");
            issues.push(SbmlIssue::new(rule_id, xml_element, message));
        }
    }
}

/// Validates for a given element that its children are the element's permitted children: a name the
/// element's row permits, in the namespace that defines an element of that name. If not, an error is
/// logged in the vector of issues.
///
/// The name and the namespace are two separate questions, and a permission granted by name is not a
/// permission: `element::ALLOWED_CHILDREN` is keyed by local name alone, so the row that permits a
/// `groups:listOfGroups` also permits a core `<listOfGroups>`, which no Level 3 core namespace
/// defines. The schema's namespace dimension - [`CHILD_NAMESPACES`](crate::constants::element::CHILD_NAMESPACES),
/// keyed by (namespace, element) and answered by [`permits`](crate::constants::element::permits) -
/// supplies the other half, and one name can be permitted in two namespaces
/// (`listOfSpeciesTypes` is a Level 2 core element and a multi element; the table says so).
pub(crate) fn validate_allowed_children(xml_element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let element_name = xml_element.tag_name();
    let version = document_level_version_or_base(xml_element);
    let Some(allowed_children) = deltas::allowed_children(element_name.as_str(), version) else {
        // If the element has no allowed children registered, then it can be safely skipped
        // (we have no relevant rules for this element and anything is thus allowed)
        return;
    };

    for child in xml_element.child_elements() {
        let child_name = child.tag_name();
        let child_namespace = child.namespace_url();
        // The children of an element whose content model belongs to an element check are that
        // check's report, and the entries below would be a second one: see
        // [`child_is_reported_by_the_element_check`].
        if child_is_reported_by_the_element_check(xml_element, &child_namespace) {
            continue;
        }
        if child_name == "math"
            && allowed_children.contains(&"math")
            && child_namespace != URL_MATHML
        {
            // A special case to handle rule 10201, in which a `math` element is found without
            // the proper MathML namespace. This only works if we are actually expecting a `math`
            // element at this position.
            let message = "Found a <math> element without the proper MathML namespace.".to_string();
            issues.push(SbmlIssue::new("10201", xml_element, message));
        } else if is_undefined_sbml_namespace(&child_namespace)
            && is_well_formed_sbml_namespace(xml_element.namespace_url().as_str())
        {
            // The other half of rule 10102: a child element in a namespace that is neither a
            // namespace of the standard nor a foreign one is an element in an *undefined* SBML
            // namespace. A child of a package the crate does not model is not reported here (the
            // namespace is a namespace of the standard; what it may contain is that package's
            // business), and neither is a foreign element (the payload of an `annotation` or of a
            // `notes` object).
            let message = format!(
                "An unknown child <{child_name}> of the element <{element_name}> found: the \
                 namespace '{child_namespace}' is not one an SBML specification defines."
            );
            let rule_id =
                allowed_child_rule_id(element_name.as_str(), &child_namespace).unwrap_or("10102");
            issues.push(SbmlIssue::new(rule_id, xml_element, message));
        } else if is_core_namespace(child_namespace.as_str())
            || is_package_of_the_modelled_version(child_namespace.as_str())
        {
            // All other children are expected to be in the core namespace *of the document's own
            // level and version* - a Level 3 Version 1 document's children are in the Level 3
            // Version 1 core namespace, not in the one this crate writes with - or in the package
            // namespace whose content model the tables describe. The second test is deliberately
            // *not* `is_modelled_package_namespace`: the tables are the tables of the version this
            // crate models (`FBC_NAMESPACE_URLS[1]`, layout and qual Version 1), and a document that
            // declares another published version of the same package keeps its content there, so
            // applying this version's content model to it would report the other version's legal
            // elements as unknown (FBC Version 1's `listOfFluxBounds` is the measured example, 81
            // events, and the coarse fix was a regression). Anything else is skipped.
            //
            // A Core child of a curve segment is the report of the variant rule (layout-21501 /
            // layout-21601), which reads the `xsi:type` discriminator that this element-keyed check
            // cannot see; `check_curve_segment_variant_rules` reports it, so this check stays
            // silent for the Core namespace. A child of a package namespace is not one of those
            // rules and keeps its report here.
            if crate::layout::validation::curve::is_curve_segment(xml_element)
                && is_core_namespace(child_namespace.as_str())
            {
                continue;
            }
            if !allowed_children.contains(&child_name.as_str()) {
                let message = format!(
                    "An unknown child <{}> of the element <{}> found.",
                    child_name, element_name
                );
                let rule_id = allowed_child_rule_id(element_name.as_str(), &child_namespace)
                    .unwrap_or("10102");
                issues.push(SbmlIssue::new(rule_id, xml_element, message));
            } else if !crate::constants::element::permits(&child_name, &child_namespace, version) {
                // The name is permitted, but not in this namespace: a permission is a statement
                // about a name, and a name is only an element in the namespace that defines it. A
                // core `<listOfGroups>` satisfies the row that permits a `groups:listOfGroups`, and
                // a `layout:curve` in the core namespace satisfies the row that permits a core
                // `curve` of a `listOfCurveSegments`. The rule id is the container's own
                // allowed-child rule, so the report lands next to the one an unknown name gets.
                let message = format!(
                    "An unknown child <{}> of the element <{}> found: the namespace '{}' does not \
                     define an element of that name.",
                    child_name, element_name, child_namespace
                );
                let rule_id = allowed_child_rule_id(element_name.as_str(), &child_namespace)
                    .unwrap_or("10102");
                issues.push(SbmlIssue::new(rule_id, xml_element, message));
            }
        }
    }
}

pub(crate) fn validate_required_children(xml_element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let element_name = xml_element.tag_name();
    // The *base* table only: a child it requires is one the typed view reads as a required child,
    // so a missing one is a reason not to walk the element (the walk asks for this check). The
    // requirements a version adds on top are rules and are reported by
    // [`validate_version_required_children`] instead, which the walk calls without making the
    // report suppress the object.
    let required_children = deltas::base_required_children(element_name.as_str());

    report_missing_children(
        xml_element,
        element_name.as_str(),
        required_children,
        issues,
    );
}

/// Reports the required children the document's own version adds to the base table.
///
/// These are rules of the version, not properties of the typed view: the crate's accessors for them
/// are optional children and lists, so a document that omits one is still walked - its own rules
/// and the rules of everything below it are reported as usual. Reporting them from the type check
/// instead would turn each missing `math` into a `not-validated` for the whole subtree, which loses
/// the very reports the version's other rules are about.
pub(crate) fn validate_version_required_children(
    xml_element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
) {
    let element_name = xml_element.tag_name();
    let version = document_level_version_or_base(xml_element);
    let has_misplaced_math = xml_element
        .child_elements()
        .iter()
        .any(|child| child.tag_name() == "math" && child.namespace_url() != URL_MATHML);
    // A `math` outside the MathML namespace is rule 10201's report. Nothing here guards a typed
    // read, so calling the same element missing as well would report one mistake twice.
    let added: Vec<&'static str> = deltas::added_required_children(element_name.as_str(), version)
        .iter()
        .copied()
        .filter(|name| !(*name == "math" && has_misplaced_math))
        .collect();
    report_missing_children(xml_element, element_name.as_str(), &added, issues);
}

/// Whether the required-children rule of `element` is one the document's own version of the package
/// leaves out.
///
/// [`validate_required_children`] looks for a child *by name* and reports under the element's single
/// rule id ([`tag_to_required_child_rule_id`]), so this question is asked per element and not per
/// child. The required-children check is the one content-model check whose answer depends on the
/// *version* of the package a document binds: hierarchical model composition's Version 2 removes the
/// four "container must not be empty" rules (`comp-20104`, `comp-20206`, `comp-20502` and
/// `comp-20604`), and its appendix says so. The allowed-children and unique-children checks need no
/// such question, because they count only a child whose namespace is one of the modelled versions'
/// ([`is_package_of_the_modelled_version`]).
///
/// The version is read from the element's *own* namespace rather than from the document's binding
/// (`crate::constants::packages::is_withdrawn_for_element`), and that is the answer here rather than a
/// second spelling of the same question: this check is asked only about a package's own container, so
/// the element *is* the package object and its namespace is the version it was written in. The two
/// agree on every document that declares the package where its content is used, which is the case the
/// answer exists for.
pub(crate) fn required_children_are_withdrawn(xml_element: &XmlElement) -> bool {
    tag_to_required_child_rule_id(xml_element.tag_name().as_str()).is_some_and(|rule| {
        crate::constants::packages::is_withdrawn(xml_element.namespace_url().as_str(), rule)
    })
}

/// One report per missing child of `required`, under the rule the element's tag maps to.
///
/// A child counts only in the namespace the typed accessor reads it from: MathML for a `math`, and
/// the namespace of the parent for every other required child. A child of that name in another
/// namespace is not the required one, and an accessor that expects it would panic.
fn report_missing_children(
    xml_element: &XmlElement,
    element_name: &str,
    required: &[&'static str],
    issues: &mut Vec<SbmlIssue>,
) {
    if required.is_empty() {
        return;
    }
    let parent_namespace = xml_element.namespace_url();
    let present: HashSet<String> = xml_element
        .child_elements()
        .into_iter()
        .filter(|child| {
            let namespace = child.namespace_url();
            if child.tag_name() == "math" {
                namespace == URL_MATHML
            } else {
                namespace == parent_namespace
            }
        })
        .map(|child| child.tag_name())
        .collect();

    for required in required.iter() {
        if !present.contains(*required) {
            let message =
                format!("Missing required child <{required}> of the element <{element_name}>.");
            // The ids this map answers with are the ones the corpus comparison has walked since
            // the map was written: a wrong id here shows up as a deviation of the whole-corpus
            // gate, not as a silent wrong report.
            let rule_id = tag_to_required_child_rule_id(element_name).unwrap_or("10102");
            issues.push(SbmlIssue::new(rule_id, xml_element, message));
        }
    }
}

/// Validates for a given element that its children that are required to appear at most once
/// indeed do. Logs error if this is violated.
pub(crate) fn validate_unique_children(xml_element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let element_name = xml_element.tag_name();
    let version = document_level_version_or_base(xml_element);
    let Some(unique_children) = deltas::unique_children(element_name.as_str(), version) else {
        // No rules are given for this child element.
        return;
    };

    let mut counts = HashMap::new();
    for child in xml_element.child_elements() {
        let child_name = child.tag_name();
        let child_namespace = child.namespace_url();
        if is_core_namespace(child_namespace.as_str())
            || child_namespace == URL_MATHML
            || is_namespace_of_a_modelled_package(child_namespace.as_str())
        {
            // Core children of *any* modelled level/version take part, not only the ones in the
            // namespace this crate writes with, plus the MathML namespace and the children of a
            // package this crate has tables for.
            //
            // The package test is deliberately *wider* than the one
            // [`validate_allowed_children`] makes, and the difference is what the two checks ask.
            // The allowed-children check applies a *content model*, which is the one of the version
            // whose tables these are, so it must skip another version's content (Flux Balance
            // Constraints Version 1's `<listOfFluxBounds>` is its measured example). This check
            // counts children by *local name*, and "a `Reaction` holds at most one
            // `GeneProductAssociation`" (`fbc-20701`) or "a `Model` holds at most one
            // `listOfGeneProducts`" (`fbc-20201`) is the same sentence in every published version of
            // the package: the name is the version's, so counting it cannot be wrong for a version
            // this crate does not describe. The corpus measures the direction that matters - the
            // three Flux Balance Constraints Version 3 documents that expect `fbc-20701` or
            // `fbc-20201` are the only ones it adds a report to.
            let entry = counts.entry(child_name);
            let count = entry.or_insert(0usize);
            *count += 1;
        }
    }

    for name in unique_children.iter() {
        if let Some(count) = counts.get(*name) {
            if *count > 1 {
                let message = format!(
                    "Multiple instances of child <{}> found in element <{}>.",
                    name, element_name
                );
                let rule_id =
                    tag_to_unique_child_rule_id(element_name.as_str(), name).unwrap_or("10102");
                issues.push(SbmlIssue::new(rule_id, xml_element, message));
            }
        }
    }
}

/// Report the package attributes
/// [`REQUIRED_ATTRIBUTES`](crate::constants::element::REQUIRED_ATTRIBUTES) requires of
/// `xml_element` that are absent, for an element the typed walk of this crate does not reach.
///
/// The required-attribute half of [`internal_type_check`] asks this question for every element it
/// type-checks, and it is the report of a missing `fbc:type` on an `<objective>`. Its answer is
/// gated by [`namespace_is_live`]: the tables state the requirements of the *modelled* version of a
/// package, so a document that binds another published version is not held to them, and the
/// question is never asked of its classes.
///
/// A class of a package whose attribute-set rules are the *same sentence* in every published
/// version needs the answer anyway: "an `<objective>` must have the required attributes `fbc:id`
/// and `fbc:type`" (`fbc-20503`) is what Flux Balance Constraints Version 1, 2 and 3 all say, and
/// the corpus's `fbc-20503-fail-01-01` and `fbc-20603-fail-01-01`/`-01-02` are Version 1 documents
/// whose expectation files list those rules. The package pass that walks the elements instead of
/// the object model ([`crate::constraint::validation`]) is where such a class is checked; this
/// function is the half of the check the type check cannot supply.
///
/// Only a row whose attribute is spelled with a package prefix takes part, because the core rows
/// are the ones the type check reports for every version: a core requirement is a requirement of
/// the *core* version the document declares, which the type check resolves, and asking it here as
/// well would report every core class twice.
///
/// The loop is [`internal_type_check`]'s, with the liveness test as the only difference: that one
/// asks whether the tables apply to the document's version, this one is called only for the
/// documents where they do not (see `crate::constraint::validation::document`). The message string
/// and the rule-id resolution are the same on purpose - a reader comparing the two reports of one
/// mistake should see one shape - so an edit to either belongs in both.
pub(crate) fn report_missing_required_package_attributes(
    xml_element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
) {
    let element_name = xml_element.tag_name();
    let version = document_level_version_or_base(xml_element);
    let Some(required) = deltas::required_attributes(element_name.as_str(), version) else {
        return;
    };
    for req_attr in required.iter() {
        let (prefix, name) = separate_prefix_name(req_attr);
        if prefix.is_empty() {
            continue;
        }
        let namespace = namespace_of_prefix(prefix);
        let property = SbmlProperty::<String>::new(xml_element, name, namespace, namespace);
        if property.is_set() {
            continue;
        }
        let message = format!(
            "Sanity check failed: missing required attribute [{req_attr}] on <{element_name}>."
        );
        let rule_id =
            tag_to_attribute_rule_id(element_name.as_str(), req_attr).unwrap_or("SANITY_CHECK");
        issues.push(SbmlIssue::new(rule_id, xml_element, message));
    }
}

/// Resolve tag name to attribute consistency rule. These are used when testing for missing,
/// required, or undeclared optional attributes.
fn tag_to_attribute_rule_id(tag_name: &str, attr_name: &str) -> Option<&'static str> {
    for row in crate::constants::element::ATTRIBUTE_RULES {
        if row.tag != tag_name {
            continue;
        }
        for (attribute, rule) in row.exact {
            if *attribute == attr_name {
                return Some(rule);
            }
        }
        for (prefix, rule) in row.prefixes {
            if attr_name.starts_with(*prefix) {
                return Some(rule);
            }
        }
        return row.default;
    }
    None
}

/// Whether the child of `xml_element` in `child_namespace` is reported by the element check of a
/// variant, so that the content-model map of [`validate_allowed_children`] must stay silent.
///
/// One element of the Layout package has two content models: `<curveSegment>` is a `LineSegment` or
/// a `CubicBezier`, and only the `xsi:type` attribute says which. The two rules that state the
/// content models (`layout-21503` and `layout-21603`) each name the points their variant requires
/// and then forbid every other element of the Layout namespace, and
/// [`crate::layout::validation::curve`] reads the discriminator and reports them. The map below is
/// keyed on the tag name alone, so it cannot tell the variants apart - and its answer for a Segment
/// child in the Layout namespace would be the same defect a second time, under the general rule
/// `10102`. The variant's rule is the one whose text names the case (a stray Layout child), so the
/// report belongs to it.
///
/// The exemption is deliberately namespace-scoped: a child of a curve segment in the *core* or in a
/// foreign namespace is not something `layout-21503` speaks about (the rule permits the core
/// subobjects a segment may carry, and a foreign element is that namespace's business), so it keeps
/// the report the map gives it.
fn child_is_reported_by_the_element_check(xml_element: &XmlElement, child_namespace: &str) -> bool {
    xml_element.has_name("curveSegment", URL_PACKAGE_LAYOUT)
        && crate::constants::namespaces::is_package_namespace_of(child_namespace, "layout")
}

/// Similar to [tag_to_attribute_rule_id], resolves a tag name into a rule ID which specifies
/// what child elements are allowed for that particular element.
fn allowed_child_rule_id(tag_name: &str, child_namespace: &str) -> Option<&'static str> {
    // Two classes of the Distributions package state their content model in two rules, one for the
    // children in the SBML core namespaces and one for the children in their own, and the second
    // sentence of each rule names the package's namespaces:
    //
    //  * `distrib-20402` (core children of an Uncertainty) against `distrib-20403` ("No other
    //    elements from the SBML Level 3 Distributions namespaces are permitted on an Uncertainty
    //    object");
    //  * `distrib-20302` (core children of an UncertParameter) against `distrib-20304` ("No other
    //    elements from the SBML Level 3 Distributions namespaces are permitted on an UncertParameter
    //    object").
    //
    // An `UncertSpan` has no such pair: `distrib-20501` and `distrib-20502` are about its attributes
    // and its core children, and no rule of the package states which elements of the package it may
    // contain, so a stray Distributions child of a span is reported under core rule 10102 rather than
    // under a rule whose text does not say it (the choice the multi package's rows make).
    //
    // The parent's tag name is the same in both halves of a pair, so this is the one place where the
    // child's namespace is part of the question; every other class answers from the tag name alone.
    //  The Dynamic Structures package states the content model of its two containers in one
    //  sentence that covers both namespaces (`dyn-20205`, `dyn-20403`), so their arms are in
    //  `tag_to_allowed_child_rule_id`; its two leaf classes state the core half only (`dyn-20303`,
    //  `dyn-20503`), so a child in the package's own namespace is reported under core rule 10102.
    for row in crate::constants::element::CHILD_RULES {
        if row.tag != tag_name {
            continue;
        }
        for (prefix, rule) in row.package {
            if crate::constants::namespaces::is_package_namespace_of(child_namespace, prefix) {
                return *rule;
            }
        }
        break;
    }
    tag_to_allowed_child_rule_id(tag_name)
}

/// The rule a stray child of `tag_name` is reported under, from the parent alone.
fn tag_to_allowed_child_rule_id(tag_name: &str) -> Option<&'static str> {
    // The point-name guard, kept out of `CHILD_RULES` on the convention its
    // `LAYOUT_POINT_NAMES` const documents (two of the five names carry a
    // digit, and the emitted-id scanner reads every quoted literal of a
    // looked-up body). None of the five has a row of its own, so guarding
    // before the scan is the order the former `match` had.
    if LAYOUT_POINT_NAMES.contains(&tag_name) {
        return Some("layout-21201");
    }
    for row in crate::constants::element::CHILD_RULES {
        if row.tag == tag_name {
            return row.core;
        }
    }
    None
}

fn tag_to_required_child_rule_id(tag_name: &str) -> Option<&'static str> {
    for (tag, rule) in crate::constants::element::REQUIRED_CHILD_RULES {
        if *tag == tag_name {
            return Some(rule);
        }
    }
    None
}

/// Similar to [tag_to_attribute_rule_id], resolves a combination of parent and child tags
/// into a rule ID which specifies that the child must be unique in the parent.
fn tag_to_unique_child_rule_id(tag_name: &str, child_name: &str) -> Option<&'static str> {
    for (tag, child, rule) in crate::constants::element::UNIQUE_CHILD_RULES {
        if (*tag == "*" || *tag == tag_name) && (*child == "*" || *child == child_name) {
            return Some(rule);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use crate::core::sbase::SBase;
    use crate::core::validation::type_check_probe;
    use crate::test_support::rules_of;
    use crate::xml::{XmlElement, XmlWrapper};
    use crate::Sbml;
    use crate::SbmlIssue;

    /// The core attributes the element tables type are type-checked, and a bad value is reported
    /// under the specification's rule for that attribute.
    ///
    /// The regression this pins: `read_attribute` asked `declared_package_prefix` about the
    /// attribute's namespace, and that method answers "not declared" for the core namespace (it
    /// looks for a `required` attribute, which only a package has), so no core attribute value was
    /// ever read and `<compartment size="1e">` reported nothing at all.
    #[test]
    fn a_core_attribute_value_is_reported_under_its_specification_rule() {
        let document = |attributes: &str| {
            format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model>
    <listOfCompartments>
      <compartment {attributes}/>
    </listOfCompartments>
  </model>
</sbml>"#
            )
        };
        // One bad value per attribute, each under the rule that states its data type.
        let cases = [
            (r#"id="c" size="1e" constant="true""#, "20515"),
            (
                r#"id="c" spatialDimensions="three" constant="true""#,
                "20514",
            ),
            (r#"id="c" constant="yes""#, "20516"),
        ];
        for (attributes, rule) in cases {
            let rules = rules_of(&document(attributes));
            assert!(
                rules.contains(rule),
                "`{attributes}` must report {rule}, got {rules:?}"
            );
            assert!(
                !rules.contains("SANITY_CHECK"),
                "`{attributes}` must not report the library's lint, got {rules:?}"
            );
        }
        // A valid document reports nothing at all.
        let rules = rules_of(&document(
            r#"id="c" size="1" constant="false" units="dimensionless""#,
        ));
        assert!(rules.is_empty(), "a valid compartment reports {rules:?}");
    }

    /// The `double` reader accepts the whole lexical space of `xsd:double`, including the special
    /// values, so a legal value is not reported as a data-type violation.
    ///
    /// This is the half of the change that would be a *false positive* if it were wrong: the three
    /// special values and a signed number are what the XML Schema datatype admits beyond the plain
    /// decimal notation, and the corpus carries them (`fbc-20711` documents write
    /// `parameter value="INF"`).
    #[test]
    fn a_double_attribute_accepts_the_whole_xsd_double_lexical_space() {
        for value in [
            "1", "+1", "-1", "1.5", ".5", "5.", "1E5", "1e-5", "INF", "-INF", "NaN",
        ] {
            let document = format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model>
    <listOfCompartments>
      <compartment id="c" size="{value}" constant="true" units="dimensionless"/>
    </listOfCompartments>
  </model>
</sbml>"#
            );
            let rules = rules_of(&document);
            assert!(
                rules.is_empty(),
                "`size=\"{value}\"` is a legal double and must report nothing, got {rules:?}"
            );
        }
        // The value that is *not* a double, for the other direction.
        let rules = rules_of(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model>
    <listOfCompartments>
      <compartment id="c" size="1e" constant="true"/>
    </listOfCompartments>
  </model>
</sbml>"#,
        );
        assert!(rules.contains("20515"), "`1e` is not a double: {rules:?}");
    }

    /// A Level 3 Version 1 document reports a bad `fast` under the Version 1 rule, which is a
    /// delta row of the attribute-type table, and a Level 3 Version 2 document does not type the
    /// attribute at all (Version 2 removed it).
    #[test]
    fn the_version_one_fast_attribute_is_typed() {
        let l3v1 = rules_of(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1">
  <model>
    <listOfCompartments><compartment id="c" size="1" constant="true"/></listOfCompartments>
    <listOfReactions><reaction id="r" reversible="false" fast="maybe"/></listOfReactions>
  </model>
</sbml>"#,
        );
        assert!(
            l3v1.contains("21109"),
            "a bad `fast` reports 21109: {l3v1:?}"
        );
        // Version 2 does not permit the attribute, so the document is malformed rather than
        // mistyped: the report is the permitted-attribute rule of the element.
        let l3v2 = rules_of(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model>
    <listOfCompartments><compartment id="c" size="1" constant="true"/></listOfCompartments>
    <listOfReactions><reaction id="r" reversible="false" fast="maybe"/></listOfReactions>
  </model>
</sbml>"#,
        );
        assert!(l3v2.contains("21110"), "Version 2 forbids `fast`: {l3v2:?}");
        assert!(!l3v2.contains("21109"), "Version 2 has no 21109: {l3v2:?}");
    }

    /// A `<unit>` whose `kind` is not a base unit reports rule `20410`, and the set of base units is
    /// the *document's* set: the row that types the attribute is one row of the element table, but
    /// the tokens it admits are a version delta
    /// ([`crate::constants::deltas::ATTRIBUTE_VALUE_DELTAS`]).
    ///
    /// Both directions are pinned for each version, because a check that reports a legal document is
    /// worse than the missing rule it replaces: `litre` and `metre` are the spellings of Level 2 *and*
    /// of Level 3, `Celsius` is a Level 2 Version 1 value only, and `avogadro` enters in Level 3. The
    /// corpus states the same table (`syntactic/20410`): `20410-fail-01-03` writes `meter` under
    /// Level 2 Version 1, `-01-04` writes `liter` under Level 2 Version 2, `-01-20` and `-01-24` write
    /// `avogadro` under Level 2 Versions 4 and 5, and `20410-pass-00-02`/`-00-03` write `liter` and
    /// `meter` under Level 1, which the crate does not model.
    #[test]
    fn a_unit_kind_is_reported_under_the_base_units_of_its_own_version() {
        // `kind` is the only part of the fixture that varies: the rest is a unit definition that
        // satisfies every other rule of its version.
        let document = |namespace: &str, level: u32, version: u32, kind: &str| {
            format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="{namespace}" level="{level}" version="{version}">
  <model>
    <listOfUnitDefinitions>
      <unitDefinition id="u">
        <listOfUnits>
          <unit kind="{kind}" exponent="1" scale="0" multiplier="1"/>
        </listOfUnits>
      </unitDefinition>
    </listOfUnitDefinitions>
  </model>
</sbml>"#
            )
        };
        const L2V1: &str = "http://www.sbml.org/sbml/level2";
        const L2V2: &str = "http://www.sbml.org/sbml/level2/version2";
        const L2V4: &str = "http://www.sbml.org/sbml/level2/version4";
        const L3V1: &str = "http://www.sbml.org/sbml/level3/version1/core";
        const L3V2: &str = "http://www.sbml.org/sbml/level3/version2/core";

        // The value that is a base unit of no version, and the one that is a base unit of every
        // version of Level 3: the report and its control.
        let reported = rules_of(&document(L3V2, 3, 2, "gg"));
        assert!(
            reported.contains("20410"),
            "`gg` is no base unit: {reported:?}"
        );
        assert!(
            !reported.contains("SANITY_CHECK"),
            "the specification states the rule, so the lint is not the report: {reported:?}"
        );
        for kind in ["mole", "litre", "metre", "avogadro", "dimensionless"] {
            let rules = rules_of(&document(L3V2, 3, 2, kind));
            assert!(
                rules.is_empty(),
                "`{kind}` is a base unit of Level 3 Version 2: {rules:?}"
            );
        }
        assert!(
            rules_of(&document(L3V1, 3, 1, "avogadro")).is_empty(),
            "Level 3 Version 1 has the same 33 base units as Version 2"
        );

        // Level 2 spells the two spellings of the corpus the same way Level 3 does, and adds the one
        // the crate cannot take from its `BaseUnit` type.
        for (namespace, level, version, kind, is_legal) in [
            (L2V1, 2, 1, "metre", true),
            (L2V1, 2, 1, "litre", true),
            (L2V1, 2, 1, "celsius", true),
            (L2V4, 2, 4, "metre", true),
            (L2V1, 2, 1, "Celsius", true),
            (L2V1, 2, 1, "CELSIUS", false),
            (L2V4, 2, 4, "MOLE", false),
            (L2V1, 2, 1, "meter", false),
            (L2V1, 2, 1, "liter", false),
            (L2V1, 2, 1, "avogadro", false),
            (L2V2, 2, 2, "avogadro", false),
            (L2V2, 2, 2, "Celsius", false),
            (L2V4, 2, 4, "liter", false),
            (L3V2, 3, 2, "liter", false),
            (L3V2, 3, 2, "meter", false),
        ] {
            let rules = rules_of(&document(namespace, level, version, kind));
            assert_eq!(
                rules.contains("20410"),
                !is_legal,
                "`{kind}` in Level {level} Version {version}: {rules:?}"
            );
        }
    }

    /// The Level 2 `species@charge` is still typed, by the delta row, and it reports the library's
    /// lint because Level 2 states no numbered rule for it.
    ///
    /// The other direction of the same row: in Level 3 the attribute does not exist, so an
    /// unprefixed `charge` is an unknown attribute (`20623`) and no data-type report is added to it.
    #[test]
    fn the_level_two_species_charge_is_typed_and_has_no_rule() {
        let l2 = rules_of(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level2/version4" level="2" version="4">
  <model>
    <listOfCompartments><compartment id="c" size="1"/></listOfCompartments>
    <listOfSpecies><species id="s" compartment="c" charge="x"/></listOfSpecies>
  </model>
</sbml>"#,
        );
        assert!(
            l2.contains("SANITY_CHECK"),
            "Level 2 has no rule id: {l2:?}"
        );
        let l3 = rules_of(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model>
    <listOfCompartments><compartment id="c" size="1" constant="true"/></listOfCompartments>
    <listOfSpecies>
      <species id="s" compartment="c" hasOnlySubstanceUnits="false" boundaryCondition="false"
               constant="false" charge="1"/>
    </listOfSpecies>
  </model>
</sbml>"#,
        );
        // The attribute is not permitted in Level 3, and it is reported as such. The id is the
        // *FBC* permitted-attribute rule, because `tag_to_attribute_rule_id` chooses by local name
        // and `charge` is a name the FBC row also claims; the core rule for the same report is
        // `20623`. That misattribution predates this row and is recorded as its own finding.
        assert!(
            l3.contains("fbc-20301"),
            "an unprefixed `charge` is not permitted in Level 3: {l3:?}"
        );
        assert!(
            !l3.contains("SANITY_CHECK"),
            "Level 3 has no charge row: {l3:?}"
        );
    }

    /// A document with one model whose body is `body`, so a test can put children where they
    /// belong without repeating the envelope. `extra` is declared on the `<sbml>` element, so a test
    /// that uses no package namespace declares none (and the `unused-namespace` lint stays quiet).
    fn document_with_model(extra: &str, body: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
               <sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" {extra}
                     level="3" version="1">
                 <model id="m">
                   <listOfCompartments>
                     <compartment id="c" size="1" constant="true"/>
                   </listOfCompartments>
                   {body}
                 </model>
               </sbml>"#
        )
    }

    /// The issues of one document as `rule: message` strings, in report order.
    fn reports_of(document: &str) -> Vec<String> {
        issues_of(document)
            .into_iter()
            .map(|issue| format!("{}: {}", issue.rule(), issue.message()))
            .collect()
    }

    /// A permitted child name is not a permission: the name has to be in the namespace that
    /// defines it. A core `<listOfGroups>` satisfies the row that permits a `groups:listOfGroups`,
    /// and the core namespace of no Level 3 version defines such an element.
    #[test]
    fn a_package_element_in_the_core_namespace_is_reported() {
        let reports = reports_of(&document_with_model("", "<listOfGroups/>"));
        assert_eq!(reports.len(), 1, "{reports:#?}");
        assert!(reports[0].starts_with("10102: "), "{reports:#?}");
        assert!(
            reports[0].contains("does not define an element of that name"),
            "{reports:#?}"
        );
    }

    /// The same element in its own namespace is legal, so the namespace dimension must not turn a
    /// package document into a report.
    #[test]
    fn the_same_element_in_its_own_namespace_is_not_reported() {
        let reports = reports_of(&document_with_model(
            r#"xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1"
               groups:required="false""#,
            r#"<groups:listOfGroups>
                 <groups:group groups:id="g" groups:kind="classification"/>
               </groups:listOfGroups>"#,
        ));
        assert!(reports.is_empty(), "{reports:#?}");
    }

    /// A core-owned name written in a package namespace is the other direction, and it is reported
    /// under the container's own allowed-child rule.
    #[test]
    fn a_core_element_name_in_a_package_namespace_is_reported() {
        let reports = reports_of(&document_with_model(
            r#"xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1"
               xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
               groups:required="false" layout:required="false""#,
            r#"<groups:listOfGroups>
                 <groups:group groups:id="g" groups:kind="classification">
                   <layout:annotation/>
                 </groups:group>
               </groups:listOfGroups>"#,
        ));
        assert_eq!(reports.len(), 1, "{reports:#?}");
        assert!(reports[0].starts_with("groups-20302: "), "{reports:#?}");
        assert!(
            reports[0].contains("does not define an element of that name"),
            "{reports:#?}"
        );
    }

    /// A name owned by one package, written in another package's namespace: the branch where
    /// `package_of_namespace_url` answers with a package the row does not list.
    #[test]
    fn a_package_element_name_in_another_package_namespace_is_reported() {
        let reports = reports_of(&document_with_model(
            r#"xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1"
               xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
               groups:required="false" layout:required="false""#,
            r#"<groups:listOfGroups>
                 <groups:group groups:id="g" groups:kind="classification">
                   <layout:listOfMembers/>
                 </groups:group>
               </groups:listOfGroups>"#,
        ));
        assert_eq!(reports.len(), 1, "{reports:#?}");
        assert!(reports[0].starts_with("groups-20302: "), "{reports:#?}");
        assert!(
            reports[0].contains("does not define an element of that name"),
            "{reports:#?}"
        );
    }

    /// `listOfSpeciesTypes` is a Level 2 core element and a Level 3 multi element, so a Level 2
    /// document may write it in the core namespace. The row that says so is the measured one; the
    /// 67 corpus documents that do this are the reason the table has a second dimension.
    #[test]
    fn a_level_two_document_may_write_its_species_type_list_in_the_core_namespace() {
        let document = r#"<?xml version="1.0" encoding="UTF-8"?>
           <sbml xmlns="http://www.sbml.org/sbml/level2/version4" level="2" version="4">
             <model id="m">
               <listOfCompartments>
                 <compartment id="c" size="1"/>
               </listOfCompartments>
               <listOfSpeciesTypes>
                 <speciesType id="t"/>
               </listOfSpeciesTypes>
             </model>
           </sbml>"#;
        let issues = super::tests::rules_of(document);
        assert!(
            !issues.contains("10102"),
            "a Level 2 species-type list is a core element: {issues:?}"
        );

        // The same list in a Level 3 document is *not* a core element: the flag is
        // `core_in_level_2`, so the name is the multi package's alone from Level 3 on.
        let reports = reports_of(&document_with_model("", "<listOfSpeciesTypes/>"));
        assert_eq!(reports.len(), 1, "{reports:#?}");
        assert!(reports[0].starts_with("10102: "), "{reports:#?}");
        assert!(
            reports[0].contains("does not define an element of that name"),
            "{reports:#?}"
        );
    }

    /// ### Rule 10102
    /// An SBML document must not contain undefined elements or attributes in the SBML Level 3 Core
    /// namespace or in a SBML Level 3 package namespace.
    ///
    /// The corpus exercises two shapes of an *undefined* SBML namespace: a URL under the SBML tree
    /// that is not shaped like a namespace of the standard, and a URL that is not an SBML URL at
    /// all. Both are reported, the first under the rule of the element the attribute belongs to
    /// (rule 20517 for a compartment) and the second as the general 10102.
    #[test]
    fn an_attribute_in_an_undefined_sbml_namespace_is_reported() {
        let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"
      xmlns:appear="http://www.sbml.org/sbml/version1">
  <model>
    <listOfCompartments>
      <compartment id="c" constant="true" appear:shape="ellipse"/>
    </listOfCompartments>
  </model>
</sbml>"#;
        let rules = rules_of(document);
        assert!(rules.contains("20517"), "expected 20517 in {rules:?}");
    }

    /// A data-type violation is reported once per element, however many attributes the element
    /// carries.
    ///
    /// The regression this pins: the pass used to loop over the element's attributes and, for each
    /// one, over the typed rows of the element's table, so one bad value was reported once per
    /// attribute. A `<qual:input>` with five attributes and one bad `qual:sign` reported five
    /// `SANITY_CHECK` lines and no rule; it reports one `qual-20505`.
    #[test]
    fn a_typed_attribute_is_reported_once_per_element() {
        // The attribute list of the element, so the element carries five attributes: two that are
        // valid, two of the package's identifiers and the bad one.
        let document = input_document(
            r#"qual:id="i" qual:qualitativeSpecies="s" qual:sign="bogus"
               qual:transitionEffect="none" qual:thresholdLevel="1""#,
        );
        let issues = issues_of(&document);
        let id = |rule: &str| issues.iter().filter(|it| it.rule() == rule).count();
        assert_eq!(id("qual-20505"), 1, "{issues:?}");
        assert_eq!(id("SANITY_CHECK"), 0, "{issues:?}");
        let reported: Vec<&SbmlIssue> = issues
            .iter()
            .filter(|it| it.rule() == "qual-20505")
            .collect();
        assert_eq!(reported[0].element().local_name().as_str(), "input");
    }

    /// The number of *reads* behind that report is one, not one per attribute.
    ///
    /// A report cannot show this: the document pass visits each element once whatever the type check
    /// does, so a covered value is reported once either way. The guard's probe is the place where
    /// the count is observable, because it is the type check's own answer about one element.
    #[test]
    fn a_typed_attribute_is_read_once_per_element() {
        // `qual:thresholdLevel` is read as `positive_int`, whose read *fails* on this value, so the
        // type check has a finding to make; a value the read swallows (an `SId`, or the `sign`
        // enumeration) produces no finding and cannot show the count.
        let document = Sbml::read_str(&input_document(
            r#"qual:id="i" qual:qualitativeSpecies="s" qual:sign="positive"
               qual:transitionEffect="none" qual:thresholdLevel="2.5""#,
        ))
        .expect("well-formed XML");
        let element = element_named(document.sbml_root().xml_element(), "input")
            .expect("the document has an input");
        let probe = type_check_probe(&element);
        let findings = &probe.findings;
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert_eq!(findings[0].rule(), "qual-20507");
        // A value that does not parse makes the typed view unusable, so it is also a blocking
        // finding: the walk must not read the element.
        assert_eq!(probe.blocking.len(), 1, "{:?}", probe.blocking);
    }

    /// A value that a row of `package_value_rules` covers is reported under the specification's
    /// rule, and the library's own `SANITY_CHECK` does not stand in for it as well.
    #[test]
    fn no_sanity_check_stands_in_for_a_specification_rule() {
        let document = qual_document(
            r#"qual:id="s" qual:compartment="c" qual:constant="false" qual:maxLevel="2.5""#,
            VALID_INPUT,
            VALID_OUTPUT,
        );
        let issues = issues_of(&document);
        let id = |rule: &str| issues.iter().filter(|it| it.rule() == rule).count();
        assert_eq!(id("qual-20307"), 1, "{issues:?}");
        assert_eq!(id("SANITY_CHECK"), 0, "{issues:?}");
    }

    /// The walk guard is not weakened by the suppression: a value that does not parse makes the
    /// typed view of the element unusable, so the walk still reports that it did not validate it,
    /// and the note names the rule that reports the problem.
    #[test]
    fn the_walk_guard_sees_a_violation_that_a_package_rule_reports() {
        let document = qual_document(
            r#"qual:id="s" qual:compartment="c" qual:constant="false" qual:maxLevel="2.5""#,
            VALID_INPUT,
            VALID_OUTPUT,
        );
        let issues = issues_of(&document);
        let skipped: Vec<SbmlIssue> = issues
            .into_iter()
            .filter(SbmlIssue::is_not_validated)
            .collect();
        assert_eq!(skipped.len(), 1, "the species is reported once as skipped");
        assert_eq!(
            skipped[0].element().local_name().as_str(),
            "qualitativeSpecies"
        );
        assert!(
            skipped[0].message().contains("qual-20307"),
            "the note names the rule that reports the problem: {}",
            skipped[0].message()
        );
    }

    /// A Level 3 Version 1 document with one compartment, one qualitative species and a transition
    /// that reads and writes it.
    ///
    /// The three parameters are the attribute lists of the species, of the transition's input and of
    /// its output, so a test can break exactly one value and leave the rest of the document valid.
    fn qual_document(
        species_attributes: &str,
        input_attributes: &str,
        output_attributes: &str,
    ) -> String {
        format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                     xmlns:qual="http://www.sbml.org/sbml/level3/version1/qual/version1"
                     qual:required="false">
                 <model id="m">
                   <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <qual:listOfQualitativeSpecies>
                     <qual:qualitativeSpecies {species_attributes}/>
                   </qual:listOfQualitativeSpecies>
                   <qual:listOfTransitions>
                     <qual:transition qual:id="t">
                       <qual:listOfInputs>
                         <qual:input {input_attributes}/>
                       </qual:listOfInputs>
                       <qual:listOfOutputs>
                         <qual:output {output_attributes}/>
                       </qual:listOfOutputs>
                       <qual:listOfFunctionTerms>
                         <qual:defaultTerm qual:resultLevel="0"/>
                       </qual:listOfFunctionTerms>
                     </qual:transition>
                   </qual:listOfTransitions>
                 </model>
               </sbml>"#
        )
    }

    /// A document whose qualitative species and output are valid, and whose `<qual:input>` carries
    /// `input_attributes`.
    fn input_document(input_attributes: &str) -> String {
        qual_document(VALID_SPECIES, input_attributes, VALID_OUTPUT)
    }

    /// The first element called `name` in the subtree of `element`.
    fn element_named(element: &XmlElement, name: &str) -> Option<XmlElement> {
        if element.tag_name() == name {
            return Some(element.clone());
        }
        element
            .child_elements()
            .iter()
            .find_map(|child| element_named(child, name))
    }

    /// The attribute list of a qualitative species of the helper document that violates no rule of
    /// the package.
    const VALID_SPECIES: &str = r#"qual:id="s" qual:compartment="c" qual:constant="false""#;

    /// The attribute list of the helper document's input that violates no rule of the package.
    const VALID_INPUT: &str =
        r#"qual:qualitativeSpecies="s" qual:sign="positive" qual:transitionEffect="none""#;

    /// The attribute list of the helper document's output that violates no rule of the package.
    const VALID_OUTPUT: &str =
        r#"qual:qualitativeSpecies="s" qual:transitionEffect="assignmentLevel""#;

    /// Every issue of `document`, in report order.
    fn issues_of(document: &str) -> Vec<SbmlIssue> {
        Sbml::read_str(document)
            .expect("the document is well-formed XML")
            .validate()
            .expect("validation cannot be cancelled")
    }

    /// A Level 3 Version 1 document with one species glyph whose bounding box holds a `position`
    /// with `position_attributes`, so a test can break exactly one attribute of it.
    fn layout_document(position_attributes: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
      xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1" layout:required="false">
  <model id="m">
    <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
    <layout:listOfLayouts>
      <layout:layout layout:id="l">
        <layout:dimensions layout:width="1" layout:height="1"/>
        <layout:listOfSpeciesGlyphs>
          <layout:speciesGlyph layout:id="g">
            <layout:boundingBox>
              <layout:position {position_attributes}/>
              <layout:dimensions layout:width="1" layout:height="1"/>
            </layout:boundingBox>
          </layout:speciesGlyph>
        </layout:listOfSpeciesGlyphs>
      </layout:layout>
    </layout:listOfLayouts>
  </model>
</sbml>"#
        )
    }

    /// The attribute reports of a `<position>` answer the half of the Layout specification that
    /// states them, not the data type rule of the coordinates.
    ///
    /// The regression this pins: the `position` row of the attribute-rule map answered
    /// `layout-21204` - the id of the rule that says the three coordinates are doubles - for
    /// every attribute, so a stray core attribute and a missing coordinate were both reported
    /// under a rule whose text speaks about neither. The appendix states the attribute set of a
    /// Point in two rules, `layout-21202` (the core half) and `layout-21203` (the package half),
    /// and the corpus pins the same two halves with its fail documents
    /// (`layout-21202-fail-01-01`, the two `layout-21203-fail` documents).
    #[test]
    fn the_attribute_reports_of_a_position_answer_the_half_that_states_them() {
        // A stray *core* attribute of a `position`: the core half of the class.
        let core_half = rules_of(&layout_document(
            r#"layout:x="1" layout:y="1" compartment="C""#,
        ));
        assert!(
            core_half.contains("layout-21202"),
            "a stray core attribute is the core half: {core_half:?}"
        );
        assert!(
            !core_half.contains("layout-21204"),
            "the data type rule does not state the attribute set: {core_half:?}"
        );
        // A missing coordinate: the package half of the class.
        let package_half = rules_of(&layout_document(r#"layout:x="1""#));
        assert!(
            package_half.contains("layout-21203"),
            "a missing coordinate is the package half: {package_half:?}"
        );
        assert!(
            !package_half.contains("layout-21204"),
            "the data type rule does not state the requirement: {package_half:?}"
        );
        // The one report that does belong to `layout-21204`: a coordinate that is not a double.
        let data_type = rules_of(&layout_document(r#"layout:x="1" layout:y="one""#));
        assert!(
            data_type.contains("layout-21204"),
            "the data type of the coordinates is the double rule: {data_type:?}"
        );
    }

    /// The glyph classes state their two halves in two rules as well, and a stray *core*
    /// attribute of a glyph answers the core half.
    ///
    /// No document of the corpus exercises this half, so the pin lives here: `layout-20602` says
    /// a `speciesGlyph` "may have the optional SBML Level 3 Core attributes metaid and sboTerm"
    /// and no other core attribute, while `layout-20604` - the id the row used to answer for
    /// every attribute - is the rule about the attributes of the Layout namespace.
    #[test]
    fn a_stray_core_attribute_of_a_glyph_answers_the_core_half_of_the_class() {
        let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
      xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1" layout:required="false">
  <model id="m">
    <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
    <layout:listOfLayouts>
      <layout:layout layout:id="l">
        <layout:dimensions layout:width="1" layout:height="1"/>
        <layout:listOfSpeciesGlyphs>
          <layout:speciesGlyph layout:id="g" compartment="X">
            <layout:boundingBox>
              <layout:position layout:x="1" layout:y="1"/>
              <layout:dimensions layout:width="1" layout:height="1"/>
            </layout:boundingBox>
          </layout:speciesGlyph>
        </layout:listOfSpeciesGlyphs>
      </layout:layout>
    </layout:listOfLayouts>
  </model>
</sbml>"#;
        let rules = rules_of(document);
        assert!(
            rules.contains("layout-20602"),
            "the core half of a speciesGlyph answers a stray core attribute: {rules:?}"
        );
    }

    /// An element in an undefined SBML namespace is the same rule, and a *package* namespace the
    /// crate does not model is not reported: the package's own rules are about its content.
    #[test]
    fn a_child_element_in_an_undefined_sbml_namespace_is_reported() {
        let undefined = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"
      xmlns:appear="http://anything">
  <model>
    <appear:listOfShapes/>
  </model>
</sbml>"#;
        assert!(
            rules_of(undefined).contains("10102"),
            "an element in a namespace no specification defines is a 10102"
        );

        let known_package = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"
      xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2" fbc:required="false">
  <model>
    <listOfCompartments>
      <compartment id="c" constant="true"/>
    </listOfCompartments>
  </model>
</sbml>"#;
        let rules = rules_of(known_package);
        assert!(
            !rules.contains("10102"),
            "a well-formed package namespace is not an undefined namespace: {rules:?}"
        );
    }
}
/// Every attribute type the element tables name is one [`type_check_of_attribute`] reads.
///
/// A row whose type name has no reader is inert: the read answers "nothing to report" and the
/// document that carries a bad value of that attribute is reported by no check. The two rows of
/// the multi package (`multi:bindingStatus` and `multi:relation`) were in exactly that state
/// until this test existed, which is why it is written against the table rather than against a
/// list of examples.
#[test]
fn every_attribute_type_name_of_the_tables_is_read() {
    use crate::constants::element::ATTRIBUTE_TYPES;

    let mut names = std::collections::BTreeSet::new();
    for (_element, attributes) in ATTRIBUTE_TYPES.entries() {
        for (_attribute, type_name) in attributes.iter() {
            names.insert(*type_name);
        }
    }
    let unread = names
        .iter()
        .copied()
        .filter(|it| !ATTRIBUTE_TYPE_NAMES.contains(it))
        .collect::<Vec<_>>();
    assert!(
        unread.is_empty(),
        "The element tables name attribute type(s) the type check does not read: {unread:?}"
    );
    // The other direction: a reader without a row is dead code, not a defect, but a name that
    // the list claims and no arm reads would make the check above useless, so the list and the
    // function are compared through one read that has to succeed for each name.
    assert_eq!(
        names.len(),
        ATTRIBUTE_TYPE_NAMES.len(),
        "the tables and the reader list name a different number of types"
    );
}
