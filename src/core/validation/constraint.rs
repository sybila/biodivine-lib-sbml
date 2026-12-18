use crate::cancellation::CancellationCheck;
use crate::constants::namespaces::URL_MATHML;
use crate::constants::version::{document_level_version, LevelVersion};
use crate::core::validation::sbase::{
    validate_sbase, xhtml_form_violation, xhtml_namespace_offenders,
};
use crate::core::validation::sbo::{self, SboSubject};
use crate::core::validation::SbmlValidable;
use crate::core::{Constraint, MetaId, SId};
use crate::xml::{OptionalXmlChild, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

impl SbmlValidable for Constraint {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);
        // Rule 10706: the sboTerm of a constraint is a term derived from
        // the mathematical-expression branch.
        sbo::check_sbo_branch(self, SboSubject::Constraint, "10706", issues);
        if let Some(math) = self.math().get() {
            math.validate(issues, check)?;
            // Rule 21001: the formula of a constraint must evaluate to a Boolean (a Level 3
            // Version 1 rule; the check gates itself).
            crate::core::validation::formula_type::apply_rule_21001(math.xml_element(), issues);
        }
        // Rules 21002, 21003 and 21006 (Level 2 only - Level 3 states no rules of these numbers
        // for the constraint): the order of the subelements, the XHTML namespace of the message
        // and its general form. Each check gates itself to the versions whose text states it.
        apply_rule_21002(self, issues);
        apply_rule_21003(self, issues);
        apply_rule_21006(self, issues);
        Ok(())
    }
}

/// ### Rule 21002
/// The order of the subelements within a [Constraint] must be the following: `math`, `message`.
/// The `message` element is optional, but if present, it must follow the `math` element. The rule
/// is stated by Level 2 Versions 2 to 5; the Level 2 Version 1 specification states no
/// [Constraint] class at all (its model carries no
/// `listOfConstraints`), so the question does not arise there, and Level 3 states no rule of this
/// number - its suite documents of the rule directory are Level 2 documents alone.
///
/// Only the two listed subelements take part: an `annotation` or `notes` child (permitted on
/// every SBase element) is not one of them, and a child in a package namespace is not one of them
/// whatever its name. A `message` that appears twice is the type check's document (its "at most
/// one" half), and the second appearance neither reports nor moves the order (task brief 3.5), as
/// in the model order rule `20202`. The report sits on the misplaced element, one per element the
/// prescribed order places after an element that precedes it - the shape the suite's counts pin
/// (its documents carry one, two and three misplaced elements with one, two and three expected
/// reports). The `math` element is the MathML-namespaced child and the `message` the core-
/// namespaced one; a `math` in another namespace is the type check's document and stays silent
/// here (brief 3.4).
fn apply_rule_21002(constraint: &Constraint, issues: &mut Vec<SbmlIssue>) {
    let Some(version) = document_level_version(constraint.xml_element()) else {
        return;
    };
    if version.level() != 2 || version == LevelVersion::L2V1 {
        return;
    }
    let xml_element = constraint.xml_element();
    let own_namespace = xml_element.namespace_url();
    let mut seen: HashSet<String> = HashSet::new();
    let mut furthest: Option<usize> = None;
    for child in xml_element.child_elements() {
        let tag = child.tag_name();
        let (position, namespace) = match tag.as_str() {
            "math" => (0usize, URL_MATHML),
            "message" => (1usize, own_namespace.as_str()),
            _ => continue,
        };
        if child.namespace_url() != namespace || !seen.insert(tag.to_string()) {
            continue;
        }
        if furthest.is_some_and(|furthest| position < furthest) {
            let message = format!(
                "The <{tag}> element of the <constraint> appears after an element whose \
                 subelement the prescribed order places after it: the subelements of the \
                 constraint must follow the order math, message."
            );
            issues.push(SbmlIssue::new("21002", &child, &message));
        }
        furthest = Some(furthest.map(|it| it.max(position)).unwrap_or(position));
    }
}

/// ### Rule 21003
/// The contents of the `message` element in a [Constraint] must be explicitly placed in the XHTML
/// XML namespace. The rule is stated by Level 2 Versions 3 to 5; the Version 2 specification
/// states no numbered rule of it, but its definition of the [Constraint]
/// class constrains the `message` content to the XHTML namespace (`message: (any: {
/// namespace="http://www.w3.org/1999/xhtml" })`), and the suite's Version 2 documents expect the
/// report, so the check runs at Version 2 too (the W9.1 reading of the Version 2 prose, as for
/// the notes rules `10801` and `10804`). Level 3 states no rule of this number for the constraint
/// (its `21003` is another package's), and the check is silent there.
///
/// The check reads the top-level children of the `message` with the shared helper of
/// [xhtml_namespace_offenders] - the
/// shape of rule `10801` for the `<notes>`: one report per offending element, the report on the
/// element itself.
fn apply_rule_21003(constraint: &Constraint, issues: &mut Vec<SbmlIssue>) {
    let Some(version) = document_level_version(constraint.xml_element()) else {
        return;
    };
    if version.level() != 2 || version == LevelVersion::L2V1 {
        return;
    }
    let Some(message) = constraint.message().get() else {
        return;
    };
    for element in xhtml_namespace_offenders(&message) {
        let message_text = format!(
            "The element '{}' of the <message> of a <constraint> is not in the XHTML XML \
             namespace: the contents of the message element must be explicitly placed in it.",
            element.full_name()
        );
        issues.push(SbmlIssue::new("21003", &element, &message_text));
    }
}

/// ### Rule 21006
/// The XHTML content inside a [Constraint]'s `message` element can only
/// take one of the three general forms the notes rule `10804` states for the `<notes>`: a
/// complete XHTML document beginning with the `html` element, the `body` portion of a document,
/// or XHTML content that is permitted within a `body` element. The rule is stated by Level 2
/// Versions 3 to 5 - the Version 3 prose states the three forms for the message ("The XHTML
/// content within a `message` element must follow the same restrictions as for the `notes`
/// element"), and the Version 2 text states no rule of this number for the message (its three
/// forms are stated for the `<notes>` alone, and its class definition constrains the namespace
/// but not the form), so the check is silent at Version 2: the suite's Version 2 document of the
/// rule is a known difference. Level 3 states no rule of this number for the constraint.
///
/// The check reads the top-level children of the `message` with the shared predicate of
/// [xhtml_form_violation] - the body of
/// rule `10804` - and reports on the `message` element, one per message whose content takes none
/// of the three forms. An empty `message` states no content and stays silent, as the empty
/// `<notes>` does (the rule `10804` documentation names the evidence).
fn apply_rule_21006(constraint: &Constraint, issues: &mut Vec<SbmlIssue>) {
    let Some(version) = document_level_version(constraint.xml_element()) else {
        return;
    };
    if !matches!(
        version,
        LevelVersion::L2V3 | LevelVersion::L2V4 | LevelVersion::L2V5
    ) {
        return;
    }
    let Some(message) = constraint.message().get() else {
        return;
    };
    let children = message.child_elements();
    if children.is_empty() {
        return;
    }
    if xhtml_form_violation(&children) {
        let message_text = "The XHTML content of the <message> of a <constraint> takes none of \
             the three general forms the rule states: a complete XHTML document beginning with \
             the html element, the body portion of a document, or XHTML content that is \
             permitted within a body element."
            .to_string();
        issues.push(SbmlIssue::new("21006", &message, &message_text));
    }
}

#[cfg(test)]
mod tests {
    use crate::Sbml;

    /// The specification rule ids `document` reports (the library's own diagnostics are not
    /// digits; the Level 2 documents carry the `partially-checked-level` lint).
    fn spec_rules(document: &str) -> Vec<String> {
        Sbml::read_str(document)
            .expect("the test document is well-formed XML")
            .validate()
            .expect("validation runs")
            .iter()
            .map(|issue| issue.rule().to_string())
            .filter(|it| it.chars().all(|c| c.is_ascii_digit() || c == '-'))
            .collect()
    }

    /// A Level 2 document of the given version carrying one constraint whose children are
    /// `children`, in the order given.
    fn l2_constraint_document(version: &str, children: &str) -> String {
        let namespace = if version == "1" {
            "http://www.sbml.org/sbml/level2".to_string()
        } else {
            format!("http://www.sbml.org/sbml/level2/version{version}")
        };
        format!(
            r#"<sbml xmlns="{namespace}" level="2" version="{version}">
                 <model>
                   <listOfCompartments><compartment id="C1" constant="false"/></listOfCompartments>
                   <listOfConstraints>
                     <constraint>{children}</constraint>
                   </listOfConstraints>
                 </model>
               </sbml>"#
        )
    }

    /// The MathML formula the suite's documents carry (the compartment reference keeps the
    /// identifier rules quiet).
    const MATH: &str = r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><apply><lt/><ci>C1</ci><ci>C1</ci></apply></math>"#;

    /// ### Rule 21002
    /// A `message` before the `math` reports the order rule, from Version 2 on (the Version 1
    /// specification states no Constraint class, so the question does not arise there); the
    /// prescribed order and Level 3 state no report.
    #[test]
    fn the_message_before_the_math_reports_21002_from_version_2_on() {
        let message_first = r#"<message><p xmlns="http://www.w3.org/1999/xhtml">x</p></message>"#;
        for version in ["2", "3", "4", "5"] {
            let broken = l2_constraint_document(version, &format!("{message_first}{MATH}"));
            assert_eq!(
                spec_rules(&broken),
                vec!["21002".to_string()],
                "version {version}: the message before the math reports 21002 alone"
            );
        }
        let ordered = l2_constraint_document(
            "2",
            &format!(r#"{MATH}<message><p xmlns="http://www.w3.org/1999/xhtml">x</p></message>"#),
        );
        assert!(
            !spec_rules(&ordered).contains(&"21002".to_string()),
            "the prescribed order reports nothing"
        );
        // Level 3 states no rule of this number for the constraint.
        let l3 = format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
                 <model>
                   <listOfCompartments><compartment id="C1" constant="false"/></listOfCompartments>
                   <listOfConstraints>
                     <constraint>{message_first}{MATH}</constraint>
                   </listOfConstraints>
                 </model>
               </sbml>"#
        );
        assert!(
            !spec_rules(&l3).contains(&"21002".to_string()),
            "level 3: the text states no rule of this number"
        );
    }

    /// ### Rule 21003
    /// A top-level child of the `message` whose name the XHTML vocabulary holds while its
    /// namespace is not the XHTML one reports the rule, from Version 2 on (the Version 2 class
    /// definition constrains the message content to the namespace and the suite's Version 2
    /// documents expect the report); compliant message content reports nothing.
    #[test]
    fn the_message_content_must_be_in_the_xhtml_namespace_from_version_2_on() {
        for version in ["2", "3", "4", "5"] {
            let broken = l2_constraint_document(
                version,
                &format!(r#"{MATH}<message><body>C1 out of range.</body></message>"#),
            );
            let rules = spec_rules(&broken);
            assert_eq!(
                rules.iter().filter(|it| *it == "21003").count(),
                1,
                "version {version}: the non-XHTML body reports 21003 once"
            );
            let compliant = l2_constraint_document(
                version,
                &format!(
                    r#"{MATH}<message><p xmlns="http://www.w3.org/1999/xhtml">C1 out of range.</p></message>"#
                ),
            );
            assert!(
                !spec_rules(&compliant).contains(&"21003".to_string()),
                "version {version}: the XHTML message reports nothing"
            );
        }
        // Level 3 states no rule of this number for the constraint.
        let l3 = format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
                 <model>
                   <listOfCompartments><compartment id="C1" constant="false"/></listOfCompartments>
                   <listOfConstraints>
                     <constraint>{MATH}<message><body>C1 out of range.</body></message></constraint>
                   </listOfConstraints>
                 </model>
               </sbml>"#
        );
        assert!(
            !spec_rules(&l3).contains(&"21003".to_string()),
            "level 3: the text states no rule of this number"
        );
    }

    /// ### Rule 21006
    /// A message whose top-level content takes none of the three general forms reports the rule,
    /// from Version 3 on (the Version 3 prose states the three forms for the message; the Version
    /// 2 text states them for the `<notes>` alone, and the suite's Version 2 document of the rule
    /// is a known difference). The shape is the rule `10804` third form: an unknown name reports
    /// whatever its namespace is.
    #[test]
    fn the_message_form_rule_runs_from_version_3_on() {
        for version in ["3", "4", "5"] {
            let broken = l2_constraint_document(
                version,
                &format!(
                    r#"{MATH}<message><center xmlns="http://www.w3.org/1999/xhtml"/><invalidTag> "Hello"</invalidTag></message>"#
                ),
            );
            let rules = spec_rules(&broken);
            assert_eq!(
                rules.iter().filter(|it| *it == "21006").count(),
                1,
                "version {version}: the unknown name reports 21006 once"
            );
            let compliant = l2_constraint_document(
                version,
                &format!(
                    r#"{MATH}<message><center xmlns="http://www.w3.org/1999/xhtml"/><p xmlns="http://www.w3.org/1999/xhtml"> "Hello"</p></message>"#
                ),
            );
            assert!(
                !spec_rules(&compliant).contains(&"21006".to_string()),
                "version {version}: the body content reports nothing"
            );
        }
        // Version 2: the text states no rule of this number for the message.
        let v2 = l2_constraint_document(
            "2",
            &format!(
                r#"{MATH}<message><center xmlns="http://www.w3.org/1999/xhtml"/><invalidTag> "Hello"</invalidTag></message>"#
            ),
        );
        assert!(
            !spec_rules(&v2).contains(&"21006".to_string()),
            "version 2: the text states no rule of this number for the message"
        );
    }
}
