use crate::cancellation::CancellationCheck;
use crate::constraint::flux_objective::FluxObjective;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::type_check::{type_check_problems, CanTypeCheck};
use crate::core::validation::SbmlValidable;
use crate::core::{MetaId, SId};
use crate::xml::XmlWrapper;
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

impl SbmlValidable for FluxObjective {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);
        Ok(())
    }
}

/// The element-local checks, and nothing beyond them: rule `fbc-20608`, the one rule about a flux
/// objective that reads an attribute of another element as well, is a document rule and is reported
/// by [`crate::constraint::validation::validate_fbc`] (the module documentation there says why).
impl CanTypeCheck for FluxObjective {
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
