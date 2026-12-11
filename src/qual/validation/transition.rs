use crate::cancellation::CancellationCheck;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::{validate_list_of_objects, SbmlValidable};
use crate::core::{MetaId, SId};
use crate::qual::Transition;
use crate::xml::{OptionalXmlChild, RequiredXmlChild, XmlChild};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

impl SbmlValidable for Transition {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);

        if self.function_terms().get_raw().is_some() {
            validate_list_of_objects(
                &self.function_terms().get(),
                issues,
                identifiers,
                meta_ids,
                check,
            )?;
        }

        if let Some(list_of_inputs) = self.inputs().get() {
            validate_list_of_objects(&list_of_inputs, issues, identifiers, meta_ids, check)?;
        }

        if let Some(list_of_outputs) = self.outputs().get() {
            validate_list_of_objects(&list_of_outputs, issues, identifiers, meta_ids, check)?;
        }
        Ok(())
    }
}
