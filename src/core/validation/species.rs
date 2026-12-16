use crate::cancellation::CancellationCheck;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::{
    apply_rule_10311, apply_rule_10313, reference_rules, validate_list_of_objects, SbmlValidable,
};
use crate::core::{MetaId, SId, Species};
use crate::xml::{OptionalXmlChild, OptionalXmlProperty, XmlProperty, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

impl SbmlValidable for Species {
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
        let sbstnc_units = self.substance_units();

        // The three reference rules of the species: its compartment must name a compartment of
        // the model (20601), its conversion factor must name a parameter of the model (20617),
        // and that parameter must be constant (20705).
        crate::validation::with_model_index_of(xml_element, |index| {
            reference_rules::apply_rule_20601(self, index, issues);
            reference_rules::apply_rule_20617(self, index, issues);
            if let Ok(Some(factor)) = self.conversion_factor().get_checked() {
                reference_rules::apply_rule_20705(&xml_element, &factor, index, issues);
            }
        });

        apply_rule_10311(
            sbstnc_units.simple_name(),
            sbstnc_units.get_raw(),
            xml_element,
            issues,
        );
        apply_rule_10313(
            sbstnc_units.simple_name(),
            sbstnc_units.get(),
            xml_element,
            issues,
        );
        if let Some(list_of_sites) = self.outward_binding_sites().get() {
            validate_list_of_objects(&list_of_sites, issues, identifiers, meta_ids, check)?;
        }
        if let Some(list_of_features) = self.species_features().get() {
            validate_list_of_objects(&list_of_features, issues, identifiers, meta_ids, check)?;
        }
        Ok(())
    }
}
