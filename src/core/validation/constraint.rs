use crate::cancellation::CancellationCheck;
use crate::core::validation::sbase::validate_sbase;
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
        Ok(())
    }
}
