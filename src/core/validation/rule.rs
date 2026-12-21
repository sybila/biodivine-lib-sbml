use crate::cancellation::CancellationCheck;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::sbo::{self, SboSubject};
use crate::core::validation::{reference_rules, SbmlValidable};
use crate::core::{AbstractRule, MetaId, Rule, RuleTypes, SId};
use crate::xml::{OptionalXmlChild, XmlList, XmlProperty, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

impl SbmlValidable for AbstractRule {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);
        // Rule 10705: the sboTerm of an algebraic, rate or assignment rule is a
        // term derived from the mathematical-expression branch.
        sbo::check_sbo_branch(self, SboSubject::Rule, "10705", issues);
        // Rules 20901 to 20904: the variable of an assignment or a rate rule must name a
        // variable-target object of the model, and that object must not be constant.
        crate::validation::with_model_index_of(self.xml_element(), |index| {
            match self.clone().cast() {
                RuleTypes::Assignment(rule) => {
                    reference_rules::apply_rule_20901_and_20903(&rule, index, issues);
                }
                RuleTypes::Rate(rule) => {
                    reference_rules::apply_rule_20902_and_20904(&rule, index, issues);
                }
                _ => {}
            }
        });
        // Rule 20911 (Level 2 Version 5 alone): the variable must not name a zero-dimensional
        // compartment; the check gates itself.
        apply_rule_20911(self, issues);
        if let Some(math) = self.math().get() {
            math.validate(issues, check)?;
            // Rule 10217: the formula of an assignment, rate or algebraic rule must yield a
            // numeric value (a Level 3 Version 1 rule; the check gates itself).
            crate::core::validation::formula_type::apply_rule_10217(math.xml_element(), issues);
        }
        Ok(())
    }
}

impl AbstractRule {
    /// ### Rule 10304
    /// The value of the attribute variable of every [AssignmentRule](crate::core::rule::AssignmentRule)
    /// and [RateRule](crate::core::rule::RateRule) objects must be unique across the set of all
    /// [AssignmentRule](crate::core::rule::AssignmentRule) and [RateRule](crate::core::rule::RateRule)
    /// objects in a model. In other words, a given model component cannot be the subject of both
    /// an assignment rule and a rate rule simultaneously.
    pub(crate) fn apply_rule_10304(
        list_of_rules: &XmlList<AbstractRule>,
        issues: &mut Vec<SbmlIssue>,
    ) {
        let mut variables: HashSet<SId> = HashSet::new();

        for rule in list_of_rules.as_vec() {
            // A rule whose `variable` is missing or unparsable is reported by the type check of
            // its own element, so this aggregation only compares the rules that have one.
            let variable = match rule.clone().cast() {
                RuleTypes::Assignment(rule) => XmlProperty::get_checked(&rule.variable()),
                RuleTypes::Rate(rule) => XmlProperty::get_checked(&rule.variable()),
                _ => continue,
            };
            let Ok(Some(variable)) = variable else {
                continue;
            };

            if variables.contains(&variable) {
                let tag_name = rule.xml_element().tag_name();
                let message = format!(
                    "The variable ('{variable}') of <{tag_name}> is already present in the set of \
                        <assignmentRule> and <rateRule> objects."
                );
                issues.push(SbmlIssue::new("10304", &rule, message));
            } else {
                variables.insert(variable);
            }
        }
    }
}

/// ### Rule 20911
/// The value of the `variable` attribute of an [AssignmentRule](crate::core::rule::AssignmentRule)
/// or a [RateRule](crate::core::rule::RateRule) must not be the identifier of a
/// [Compartment](crate::core::Compartment) with a `spatialDimensions` value of 0. The rule is
/// stated by Level 2 Version 5 alone - the Version 5 text and its three suite documents - and the
/// check is silent at every other level and version.
///
/// A zero-dimensional compartment has no size (the family of rules 20501 and 20502 states as much),
/// so a rule that assigns or rates its value has nothing to determine - the reasoning rule 20806
/// gives for the symbol of an initial assignment, and the same helper of
/// `core::validation::compartment` reads the written `spatialDimensions` with it (shared with
/// rules 10222 and 20806). A variable the model cannot place, or a compartment whose value the type
/// check reports, states nothing and stays silent (brief 3.4). The report sits on the rule, one per
/// rule whose variable names such a compartment; the rules that read the written `constant` (20903
/// and 20904) and the compartment family (20503) report their own shapes beside it, as the
/// suite's dual documents expect (brief 3.5).
fn apply_rule_20911(rule: &AbstractRule, issues: &mut Vec<SbmlIssue>) {
    use crate::constants::version::{document_level_version, LevelVersion};
    use crate::core::Model;
    let Some(version) = document_level_version(rule.xml_element()) else {
        return;
    };
    if version != LevelVersion::L2V5 {
        return;
    }
    // Only the assignment and the rate rules have a variable the model changes; the algebraic
    // rule has none.
    let variable = match rule.clone().cast() {
        RuleTypes::Assignment(rule) => XmlProperty::get_checked(&rule.variable()),
        RuleTypes::Rate(rule) => XmlProperty::get_checked(&rule.variable()),
        _ => return,
    };
    // A variable that is absent or not an SId is the type check's document and stays silent.
    let Ok(Some(variable)) = variable else {
        return;
    };
    if Model::for_child_element(rule.xml_element()).is_none() {
        return;
    }
    // The zero-dimensional compartments come from the model index, built once per model.
    let zero = crate::validation::with_model_index_of(rule.xml_element(), |index| {
        index
            .zero_dimensional_compartments()
            .contains(variable.as_str())
    });
    if !zero {
        return;
    }
    let tag_name = rule.xml_element().tag_name();
    let message = format!(
        "The variable ('{variable}') of the <{tag_name}> names a <compartment> with a \
         spatialDimensions of 0: a compartment with no dimensions has no size for a rule to \
         assign or rate."
    );
    issues.push(SbmlIssue::new("20911", rule.xml_element(), &message));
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

    /// A Level 2 document of the given version: one compartment and one rule over it.
    fn l2_rule_document(version: &str, compartment: &str, rule: &str) -> String {
        let namespace = if version == "1" {
            "http://www.sbml.org/sbml/level2".to_string()
        } else {
            format!("http://www.sbml.org/sbml/level2/version{version}")
        };
        format!(
            r#"<sbml xmlns="{namespace}" level="2" version="{version}">
                 <model>
                   <listOfCompartments>{compartment}</listOfCompartments>
                   <listOfRules>{rule}</listOfRules>
                 </model>
               </sbml>"#
        )
    }

    /// ### Rule 20911
    /// An assignment or a rate rule whose variable names a zero-dimensional compartment reports
    /// the rule at Level 2 Version 5, beside the report of the constant rules - a 0D compartment
    /// is constant from Version 5 on (the default of the attribute), so a rule over it reports
    /// 20903/20904 (or 20503 when the compartment carries the written `constant="false"` that the
    /// compartment family forbids), exactly as the suite's three dual documents state it. The
    /// check is silent at every other Level 2 version and at Level 3: the Version 5 text states
    /// the rule alone.
    #[test]
    fn a_rule_over_a_zero_dimensional_compartment_reports_20911_at_version_5_only() {
        let assignment = r#"<assignmentRule variable="c"><math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math></assignmentRule>"#;
        let rate = r#"<rateRule variable="c"><math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math></rateRule>"#;
        // The suite's first dual shape: the constant compartment (written or by the Version 5
        // default) plus the rule over it.
        for compartment in [
            r#"<compartment id="c" spatialDimensions="0" constant="true"/>"#,
            r#"<compartment id="c" spatialDimensions="0"/>"#,
        ] {
            let document = l2_rule_document("5", compartment, assignment);
            let mut rules = spec_rules(&document);
            rules.sort();
            assert_eq!(
                rules,
                vec!["20903".to_string(), "20911".to_string()],
                "version 5: the assignment over the 0D compartment reports 20903 and 20911"
            );
        }
        // The rate-rule shape reports 20904 beside 20911.
        let document = l2_rule_document(
            "5",
            r#"<compartment id="c" spatialDimensions="0" constant="true"/>"#,
            rate,
        );
        let mut rules = spec_rules(&document);
        rules.sort();
        assert_eq!(
            rules,
            vec!["20904".to_string(), "20911".to_string()],
            "version 5: the rate rule over the 0D compartment reports 20904 and 20911"
        );
        // The suite's third dual shape: the written `constant="false"` the compartment family
        // forbids on a 0D compartment (20503) plus the rule (20911).
        let document = l2_rule_document(
            "5",
            r#"<compartment id="c" spatialDimensions="0" constant="false"/>"#,
            assignment,
        );
        let mut rules = spec_rules(&document);
        rules.sort();
        assert_eq!(
            rules,
            vec!["20503".to_string(), "20911".to_string()],
            "version 5: the assignment over the non-constant 0D compartment reports 20503 and 20911"
        );
        // The same documents at the other Level 2 versions: the text states no rule of this
        // number there (the constant rules still report their own shapes).
        for version in ["2", "3", "4"] {
            let document = l2_rule_document(
                version,
                r#"<compartment id="c" spatialDimensions="0" constant="true"/>"#,
                assignment,
            );
            let rules = spec_rules(&document);
            assert!(
                !rules.contains(&"20911".to_string()),
                "version {version}: the text states no rule of this number, got {rules:?}"
            );
        }
        let document = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
             <model>
               <listOfCompartments><compartment id="c" spatialDimensions="0"/></listOfCompartments>
               <listOfRules>
                 <assignmentRule variable="c"><math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math></assignmentRule>
               </listOfRules>
             </model>
           </sbml>"#;
        assert!(
            !spec_rules(document).contains(&"20911".to_string()),
            "level 3: the text states no rule of this number"
        );
    }

    /// ### Rule 20911, the passing shapes
    /// A rule over a compartment with spatial dimensions, and a rule whose variable names another
    /// object while its formula merely mentions the 0D compartment, report nothing.
    #[test]
    fn a_rule_over_another_object_reports_nothing() {
        let document = l2_rule_document(
            "5",
            r#"<compartment id="c" spatialDimensions="3"/>"#,
            r#"<assignmentRule variable="c"><math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math></assignmentRule>"#,
        );
        assert!(
            !spec_rules(&document).contains(&"20911".to_string()),
            "the 3D compartment is not the rule's subject"
        );
        let document = l2_rule_document(
            "5",
            r#"<compartment id="c" spatialDimensions="0"/>
               <listOfParameters><parameter id="p" value="1" constant="false"/></listOfParameters>"#,
            r#"<assignmentRule variable="p"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci>c</ci></math></assignmentRule>"#,
        );
        assert!(
            !spec_rules(&document).contains(&"20911".to_string()),
            "the variable names the parameter, not the 0D compartment (the ci is 10222's business)"
        );
    }
}
