use crate::cancellation::CancellationCheck;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::type_check::{type_check_of_list, CanTypeCheck};
use crate::core::validation::{
    apply_rule_10311, apply_rule_10313, validate_list_of_objects, SbmlValidable,
};
use crate::core::{Compartment, MetaId, SId};
use crate::xml::{OptionalXmlChild, OptionalXmlProperty, XmlProperty, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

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

impl CanTypeCheck for Compartment {
    fn type_check(
        &self,
        issues: &mut Vec<SbmlIssue>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        issues.extend(crate::core::validation::type_check::type_check_problems(
            self.xml_element(),
        ));
        if let Some(list_of_references) = self.compartment_references().get() {
            type_check_of_list(&list_of_references, issues, check)?;
        }
        Ok(())
    }
}
