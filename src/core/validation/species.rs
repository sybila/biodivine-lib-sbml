use crate::cancellation::CancellationCheck;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::sbo::{self, SboSubject};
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
        // Rule 10713: the sboTerm of a species, derived from the branch the
        // document's Level 3 version states (see `core::validation::sbo`).
        sbo::check_sbo_branch(self, SboSubject::Species, "10713", issues);
        let xml_element = self.xml_element();
        let sbstnc_units = self.substance_units();

        // The three reference rules of the species: its compartment must name a compartment of
        // the model (20601), its conversion factor must name a parameter of the model (20617),
        // and that parameter must be constant (20705).
        crate::validation::with_model_index_of(xml_element, |index| {
            reference_rules::apply_rule_20601(self, index, issues);
            reference_rules::apply_rule_20617(self, index, issues);
            if let Ok(Some(factor)) = self.conversion_factor().get_checked() {
                reference_rules::apply_rule_20705(xml_element, &factor, index, issues);
            }
        });

        // Rule 20609: initialConcentration and initialAmount are mutually exclusive. The Level 2
        // Version 1 text states it ("These fields are mutually exclusive; i.e., only one can be
        // used", the component section of the Version 1 specification), and the suite's Version 1
        // documents expect the report, so the check runs at every Level 2 version.
        {
            let amount = self.initial_amount().get_checked();
            let concentration = self.initial_concentration().get_checked();
            if matches!((&amount, &concentration), (Ok(Some(_)), Ok(Some(_)))) {
                let message = "The species carries both an initialAmount and an \
                     initialConcentration: the two attributes are mutually exclusive.";
                issues.push(SbmlIssue::new("20609", xml_element, message));
            }
        }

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

#[cfg(test)]
mod tests {
    use crate::test_support::rules_of;

    /// A Level 3 document whose `<model>` carries `body`.
    fn document(body: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1">
  <model>{body}</model>
</sbml>"#
        )
    }

    /// Rule 20609: a species cannot set both `initialAmount` and `initialConcentration`.
    #[test]
    fn a_species_sets_only_one_of_its_two_initial_values() {
        let species = |attributes: &str| {
            document(&format!(
                r#"<listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
    <listOfSpecies>
      <species id="s" compartment="c" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false" {attributes}/>
    </listOfSpecies>"#
            ))
        };
        let breaking = species(r#"initialAmount="1" initialConcentration="2""#);
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("20609"),
            "the document breaks 20609: {rules:?}"
        );

        for fine in [
            species(r#"initialAmount="1""#),
            species(r#"initialConcentration="2""#),
            species(""),
        ] {
            let rules = rules_of(&fine);
            assert!(
                !rules.contains("20609"),
                "the similar document is fine: {rules:?}"
            );
        }
    }
}
