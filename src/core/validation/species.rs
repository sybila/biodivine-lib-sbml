use crate::cancellation::CancellationCheck;
use crate::constants::namespaces::NS_FBC;
use crate::constraint::FbcSpecies;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::type_check::{type_check_of_list, type_check_problems, CanTypeCheck};
use crate::core::validation::{
    apply_rule_10311, apply_rule_10313, validate_list_of_objects, SbmlValidable,
};
use crate::core::{MetaId, SBase, SId, Species};
use crate::xml::{OptionalXmlChild, OptionalXmlProperty, XmlProperty, XmlSubtype, XmlWrapper};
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

impl CanTypeCheck for Species {
    fn type_check(
        &self,
        issues: &mut Vec<SbmlIssue>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        // An FBC species is this element seen through a narrower wrapper, and its own type check
        // reports the same element, so exactly one of the two reports it: see
        // `GraphicalObject::type_check` in `crate::layout` for the same arrangement and the reason.
        if self.sbml_root().declares_modelled_package(NS_FBC) {
            if let Some(fbc_species) = FbcSpecies::try_cast_from_super(self) {
                return fbc_species.type_check(issues, check);
            }
        }
        issues.extend(type_check_problems(self.xml_element()));
        if let Some(list_of_sites) = self.outward_binding_sites().get() {
            type_check_of_list(&list_of_sites, issues, check)?;
        }
        if let Some(list_of_features) = self.species_features().get() {
            type_check_of_list(&list_of_features, issues, check)?;
        }
        Ok(())
    }
}
