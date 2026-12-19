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
