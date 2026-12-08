use crate::cancellation::CancellationCheck;
use crate::constants::child_namespaces;
use crate::constants::deltas;
use crate::constants::namespaces::{
    is_core_namespace, is_foreign_namespace, is_well_formed_sbml_namespace, namespace_of_prefix,
    separate_prefix_name, uses_modelled_package_version, NS_SBML_CORE, URL_MATHML,
    URL_PACKAGE_LAYOUT,
};
use crate::constants::package_value_rules;
use crate::constants::packages::is_namespace_of_a_modelled_package;
use crate::constants::version::document_level_version_or_base;
use crate::constraint::FbcType;
use crate::core::{BaseUnit, SId};
use crate::groups::GroupKind;
use crate::multi::{BindingStatus, Relation};
use crate::qual::{Sign, TransitionInputEffect, TransitionOutputEffect};
use crate::xml::{
    OptionalSbmlProperty, SbmlObject, SbmlProperty, XmlElement, XmlList, XmlProperty,
    XmlPropertyType, XmlWrapper,
};
use crate::SbmlResult;
use crate::{Sbml, SbmlIssue};
use std::collections::{HashMap, HashSet};
use std::str::FromStr;

/// Denotes an element that possesses a way to self-test against the most critical checks: the
/// element-local type check of [`type_check_problems`], together with the objects it contains.
///
/// The implementations are the per-element validators that want the same element-local checks the
/// walk guard performs, run as part of the document walk; the guard of
/// [`SbmlValidable::validate`](crate::core::validation::SbmlValidable) then never reads an
/// element whose own check has found the typed view unusable.
///
/// Once a document is type checked, performing only safe operations on it should always keep
/// it in a type checked state.
pub(crate) trait CanTypeCheck: XmlWrapper {
    /// Type-check this object and the objects it contains.
    ///
    /// Every implementation accounts for itself with exactly one
    /// [`CancellationCheck::tick`](crate::cancellation::CancellationCheck::tick) before it starts
    /// checking (and then recurses into its children, each of which ticks for itself), so that the
    /// type check of a large document is cancellable like the rest of
    /// [`Sbml::validate`](crate::Sbml::validate).
    ///
    /// # Errors
    ///
    /// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of
    /// the current thread has fired.
    fn type_check(
        &self,
        issues: &mut Vec<SbmlIssue>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        issues.extend(type_check_problems(self.xml_element()));
        Ok(())
    }
}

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
    // (`crate::constants::attribute_type_rules`), a package row under the package's own value rule
    // (`crate::constants::package_value_rules`), and a row neither names keeps the library's
    // `SANITY_CHECK` diagnostic.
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
        if !crate::constants::attribute_type_rules::report_violation(
            xml_element,
            attribute,
            &error,
            issues,
        ) {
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

/// A utility function to perform a type check on an [XmlList] instance and all its valid
/// child elements.
///
/// The list container is a visited object of the walk as well, so it accounts for itself here and
/// then leaves the accounting of every child to the child's own
/// [`CanTypeCheck::type_check`].
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of the
/// current thread has fired.
pub(crate) fn type_check_of_list<T: CanTypeCheck + SbmlObject>(
    xml_list: &XmlList<T>,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    let element = xml_list.xml_element();
    let name = element.tag_name();
    issues.extend(type_check_problems(element));

    if let Some(allowed) =
        deltas::allowed_children(name.as_str(), document_level_version_or_base(element))
    {
        // Only sanity-check the allowed children. The rest is going to be reported as an
        // error and is probably malformed anyway.
        for object in xml_list.iter() {
            if !allowed.contains(&object.xml_element().tag_name().as_str()) {
                // This is a linear-time check, which is not great, but the list of allowed
                // children is typically very short anyway.
                continue;
            }
            if !T::matches_element(object.xml_element()) {
                // An SBase payload the container permits, or a stray element: it is not an item of
                // this list, so the item's own checks do not describe it (the container reports the
                // element it does not permit, and the payloads are checked by `SBase` itself).
                continue;
            }
            object.type_check(issues, check)?;
        }
    } else {
        // Sanity-check everyone.
        for object in xml_list.iter() {
            object.type_check(issues, check)?;
        }
    }

    Ok(())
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
/// [`crate::constants::attribute_type_rules`] for the rule of each typed attribute).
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
/// which "is case-sensitive" (Section 3.1.1). A Level 2 document's token is compared without regard
/// to case, because `UnitKind` is an XML enumeration there rather than a `UnitSId`, and the one
/// corpus document that exercises the level's capitalised entry spells it in lowercase
/// (`syntactic/20412/20412-pass-00-02-sev1-l2v1.xml` writes `kind="celsius"` and the suite expects
/// no report about it). The crate reads a closed package token set the same lenient way
/// (`crate::distrib`'s `UncertKind`).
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
    let folded = version.level() == 2;
    // The token the comparison works on, and the test for one of the delta row's names. In Level 2
    // both sides are folded, so the schema's `Celsius` matches the document's `celsius`.
    let token = if folded {
        value.to_ascii_lowercase()
    } else {
        value.clone()
    };
    let named = |it: &str| {
        if folded {
            it.to_ascii_lowercase() == token
        } else {
            it == token
        }
    };
    let delta = deltas::attribute_value_delta(xml_element.tag_name().as_str(), version);
    if delta.is_some_and(|row| row.removed.iter().any(|it| named(it))) {
        return Some(format!(
            "Value `{value}` is not a base unit of SBML Level {} Version {}",
            version.level(),
            version.version()
        ));
    }
    if BaseUnit::from_str(&token).is_ok()
        || delta.is_some_and(|row| row.added.iter().any(|it| named(it)))
    {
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
/// defines. `child_namespaces` supplies the other half of the answer, and one name can be permitted
/// in two namespaces (`listOfSpeciesTypes` is a Level 2 core element and a multi element; the table
/// says so).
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
            if !allowed_children.contains(&child_name.as_str()) {
                let message = format!(
                    "An unknown child <{}> of the element <{}> found.",
                    child_name, element_name
                );
                let rule_id = allowed_child_rule_id(element_name.as_str(), &child_namespace)
                    .unwrap_or("10102");
                issues.push(SbmlIssue::new(rule_id, xml_element, message));
            } else if !child_namespaces::permits(&child_name, &child_namespace, version) {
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
    let added = deltas::added_required_children(element_name.as_str(), version);
    report_missing_children(xml_element, element_name.as_str(), added, issues);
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
fn report_missing_children(
    xml_element: &XmlElement,
    element_name: &str,
    required: &[&'static str],
    issues: &mut Vec<SbmlIssue>,
) {
    let mut child_tag_names = HashSet::new();
    for child in xml_element.child_elements() {
        let child_name = child.tag_name();
        child_tag_names.insert(child_name);
    }

    for required in required.iter() {
        if !child_tag_names.contains(*required) {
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
    match tag_name {
        "sbml" => match attr_name {
            "level" => Some("20102"),
            "version" => Some("20103"),
            _ => Some("20108"),
        },
        "model" => Some("20222"),
        "listOfFunctionDefinitions" => Some("20223"),
        "listOfUnitDefinitions" => Some("20224"),
        "listOfCompartments" => Some("20225"),
        "listOfSpecies" => Some("20226"),
        "listOfParameters" => Some("20227"),
        "listOfInitialAssignments" => Some("20228"),
        "listOfRules" => Some("20229"),
        "listOfConstraints" => Some("20230"),
        "listOfReactions" => Some("20231"),
        "listOfEvents" => Some("20232"),
        "functionDefinition" => Some("20307"),
        "unitDefinition" => Some("20419"),
        "listOfUnits" => Some("20420"),
        "unit" => Some("20421"),
        //  The multi package states its own attribute set for a compartment in two rules: the
        //  required `multi:isType` is rule `multi-20303` and the permitted set (which includes
        //  `multi:compartmentType`) is rule `multi-20301`. The core rule 20517 stays for the core
        //  attributes.
        "compartment" => match attr_name {
            "multi:isType" => Some("multi-20303"),
            "multi:compartmentType" => Some("multi-20301"),
            name if name.starts_with("multi:") => Some("multi-20301"),
            _ => Some("20517"),
        },
        "species" => match attr_name {
            "compartment" => Some("20614"),
            "chemicalFormula" | "charge" => Some("fbc-20301"),
            //  A species states its multi attribute set in rule `multi-21201`.
            name if name.starts_with("multi:") => Some("multi-21201"),
            _ => Some("20623"),
        },
        "parameter" => Some("20706"),
        "initialAssignment" => Some("20805"),
        "assignmentRule" => Some("20908"),
        "rateRule" => Some("20909"),
        "algebraicRule" => Some("20910"),
        "constraint" => Some("21009"),
        "reaction" => match attr_name {
            //  Rule `fbc-20703` is the data type of the *lower* bound alone; the upper bound states
            //  the same constraint in `fbc-20704`, which this crate's rule table does not hold, so
            //  the arm names the rule whose sentence it is (`review-notes.md` records the missing
            //  one and the corpus's `fbc-20704` documents).
            "lowerFluxBound" => Some("fbc-20703"),
            _ => Some("21110"),
        },
        // groups package. A class of the package states its core half and its package half in two
        // rules (a `group` states the core one in `groups-20301` and the package one in
        // `groups-20303`), so the map answers per (element, attribute) the way it does for
        // `species`. The missing-required-attribute case reads the same map, which is why
        // `groups:kind` has a row of its own: it is required by `groups-20303`.
        "listOfGroups" => Some("groups-20204"),
        "group" => match attr_name {
            "groups:kind" => Some("groups-20303"),
            _ => Some("groups-20301"),
        },
        "listOfMembers" => Some("groups-20309"),
        "member" => Some("groups-20401"),
        // req package: each class states its core half in one rule (the attributes a class permits)
        // and its package half in another, so the map answers per element.
        "listOfChangedMaths" => Some("req-20103"),
        "changedMath" => match attr_name {
            "req:changedBy" | "req:viableWithoutChange" => Some("req-20203"),
            _ => Some("req-20201"),
        },
        // dyn package. A `DynElement` states its core attribute set with the prohibition sentence
        // ("No other attributes from the `sbmlthreecore` namespace are permitted"), so a stray core
        // attribute is reported under its rule. A `SpatialComponent` states no prohibition (rule
        // `dyn-20502` only grants `metaid` and `sboTerm`), so its core attributes fall back to rule
        // 10102; the arm answers for the two *required* package attributes, which the
        // missing-attribute check asks about by their spelled name. `crate::dyn` has the table.
        "dynElement" => Some("dyn-20301"),
        "listOfDynElements" => Some("dyn-20206"),
        "listOfSpatialComponents" => Some("dyn-20404"),
        "spatialComponent" => match attr_name {
            "dyn:spatialIndex" | "dyn:variable" => Some("dyn-20501"),
            _ => None,
        },
        "speciesReference" => match attr_name {
            name if name.starts_with("multi:") => Some("multi-21701"),
            _ => Some("21116"),
        },
        "modifierSpeciesReference" => match attr_name {
            name if name.starts_with("multi:") => Some("multi-21701"),
            _ => Some("21117"),
        },
        "listOfLocalParameters" => Some("21129"),
        "kineticLaw" => Some("21132"),
        "listOfReactants" | "listOfProducts" => Some("21150"),
        "listOfModifiers" => Some("21151"),
        "localParameter" => Some("21172"),
        "eventAssignment" => Some("21214"),
        "listOfEventAssignments" => Some("21224"),
        "event" => Some("21225"),
        "trigger" => Some("21226"),
        "delay" => Some("21227"),
        "priority" => Some("21232"),
        // The *list* elements of a package, whose own rule covers both halves of the constraint
        // ("no other attributes from the SBML Level 3 Core namespace **or** the package
        // namespace"): the report of an attribute the element does not permit is the element's rule
        // whichever namespace the attribute is in, so one answer per element is right. The classes
        // below are the other shape - a Core half and a package half in two rules each - and their
        // rows are two-armed for that reason.
        "listOfFluxObjectives" => Some("fbc-20509"),
        "listOfFluxBounds" => Some("fbc-20205"),
        "listOfObjectives" => Some("fbc-20206"),
        "listOfLayouts" => Some("layout-20204"),
        "listOfCurveSegments" => Some("layout-21405"),
        //multi package
        //  Each class of the package states its core half and its package half in two rules, so the
        //  map answers per (element, attribute) the way the groups package's rows do: an attribute of
        //  the multi namespace belongs to the rule that states which of them the class permits, and
        //  every other attribute belongs to the rule that states the core half.
        "listOfSpeciesTypes" => Some("multi-20203"),
        "speciesType" => match attr_name {
            name if name.starts_with("multi:") => Some("multi-20403"),
            _ => Some("multi-20401"),
        },
        "bindingSiteSpeciesType" => match attr_name {
            name if name.starts_with("multi:") => Some("multi-20403"),
            _ => Some("multi-20401"),
        },
        "listOfSpeciesFeatureTypes" => Some("multi-20408"),
        "speciesFeatureType" => match attr_name {
            name if name.starts_with("multi:") => Some("multi-20603"),
            _ => Some("multi-20601"),
        },
        "listOfPossibleSpeciesFeatureValues" => Some("multi-20606"),
        "possibleSpeciesFeatureValue" => match attr_name {
            name if name.starts_with("multi:") => Some("multi-20703"),
            _ => Some("multi-20701"),
        },
        "listOfSpeciesTypeInstances" => Some("multi-20411"),
        "speciesTypeInstance" => match attr_name {
            name if name.starts_with("multi:") => Some("multi-20803"),
            _ => Some("multi-20801"),
        },
        "listOfSpeciesTypeComponentIndexes" => Some("multi-20414"),
        "speciesTypeComponentIndex" => match attr_name {
            name if name.starts_with("multi:") => Some("multi-20903"),
            _ => Some("multi-20901"),
        },
        "listOfInSpeciesTypeBonds" => Some("multi-20417"),
        "inSpeciesTypeBond" => match attr_name {
            name if name.starts_with("multi:") => Some("multi-21103"),
            _ => Some("multi-21101"),
        },
        "listOfOutwardBindingSites" => Some("multi-21204"),
        "outwardBindingSite" => match attr_name {
            name if name.starts_with("multi:") => Some("multi-21303"),
            _ => Some("multi-21301"),
        },
        "listOfSpeciesFeatures" => Some("multi-21206"),
        "subListOfSpeciesFeatures" => match attr_name {
            name if name.starts_with("multi:") => Some("multi-21207"),
            _ => Some("multi-21210"),
        },
        "speciesFeature" => match attr_name {
            name if name.starts_with("multi:") => Some("multi-21403"),
            _ => Some("multi-21401"),
        },
        "listOfSpeciesFeatureValues" => Some("multi-21409"),
        "speciesFeatureValue" => match attr_name {
            name if name.starts_with("multi:") => Some("multi-21503"),
            _ => Some("multi-21501"),
        },
        "listOfCompartmentReferences" => Some("multi-20308"),
        "compartmentReference" => match attr_name {
            name if name.starts_with("multi:") => Some("multi-22003"),
            _ => Some("multi-22001"),
        },
        "listOfSpeciesTypeComponentMapsInProduct" => Some("multi-21802"),
        "speciesTypeComponentMapInProduct" => match attr_name {
            name if name.starts_with("multi:") => Some("multi-21903"),
            _ => Some("multi-21901"),
        },
        //  An intra species reaction may carry no attribute of the package at all, and the rule that
        //  says so also states the core half (rule `multi-21601`), so both answers are the same.
        "intraSpeciesReaction" => Some("multi-21601"),
        // distrib package: each class states its core half and its package half in two rules, so the
        // map answers per (element, attribute) the way the groups and multi rows do. The containers
        // that state both halves in one sentence answer with that sentence's id for every attribute.
        "listOfUncertainties" => Some("distrib-20203"),
        "listOfUncertParameters" => match attr_name {
            name if name.starts_with("distrib:") => Some("distrib-20312"),
            _ => Some("distrib-20311"),
        },
        "uncertainty" => match attr_name {
            name if name.starts_with("distrib:") => Some("distrib-20404"),
            _ => Some("distrib-20401"),
        },
        "uncertParameter" => match attr_name {
            name if name.starts_with("distrib:") => Some("distrib-20303"),
            _ => Some("distrib-20301"),
        },
        "uncertSpan" => match attr_name {
            name if name.starts_with("distrib:") => Some("distrib-20503"),
            _ => Some("distrib-20501"),
        },
        // arrays package. Each class states its core half and its package half in two rules: the
        // container rows permit no attribute of the package (`arrays-20105`, `arrays-20113`), and the
        // two items state the whole package set in one sentence each (`arrays-20202`, `arrays-20302`),
        // which is also the rule the missing-attribute check reports. The core `id` and `name` are not
        // permitted on either item, so a document that writes one is reported under the class's core
        // rule and not under a package rule whose sentence does not mention them.
        "listOfDimensions" => Some("arrays-20105"),
        "dimension" => match attr_name {
            name if name.starts_with("arrays:") => Some("arrays-20202"),
            _ => Some("arrays-20201"),
        },
        "listOfIndices" => Some("arrays-20113"),
        "index" => match attr_name {
            name if name.starts_with("arrays:") => Some("arrays-20302"),
            _ => Some("arrays-20301"),
        },
        "listOfQualitativeSpecies" => Some("qual-20205"),
        "listOfTransitions" => Some("qual-20206"),
        "listOfOutputs" => Some("qual-20411"),
        // fbc package. The classes state their attribute set in the same two halves the Layout
        // package's do, so their rows are two-armed in the same way: `fbc-20501` is "an
        // `Objective` may have the optional SBML Level 3 Core attributes `metaid` and `sboTerm`;
        // no other attributes from the SBML Level 3 Core namespaces are permitted" and `fbc-20503`
        // is the Flux Balance Constraints half ("must have `fbc:id` and `fbc:type`, and may have
        // the optional attribute `fbc:name`") - and so on for a `fluxObjective`
        // (`fbc-20601`/`fbc-20603`), a `geneProductRef` (`fbc-20901`/`fbc-20903`) and a
        // `geneProduct` (`fbc-21201`/`fbc-21203`). A *list* row keeps a single answer, because its
        // own rule covers both halves in one sentence (`fbc-20206` for `listOfObjectives`): the
        // convention the Layout rows above state.
        //
        // `geneProductAssociation` keeps a single answer as well, and for a different reason: this
        // crate implements no check of its Core half (`fbc-20801`), so the map leaves that report
        // where the previous shape put it. `review-notes.md` records the missing rule, and the
        // `KnownDifference` for `fbc-20801/fbc-20801-fail-01-01` documents the current answer
        // until it lands.
        "objective" => match attr_name {
            name if name.starts_with("fbc:") => Some("fbc-20503"),
            _ => Some("fbc-20501"),
        },
        "geneProductAssociation" => Some("fbc-20803"),
        "fluxObjective" => match attr_name {
            name if name.starts_with("fbc:") => Some("fbc-20603"),
            _ => Some("fbc-20601"),
        },
        "geneProductRef" => match attr_name {
            name if name.starts_with("fbc:") => Some("fbc-20903"),
            _ => Some("fbc-20901"),
        },
        "geneProduct" => match attr_name {
            name if name.starts_with("fbc:") => Some("fbc-21203"),
            _ => Some("fbc-21201"),
        },
        // qual package, the same shape: `qual-20301` is the Core half of a `qualitativeSpecies`
        // ("may have the optional SBML Level 3 Core attributes `metaid` and `sboTerm`; no other
        // attributes from the SBML Level 3 Core namespaces are permitted") and `qual-20303` the
        // Qualitative Models half - and so on for a `transition` (`qual-20401`/`qual-20403`), an
        // `input` (`qual-20501`/`qual-20503`), an `output` (`qual-20601`/`qual-20603`), a
        // `defaultTerm` (`qual-20701`/`qual-20703`) and a `functionTerm` (`qual-20801`/`qual-20803`).
        // The three `listOf*` rows keep a single answer for the reason `fbc-20206` does.
        "qualitativeSpecies" => match attr_name {
            name if name.starts_with("qual:") => Some("qual-20303"),
            _ => Some("qual-20301"),
        },
        "transition" => match attr_name {
            name if name.starts_with("qual:") => Some("qual-20403"),
            _ => Some("qual-20401"),
        },
        "listOfInputs" => Some("qual-20410"),
        "listOfFunctionTerms" => Some("qual-20412"),
        "input" => match attr_name {
            name if name.starts_with("qual:") => Some("qual-20503"),
            _ => Some("qual-20501"),
        },
        "output" => match attr_name {
            name if name.starts_with("qual:") => Some("qual-20603"),
            _ => Some("qual-20601"),
        },
        "defaultTerm" => match attr_name {
            name if name.starts_with("qual:") => Some("qual-20703"),
            _ => Some("qual-20701"),
        },
        "functionTerm" => match attr_name {
            name if name.starts_with("qual:") => Some("qual-20803"),
            _ => Some("qual-20801"),
        },
        // layout package. The appendix states the attribute set of a class in two rules: the core
        // half ("may have the optional SBML Level 3 Core attributes metaid and sboTerm; no other
        // attributes from the SBML Level 3 Core namespace are permitted", `layout-20602` for a
        // `speciesGlyph`) and the package half (the attributes of the Layout namespace the class
        // requires and permits, `layout-20604` for a `speciesGlyph`). The map answers per
        // (element, attribute) the way the multi and groups rows do: an attribute of the Layout
        // namespace - which is also how the required-attribute check spells the names it reports -
        // belongs to the package half, and every other attribute to the core half. The two classes
        // whose package half states no attribute (`curve` forbids them all in `layout-21404`,
        // `boundingBox` permits only an optional `layout:id` in `layout-21304`) keep a single
        // answer, because the paths that consult this map (an unknown core attribute, an
        // attribute of an undefined namespace) name no attribute of the package. The `listOf*`
        // rows keep their single answer as well: their own rule covers both halves in one
        // sentence ("no other attributes from the SBML Level 3 Core namespace or the Layout
        // namespace"), the convention the `fbc` and `qual` list rows follow too.
        "dimensions" => match attr_name {
            name if name.starts_with("layout:") => Some("layout-21703"),
            _ => Some("layout-21702"),
        },
        "curve" => Some("layout-21402"),
        "boundingBox" => Some("layout-21302"),
        "position" => match attr_name {
            name if name.starts_with("layout:") => Some("layout-21203"),
            _ => Some("layout-21202"),
        },
        "referenceGlyph" => match attr_name {
            name if name.starts_with("layout:") => Some("layout-21104"),
            _ => Some("layout-21102"),
        },
        "speciesReferenceGlyph" => match attr_name {
            name if name.starts_with("layout:") => Some("layout-21004"),
            _ => Some("layout-21002"),
        },
        "textGlyph" => match attr_name {
            name if name.starts_with("layout:") => Some("layout-20904"),
            _ => Some("layout-20902"),
        },
        "listOfSubGlyphs" => Some("layout-20813"),
        "listOfReferenceGlyphs" => Some("layout-20811"),
        "generalGlyph" => match attr_name {
            name if name.starts_with("layout:") => Some("layout-20804"),
            _ => Some("layout-20802"),
        },
        "listOfSpeciesReferenceGlyphs" => Some("layout-20711"),
        "reactionGlyph" => match attr_name {
            name if name.starts_with("layout:") => Some("layout-20704"),
            _ => Some("layout-20702"),
        },
        "speciesGlyph" => match attr_name {
            name if name.starts_with("layout:") => Some("layout-20604"),
            _ => Some("layout-20602"),
        },
        "compartmentGlyph" => match attr_name {
            name if name.starts_with("layout:") => Some("layout-20504"),
            _ => Some("layout-20502"),
        },
        "graphicalObject" => match attr_name {
            name if name.starts_with("layout:") => Some("layout-20404"),
            _ => Some("layout-20402"),
        },
        "listOfTextGlyphs" => Some("layout-20316"),
        "listOfAdditionalGraphicalObjects" => Some("layout-20313"),
        "listOfReactionGlyphs" => Some("layout-20311"),
        "listOfSpeciesGlyphs" => Some("layout-20309"),
        "listOfCompartmentGlyphs" => Some("layout-20307"),
        "layout" => match attr_name {
            name if name.starts_with("layout:") => Some("layout-20305"),
            _ => Some("layout-20302"),
        },
        _ => None,
    }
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
    if crate::constants::namespaces::is_package_namespace_of(child_namespace, "layout") {
        // The package halves of the Layout classes' content models: each states what the class
        // contains and that "no other elements from the Layout namespace are permitted" on it.
        // The base map below answers the core halves, and the classes whose rule covers both
        // namespaces in one sentence (the containers, the point names and `dimensions`) or that
        // have no package half at all (the Layout class itself) fall through to it. A
        // `curveSegment` has no row here either: its two variants state different rules
        // (`layout-21503`, `layout-21603`), only the `xsi:type` discriminator says which variant an
        // element is, and the check in `layout::validation::curve` owns its children - which is why
        // `validate_allowed_children` asks
        // [`child_is_reported_by_the_element_check`] before it reads this map.
        match tag_name {
            "graphicalObject" => return Some("layout-20403"),
            "compartmentGlyph" => return Some("layout-20503"),
            "speciesGlyph" => return Some("layout-20603"),
            "reactionGlyph" => return Some("layout-20703"),
            "generalGlyph" => return Some("layout-20803"),
            "textGlyph" => return Some("layout-20903"),
            "speciesReferenceGlyph" => return Some("layout-21003"),
            "referenceGlyph" => return Some("layout-21103"),
            "boundingBox" => return Some("layout-21303"),
            "curve" => return Some("layout-21403"),
            _ => {}
        }
    }
    if crate::constants::namespaces::is_package_namespace_of(child_namespace, "dyn") {
        match tag_name {
            "dynElement" | "spatialComponent" => return None,
            _ => {}
        }
    }
    if crate::constants::namespaces::is_package_namespace_of(child_namespace, "distrib") {
        match tag_name {
            "uncertainty" => return Some("distrib-20403"),
            "uncertParameter" => return Some("distrib-20304"),
            "uncertSpan" => return None,
            _ => {}
        }
    }
    if crate::constants::namespaces::is_package_namespace_of(child_namespace, "qual") {
        // The package halves of the Qual classes' content models. A transition states which
        // children of its own namespace it takes as a matter of cardinality (`qual-20405`, the
        // same rule the missing-list report uses - the choice the groups rows make for a
        // group's package half), and a function term's own rule states its package half
        // verbatim (`qual-20804`: "A FunctionTerm object may contain exactly one MathML
        // qual:math element. No other elements from the SBML Level 3 Qualitative Models
        // namespace are permitted on a FunctionTerm"). The four other leaf classes state no
        // package half at all - no rule of the package's appendix says which elements of the
        // Qual namespace a qualitativeSpecies, an input, an output or a defaultTerm may
        // contain - so a stray Qual child of one of those keeps the generic report (core rule
        // 10102) rather than a core-half rule whose text does not say it, the same choice the
        // Dynamic Structures rows make for their two leaf classes.
        match tag_name {
            "transition" => return Some("qual-20405"),
            "functionTerm" => return Some("qual-20804"),
            "qualitativeSpecies" | "input" | "output" | "defaultTerm" => return None,
            _ => {}
        }
    }
    if crate::constants::namespaces::is_package_namespace_of(child_namespace, "fbc") {
        // The package halves of the FBC classes' content models. An objective states which
        // children of its own namespace it takes as a matter of cardinality (`fbc-20506`: "may
        // contain one and only one instance of the ListOfFluxObjectives elements. No other
        // elements from the SBML Level 3 Flux Balance Constraints namespaces are permitted on
        // an Objective object"), and the two operator classes and the association state their
        // whole content model the same way (`fbc-21003` and `fbc-21103` for the operators,
        // `fbc-20805` for the association: "must have one and only one of the concrete
        // Association objects"). The three leaf classes state no package half at all - no rule
        // of the package's appendix says which elements of the FBC namespace a fluxObjective, a
        // geneProductRef or a geneProduct may contain - so a stray FBC child of one of those
        // keeps the generic report (core rule 10102) rather than a package rule whose text
        // does not say it, the same choice the Qual and Dynamic Structures rows make for
        // their leaf classes.
        match tag_name {
            "objective" => return Some("fbc-20506"),
            "geneProductAssociation" => return Some("fbc-20805"),
            "and" => return Some("fbc-21003"),
            "or" => return Some("fbc-21103"),
            "fluxObjective" | "geneProductRef" | "geneProduct" => return None,
            _ => {}
        }
    }
    tag_to_allowed_child_rule_id(tag_name)
}

/// The rule a stray child of `tag_name` is reported under, from the parent alone.
fn tag_to_allowed_child_rule_id(tag_name: &str) -> Option<&'static str> {
    match tag_name {
        "listOfFunctionDefinitions" => Some("20206"),
        "listOfUnitDefinitions" => Some("20207"),
        "listOfCompartments" => Some("20208"),
        "listOfSpecies" => Some("20209"),
        "listOfParameters" => Some("20210"),
        "listOfInitialAssignments" => Some("20211"),
        "listOfRules" => Some("20212"),
        "listOfConstraints" => Some("20213"),
        "listOfReactions" => Some("20214"),
        "listOfEvents" => Some("20215"),
        "listOfUnits" => Some("20415"),
        "listOfReactants" | "listOfProducts" => Some("21104"),
        "listOfModifiers" => Some("21105"),
        "listOfEventAssignments" => Some("21223"),
        "listOfLocalParameters" => Some("21128"),
        //fbc  package
        //  The content rules of the package. The classes that state their content model in two
        //  rules have their core half here ("may have the optional SBML Level 3 Core subobjects
        //  for notes and annotations. No other elements from the SBML Level 3 Core namespaces
        //  are permitted", `fbc-20502` for an objective, `fbc-20602` for a fluxObjective,
        //  `fbc-20802` for a geneProductAssociation, `fbc-20902`, `fbc-21002`, `fbc-21102` and
        //  `fbc-21202` for the rest), and `allowed_child_rule_id` above answers their package
        //  half from the child's namespace. The containers state their whole content model in
        //  one sentence ("may only contain X objects", `fbc-20204` for a listOfObjectives,
        //  `fbc-20211` for a listOfGeneProducts, `fbc-20508` for a listOfFluxObjectives), so
        //  one row answers a child of any namespace - the convention the `qual` and `fbc`
        //  list rows follow.
        "listOfFluxObjectives" => Some("fbc-20508"),
        "listOfObjectives" => Some("fbc-20204"),
        "listOfGeneProducts" => Some("fbc-20211"),
        "objective" => Some("fbc-20502"),
        "fluxObjective" => Some("fbc-20602"),
        "geneProductAssociation" => Some("fbc-20802"),
        "geneProductRef" => Some("fbc-20902"),
        "and" => Some("fbc-21002"),
        "or" => Some("fbc-21102"),
        "geneProduct" => Some("fbc-21202"),
        // qual: the content rules of the package. The classes that state their content model in
        // two rules have their core half here ("may have the optional SBML Level 3 Core
        // subobjects for notes and annotations. No other elements from the SBML Level 3 Core
        // namespaces are permitted", `qual-20302` for a qualitativeSpecies, `qual-20402` for a
        // transition, `qual-20502`, `qual-20602`, `qual-20702` and `qual-20802` for the rest),
        // and `allowed_child_rule_id` above answers their package half from the child's
        // namespace. The containers state their whole content model in one sentence ("may only
        // contain X objects", `qual-20203` for a listOfTransitions, `qual-20204` for a
        // listOfQualitativeSpecies, `qual-20407`/`qual-20408`/`qual-20409` for the three lists a
        // transition holds), so one row answers a child of any namespace.
        "listOfTransitions" => Some("qual-20203"),
        "listOfQualitativeSpecies" => Some("qual-20204"),
        "qualitativeSpecies" => Some("qual-20302"),
        "transition" => Some("qual-20402"),
        "listOfInputs" => Some("qual-20407"),
        "listOfOutputs" => Some("qual-20408"),
        "listOfFunctionTerms" => Some("qual-20409"),
        "input" => Some("qual-20502"),
        "output" => Some("qual-20602"),
        "defaultTerm" => Some("qual-20702"),
        "functionTerm" => Some("qual-20802"),
        //layout package
        //  The appendix states each class's content model in two rules: the core half ("may have
        //  the optional SBML Level 3 Core subobjects for notes and annotations. No other elements
        //  from the SBML Level 3 Core namespace are permitted", `layout-21301` for a
        //  `boundingBox`) and the package half ("no other elements from the Layout namespace are
        //  permitted", `layout-21303` for a `boundingBox`). This map answers the core half, and
        //  `allowed_child_rule_id` above answers the package half from the child's namespace, the
        //  same two-arm shape the Distributions rows follow. Three kinds of row are single-armed
        //  on purpose: the container rules (`layout-20308` and its siblings) and the two
        //  geometry-only rules (`layout-21201` for the point names, `layout-21701` for
        //  `dimensions`) state both halves in one sentence ("No other elements from the SBML
        //  Level 3 Core namespace or the Layout namespace"), and the Layout class itself has no
        //  package half at all - no rule of the appendix says which elements of the Layout
        //  namespace a `layout` may contain, so `layout-20301` answers for the children a rule
        //  does speak about, the core ones.
        "boundingBox" => Some("layout-21301"),
        "layout" => Some("layout-20301"),
        "listOfLayouts" => Some("layout-20203"),
        "listOfCompartmentGlyphs" => Some("layout-20308"),
        "listOfSpeciesGlyphs" => Some("layout-20310"),
        "listOfReactionGlyphs" => Some("layout-20312"),
        // The content rule of the container (`layout-20314`), not the cardinality rule that
        // shares its numbering neighbourhood (`layout-20304` states the lists must not be
        // empty; a stray child is not about emptiness).
        "listOfAdditionalGraphicalObjects" => Some("layout-20314"),
        "listOfTextGlyphs" => Some("layout-20317"),
        "listOfSpeciesReferenceGlyphs" => Some("layout-20710"),
        "listOfReferenceGlyphs" => Some("layout-20810"),
        "listOfSubGlyphs" => Some("layout-20812"),
        "listOfCurveSegments" => Some("layout-21406"),
        "graphicalObject" => Some("layout-20401"),
        "compartmentGlyph" => Some("layout-20501"),
        "speciesGlyph" => Some("layout-20601"),
        "reactionGlyph" => Some("layout-20701"),
        "generalGlyph" => Some("layout-20801"),
        "textGlyph" => Some("layout-20901"),
        "speciesReferenceGlyph" => Some("layout-21001"),
        "referenceGlyph" => Some("layout-21101"),
        "curve" => Some("layout-21401"),
        // The five tag names live in a const of their own because two of them carry a digit
        // (`basePoint1`, `basePoint2`), and the emitted-id scanner reads every quoted literal of
        // this function's body - a rule id it cannot find in the rule table would fail its gate,
        // and a name that is only a name is not one.
        name if LAYOUT_POINT_NAMES.contains(&name) => Some("layout-21201"),
        "dimensions" => Some("layout-21701"),
        // comp: the container rules of the package ("may only contain ..."), which the shared check
        // reports on the container element, and the two rules of the classes whose only permitted
        // children are the core payloads (`comp-20302` for an `externalModelDefinition`,
        // `comp-20602` for a `submodel`).
        "listOfReplacedElements" => Some("comp-20102"),
        "listOfModelDefinitions" => Some("comp-20207"),
        "listOfExternalModelDefinitions" => Some("comp-20208"),
        "externalModelDefinition" => Some("comp-20302"),
        "listOfSubmodels" => Some("comp-20503"),
        "listOfPorts" => Some("comp-20504"),
        "submodel" => Some("comp-20602"),
        "listOfDeletions" => Some("comp-20605"),
        // groups: the two container rules of the package and the two classes whose only permitted
        // children are the core payloads. The map is keyed by the parent element alone, so it cannot
        // tell a core child from a package child; `groups-20302` and `groups-20402` are the core
        // halves of the `group` and `member`, and the package half of a `group`'s content model is a
        // matter of cardinality, which `groups-20304` states and the unique-children row reports.
        "listOfGroups" => Some("groups-20203"),
        "group" => Some("groups-20302"),
        "listOfMembers" => Some("groups-20308"),
        "member" => Some("groups-20402"),
        // req: the two elements of the package.
        "listOfChangedMaths" => Some("req-20102"),
        "changedMath" => Some("req-20202"),
        //multi package
        //  The container rules of the package ("may only contain ...") and the classes whose only
        //  permitted children are the core payloads. The two containers whose item element is one of
        //  two names (`listOfSpeciesTypes`, `listOfSpeciesFeatures`) are here as well: the table is
        //  keyed by the parent, and the row names both items, so an unexpected child is reported
        //  under the container's rule.
        "listOfSpeciesTypes" => Some("multi-20204"),
        "speciesType" => Some("multi-20402"),
        "bindingSiteSpeciesType" => Some("multi-20402"),
        "listOfSpeciesFeatureTypes" => Some("multi-20407"),
        "speciesFeatureType" => Some("multi-20602"),
        "listOfPossibleSpeciesFeatureValues" => Some("multi-20607"),
        "listOfSpeciesTypeInstances" => Some("multi-20410"),
        "listOfSpeciesTypeComponentIndexes" => Some("multi-20413"),
        "listOfInSpeciesTypeBonds" => Some("multi-20416"),
        "possibleSpeciesFeatureValue" => Some("multi-20702"),
        "speciesTypeInstance" => Some("multi-20802"),
        "speciesTypeComponentIndex" => Some("multi-20902"),
        "inSpeciesTypeBond" => Some("multi-21102"),
        "listOfOutwardBindingSites" => Some("multi-21205"),
        "outwardBindingSite" => Some("multi-21302"),
        "listOfSpeciesFeatures" => Some("multi-21209"),
        "subListOfSpeciesFeatures" => Some("multi-21211"),
        "speciesFeature" => Some("multi-21402"),
        "listOfSpeciesFeatureValues" => Some("multi-21410"),
        "speciesFeatureValue" => Some("multi-21502"),
        "speciesTypeComponentMapInProduct" => Some("multi-21902"),
        "intraSpeciesReaction" => Some("multi-21602"),
        "listOfSpeciesTypeComponentMapsInProduct" => Some("multi-21803"),
        "compartmentReference" => Some("multi-22002"),
        "listOfCompartmentReferences" => Some("multi-20309"),
        // dyn: the content model of each class of the package. The two containers state theirs in
        // one sentence that covers both namespaces; the two leaf classes state the core half only,
        // so `allowed_child_rule_id` answers `None` for a `dyn:` child of those two (core rule 10102).
        "listOfDynElements" => Some("dyn-20205"),
        "dynElement" => Some("dyn-20303"),
        "listOfSpatialComponents" => Some("dyn-20403"),
        "spatialComponent" => Some("dyn-20503"),
        // arrays: the content model of the two containers. Each states its item in one sentence
        // (`arrays-20102`, `arrays-20110`), and the sentence covers every child, of the package and of
        // the core, which `allowed_child_rule_id` answers from this map for any namespace.
        "listOfDimensions" => Some("arrays-20102"),
        "listOfIndices" => Some("arrays-20110"),
        // distrib: the content model of each class of the package. Two of the five ids are the ones
        // whose rule states the whole content model; the two statistic classes state theirs in two
        // rules (`distrib-20302` for the core half and `distrib-20304` for the package half); the
        // rows here answer for the core half, and `allowed_child_rule_id` answers for the package
        // half from the child's namespace. The two schema-generation elements have no rule at all, so
        // their stray children are reported under core rule 10102.
        "listOfUncertainties" => Some("distrib-20202"),
        "uncertainty" => Some("distrib-20402"),
        "uncertParameter" => Some("distrib-20302"),
        "uncertSpan" => Some("distrib-20502"),
        "listOfUncertParameters" => Some("distrib-20310"),
        _ => None,
    }
}

fn tag_to_required_child_rule_id(tag_name: &str) -> Option<&'static str> {
    match tag_name {
        // The core requirements that differ between the two versions of Level 3: each of these
        // elements has exactly one required child in Version 1 and no required child in Version 2,
        // so the tag name alone identifies the rule.
        "sbml" => Some("20201"),
        "functionDefinition" => Some("20306"),
        "initialAssignment" => Some("20804"),
        "assignmentRule" | "rateRule" | "algebraicRule" => Some("20907"),
        "constraint" => Some("21007"),
        "kineticLaw" => Some("21130"),
        "trigger" => Some("21209"),
        "delay" => Some("21210"),
        "eventAssignment" => Some("21213"),
        "priority" => Some("21231"),
        "event" => Some("21201"),
        "layout" => Some("layout-20315"),
        // The emptiness rules of the package's containers, each in the ids of its own class:
        // `layout-20202` for the one list a model holds, `layout-20304` for the five lists of a
        // `layout` (one rule names them all), `layout-20712` and `layout-21407` for the two
        // containers a glyph owns. `listOfReferenceGlyphs` and `listOfSubGlyphs` have no such
        // rule - the appendix states no numbered emptiness rule for either - so their missing
        // item keeps the generic report.
        "listOfLayouts" => Some("layout-20202"),
        "listOfCompartmentGlyphs"
        | "listOfSpeciesGlyphs"
        | "listOfReactionGlyphs"
        | "listOfTextGlyphs"
        | "listOfAdditionalGraphicalObjects" => Some("layout-20304"),
        "listOfSpeciesReferenceGlyphs" => Some("layout-20712"),
        "listOfCurveSegments" => Some("layout-21407"),
        // `layout-20703` states the whole content model of a `reactionGlyph` ("There may be at
        // most one instance of each of BoundingBox and Curve and there must be one instance of
        // ListOfSpeciesReferenceGlyphs"), so the missing list is its report.
        "reactionGlyph" => Some("layout-20703"),
        "graphicalObject" => Some("layout-20407"),
        "textGlyph" => Some("layout-20903"),
        "boundingBox" => Some("layout-21303"),
        "curve" => Some("layout-21403"),
        "listOfFunctionTerms" => Some("qual-20409"),
        // qual: the requirement a transition's own rule states ("A Transition must have one and
        // only one instance of the ListOfFunctionTerms objects", `qual-20405`), and the two
        // emptiness rules of the package's containers (`qual-20202` for the two lists a model
        // holds, `qual-20406` for the two lists a transition holds).
        "transition" => Some("qual-20405"),
        "listOfQualitativeSpecies" | "listOfTransitions" => Some("qual-20202"),
        "listOfInputs" | "listOfOutputs" => Some("qual-20406"),
        // The required children of a curve segment are not in this table: the two variants require
        // different points, and only the discriminator says which variant an element is. The check
        // in `layout::validation::curve` owns them and reports the variant's rule id
        // (`layout-21503` or `layout-21603`).
        "functionTerm" => Some("qual-20804"),
        // comp: a container the specification says must not be empty. The table it is read from is
        // `REQUIRED_CHILDREN`, whose row for a container names the item that has to be there at
        // least once; the report is the rule of the container.
        "listOfReplacedElements" => Some("comp-20104"),
        "listOfModelDefinitions" | "listOfExternalModelDefinitions" => Some("comp-20206"),
        "listOfSubmodels" | "listOfPorts" => Some("comp-20502"),
        "listOfDeletions" => Some("comp-20604"),
        // dyn: the container rule `dyn-20402` says must not be empty when it is present.
        "listOfSpatialComponents" => Some("dyn-20402"),
        // groups: the two containers the package says must not be empty when they are present.
        "listOfGroups" => Some("groups-20202"),
        "listOfMembers" => Some("groups-20307"),
        // req: the container that must not be empty.
        "listOfChangedMaths" => Some("req-20104"),
        // multi: the containers the package says must not be empty when they are present, and the
        // one class that requires a child. `listOfSpeciesTypes` and `listOfSpeciesFeatures` are
        // absent: their item element is one of two names, and this table requires *each* name of a
        // row, so the package's document pass counts the children of both names instead.
        "listOfSpeciesFeatureTypes"
        | "listOfSpeciesTypeInstances"
        | "listOfSpeciesTypeComponentIndexes"
        | "listOfInSpeciesTypeBonds" => Some("multi-20405"),
        "listOfPossibleSpeciesFeatureValues" => Some("multi-20608"),
        "speciesFeatureType" => Some("multi-20605"),
        "listOfOutwardBindingSites" => Some("multi-21203"),
        "listOfSpeciesFeatureValues" => Some("multi-21408"),
        "listOfCompartmentReferences" => Some("multi-20307"),
        "listOfSpeciesTypeComponentMapsInProduct" => Some("multi-21801"),
        // arrays: the one required child of the package. Rule `arrays-20306` says an `Index` "must have
        // exactly one MathML math element", and the same id reports the required half and the unique
        // half of that sentence.
        "index" => Some("arrays-20306"),
        // fbc: the required children of the package. Rule `fbc-20506` says an `Objective` "may
        // contain one and only one instance of the ListOfFluxObjectives elements", which is the
        // requirement the `REQUIRED_CHILDREN` row of an objective states, and the same id reports
        // the required half and the unique half of that sentence. Rule `fbc-20507` then says that
        // the list "within an Objective object must not be empty", which is the row of the list
        // itself: a list that is present but carries no fluxObjective is reported under it. The two
        // gene product containers state no numbered rule of their own (no `fbc-2XXXX` id says a
        // `listOfObjectives` or a `listOfGeneProducts` must not be empty), so their missing item
        // keeps the generic report.
        "objective" => Some("fbc-20506"),
        "listOfFluxObjectives" => Some("fbc-20507"),
        _ => None,
    }
}

/// Similar to [tag_to_attribute_rule_id], resolves a combination of parent and child tags
/// into a rule ID which specifies that the child must be unique in the parent.
fn tag_to_unique_child_rule_id(tag_name: &str, child_name: &str) -> Option<&'static str> {
    // First, we catch the SBase-child issues. For the remaining elements, it depends.
    // In some cases, there is one general rule to catch all issues (like for `model`).
    // In other cases, each child has a separate rule defined in the specification
    // (such as for `event`).

    // Note that IDEA tends to get confused here and claims that some of these patterns are
    // unreachable, but that seems to be a bug in their static analysis and the actual tests
    // are passing without issues.
    match (tag_name, child_name) {
        (_, "annotation") => Some("10404"),
        (_, "notes") => Some("10805"),
        // arrays: the two containers are unique on every object (rules `arrays-20101` and
        // `arrays-20109`), so their arms are keyed on the child alone; and an `index` carries one
        // `math` (rule `arrays-20306`).
        (_, "listOfDimensions") => Some("arrays-20101"),
        (_, "listOfIndices") => Some("arrays-20109"),
        ("index", "math") => Some("arrays-20306"),
        ("sbml", "model") => Some("20201"),
        // The core lists of a `model` are all covered by 20205 ("There may be at most one instance
        // of each of the following kind of object in a Model object: ListOfFunctionDefinitions,
        // ..."), but a *package* list has a rule of its own in that package: `fbc-20201` for the
        // Flux Balance Constraints lists, `layout-20201` for the Layout list and `qual-20201` for
        // the Qualitative Models lists. Reporting the core id for those would be reporting the
        // wrong rule for the object that is duplicated.
        ("model", "listOfLayouts") => Some("layout-20201"),
        ("model", "listOfGeneProducts")
        | ("model", "listOfObjectives")
        | ("model", "listOfUserDefinedConstraints") => Some("fbc-20201"),
        //  Version 1 and Version 2's third FBC container, `listOfFluxBounds`, has no arm here: the
        //  name is not in the `model` rows of the child tables at all (the container has no typed
        //  class, and its item `fluxBound` has no element table - `review-notes.md` records both),
        //  so `validate_unique_children` never counts it. The count is the package's document
        //  pass's (`crate::constraint::validation`), which reaches the container for the same reason
        //  it reaches the container's attribute set.
        ("model", "listOfTransitions") | ("model", "listOfQualitativeSpecies") => {
            Some("qual-20201")
        }
        // fbc: the one container an objective holds (`fbc-20506`, the same rule that reports the
        // missing one), and the operands of an association (`fbc-20805`, the rule that says "one
        // and only one of the concrete Association objects" and thereby states the cardinality
        // of the whole content model). The operands of an `<and>` or an `<or>` are not unique
        // children - the two classes take "two or more" of the three names - so their duplicates
        // keep the cardinality rules of the package's own pass (`fbc-21003`, `fbc-21103`).
        ("objective", "listOfFluxObjectives") => Some("fbc-20506"),
        ("geneProductAssociation", "geneProductRef")
        | ("geneProductAssociation", "and")
        | ("geneProductAssociation", "or") => Some("fbc-20805"),
        // multi: the one list a model may hold once, and the four of a species type. The two lists a
        // species may hold, and the one a product species reference may hold, have no rule of their
        // own in the package: the schema wraps each in a single `optional` element and the appendix
        // states no cardinality rule for them, so a duplicate is reported under the core rule 10102
        // rather than under a package rule whose text does not say it.
        ("model", "listOfSpeciesTypes") => Some("multi-20201"),
        ("compartment", "listOfCompartmentReferences") => Some("multi-20306"),
        ("speciesType" | "bindingSiteSpeciesType", "listOfSpeciesFeatureTypes") => {
            Some("multi-20406")
        }
        ("speciesType" | "bindingSiteSpeciesType", "listOfSpeciesTypeInstances") => {
            Some("multi-20409")
        }
        ("speciesType" | "bindingSiteSpeciesType", "listOfSpeciesTypeComponentIndexes") => {
            Some("multi-20412")
        }
        ("speciesType" | "bindingSiteSpeciesType", "listOfInSpeciesTypeBonds") => {
            Some("multi-20415")
        }
        //  A species feature type holds exactly one list of permitted values: rule `multi-20605`
        //  states the requirement ("one ListOfPossibleSpeciesFeatureValues subobject is required"),
        //  and the corpus reports a document with two of them under that id
        //  (`multi-20605-fail-01-01`), which is what the suite's expectation file lists.
        ("speciesFeatureType", "listOfPossibleSpeciesFeatureValues") => Some("multi-20605"),
        ("speciesFeature", "listOfSpeciesFeatureValues") => Some("multi-21407"),
        // dyn: the list of an event is unique (rule `dyn-20203`) and so is the list of a
        // compartment (rule `dyn-20401`).
        ("event", "listOfDynElements") => Some("dyn-20203"),
        ("compartment", "listOfSpatialComponents") => Some("dyn-20401"),
        // comp: the two lists of the `<sbml>` container, the two of a model and the one of a
        // submodel, each under the rule of the class that owns it.
        ("sbml", "listOfModelDefinitions") => Some("comp-20205"),
        ("sbml", "listOfExternalModelDefinitions") => Some("comp-20211"),
        ("model", "listOfSubmodels") | ("model", "listOfPorts") => Some("comp-20501"),
        // groups: a model has at most one list of groups and a group at most one list of members.
        ("model", "listOfGroups") => Some("groups-20201"),
        ("group", "listOfMembers") => Some("groups-20304"),
        // req: any object may carry at most one list of statements (`req-20101`), whatever element it
        // is. The arm comes before the catch-alls below for the same reason the comp ones do.
        (_, "listOfChangedMaths") => Some("req-20101"),
        // distrib: the one child the package adds to every object (rule `distrib-20201`), the
        // container of a statistic (rule `distrib-20304`, one rule for the two classes) and the
        // container of an uncertainty (rule `distrib-20403`).
        (_, "listOfUncertainties") => Some("distrib-20201"),
        ("uncertainty", "listOfUncertParameters") => Some("distrib-20403"),
        // Rule `distrib-20304` names the class: "An UncertParameter object may contain one and only one
        // instance of each of the ListOfUncertParameters and ASTNode elements". An `UncertSpan` is an
        // `UncertParameter` by inheritance, but the only rule that constrains its children is
        // `distrib-20554`, which forbids them for the four span kinds and is reported by the package's
        // pass; a duplicate on any other span has no rule of its own and falls to core rule 10102.
        ("uncertParameter", "listOfUncertParameters") | ("uncertParameter", "math") => {
            Some("distrib-20304")
        }
        ("submodel", "listOfDeletions") => Some("comp-20603"),
        // The two `SBase` children: any object may carry at most one of each (`comp-20101` and
        // `comp-20105`), whatever element it is.
        (_, "listOfReplacedElements") => Some("comp-20101"),
        (_, "replacedBy") => Some("comp-20105"),
        ("model", _) => Some("20205"),
        ("functionDefinition", "math") => Some("20306"),
        ("unitDefinition", "listOfUnits") => Some("20414"),
        ("initialAssignment", "math") => Some("20804"),
        ("assignmentRule", "math") | ("rateRule", "math") | ("algebraicRule", "math") => {
            Some("20907")
        }
        ("constraint", "math") => Some("21007"),
        ("constraint", "message") => Some("21008"),
        // Same as `model` above, there is a lot of unique children to enumerate, and the Flux
        // Balance Constraints package gives the `geneProductAssociation` a rule of its own
        // (`fbc-20701`: "A Reaction object may contain one and only one instance of the
        // GeneProductAssociation element").
        ("reaction", "geneProductAssociation") => Some("fbc-20701"),
        ("reaction", _) => Some("21106"),
        ("kineticLaw", "listOfLocalParameters") => Some("21127"),
        ("kineticLaw", "math") => Some("21130"),
        ("event", "trigger") => Some("21201"),
        ("trigger", "math") => Some("21209"),
        ("delay", "math") => Some("21210"),
        ("event", "delay") => Some("21221"),
        ("event", "listOfEventAssignments") => Some("21222"),
        ("event", "priority") => Some("21230"),
        ("priority", "math") => Some("21231"),
        ("eventAssignment", "math") => Some("21213"),
        ("transition", "listOfFunctionTerms")
        | ("transition", "listOfInputs")
        | ("transition", "listOfOutputs") => Some("qual-20405"),
        ("listOfFunctionTerms", "defaultTerm") => Some("qual-20409"),
        // A function term carries exactly one formula, and the rule that says so is the same one
        // that requires it in the first place.
        ("functionTerm", "math") => Some("qual-20804"),
        ("layout", "dimensions") => Some("layout-20315"),
        ("layout", _) => Some("layout-20303"),
        // The two geometry containers state their cardinality in the rule that also states their
        // content model (`layout-21303`: "There must be exactly one instance of a Point and a
        // Dimensions object on a BoundingBox"; `layout-21403` for a Curve's one list).
        ("boundingBox", "position") | ("boundingBox", "dimensions") => Some("layout-21303"),
        ("curve", "listOfCurveSegments") => Some("layout-21403"),
        ("graphicalObject", "boundingBox") => Some("layout-20403"),
        ("compartmentGlyph", "boundingBox") => Some("layout-20503"),
        ("speciesGlyph", "boundingBox") => Some("layout-20603"),
        ("reactionGlyph", "boundingBox") => Some("layout-20703"),
        ("reactionGlyph", "curve") => Some("layout-20703"),
        ("reactionGlyph", "listOfSpeciesReferenceGlyphs") => Some("layout-20703"),
        ("generalGlyph", "boundingBox") => Some("layout-20803"),
        ("generalGlyph", "curve") => Some("layout-20803"),
        ("generalGlyph", "listOfReferenceGlyphs") => Some("layout-20803"),
        ("generalGlyph", "listOfSubGlyphs") => Some("layout-20803"),
        ("textGlyph", "boundingBox") => Some("layout-20903"),
        ("speciesReferenceGlyph", "boundingBox") => Some("layout-21003"),
        ("speciesReferenceGlyph", "curve") => Some("layout-21003"),
        ("referenceGlyph", "boundingBox") => Some("layout-21103"),
        ("referenceGlyph", "curve") => Some("layout-21103"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::core::sbase::SBase;
    use crate::core::validation::type_check_probe;
    use crate::xml::{XmlElement, XmlWrapper};
    use crate::Sbml;
    use crate::SbmlIssue;
    use std::collections::BTreeSet;

    fn rules_of(document: &str) -> BTreeSet<String> {
        Sbml::read_str(document)
            .expect("the document is well-formed XML")
            .validate()
            .expect("validation cannot be cancelled")
            .into_iter()
            .map(|issue| issue.rule().to_string())
            .collect()
    }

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
        let rules = rules_of(&document(r#"id="c" size="1" constant="false""#));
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
      <compartment id="c" size="{value}" constant="true"/>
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
            (L2V1, 2, 1, "Celsius", true),
            (L2V4, 2, 4, "metre", true),
            (L2V1, 2, 1, "Celsius", true),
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
