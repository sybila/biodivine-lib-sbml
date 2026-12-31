use crate::cancellation::CancellationCheck;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::sbo::{self, SboSubject};
use crate::core::validation::units::EXPONENT_ABSOLUTE_TOLERANCE;
use crate::core::validation::{
    apply_rule_10311, apply_rule_10313, validate_list_of_objects, SbmlValidable,
};
use crate::core::{Compartment, MetaId, Model, SId};
use crate::xml::{OptionalXmlChild, OptionalXmlProperty, XmlElement, XmlProperty, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::{BTreeSet, HashMap, HashSet};

impl SbmlValidable for Compartment {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);
        // Rule 10712: the sboTerm of a compartment, derived from the branch
        // the document's Level 3 version states (see `core::validation::sbo`).
        sbo::check_sbo_branch(self, SboSubject::Compartment, "10712", issues);
        let xml_element = self.xml_element();
        let units = self.units();

        apply_rule_10311(units.simple_name(), units.get_raw(), xml_element, issues);
        apply_rule_10313(units.simple_name(), units.get(), xml_element, issues);
        if let Some(list_of_references) = self.compartment_references().get() {
            validate_list_of_objects(&list_of_references, issues, identifiers, meta_ids, check)?;
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------
// The Level 2 compartment family: 20501 to 20506 and 20510 (W9.2)
// ---------------------------------------------------------------------------------------------

/// The identifiers of the model's compartments whose written `spatialDimensions` is 0.
///
/// The rules that read the set (10222 and 20806 at Level 2 Version 5) ask for compartments that
/// *have* a value of 0, and the attribute's default is 3 at every Level 2 version, so only a
/// written 0 qualifies; a value the type check reports stays invisible here (brief 3.4), like
/// everywhere in this family.
pub(crate) fn zero_dimensional_compartment_ids(model: &Model) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    let Some(compartments) = model.compartments().get() else {
        return ids;
    };
    for compartment in compartments.as_vec() {
        let Ok(Some(sd)) = XmlProperty::get_checked(&compartment.spatial_dimensions()) else {
            continue;
        };
        if (sd - 0.0).abs() > EXPONENT_ABSOLUTE_TOLERANCE {
            continue;
        }
        if let Ok(Some(id)) = XmlProperty::get_checked(&compartment.id()) {
            ids.insert(id.as_str().to_string());
        }
    }
    ids
}

/// The Level 2 rules of the compartment family, run once per model.
///
/// The family is stated by the Level 2 appendices (Version 2 and up) and by the Version 1 prose,
/// and it is silent at Level 3: the `outside` attribute does not exist there, and the
/// `spatialDimensions` implications of the Level 3 texts belong to other rules (`20511` to
/// `20513`, `20518`, the undeclared-unit family; `20604`). The function gates itself to Level 2 and, per rule, to
/// the versions whose text states it:
///
///  * `20501`, `20503`, `20504`: the Version 1 prose states all three (the `size` field "must not
///    be present if the spatialDimensions field is 0"; the `constant` field "must default to or be
///    set to true if the spatialDimensions field is 0"; the `outside` value "must be the name of
///    another compartment"), and the suite's Version 1 documents expect the reports - the W9.1
///    reading of the Version 1 documents, as for the container rules;
///  * `20502`: the Version 1 prose states a *different* requirement for the units of a
///    zero-dimensional compartment ("they must be dimensionless"), not the "must not be set" of
///    the Version 2 text, and the suite's Version 1 documents include one whose compartment sets
///    `units="dimensionless"` and expects the report anyway - a document the Version 1 prose
///    allows. The rule is stated from Version 2 on, so the check is silent at Version 1 and the
///    three Version 1 documents of the suite are known differences;
///  * `20505`, `20506`: the Version 1 prose states neither the acyclicity of the `outside`
///    graph nor the zero-dimensional restriction (the suite's Version 1 documents cite "L2V1
///    erratum 11", which the specification sources do not carry), so the check is silent at
///    Version 1 and those documents are known differences.
///
/// Every check reads the *written* attribute only (brief 3.4): a compartment without a written
/// `spatialDimensions` has the default of 3, which no rule of this family turns into a 0, and a
/// value the type check reports (`20514` and friends) stays invisible here. The references
/// (`outside`, `compartmentType`) resolve against maps the pass collects from the model's own
/// lists - never through `find_element_by_attribute`, whose first-match reading is the open
/// id-collision bug - and a reference the reference rule already reports (`20504` for `outside`,
/// `20510` for `compartmentType`) keeps the rules that consume it silent (brief 3.5).
///
/// # The direction of rule 20506, against the suite
///
/// The text states: "The outside attribute value of a given Compartment instance cannot be a
/// compartment having a spatialDimensions value of 0, unless both compartments have
/// spatialDimensions=0" - and the Level 2 prose of the attribute agrees ("a compartment with
/// spatialDimensions of 0 has no size, and therefore such a compartment cannot act as the 'outside' of any
/// other compartment except compartments that also have spatialDimensions values of 0"). With the
/// semantics the prose of the attribute itself fixes (`X.outside=Y` means Y surrounds X), the
/// violation is a zero-dimensional compartment acting as the outside of a compartment with
/// anything else, which is what the check reports.
///
/// The reference implementation - and with it the suite's expectation files - check the other
/// way round: their documents of this rule carry a zero-dimensional compartment whose `outside`
/// names a compartment with dimensions, and the report names the *target* as the fault. The two
/// readings are complements, not one rule read twice: under the text's reading the suite's five
/// documents are legal, and under the implementation's reading a zero-dimensional compartment
/// inside a two-dimensional one - ordinary SBML - is an error. The text decides (brief 3.6), so
/// the check states the text's direction and the five documents are known differences.
pub(crate) fn apply_level_2_compartment_rules(model: &Model, issues: &mut Vec<SbmlIssue>) {
    use crate::constants::version::document_level_version;
    let Some(version) = document_level_version(model.xml_element()) else {
        return;
    };
    if version.level() != 2 {
        return;
    }
    // The versions whose text states each rule: 20501/20503/20504 from Version 1 on (the prose
    // states them), the rest from Version 2 on.
    let at_least_v2 = version != crate::constants::version::LevelVersion::L2V1;
    let Some(compartments) = model.compartments().get() else {
        return;
    };
    let compartments = compartments.as_vec();

    // One row of facts per compartment, in document order: the written id, the written
    // spatialDimensions, the written size/units/constant/compartmentType and the written outside.
    struct Facts {
        element: XmlElement,
        id: Option<SId>,
        sd: Option<f64>,
        size: bool,
        units: bool,
        constant_false: bool,
        compartment_type: Option<SId>,
        outside: Option<String>,
    }
    let facts: Vec<Facts> = compartments
        .iter()
        .map(|compartment| {
            let element = compartment.xml_element().clone();
            let outside = element.get_attribute("outside");
            Facts {
                element,
                id: XmlProperty::get_checked(&compartment.id()).ok().flatten(),
                sd: XmlProperty::get_checked(&compartment.spatial_dimensions())
                    .ok()
                    .flatten(),
                size: XmlProperty::get_checked(&compartment.size())
                    .ok()
                    .flatten()
                    .is_some(),
                units: XmlProperty::get_checked(&compartment.units())
                    .ok()
                    .flatten()
                    .is_some(),
                constant_false: XmlProperty::get_checked(&compartment.constant())
                    .ok()
                    .flatten()
                    == Some(false),
                compartment_type: XmlProperty::get_checked(&compartment.compartment_type())
                    .ok()
                    .flatten(),
                outside,
            }
        })
        .collect();

    let is_zero = |value: Option<f64>| {
        value.is_some_and(|it| (it - 0.0).abs() <= EXPONENT_ABSOLUTE_TOLERANCE)
    };

    // The attribute rules, one pass in document order: 20501, 20502, 20503, 20504, 20506, 20510.
    // The reference resolution of 20504/20506 uses the first compartment of an identifier, the
    // reading the identifier-uniqueness rule (10301) reports otherwise.
    let mut first_of_id: HashMap<String, usize> = HashMap::new();
    for (index, fact) in facts.iter().enumerate() {
        if let Some(id) = fact.id.as_ref() {
            first_of_id.entry(id.as_str().to_string()).or_insert(index);
        }
    }
    // The compartmentType identifiers of the model, from the container the crate carries no typed
    // class for (the same one the identifier walk reads).
    let compartment_type_ids: HashSet<String> = model
        .xml_element()
        .core_child("listOfCompartmentTypes")
        .map(|list| {
            list.child_elements()
                .into_iter()
                .filter(|child| {
                    crate::constants::namespaces::is_core_namespace(&child.namespace_url())
                })
                .filter_map(|child| child.get_attribute("id"))
                .collect()
        })
        .unwrap_or_default();

    for fact in &facts {
        let Some(element_id) = fact.id.as_ref() else {
            continue;
        };
        let zero = is_zero(fact.sd);
        if zero && fact.size {
            let message = format!(
                "The <compartment> ('{element_id}') has a spatialDimensions of 0 and sets a size: \
                 a compartment with no dimensions has no size to set."
            );
            issues.push(SbmlIssue::new("20501", &fact.element, &message));
        }
        if at_least_v2 && zero && fact.units {
            let message = format!(
                "The <compartment> ('{element_id}') has a spatialDimensions of 0 and sets units: \
                 no units can be associated with a non-existent size."
            );
            issues.push(SbmlIssue::new("20502", &fact.element, &message));
        }
        if zero && fact.constant_false {
            let message = format!(
                "The <compartment> ('{element_id}') has a spatialDimensions of 0 and sets its \
                 constant attribute to false: its size can never change."
            );
            issues.push(SbmlIssue::new("20503", &fact.element, &message));
        }
        if let Some(outside) = fact.outside.as_ref() {
            let target = first_of_id.get(outside).copied();
            match target {
                None => {
                    let message = format!(
                        "The 'outside' attribute of the <compartment> ('{element_id}') names \
                         '{outside}', which is not the identifier of a <compartment> of the model."
                    );
                    issues.push(SbmlIssue::new("20504", &fact.element, &message));
                }
                Some(index) if at_least_v2 && is_zero(facts[index].sd) && !zero => {
                    // 20506, in the direction the text states: a zero-dimensional compartment
                    // cannot act as the outside of a compartment with dimensions. The module
                    // documentation above records the disagreement with the suite.
                    let message = format!(
                        "The 'outside' attribute of the <compartment> ('{element_id}') names \
                         '{outside}', a compartment with a spatialDimensions of 0: a \
                         zero-dimensional compartment cannot act as the outside of a compartment \
                         with anything other than zero dimensions."
                    );
                    issues.push(SbmlIssue::new("20506", &fact.element, &message));
                }
                _ => {}
            }
        }
        if let Some(kind) = fact.compartment_type.as_ref() {
            if at_least_v2 && !compartment_type_ids.contains(kind.as_str()) {
                let message = format!(
                    "The 'compartmentType' attribute of the <compartment> ('{element_id}') names \
                     '{kind}', which is not the identifier of a <compartmentType> of the model."
                );
                issues.push(SbmlIssue::new("20510", &fact.element, &message));
            }
        }
    }

    // 20505, the enclosure cycles: one report per cycle, on the compartment of the cycle that
    // comes first in document order, the reports in that order. The `outside` references form a
    // functional graph (each compartment names at most one outside), so one walk from every
    // compartment not yet visited finds each cycle exactly once, and every compartment is visited
    // once in all: the walk stops at a compartment an earlier walk finished. The walk is
    // iterative (brief W6: a long chain must not overflow the stack).
    if at_least_v2 {
        // 0 = not visited, 1 = on the current walk, 2 = finished.
        let mut state = vec![0u8; facts.len()];
        let mut cycles: Vec<Vec<usize>> = Vec::new();
        for start in 0..facts.len() {
            if state[start] != 0 || facts[start].id.is_none() {
                continue;
            }
            let mut path: Vec<usize> = Vec::new();
            let mut current = start;
            loop {
                state[current] = 1;
                path.push(current);
                let next = facts[current]
                    .outside
                    .as_ref()
                    .and_then(|outside| first_of_id.get(outside).copied());
                let Some(next) = next else {
                    break;
                };
                match state[next] {
                    0 => current = next,
                    1 => {
                        // The walk closed on itself: the cycle is the path from `next` on.
                        let position = path.iter().position(|it| *it == next).unwrap();
                        cycles.push(path[position..].to_vec());
                        break;
                    }
                    _ => break,
                }
            }
            for index in path {
                state[index] = 2;
            }
        }
        // Each cycle starts at its first compartment in document order, and the reports follow
        // that order.
        for cycle in &mut cycles {
            let first = (0..cycle.len()).min_by_key(|it| cycle[*it]).unwrap();
            cycle.rotate_left(first);
        }
        cycles.sort_by_key(|cycle| cycle[0]);
        for cycle in cycles {
            let ids: Vec<String> = cycle
                .iter()
                .map(|index| facts[*index].id.as_ref().unwrap().as_str().to_string())
                .collect();
            let chain = ids.join(" -> ");
            let message = format!(
                "The <compartment> ('{}') encloses itself through a chain of 'outside' \
                 references: {chain} -> {}.",
                ids[0], ids[0],
            );
            // The report sits on the first compartment of the cycle, the reading the suite's
            // documents state (their line numbers point at it).
            issues.push(SbmlIssue::new("20505", &facts[cycle[0]].element, &message));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::Sbml;

    /// The specification rules `document` reports, in report order, without the library's own
    /// diagnostics (the Level 2 documents carry the `partially-checked-level` lint, and the exact
    /// reports are what the tests pin).
    fn spec_rules(document: &str) -> Vec<String> {
        let sbml = Sbml::read_str(document).expect("the test document is well-formed XML");
        sbml.validate()
            .expect("validation runs")
            .iter()
            .map(|issue| issue.rule().to_string())
            .filter(|id| {
                crate::validation::RuleSet::CORE
                    .get(id)
                    .map(|rule| rule.kind != crate::validation::RuleKind::LibraryLint)
                    .unwrap_or(true)
            })
            .collect()
    }

    /// A Level 2 document of the given version whose model body is `body`.
    fn l2(version: &str, body: &str) -> String {
        let namespace = if version == "1" {
            "http://www.sbml.org/sbml/level2".to_string()
        } else {
            format!("http://www.sbml.org/sbml/level2/version{version}")
        };
        format!(
            r#"<sbml xmlns="{namespace}" level="2" version="{version}"><model>{body}</model></sbml>"#
        )
    }

    /// A model body with the given compartments.
    fn compartments(items: &str) -> String {
        format!("<listOfCompartments>{items}</listOfCompartments>")
    }

    /// Rule 20501: the size of a zero-dimensional compartment, at every Level 2 version (the
    /// Version 1 prose states the requirement too).
    #[test]
    fn the_size_of_a_zero_dimensional_compartment_is_reported() {
        for version in ["1", "2", "3", "4", "5"] {
            let breaking = l2(
                version,
                &compartments(r#"<compartment id="c" spatialDimensions="0" size="1.2"/>"#),
            );
            assert_eq!(
                spec_rules(&breaking),
                vec!["20501".to_string()],
                "L2V{version}: the breaking document reports only 20501"
            );
            let passing = l2(
                version,
                &compartments(r#"<compartment id="c" spatialDimensions="0" constant="true"/>"#),
            );
            assert_eq!(
                spec_rules(&passing),
                Vec::<String>::new(),
                "L2V{version}: a zero-dimensional compartment without a size is silent"
            );
            let three_dimensions = l2(
                version,
                &compartments(r#"<compartment id="c" spatialDimensions="3" size="1.2"/>"#),
            );
            assert_eq!(
                spec_rules(&three_dimensions),
                Vec::<String>::new(),
                "L2V{version}: a compartment with dimensions may set a size"
            );
        }
    }

    /// Rule 20502: the units of a zero-dimensional compartment, from Version 2 on. The Version 1
    /// prose states a different requirement (the units "must be dimensionless"), so the check is
    /// silent there and the suite's three Version 1 documents are known differences.
    #[test]
    fn the_units_of_a_zero_dimensional_compartment_are_reported_from_version_2() {
        for version in ["2", "3", "4", "5"] {
            // Every written units value breaks it, `dimensionless` included: the rule is about
            // the attribute being set, not about its value (the suite's documents state it so).
            let breaking = l2(
                version,
                &compartments(
                    r#"<compartment id="c" spatialDimensions="0" units="dimensionless"/>"#,
                ),
            );
            assert_eq!(
                spec_rules(&breaking),
                vec!["20502".to_string()],
                "L2V{version}: the breaking document reports only 20502"
            );
            let passing = l2(
                version,
                &compartments(r#"<compartment id="c" spatialDimensions="0" constant="true"/>"#),
            );
            assert_eq!(
                spec_rules(&passing),
                Vec::<String>::new(),
                "L2V{version}: a zero-dimensional compartment without units is silent"
            );
        }
        // Version 1: silent whatever the units value is.
        let version_1 = l2(
            "1",
            &compartments(r#"<compartment id="c" spatialDimensions="0" units="ml"/>"#),
        );
        assert_eq!(
            spec_rules(&version_1),
            Vec::<String>::new(),
            "L2V1: the rule is stated from Version 2 on"
        );
    }

    /// Rule 20503: the constant attribute of a zero-dimensional compartment, at every Level 2
    /// version (the Version 1 prose states the requirement too).
    #[test]
    fn the_constant_of_a_zero_dimensional_compartment_is_reported_when_false() {
        for version in ["1", "2", "3", "4", "5"] {
            let breaking = l2(
                version,
                &compartments(r#"<compartment id="c" spatialDimensions="0" constant="false"/>"#),
            );
            assert_eq!(
                spec_rules(&breaking),
                vec!["20503".to_string()],
                "L2V{version}: the breaking document reports only 20503"
            );
            let default = l2(
                version,
                &compartments(r#"<compartment id="c" spatialDimensions="0"/>"#),
            );
            assert_eq!(
                spec_rules(&default),
                Vec::<String>::new(),
                "L2V{version}: the default constant (true) is silent"
            );
            let set_true = l2(
                version,
                &compartments(r#"<compartment id="c" spatialDimensions="0" constant="true"/>"#),
            );
            assert_eq!(
                spec_rules(&set_true),
                Vec::<String>::new(),
                "L2V{version}: a constant zero-dimensional compartment is silent"
            );
        }
    }

    /// Rule 20504: the `outside` attribute must name a compartment of the model, at every Level 2
    /// version (the Version 1 prose states the requirement too). A self-reference is not this
    /// rule's: the enclosure rule 20505 owns it.
    #[test]
    fn the_outside_attribute_must_name_a_compartment() {
        for version in ["1", "2", "3", "4", "5"] {
            let breaking = l2(
                version,
                &compartments(r#"<compartment id="c" outside="a"/>"#),
            );
            assert_eq!(
                spec_rules(&breaking),
                vec!["20504".to_string()],
                "L2V{version}: the dangling reference reports only 20504"
            );
            let passing = l2(
                version,
                &compartments(r#"<compartment id="a"/><compartment id="c" outside="a"/>"#),
            );
            assert_eq!(
                spec_rules(&passing),
                Vec::<String>::new(),
                "L2V{version}: a reference to an existing compartment is silent"
            );
            // A self-reference: 20505 owns it at Version 2 on, and nothing at Version 1.
            let self_reference = l2(
                version,
                &compartments(r#"<compartment id="c" outside="c"/>"#),
            );
            let rules = spec_rules(&self_reference);
            let expected: Vec<String> = if version == "1" {
                Vec::new()
            } else {
                vec!["20505".to_string()]
            };
            assert_eq!(rules, expected, "L2V{version}: the self-reference");
        }
    }

    /// Rule 20505: the enclosure cycles, one report per cycle on its first compartment in
    /// document order. Version 2 on; the Version 1 prose states no acyclicity requirement.
    #[test]
    fn the_outside_cycles_are_reported_once_per_cycle() {
        for version in ["2", "3", "4", "5"] {
            // A self-loop.
            let breaking = l2(
                version,
                &compartments(r#"<compartment id="a" outside="a"/>"#),
            );
            assert_eq!(
                spec_rules(&breaking),
                vec!["20505".to_string()],
                "L2V{version}: the self-loop reports once"
            );
            // The suite's `fail-02-07` shape: a self-loop beside a four-cycle, two reports, on
            // `e` (first) and `a` (first of the four-cycle).
            let two_cycles = l2(
                version,
                &compartments(
                    r#"<compartment id="e" outside="e"/>
                       <compartment id="a" outside="b"/><compartment id="b" outside="c"/>
                       <compartment id="c" outside="d"/><compartment id="d" outside="a"/>"#,
                ),
            );
            assert_eq!(
                spec_rules(&two_cycles),
                vec!["20505".to_string(), "20505".to_string()],
                "L2V{version}: the two cycles report twice"
            );
            // A tail leading into a cycle is not itself a cycle: one report, on the cycle.
            let tail = l2(
                version,
                &compartments(
                    r#"<compartment id="x" outside="a"/><compartment id="a" outside="b"/>
                       <compartment id="b" outside="a"/>"#,
                ),
            );
            assert_eq!(
                spec_rules(&tail),
                vec!["20505".to_string()],
                "L2V{version}: the tail into the cycle reports once"
            );
            // A chain without a cycle is silent.
            let passing = l2(
                version,
                &compartments(
                    r#"<compartment id="a"/><compartment id="b" outside="a"/>
                       <compartment id="c" outside="b"/>"#,
                ),
            );
            assert_eq!(
                spec_rules(&passing),
                Vec::<String>::new(),
                "L2V{version}: a chain without a cycle is silent"
            );
        }
        // Version 1: silent (the prose states no acyclicity requirement; the suite's Version 1
        // documents are known differences).
        let version_1 = l2("1", &compartments(r#"<compartment id="a" outside="a"/>"#));
        assert_eq!(
            spec_rules(&version_1),
            Vec::<String>::new(),
            "L2V1: the rule is stated from Version 2 on"
        );
    }

    /// Rule 20505 reports each cycle on its first compartment in document order and in that order,
    /// even when a walk from an earlier compartment reaches a later cycle first: here the tail `x`
    /// leads into the `c`/`d` cycle, and the self-loop `a` still reports first.
    #[test]
    fn the_outside_cycles_report_in_document_order() {
        let document = l2(
            "4",
            &compartments(
                r#"<compartment id="x" outside="c"/><compartment id="a" outside="a"/>
                   <compartment id="c" outside="d"/><compartment id="d" outside="c"/>"#,
            ),
        );
        let sbml = Sbml::read_str(&document).expect("the test document is well-formed XML");
        let starts: Vec<String> = sbml
            .validate()
            .expect("validation runs")
            .iter()
            .filter(|issue| issue.rule() == "20505")
            .map(|issue| issue.message().to_string())
            .collect();
        assert_eq!(starts.len(), 2, "{starts:?}");
        assert!(starts[0].contains("('a')"), "{starts:?}");
        assert!(
            starts[1].contains("('c')") && starts[1].contains("c -> d -> c"),
            "{starts:?}"
        );
    }

    /// A duplicated compartment identifier resolves to the first compartment that carries it (the
    /// second is rule 10301's report): `y` names `z`, and the first `z` is zero-dimensional, so
    /// 20506 reports.
    #[test]
    fn a_duplicated_identifier_resolves_to_its_first_compartment() {
        let document = l2(
            "4",
            &compartments(
                r#"<compartment id="z" spatialDimensions="0"/>
                   <compartment id="z" spatialDimensions="3"/>
                   <compartment id="y" outside="z"/>"#,
            ),
        );
        let rules = spec_rules(&document);
        assert!(rules.contains(&"20506".to_string()), "{rules:?}");
    }

    /// Rule 20506, in the direction the text states: a zero-dimensional compartment cannot act as
    /// the outside of a compartment with dimensions. The suite's documents carry the complement
    /// (a zero-dimensional compartment whose outside has dimensions) and are known differences -
    /// the module documentation of this family records the adjudication.
    #[test]
    fn the_zero_dimensional_outside_is_reported_in_the_texts_direction() {
        for version in ["2", "3", "4", "5"] {
            // The text's violation: the outside (a) is zero-dimensional, the compartment (c) has
            // dimensions.
            let breaking = l2(
                version,
                &compartments(
                    r#"<compartment id="a" spatialDimensions="0"/>
                       <compartment id="c" spatialDimensions="2" outside="a"/>"#,
                ),
            );
            assert_eq!(
                spec_rules(&breaking),
                vec!["20506".to_string()],
                "L2V{version}: the text's violation reports only 20506"
            );
            // Both zero-dimensional: legal.
            let both_zero = l2(
                version,
                &compartments(
                    r#"<compartment id="a" spatialDimensions="0"/>
                       <compartment id="c" spatialDimensions="0" outside="a"/>"#,
                ),
            );
            assert_eq!(
                spec_rules(&both_zero),
                Vec::<String>::new(),
                "L2V{version}: two zero-dimensional compartments are silent"
            );
            // The suite's shape: a zero-dimensional compartment inside one with dimensions. The
            // text allows it (a point inside a surface); the check is silent and the suite's
            // document is a known difference.
            let the_suite_shape = l2(
                version,
                &compartments(
                    r#"<compartment id="a" spatialDimensions="2"/>
                       <compartment id="c" spatialDimensions="0" outside="a"/>"#,
                ),
            );
            assert_eq!(
                spec_rules(&the_suite_shape),
                Vec::<String>::new(),
                "L2V{version}: the suite's shape is legal under the text"
            );
            // A compartment without a written spatialDimensions has the default of 3: a
            // zero-dimensional outside of it is the text's violation.
            let default_dimensions = l2(
                version,
                &compartments(
                    r#"<compartment id="a" spatialDimensions="0"/>
                       <compartment id="c" outside="a"/>"#,
                ),
            );
            assert_eq!(
                spec_rules(&default_dimensions),
                vec!["20506".to_string()],
                "L2V{version}: the default dimensions are not zero"
            );
        }
        // Version 1: silent.
        let version_1 = l2(
            "1",
            &compartments(
                r#"<compartment id="a" spatialDimensions="0"/>
                   <compartment id="c" spatialDimensions="2" outside="a"/>"#,
            ),
        );
        assert_eq!(
            spec_rules(&version_1),
            Vec::<String>::new(),
            "L2V1: the rule is stated from Version 2 on"
        );
    }

    /// Rule 20510: the `compartmentType` attribute must name a `<compartmentType>` of the model,
    /// from Version 2 on (the class arrives with Version 2).
    #[test]
    fn the_compartment_type_must_name_a_compartment_type() {
        for version in ["2", "3", "4", "5"] {
            let breaking = l2(
                version,
                &format!(
                    "<listOfCompartmentTypes><compartmentType id=\"gg\"/></listOfCompartmentTypes>{}",
                    compartments(r#"<compartment id="c" compartmentType="hh"/>"#)
                ),
            );
            assert_eq!(
                spec_rules(&breaking),
                vec!["20510".to_string()],
                "L2V{version}: the dangling reference reports only 20510"
            );
            let passing = l2(
                version,
                &format!(
                    "<listOfCompartmentTypes><compartmentType id=\"gg\"/></listOfCompartmentTypes>{}",
                    compartments(r#"<compartment id="c" compartmentType="gg"/>"#)
                ),
            );
            assert_eq!(
                spec_rules(&passing),
                Vec::<String>::new(),
                "L2V{version}: a reference to an existing type is silent"
            );
            // A speciesType identifier is not a compartmentType: the class must match.
            let wrong_class = l2(
                version,
                &format!(
                    "<listOfCompartmentTypes><compartmentType id=\"gg\"/></listOfCompartmentTypes>\
                     <listOfSpeciesTypes><speciesType id=\"st\"/></listOfSpeciesTypes>{}",
                    compartments(r#"<compartment id="c" compartmentType="st"/>"#)
                ),
            );
            assert_eq!(
                spec_rules(&wrong_class),
                vec!["20510".to_string()],
                "L2V{version}: a speciesType identifier is not a compartmentType"
            );
        }
        // Version 1: silent (the class does not exist there; the version rule 20517 reports the
        // attribute that Version 1 does not define, and that is its report, not this rule's).
        let version_1 = l2(
            "1",
            &compartments(r#"<compartment id="c" compartmentType="hh"/>"#),
        );
        let rules = spec_rules(&version_1);
        assert!(
            !rules.contains(&"20510".to_string()),
            "L2V1: the class arrives with Version 2, but the document reports {rules:?}"
        );
    }

    /// Level 3: the whole family is silent (the `outside` attribute does not exist there and the
    /// Level 3 spatial rules belong to other rules).
    #[test]
    fn the_family_is_silent_at_level_3() {
        let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model>
    <listOfCompartments>
      <compartment id="a" spatialDimensions="0"/>
      <compartment id="c" spatialDimensions="0" size="1" units="dimensionless" constant="false"
                   outside="a" compartmentType="hh"/>
    </listOfCompartments>
  </model>
</sbml>"#;
        let rules = spec_rules(document);
        for id in [
            "20501", "20502", "20503", "20504", "20505", "20506", "20510",
        ] {
            assert!(
                !rules.contains(&id.to_string()),
                "Level 3 must not report {id}: {rules:?}"
            );
        }
    }
}
