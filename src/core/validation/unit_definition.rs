use crate::cancellation::CancellationCheck;
use crate::constants::version::{document_level_version, LevelVersion};
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::units::{read_attribute, Read, EXPONENT_ABSOLUTE_TOLERANCE};
use crate::core::validation::{
    apply_rule_10311, is_level_3_version_1, validate_list_of_objects, SbmlValidable,
};
use crate::core::{BaseUnit, MetaId, SId, UnitDefinition};
use crate::xml::{OptionalXmlChild, XmlList, XmlProperty, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;
use std::str::FromStr;

impl SbmlValidable for UnitDefinition {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);
        let xml_element = self.xml_element();
        let id = self.id();

        apply_rule_10311("id", id.get_raw(), xml_element, issues);
        self.apply_rule_20401(issues);
        self.apply_rule_20409(issues);
        self.apply_rule_20413(issues);
        self.apply_rules_20402_to_20408(issues);

        if let Some(list_of_units) = self.units().get() {
            validate_list_of_objects(&list_of_units, issues, identifiers, meta_ids, check)?;
        }
        Ok(())
    }
}

impl UnitDefinition {
    /// ### Rule 20401
    /// The value of the attribute *id* in a [UnitDefinition] must not be identical to any unit
    /// predefined in SBML; that is, it must not name a [BaseUnit]. (The Version 1 text opens with
    /// a sentence that requires the id to be a `UnitSId` as well, which rule 10311 reports.) The
    /// half about the predefined units is the same in Level 3 Version 1 and Version 2, so the
    /// check asks no version of Level 3 - but it asks the level: the Level 2 base-unit table does
    /// not name `avogadro`, which the Level 3 enum does, and a Level 2 document with a
    /// UnitDefinition of that id names no predefined unit (the suite's
    /// `20401-pass-00-18-l2v5` is exactly that document and lists nothing). The five redefinable
    /// role identifiers (`substance`, `length`, `area`, `time`, `volume`) are forbidden at no
    /// level: a UnitDefinition carrying one of them redefines the model-wide default unit, which
    /// the component section of the Level 2 specification states.
    pub(crate) fn apply_rule_20401(&self, issues: &mut Vec<SbmlIssue>) {
        // An id that is absent or is not an SId is reported by rule 10311 and by the attribute
        // checks of the element, so this check sees an id only through its parsed form.
        let Some(id) = self.id().get_checked().ok().flatten() else {
            return;
        };
        let predefined = BaseUnit::from_str(id.as_str()).is_ok()
            && !(crate::constants::version::document_level_version(self.xml_element())
                .is_some_and(|version| version.level() == 2)
                && id.as_str() == "avogadro");
        if predefined {
            let message = format!(
                "The identifier ('{id}') of <unitDefinition> is a unit predefined in SBML. \
                 A <unitDefinition> id must not be the name of a base unit."
            );
            issues.push(SbmlIssue::new("20401", self, message));
        }
    }

    /// ### Rule 20413
    /// The *listOfUnits* container of a [UnitDefinition] is optional, but if present, it must not
    /// be empty. The specification removed this rule in Level 3 Version 2, where an empty list is
    /// legal, so the check asks the document's version first: a Version 2 document is not checked
    /// against a rule its specification no longer states.
    pub(crate) fn apply_rule_20413(&self, issues: &mut Vec<SbmlIssue>) {
        if !is_level_3_version_1(self.xml_element()) {
            return;
        }
        let Some(list_of_units) = self.units().get() else {
            return;
        };
        if list_of_units.is_empty() {
            let message = "The <listOfUnits> of <unitDefinition> is present but empty. \
                In a Level 3 Version 1 document it must contain at least one <unit> element."
                .to_string();
            issues.push(SbmlIssue::new("20413", &list_of_units, message));
        }
    }

    /// ### Rule 20409
    /// The *listOfUnits* container of a [UnitDefinition] cannot be empty. The rule is stated by
    /// Level 2 Versions 2 to 5; the Version 1 specification states no numbered rule of it (its
    /// prose says the `listOf_` elements "should always have content", a recommendation the suite
    /// pins nowhere - the suite's Version 1 documents of the rule directory are pass documents -
    /// and the reference implementation answers the empty list at Version 1 with its schema rule
    /// `10103`, which this crate does not report), so the check is silent there. Level 3 states
    /// the rule under the number `20413` (Version 1 only), which the check above owns.
    ///
    /// The report sits on the `listOfUnits` element, as the rule `20413` report does, and the two
    /// never fire on one document: the levels are disjoint.
    pub(crate) fn apply_rule_20409(&self, issues: &mut Vec<SbmlIssue>) {
        let Some(version) = document_level_version(self.xml_element()) else {
            return;
        };
        if version.level() != 2 || version == LevelVersion::L2V1 {
            return;
        }
        let Some(list_of_units) = self.units().get() else {
            return;
        };
        if list_of_units.is_empty() {
            let message = "The <listOfUnits> of <unitDefinition> is present but empty: the \
                 listOfUnits container in a Level 2 UnitDefinition cannot be empty."
                .to_string();
            issues.push(SbmlIssue::new("20409", &list_of_units, message));
        }
    }

    /// ### Rules 20402 to 20405, 20407 and 20408
    /// The redefinition of a predefined role unit. A [UnitDefinition] whose identifier is
    /// one of the five role identifiers (`substance`, `length`, `area`, `time`, `volume`) redefines
    /// the model-wide default unit of that role, and the Level 2 texts restrict what the
    /// redefinition may consist of. The rules are stated by Level 2 only (the coverage matrix holds
    /// no Level 3 row: Level 3 has no predefined role unit to redefine), and the check is silent at
    /// Level 3.
    ///
    /// The Version 1 text states the restriction through the built-in-units table ("the set of
    /// units that should be used in redefining a given built-in unit": substance - mole, item;
    /// length - metre; area - square metre; time - second; volume - litre, cubic metre) and the
    /// suite's Version 1 documents expect the reports, so the check runs at Version 1 too (the
    /// W9.1 reading of the Version 1 prose, as for the container rules). The Version 1 table names
    /// no `dimensionless` unit, and the reference implementation reports a definition that
    /// consists of `dimensionless` alone at Version 1 where Versions 2 to 5 pass it.
    ///
    /// "Must simplify to a single Unit" is read as the reference implementation reads it (the
    /// oracle experiments of W9.3, `/sandbox/tmp-w93/calib*.py`): a `dimensionless` unit (or a
    /// unit whose written exponent is 0) contributes nothing to the product, so the remaining
    /// units must be exactly one, carrying the rule's kind and exponent; a definition whose
    /// remaining units are none passes at Versions 2 to 5 only when the single `dimensionless`
    /// unit stands alone (two `dimensionless` units are reported there, and `dimensionless` is
    /// not admitted at Version 1 at all). A definition with two or more remaining units is not a
    /// single unit whatever they are. `scale` and `multiplier` do not take part (the Version 1
    /// spec's own milliliter example redefines `volume` with `scale="-3"` and passes).
    ///
    /// A `kind` the document's version does not admit is rule `20410`'s report, and the suite's
    /// dual document `20403-fail-01-07-20410-sev2-l2v1` expects `20403` and `20410` together over
    /// `kind="meter"` - so an unadmitted `kind` is not "unknown" here: it is not one of the
    /// rule's admitted kinds, and the rule reports it beside `20410` (task brief 3.5, the
    /// suite's own expectation). An unreadable `kind` or `exponent` (a shape the type check
    /// reports under `20419`/`20416`) stays silent, as does a definition with no `listOfUnits`
    /// at all (the required-children check owns that shape).
    ///
    /// Rules 20407 and 20408 (the `volume` role, Versions 1 to 3 only - the Version 4 text
    /// incorporated them into `20406`, which this crate does not check yet) are conditional: the
    /// rule reports only a definition that simplifies to a single `litre` with an exponent other
    /// than 1 (`20407`) or a single `metre` with an exponent other than 3 (`20408`); every other
    /// shape - `dimensionless`, `gram`, two units - is rule `20406`'s business and stays silent
    /// here, as it does in the reference implementation, which answers those shapes with `20406`
    /// at every version.
    pub(crate) fn apply_rules_20402_to_20408(&self, issues: &mut Vec<SbmlIssue>) {
        let Some(version) = document_level_version(self.xml_element()) else {
            return;
        };
        if version.level() != 2 {
            return;
        }
        // An absent or unparsable identifier is rule 10311's report, so the check sees an id
        // only through its parsed form (the same gate rule 20401 uses).
        let Some(id) = self.id().get_checked().ok().flatten() else {
            return;
        };
        // The raw child elements of the list (the typed items would hide the children the
        // content model does not permit, whose position the type check owns).
        let Some(list_element) = self.xml_element().core_child("listOfUnits") else {
            return;
        };
        let own_namespace = self.xml_element().namespace_url();
        let mut units = Vec::new();
        for element in list_element.child_elements() {
            if element.tag_name() != "unit" || element.namespace_url() != own_namespace {
                continue;
            }
            let kind = match read_attribute::<String>(&element, "kind") {
                Read::Value(kind) => kind,
                // An absent or malformed `kind` is the structural layer's document (20419 and
                // friends); the simplification cannot be established without it.
                _ => return,
            };
            let exponent = match read_attribute::<f64>(&element, "exponent") {
                Read::Value(exponent) => exponent,
                Read::Absent => 1.0,
                Read::Malformed => return,
            };
            units.push((kind, exponent));
        }
        // The units that contribute something to the product: not `dimensionless`, and not of
        // exponent 0 (the algebra's empty factor).
        let contributing: Vec<(&String, f64)> = units
            .iter()
            .filter(|(kind, exponent)| kind.as_str() != "dimensionless" && *exponent != 0.0)
            .map(|(kind, exponent)| (kind, *exponent))
            .collect();

        match id.as_str() {
            "substance" | "length" | "area" | "time" => {
                let admitted = redefinition_set(id.as_str(), version);
                let violation = if contributing.len() >= 2 {
                    true
                } else if let Some((kind, exponent)) = contributing.first() {
                    !admitted.iter().any(|&(name, required)| {
                        name == kind.as_str()
                            && (exponent - required).abs() <= EXPONENT_ABSOLUTE_TOLERANCE
                    })
                } else {
                    // Nothing contributes: only a single `dimensionless` unit stands alone (a
                    // lone unit of exponent 0 of another kind is not the admitted shape).
                    version == LevelVersion::L2V1
                        || units.len() != 1
                        || units[0].0 != "dimensionless"
                };
                if violation {
                    let message = format!(
                        "The <unitDefinition> with the identifier '{id}' redefines the predefined \
                         unit '{id}': it must simplify to a single <unit> based on {allowed}.",
                        allowed = redefinition_allowed(id.as_str(), version)
                    );
                    // The rule id is a literal at the issue constructor, one per role.
                    match id.as_str() {
                        "substance" => issues.push(SbmlIssue::new("20402", self, &message)),
                        "length" => issues.push(SbmlIssue::new("20403", self, &message)),
                        "area" => issues.push(SbmlIssue::new("20404", self, &message)),
                        _ => issues.push(SbmlIssue::new("20405", self, &message)),
                    };
                }
            }
            "volume" => {
                if version == LevelVersion::L2V4 || version == LevelVersion::L2V5 {
                    // Incorporated into 20406 from Version 4 on; the rule text says so.
                    return;
                }
                if contributing.len() == 1 {
                    let (kind, exponent) = contributing[0];
                    let (rule_id, required) = match kind.as_str() {
                        "litre" => ("20407", 1.0),
                        "metre" => ("20408", 3.0),
                        _ => return,
                    };
                    if (exponent - required).abs() > EXPONENT_ABSOLUTE_TOLERANCE {
                        let message = format!(
                            "The <unitDefinition> with the identifier 'volume' redefines the \
                             predefined unit 'volume': a definition that simplifies to a single \
                             <unit> of kind '{kind}' must carry an exponent of {required}."
                        );
                        match rule_id {
                            "20407" => issues.push(SbmlIssue::new("20407", self, &message)),
                            _ => issues.push(SbmlIssue::new("20408", self, &message)),
                        };
                    }
                }
            }
            _ => {}
        }
    }

    pub(crate) fn apply_rule_10302(
        list_of_unit_definitions: &XmlList<UnitDefinition>,
        issues: &mut Vec<SbmlIssue>,
    ) {
        let mut identifiers: HashSet<SId> = HashSet::new();

        for unit_definition in list_of_unit_definitions.iter() {
            let Some(id) = unit_definition.id().get_checked().ok().flatten() else {
                continue;
            };

            if identifiers.contains(&id) {
                let message = format!("The identifier ('{id}') of <unitDefinition> is already present in the <listOfUnitDefinitions>.");
                issues.push(SbmlIssue::new("10302", &unit_definition, message));
            } else {
                identifiers.insert(id);
            }
        }
    }
}

/// The `(kind, required exponent)` pairs a redefinition of the role unit may consist of, per the
/// rule's version: the Version 1 built-in-units table (no `dimensionless` entry - the table names
/// no dimensionless unit for any role, and the reference implementation reports a definition that
/// consists of `dimensionless` alone at Version 1), the Version 2 to 5 text (the `dimensionless`
/// clause belongs to the all-`dimensionless` branch of the check, not to this table).
fn redefinition_set(role: &str, version: LevelVersion) -> Vec<(&'static str, f64)> {
    let v1 = version == LevelVersion::L2V1;
    match role {
        "substance" if v1 => vec![("mole", 1.0), ("item", 1.0)],
        "substance" => vec![
            ("mole", 1.0),
            ("item", 1.0),
            ("gram", 1.0),
            ("kilogram", 1.0),
        ],
        "length" => vec![("metre", 1.0)],
        "area" => vec![("metre", 2.0)],
        "time" => vec![("second", 1.0)],
        _ => Vec::new(),
    }
}

/// The admitted units, for the message of rules 20402 to 20405.
fn redefinition_allowed(role: &str, version: LevelVersion) -> &'static str {
    match (role, version == LevelVersion::L2V1) {
        ("substance", true) => "the units 'mole' or 'item'",
        ("substance", false) => "the units 'mole', 'item', 'gram', 'kilogram', or 'dimensionless'",
        ("length", true) => "the unit 'metre'",
        ("length", false) => "the unit 'metre' or 'dimensionless'",
        ("area", true) => "squared metres",
        ("area", false) => "squared metres or 'dimensionless'",
        ("time", true) => "the unit 'second'",
        ("time", false) => "the unit 'second' or 'dimensionless'",
        _ => "the units the rule states",
    }
}

#[cfg(test)]
mod tests {
    use crate::test_support::rules_of;
    use std::collections::BTreeSet;

    /// A Level 3 document of the given version whose model carries one `<unitDefinition>`.
    ///
    /// The namespace is the one the specification of that version defines, which is also the shape
    /// of the corpus's `l3v1` documents: the suite ships them in the Version 1 namespace with
    /// `version="1"`, and the object model resolves both namespaces.
    fn document_with_unit_definition(version: &str, unit_definition: &str) -> String {
        let namespace = match version {
            "1" => "http://www.sbml.org/sbml/level3/version1/core",
            _ => "http://www.sbml.org/sbml/level3/version2/core",
        };
        format!(
            r#"<sbml xmlns="{namespace}" level="3" version="{version}">
                 <model>
                   <listOfUnitDefinitions>{unit_definition}</listOfUnitDefinitions>
                 </model>
               </sbml>"#
        )
    }

    /// ### Rule 20401
    /// A `<unitDefinition>` that names a predefined unit reports the rule, in a Version 1 document
    /// and in a Version 2 one alike: the rule text is the same in both specifications.
    #[test]
    fn a_predefined_unit_name_is_reported_as_a_unit_definition_id() {
        for version in ["1", "2"] {
            let litre = document_with_unit_definition(
                version,
                r#"<unitDefinition id="litre"><listOfUnits>
                     <unit kind="second" exponent="1" scale="0" multiplier="1"/>
                   </listOfUnits></unitDefinition>"#,
            );
            assert_eq!(
                rules_of(&litre),
                BTreeSet::from(["20401".to_string()]),
                "version {version}: the id names the base unit `litre`"
            );
        }
    }

    /// ### Rule 20401, the legal case
    /// An id that is no base unit's name is not reported, and an id that is absent or is not an
    /// SId belongs to the rules that report it (20419, 10311), not to this one.
    #[test]
    fn an_id_that_names_no_base_unit_is_not_reported() {
        let valid = document_with_unit_definition(
            "1",
            r#"<unitDefinition id="mmls"><listOfUnits>
                 <unit kind="second" exponent="1" scale="0" multiplier="1"/>
               </listOfUnits></unitDefinition>"#,
        );
        assert_eq!(rules_of(&valid), BTreeSet::new());
    }

    /// ### Rule 20413, the version difference
    /// An empty `<listOfUnits>` is a Version 1 violation, and the same document as Version 2 is
    /// legal: the rule is one the Version 2 specification removed.
    #[test]
    fn an_empty_list_of_units_is_reported_in_a_version_1_document_only() {
        let empty = r#"<unitDefinition id="time"><listOfUnits></listOfUnits></unitDefinition>"#;
        assert_eq!(
            rules_of(&document_with_unit_definition("1", empty)),
            BTreeSet::from(["20413".to_string()]),
            "the Version 1 rule states the container must not be empty"
        );
        assert_eq!(
            rules_of(&document_with_unit_definition("2", empty)),
            BTreeSet::new(),
            "the Version 2 specification removed the rule"
        );
    }

    /// A Level 2 document of the given version whose model carries one `<unitDefinition>`.
    ///
    /// The Version 1 namespace carries no version suffix (the one without a suffix is the
    /// Version 1 namespace; `version1` is not a published namespace and `20101` reports it).
    fn l2_document_with_unit_definition(version: &str, unit_definition: &str) -> String {
        let namespace = if version == "1" {
            "http://www.sbml.org/sbml/level2".to_string()
        } else {
            format!("http://www.sbml.org/sbml/level2/version{version}")
        };
        format!(
            r#"<sbml xmlns="{namespace}" level="2" version="{version}">
                 <model>
                   <listOfUnitDefinitions>{unit_definition}</listOfUnitDefinitions>
                 </model>
               </sbml>"#
        )
    }

    /// The specification rule ids `document` reports: [`rules_of`] minus the library's own
    /// diagnostics, which are not digits (the `partially-checked-level` lint every Level 2
    /// document carries).
    fn spec_rules_of(document: &str) -> BTreeSet<String> {
        rules_of(document)
            .into_iter()
            .filter(|it| it.chars().all(|c| c.is_ascii_digit() || c == '-'))
            .collect()
    }

    /// ### Rules 20402 to 20405
    /// A redefinition of a role unit that does not simplify to the single unit the version's text
    /// admits reports the role's rule, and the admitted shape reports nothing.
    #[test]
    fn the_role_redefinitions_report_their_own_rules() {
        // (role id, rule id, breaking <unit> content, passing <unit> content)
        let cases: &[(&str, &str, &str, &str)] = &[
            (
                "substance",
                "20402",
                r#"<unit kind="item" exponent="3"/>"#,
                r#"<unit kind="mole" exponent="1"/>"#,
            ),
            (
                "length",
                "20403",
                r#"<unit kind="metre" exponent="2"/>"#,
                r#"<unit kind="metre" exponent="1"/>"#,
            ),
            (
                "area",
                "20404",
                r#"<unit kind="metre" exponent="1"/>"#,
                r#"<unit kind="metre" exponent="2"/>"#,
            ),
            (
                "time",
                "20405",
                r#"<unit kind="second" exponent="2"/>"#,
                r#"<unit kind="second" exponent="1"/>"#,
            ),
        ];
        for (role, rule, breaking, passing) in cases {
            for version in ["2", "3", "4", "5"] {
                let document = l2_document_with_unit_definition(
                    version,
                    &format!(
                        r#"<unitDefinition id="{role}"><listOfUnits>{breaking}</listOfUnits></unitDefinition>"#
                    ),
                );
                assert_eq!(
                    spec_rules_of(&document),
                    BTreeSet::from([rule.to_string()]),
                    "version {version}: {role} = {breaking} breaks only {rule}"
                );
                let document = l2_document_with_unit_definition(
                    version,
                    &format!(
                        r#"<unitDefinition id="{role}"><listOfUnits>{passing}</listOfUnits></unitDefinition>"#
                    ),
                );
                assert_eq!(
                    spec_rules_of(&document),
                    BTreeSet::new(),
                    "version {version}: {role} = {passing} is the admitted shape"
                );
            }
        }
    }

    /// ### Rules 20402 to 20405, a lone non-contributing unit
    /// A single unit that contributes nothing (exponent 0) passes only when it is `dimensionless`:
    /// a lone `metre` of exponent 0 is not the admitted shape of `length`.
    #[test]
    fn a_lone_zero_exponent_unit_is_not_the_dimensionless_shape() {
        for version in ["2", "3", "4", "5"] {
            let zero = l2_document_with_unit_definition(
                version,
                r#"<unitDefinition id="length"><listOfUnits><unit kind="metre" exponent="0"/></listOfUnits></unitDefinition>"#,
            );
            assert!(
                spec_rules_of(&zero).contains("20403"),
                "version {version}: metre^0 alone is not the dimensionless shape"
            );
            let dimensionless = l2_document_with_unit_definition(
                version,
                r#"<unitDefinition id="length"><listOfUnits><unit kind="dimensionless" exponent="0"/></listOfUnits></unitDefinition>"#,
            );
            assert!(
                !spec_rules_of(&dimensionless).contains("20403"),
                "version {version}: a lone dimensionless unit is admitted"
            );
        }
    }

    /// ### Rules 20402 to 20405, the Version 1 text
    /// The Version 1 built-in-units table admits no `dimensionless` unit and, for substance, no
    /// `gram` or `kilogram`; the suite's Version 1 documents expect the reports, so the check
    /// runs at Version 1 with the narrower set.
    #[test]
    fn the_version_1_role_redefinitions_are_narrower() {
        let gram = l2_document_with_unit_definition(
            "1",
            r#"<unitDefinition id="substance"><listOfUnits><unit kind="gram" exponent="1"/></listOfUnits></unitDefinition>"#,
        );
        assert_eq!(
            spec_rules_of(&gram),
            BTreeSet::from(["20402".to_string()]),
            "the Version 1 table admits mole and item for substance only"
        );
        let dimensionless = l2_document_with_unit_definition(
            "1",
            r#"<unitDefinition id="substance"><listOfUnits><unit kind="dimensionless"/></listOfUnits></unitDefinition>"#,
        );
        assert_eq!(
            spec_rules_of(&dimensionless),
            BTreeSet::from(["20402".to_string()]),
            "the Version 1 table names no dimensionless unit"
        );
        // The same two shapes pass at Version 2, where the text admits them.
        for version in ["2", "5"] {
            let document = l2_document_with_unit_definition(
                version,
                r#"<unitDefinition id="substance"><listOfUnits><unit kind="gram" exponent="1"/></listOfUnits></unitDefinition>"#,
            );
            assert!(
                spec_rules_of(&document).is_empty(),
                "version {version}: gram is admitted"
            );
            let document = l2_document_with_unit_definition(
                version,
                r#"<unitDefinition id="substance"><listOfUnits><unit kind="dimensionless"/></listOfUnits></unitDefinition>"#,
            );
            assert!(
                spec_rules_of(&document).is_empty(),
                "version {version}: dimensionless is admitted"
            );
        }
    }

    /// ### Rules 20402 to 20405, the simplification
    /// A `dimensionless` unit contributes nothing to the product: one admitted unit beside any
    /// number of `dimensionless` units passes, two `dimensionless` units do not (from Version 2
    /// on), and an admitted unit of the wrong exponent fails whatever stands beside it.
    #[test]
    fn the_dimensionless_combinations_follow_the_version() {
        let combination = |units: &str| {
            format!(
                r#"<unitDefinition id="substance"><listOfUnits>{units}</listOfUnits></unitDefinition>"#
            )
        };
        for version in ["2", "3", "4", "5"] {
            let document = l2_document_with_unit_definition(
                version,
                &combination(r#"<unit kind="item" exponent="1"/><unit kind="dimensionless"/>"#),
            );
            assert!(
                spec_rules_of(&document).is_empty(),
                "version {version}: item beside dimensionless simplifies to item"
            );
            let document = l2_document_with_unit_definition(
                version,
                &combination(
                    r#"<unit kind="dimensionless"/><unit kind="dimensionless" exponent="3"/>"#,
                ),
            );
            assert_eq!(
                spec_rules_of(&document),
                BTreeSet::from(["20402".to_string()]),
                "version {version}: two dimensionless units are not the admitted single unit"
            );
            let document = l2_document_with_unit_definition(
                version,
                &combination(r#"<unit kind="mole" exponent="2"/><unit kind="dimensionless"/>"#),
            );
            assert_eq!(
                spec_rules_of(&document),
                BTreeSet::from(["20402".to_string()]),
                "version {version}: the wrong exponent fails whatever stands beside it"
            );
        }
        // At Version 1 the dimensionless unit alone is not admitted at all, and beside an
        // admitted unit it drops out as it does from Version 2 on.
        let document = l2_document_with_unit_definition(
            "1",
            &combination(r#"<unit kind="dimensionless" exponent="2"/>"#),
        );
        assert_eq!(
            spec_rules_of(&document),
            BTreeSet::from(["20402".to_string()]),
            "version 1: dimensionless alone is not the admitted shape"
        );
        let document = l2_document_with_unit_definition(
            "1",
            &combination(r#"<unit kind="mole" exponent="1"/><unit kind="dimensionless"/>"#),
        );
        assert!(
            spec_rules_of(&document).is_empty(),
            "version 1: dimensionless beside mole drops out (the reference implementation)"
        );
    }

    /// ### Rules 20407 and 20408
    /// The `volume` rules are conditional and stated by Versions 1 to 3 only: a single `litre`
    /// with an exponent other than 1 reports `20407`, a single `metre` with an exponent other
    /// than 3 reports `20408`, and every other shape - `dimensionless`, `gram`, two units - is
    /// rule `20406`'s business and stays silent. The Version 4 text incorporated the two rules
    /// into `20406`, and the check is silent there.
    #[test]
    fn the_volume_rules_are_conditional_and_version_gated() {
        let volume = |units: &str| {
            format!(
                r#"<unitDefinition id="volume"><listOfUnits>{units}</listOfUnits></unitDefinition>"#
            )
        };
        for version in ["1", "2", "3"] {
            let document = l2_document_with_unit_definition(
                version,
                &volume(r#"<unit kind="litre" exponent="2"/>"#),
            );
            assert_eq!(
                spec_rules_of(&document),
                BTreeSet::from(["20407".to_string()]),
                "version {version}: litre squared breaks 20407 alone"
            );
            let document = l2_document_with_unit_definition(
                version,
                &volume(r#"<unit kind="metre" exponent="1"/>"#),
            );
            assert_eq!(
                spec_rules_of(&document),
                BTreeSet::from(["20408".to_string()]),
                "version {version}: metre alone breaks 20408 alone"
            );
            for passing in [
                r#"<unit kind="litre" exponent="1"/>"#,
                r#"<unit kind="metre" exponent="3"/>"#,
                r#"<unit kind="dimensionless"/>"#,
                r#"<unit kind="gram" exponent="1"/>"#,
                r#"<unit kind="litre" exponent="1"/><unit kind="litre" exponent="1"/>"#,
                r#"<unit kind="litre" exponent="1"/><unit kind="dimensionless"/>"#,
            ] {
                let document = l2_document_with_unit_definition(version, &volume(passing));
                assert!(
                    spec_rules_of(&document).is_empty(),
                    "version {version}: {passing} is 20406's business, silent here"
                );
            }
        }
        for version in ["4", "5"] {
            let document = l2_document_with_unit_definition(
                version,
                &volume(r#"<unit kind="litre" exponent="2"/>"#),
            );
            assert!(
                spec_rules_of(&document).is_empty(),
                "version {version}: the text incorporated the rules into 20406"
            );
        }
    }

    /// ### Rule 20409
    /// An empty `<listOfUnits>` reports `20409` at Level 2 Versions 2 to 5, and stays silent at
    /// Version 1 (the text is absent there; the reference implementation answers the schema rule
    /// `10103`, which this crate does not report). The Level 3 shapes belong to `20413`.
    #[test]
    fn the_empty_list_of_units_reports_20409_from_version_2_on() {
        let empty = r#"<unitDefinition id="foo"><listOfUnits></listOfUnits></unitDefinition>"#;
        for version in ["2", "3", "4", "5"] {
            let document = l2_document_with_unit_definition(version, empty);
            assert_eq!(
                spec_rules_of(&document),
                BTreeSet::from(["20409".to_string()]),
                "version {version}: the empty container reports 20409 alone"
            );
        }
        let document = l2_document_with_unit_definition("1", empty);
        assert_eq!(
            spec_rules_of(&document),
            BTreeSet::new(),
            "version 1: the text states no rule of this number"
        );
        // The Level 3 shapes: Version 1 reports 20413, Version 2 is legal.
        assert_eq!(
            spec_rules_of(&document_with_unit_definition(
                "1",
                r#"<unitDefinition id="foo"><listOfUnits></listOfUnits></unitDefinition>"#
            )),
            BTreeSet::from(["20413".to_string()]),
        );
        assert!(spec_rules_of(&document_with_unit_definition(
            "2",
            r#"<unitDefinition id="foo"><listOfUnits></listOfUnits></unitDefinition>"#
        ))
        .is_empty());
    }

    /// ### Rule 20403, the unadmitted kind
    /// A `kind` the document's version does not admit is rule `20410`'s report, and the suite's
    /// dual document `20403-fail-01-07-20410-sev2-l2v1` expects both rules together: the
    /// unadmitted kind is not one of the rule's admitted kinds, so `20403` reports beside it.
    #[test]
    fn an_unadmitted_kind_reports_beside_20410() {
        let document = l2_document_with_unit_definition(
            "1",
            r#"<unitDefinition id="length"><listOfUnits><unit kind="meter" scale="-3" exponent="1"/></listOfUnits></unitDefinition>"#,
        );
        assert_eq!(
            spec_rules_of(&document),
            BTreeSet::from(["20403".to_string(), "20410".to_string()]),
            "the suite's dual document expects both rules"
        );
    }

    /// ### Rule 20413, the optional case
    /// A `<unitDefinition>` without a `<listOfUnits>` at all is legal in every version, which is
    /// the other half of the rule's "optional, but if present" sentence.
    #[test]
    fn a_missing_list_of_units_is_not_reported() {
        let bare = r#"<unitDefinition id="time"></unitDefinition>"#;
        for version in ["1", "2"] {
            assert_eq!(
                rules_of(&document_with_unit_definition(version, bare)),
                BTreeSet::new(),
                "version {version}"
            );
        }
    }
}
