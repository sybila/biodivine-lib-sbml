use const_format::formatcp;
use regex::Regex;
use std::borrow::Cow;
use std::collections::HashSet;
use std::fmt::Display;
use std::hash::Hash;

use crate::cancellation::CancellationCheck;
use crate::constants::deltas;
pub(crate) use crate::constants::version::is_level_3_version_1;
use crate::constants::version::{
    document_level_version, document_level_version_or_base, LevelVersion,
};
use crate::core::sbase::SId;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::type_check::validate_version_required_children;
use crate::core::{BaseUnit, MetaId, Model};
use crate::xml::XmlElement;
use crate::xml::XmlList;
use crate::xml::{SbmlObject, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;

mod compartment;
pub(crate) use compartment::zero_dimensional_compartment_ids;
mod constraint;
pub(crate) mod declared_units;
pub(crate) mod dependency_graph;
mod event;
pub(crate) mod formula_type;
pub(crate) mod formula_units;
mod function_definition;
mod initial_assignment;
mod math;
mod model;
mod parameter;
mod reaction;
pub(crate) mod reference_rules;
mod rule;
pub(crate) mod sbase;
pub(crate) use sbase::{RULES_10301_CLASSES, RULES_10301_CLASSES_L3V1};
pub(crate) mod sbo;
mod species;
mod undeclared_units;
mod uniqueness;
use crate::core::validation::type_check::type_check_probe;

/// This module implements basic integrity checks that are necessary to enable full validation.
/// In general, these should ensure that our XML abstractions work as expected and the model
/// is safe to work with. In particular:
///  - All required properties are set.
///  - All properties have the correct type.
///  - All required child elements are present.
///  - All child elements appear only once in their parents.
///  - All XML lists only contain children of the allowed type.
///  - Namespaces are correctly applied.
///
/// Most of these checks are technically covered by rule 10102, but for most SBML elements, a more
/// specific rule ID exists as well. In order to avoid implementing all these rules
/// independently, we perform a single recursive "type check" procedure that then maps
/// any discovered issues to the correct rule ID (and defaults to 10102 or other appropriate rule
/// when an element-specific rule does not exist).
pub(crate) mod type_check;
pub(crate) mod type_walk;
mod unit;
mod unit_definition;
pub(crate) mod units;
mod xml_definitions;

#[cfg(test)]
mod tests;

/// Denotes an element that can be (and should be) validated against the SBML
/// validation rules.
pub(crate) trait SbmlValidable: XmlWrapper {
    /// Walk this object and its SBML children, unless its typed view is unusable.
    ///
    /// This method is the one entry point of the object walk, and it is a *guard*: it asks the
    /// element-local type check of [`type_check_probe`] whether the object's typed view is usable,
    /// and, if it is not, it reports one `not-validated` issue for the object and returns without
    /// descending. What makes the view unusable is narrow, and it is decided where the finding is
    /// produced (see `type_check::TypeCheckProbe`): an attribute value that does not convert, a
    /// missing required attribute, a missing required child, and a curve segment whose geometry the
    /// variant requires. A *content-model* finding does not qualify: an unknown child, an unknown
    /// attribute or a repeated child leaves every typed read working, because the lists filter by
    /// name and the properties are keyed by name, so the object is walked and its remaining rules
    /// are reported. The check is not skipped for the whole document either: the walk reaches every
    /// object whose typed view is usable, and the objects it does not reach are named in the
    /// report.
    ///
    /// A `check` is handed down explicitly rather than read from a thread-local, so that the
    /// countdown of a document walk cannot be reset by a nested walk; the guard accounts for the
    /// object with [`CancellationCheck::tick`](crate::cancellation::CancellationCheck::tick) (and
    /// every implementation accounts for itself again, which is harmless).
    ///
    /// # Errors
    ///
    /// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of
    /// the current thread has fired.
    fn validate(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        // The requirements the document's own version adds to the base tables are rules, not
        // properties of the typed view, so they are reported here and the object is still walked:
        // see `type_check::validate_version_required_children` for why that distinction matters.
        validate_version_required_children(self.xml_element(), issues);
        let probe = type_check_probe(self.xml_element());
        if !probe.blocking.is_empty() {
            let element = self.xml_element().tag_name();
            let total = probe.findings.len();
            let blocking = probe.blocking.len();
            let first = probe
                .blocking
                .first()
                .map(|issue| issue.rule())
                .unwrap_or("type check");
            let message = format!(
                "The element <{element}> was not validated, together with the elements below it: \
                 its type check reported {total} finding(s), {blocking} of which make its typed \
                 view unusable, the first of them rule {first}. Fix the report of that rule to \
                 have this part of the document validated."
            );
            issues.push(SbmlIssue::new("not-validated", self.xml_element(), message));
            return Ok(());
        }
        self.validate_object(issues, identifiers, meta_ids, check)
    }

    /// Check this object and its SBML children against the rules of the specification.
    ///
    /// The implementations of this method are the walk itself; a caller outside the walk uses
    /// [`SbmlValidable::validate`], which is what guards them.
    ///
    /// # Errors
    ///
    /// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of
    /// the current thread has fired.
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()>;
}

/// Executes a validation of xml list object itself and all its children.
///
/// The list container is a visited object of the walk as well, so it accounts for itself here and
/// then leaves the accounting of every element to the leading tick of the element's own
/// [`SbmlValidable::validate`] implementation.
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of the
/// current thread has fired.
pub(crate) fn validate_list_of_objects<T: SbmlValidable + SbmlObject>(
    list: &XmlList<T>,
    issues: &mut Vec<SbmlIssue>,
    identifiers: &mut HashSet<SId>,
    meta_ids: &mut HashSet<MetaId>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    validate_sbase(list, issues, identifiers, meta_ids);

    let allowed = get_allowed_children(list.xml_element());
    for object in list.as_vec() {
        // Two filters, because either of them alone would hand an element to a wrapper that does
        // not describe it: the allowed-child table of the container (a child the container permits)
        // and the identity of the item type (the wrapper the container declares. The SBase payloads
        // `notes` and `annotation` pass the first test - every container permits them - but they are
        // not items, so validating them as one would read properties they cannot have.
        if allowed.contains(&object.xml_element().tag_name().as_str())
            && T::matches_element(object.xml_element())
        {
            object.validate(issues, identifiers, meta_ids, check)?;
        }
    }

    Ok(())
}

/// The children the given element permits, in the version of the document it belongs to.
///
/// The lookup is the core element table first and the MathML subset second, exactly as before; both
/// are now version-aware, so the Level 3 Version 1 subset of rule 10202 (the Version 2 one without
/// the five operators Version 2 added) comes out of the MathML delta rather than out of a
/// hand-maintained copy of the whole list.
pub(crate) fn get_allowed_children(xml_element: &XmlElement) -> Cow<'static, [&'static str]> {
    let tag_name = xml_element.tag_name();
    let version = document_level_version_or_base(xml_element);
    if let Some(allowed) = deltas::allowed_children(&tag_name, version) {
        allowed
    } else if let Some(allowed) = deltas::mathml_children(&tag_name, version) {
        allowed
    } else {
        Cow::Borrowed(&[])
    }
}

/// Checks that a given identifier is unique in the given set of identifiers. If the identifier
/// is unique, it is included in the given set of identifiers, otherwise error is logged in the
/// vector of issues.
fn check_identifier_uniqueness<ID: Eq + Hash + Display>(
    rule: &str,
    attr_name: &str,
    identifier: Option<ID>,
    xml_element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    identifiers: &mut HashSet<ID>,
) {
    if let Some(identifier) = identifier {
        if identifiers.contains(&identifier) {
            let tag_name = xml_element.tag_name();
            let message = format!(
                "The {attr_name} ('{identifier}') of <{tag_name}> is already present in the <model>."
            );
            issues.push(SbmlIssue::new(rule, xml_element, message));
        } else {
            identifiers.insert(identifier);
        }
    }
}

/// Checks that a given value conforms to the syntax described in pattern.
///
/// An absent value (`None`) satisfies every pattern: the checks this serves report a *present*
/// value that is malformed, and the required-attribute checks report absence separately.
fn matches_pattern(value: Option<&str>, pattern: &Regex) -> bool {
    match value {
        Some(value) => pattern.is_match(value),
        None => true,
    }
}

/// Check that a given value conforms to the **SId** syntax.
pub(crate) fn matches_sid_pattern(value: Option<&str>) -> bool {
    // The pattern is a constant, so the compile cannot fail; it runs once per process
    // (see the note on `matches_xml_id_pattern` for why that matters).
    static PATTERN: std::sync::LazyLock<Regex> =
        std::sync::LazyLock::new(|| Regex::new(r"^[a-zA-Z_][a-zA-Z0-9_]*$").unwrap());
    matches_pattern(value, &PATTERN)
}

/// Checks that a given value conforms to the **SBOTerm** syntax.
pub(crate) fn matches_sboterm_pattern(value: Option<&str>) -> bool {
    // The pattern is a constant, so the compile cannot fail; it runs once per process.
    static PATTERN: std::sync::LazyLock<Regex> =
        std::sync::LazyLock::new(|| Regex::new(r"^SBO:\d{7}$").unwrap());
    matches_pattern(value, &PATTERN)
}

/// Checks that a given value conforms to the **XML 1.0 ID** syntax.
pub(crate) fn matches_xml_id_pattern(value: Option<&str>) -> bool {
    static PATTERN: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| {
        let pattern = formatcp!(
            "^[{0}_:][{0}{1}.\\-_:{2}{3}]*$",
            xml_definitions::build_letter_group(),
            xml_definitions::build_digit_group(),
            xml_definitions::build_combining_char_group(),
            xml_definitions::build_extender_group(),
        );
        // The pattern is built from the constant ranges of `xml_definitions`, so the compile
        // cannot fail. It runs once per process: this check runs for every `metaid` of every
        // element, and compiling the ranges per call was the dominant cost of validating a
        // corpus.
        Regex::new(pattern).unwrap()
    });
    matches_pattern(value, &PATTERN)
}

/// Checks that a given value conform to the **UnitSId** syntax, which is the same as **SId** syntax.
pub(crate) fn matches_unit_sid_pattern(value: Option<&str>) -> bool {
    matches_sid_pattern(value)
}

/// ### Rule 10311
/// Unit identifiers (that is, the values of the **id** attribute on
/// [UnitDefinition](crate::core::UnitDefinition), the **units** attribute
/// on [Compartment](crate::core::Compartment), the **units** attribute on
/// [Parameter](crate::core::Parameter), the **units** attribute on
/// [LocalParameter](crate::core::LocalParameter), the **substanceUnits** attribute on
/// [Species](crate::core::Species), the SBML **units** attribute on MathML **cn** elements, and the
/// **substanceUnits**, **volumeUnits**, **areaUnits**, **lengthUnits**, **timeUnits** and
/// **extentUnits** on [Model]) must always conform to the syntax of the SBML
/// data type **UnitSId**.
pub(crate) fn apply_rule_10311(
    attr_name: &str,
    unit_sid: Option<String>,
    xml_element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
) {
    if !matches_unit_sid_pattern(unit_sid.as_deref()) {
        let message = format!(
            "The [{attr_name}] attribute value ('{0}') does not conform to the syntax of UnitSId data type.",
            unit_sid.unwrap()
        );
        issues.push(SbmlIssue::new("10311", xml_element, message))
    }
}

/// ### Rule 10313
/// Unit identifier references (that is, the *units* attribute on
/// [Compartment](crate::core::Compartment), the *units* attribute on
/// [Parameter](crate::core::Parameter), the *units* attribute on
/// [LocalParameter](crate::core::LocalParameter), the *substanceUnits* attribute on [Species](crate::core::Species),
/// the SBML *units* attribute on MathML **ci** elements, and the *substanceUnits*, *volumeUnits*,
/// *areaUnits*, *lengthUnits*, *timeUnits* and *extentUnits* on [Model]) must be the identifier of
/// a [UnitDefinition](crate::core::UnitDefinition) in the [Model], or the identifier of a predefined unit in SBML, that is, any
/// of the following [BaseUnit]: `ampere`, `avogadro`, `becquerel`, `candela`, `coulomb`, `dimensionless`, `farad`, `gram`,
// `gray`, `henry`, `hertz`, `item`, `joule`, `katal`, `kelvin`, `kilogram`, `litre`, `lumen`,
// `lux`, `metre`, `mole`, `newton`, `ohm`, `pascal`, `radian`, `second`, `siemens`, `sievert`,
// `steradian`, `tesla`, `volt`, `watt`, or `weber`.
///
/// The rule applies where its text is stated: Level 3 (both versions) and Level 2 Version 5. The
/// Level 2 Versions 1 to 4 state no rule of this number (their unit-reference check is `10311`
/// alone - the rule file reaches the Level 2 line at Version 5), and the check stays silent there.
/// At Level 2 Version 5 the token set is the Level 2 base-unit table - the Level 3 enum minus
/// `avogadro`, which the Level 2 text does not list - plus the five predefined role identifiers
/// the component section lists as values of the type `UnitSId` (`substance`, `volume`, `area`,
/// `length`, `time`); the suite's documents pin both halves (the `10313-fail-01-*-sev2-l2v5`
/// documents report a dangling `mm` and pass `litre`/`volt`/`mole`, and the `10551`/`10531` pass
/// documents over the role identifiers expect no report).
pub(crate) fn apply_rule_10313(
    attr_name: &str,
    unit_ref: Option<SId>,
    xml_element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
) {
    let Some(unit_ref) = unit_ref else {
        return;
    };
    // An element outside a `<model>` has no unit definitions its attribute could name, so the
    // rule cannot be checked for it. The walk reaches every caller of this check from a model,
    // but the check itself answers for any element it is given.
    let Some(model) = Model::for_child_element(xml_element) else {
        return;
    };
    // The rule text decides where the rule applies: Level 3 and Level 2 Version 5 (the rule
    // documentation above names the evidence).
    let Some(level_version) = document_level_version(xml_element) else {
        return;
    };
    if level_version.level() != 3 && level_version != LevelVersion::L2V5 {
        return;
    }
    // The identifiers are re-collected per call: models hold a handful of unit definitions, and
    // the corpus walk shows no measurable cost in collecting them per attribute.
    let unit_definition_ids = model.unit_definition_identifiers();

    let known = unit_definition_ids.contains(&unit_ref)
        || admits_unit_token(unit_ref.as_str(), level_version);
    if !known {
        let message = format!(
            "The [{attr_name}] attribute value ('{unit_ref}') is not a \
        known <unitDefinition> identifier nor a valid base unit."
        );
        issues.push(SbmlIssue::new("10313", xml_element, message));
    }
}

/// Whether `token` is one of the predefined unit identifiers the document's version admits for
/// rule `10313`: at Level 3, any [BaseUnit]; at Level 2 Version 5, the Level 2 base-unit table -
/// the enum minus `avogadro`, which the Level 2 text does not list - plus the five predefined role
/// identifiers the component section states as values of the type `UnitSId`.
fn admits_unit_token(token: &str, level_version: LevelVersion) -> bool {
    if level_version.level() == 3 {
        return BaseUnit::try_from(token).is_ok();
    }
    matches!(token, "substance" | "volume" | "area" | "length" | "time")
        || (BaseUnit::try_from(token).is_ok() && token != "avogadro")
}

#[cfg(test)]
mod version_tests {
    use crate::test_support::rules_of;

    /// ### Rule 10202, the version difference
    /// The MathML subset of Level 3 Version 1 is the Version 2 subset without the five operators
    /// the specification marks with `\vertwo` (`implies`, `max`, `min`, `quotient`, `rem`), so a
    /// Version 1 document that uses one of them has an unknown `<math>` child (10202) and the same
    /// document as Version 2 does not.
    ///
    /// The two fixtures differ in the `version` attribute *and* in the namespace, because that is
    /// how a Version 1 document reaches this library: the test-suite harness lifts the core
    /// namespace of its `l3v1` documents to the Version 2 one and keeps `version="1"`, so the
    /// version attribute is what a check has to read (a document in the Version 1 namespace is not
    /// resolved by the object model at all).
    #[test]
    fn the_mathml_subset_of_a_version_1_document_excludes_the_version_2_operators() {
        let document_of_version = |version: &str| {
            format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="{version}">
  <model>
    <listOfParameters><parameter id="p" constant="true"/></listOfParameters>
    <listOfConstraints>
      <constraint><math xmlns="http://www.w3.org/1998/Math/MathML">
        <apply><implies/><ci>p</ci><ci>p</ci></apply>
      </math></constraint>
    </listOfConstraints>
  </model>
</sbml>"#
            )
        };
        assert!(
            rules_of(&document_of_version("1")).contains("10202"),
            "`implies` is not in the Version 1 subset"
        );
        assert!(
            !rules_of(&document_of_version("2")).contains("10202"),
            "`implies` is in the Version 2 subset"
        );
    }
}

#[cfg(test)]
mod version_applicability_tests {
    use crate::test_support::rules_of;

    /// ### Rules 10223, 10224, 10225 (new in Level 3 Version 2)
    /// The specification marks the three `rateOf` rules with `\validationRuleVerTwo`, and no rule
    /// of those numbers exists in the Version 1 specification: the `rateOf` csymbol itself is a
    /// Version 2 addition. A Version 1 document is therefore not checked against them, and the same
    /// document as Version 2 is.
    #[test]
    fn the_rate_of_rules_apply_to_a_version_2_document_only() {
        let document_of_version = |version: &str| {
            format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="{version}">
  <model>
    <listOfParameters>
      <parameter id="p" constant="false"/>
      <parameter id="q" constant="false"/>
    </listOfParameters>
    <listOfRules>
      <rateRule variable="p"><math xmlns="http://www.w3.org/1998/Math/MathML">
        <apply><csymbol definitionURL="http://www.sbml.org/sbml/symbols/rateOf"/>
          <ci>p</ci><ci>q</ci></apply>
      </math></rateRule>
    </listOfRules>
  </model>
</sbml>"#
            )
        };
        let version_2 = rules_of(&document_of_version("2"));
        let version_1 = rules_of(&document_of_version("1"));
        assert!(
            version_2.contains("10223") || version_2.contains("10224"),
            "the Version 2 document is checked against the rateOf rules: {version_2:?}"
        );
        assert!(
            !version_1.contains("10223") && !version_1.contains("10224"),
            "the Version 1 document is not checked against the rateOf rules: {version_1:?}"
        );
    }
}

#[cfg(test)]
mod walk_guard_tests {
    use crate::test_support::rules_of;

    /// A content-model finding does not cost the element its remaining rules.
    ///
    /// The regression this pins: the guard asked whether the element-local type check had *any*
    /// finding and skipped the element when it had, so an unknown child of `<model>` (rule 10102) hid
    /// the duplicate identifiers of two compartments (rule 10301) below it. An unknown child leaves
    /// the typed view usable (the lists filter by name), so the walk continues and both rules are
    /// reported. The same holds for an unknown attribute, which is the second case below.
    #[test]
    fn a_content_model_finding_does_not_cost_the_element_its_rules() {
        let document = |model_attributes: &str, extra_child: &str| {
            format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m"{model_attributes}>
    <listOfCompartments>
      <compartment id="c" size="1" constant="true"/>
      <compartment id="c" size="2" constant="true"/>
    </listOfCompartments>{extra_child}
  </model>
</sbml>"#
            )
        };
        // The control: the duplicate is reported when the model carries nothing else.
        let clean = rules_of(&document("", ""));
        assert!(
            clean.contains("10301"),
            "the duplicate is reported: {clean:?}"
        );
        // An unknown child of the model, and an unknown attribute of it: both keep the rules below.
        for (attributes, child) in [("", "\n    <foo/>"), (" bogus=\"1\"", "")] {
            let rules = rules_of(&document(attributes, child));
            assert!(
                rules.contains("10301"),
                "the duplicate below a content-model finding is still reported: {rules:?}"
            );
            assert!(
                !rules.contains("not-validated"),
                "the model is not skipped for a content-model finding: {rules:?}"
            );
        }
    }

    /// The findings that make the typed view unusable still stop the walk.
    ///
    /// Three classes, one per finding the guard treats as blocking: a missing required attribute (a
    /// `RequiredXmlProperty` read would panic), a missing required child (`RequiredXmlChild`) and a
    /// value that does not convert (`OptionalXmlProperty::get` panics on a conversion error, so even
    /// an optional attribute of the wrong type counts).
    #[test]
    fn the_findings_that_make_the_typed_view_unusable_still_stop_the_walk() {
        // A missing required attribute: `parameter@constant`.
        let missing_attribute = rules_of(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
    <listOfParameters><parameter id="p"/></listOfParameters>
  </model>
</sbml>"#,
        );
        assert!(
            missing_attribute.contains("not-validated"),
            "a missing required attribute stops the walk: {missing_attribute:?}"
        );
        // A missing required child: a `layout:boundingBox` reads `position` and `dimensions` as
        // required children.
        let missing_child = rules_of(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
      xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
      level="3" version="1" layout:required="false">
  <model id="m">
    <layout:listOfLayouts>
      <layout:layout layout:id="l">
        <layout:dimensions layout:width="1" layout:height="1"/>
        <layout:listOfSpeciesGlyphs>
          <layout:speciesGlyph layout:id="g">
            <layout:boundingBox/>
          </layout:speciesGlyph>
        </layout:listOfSpeciesGlyphs>
      </layout:layout>
    </layout:listOfLayouts>
  </model>
</sbml>"#,
        );
        assert!(
            missing_child.contains("not-validated"),
            "a missing required child stops the walk: {missing_child:?}"
        );
        // A value that does not convert: an optional attribute, which is enough because the typed
        // read of an optional property panics on a conversion error as well.
        let bad_value = rules_of(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
    <listOfCompartments><compartment id="c" size="1e" constant="true"/></listOfCompartments>
  </model>
</sbml>"#,
        );
        assert!(
            bad_value.contains("not-validated"),
            "a value that does not convert stops the walk: {bad_value:?}"
        );
    }
}
