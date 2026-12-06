use crate::cancellation::CancellationCheck;
use crate::core::sbase::SbmlUtils;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::type_check::CanTypeCheck;
use crate::core::validation::SbmlValidable;
use crate::core::{MetaId, SId};
use crate::qual::qual_input::QualInput;
use crate::qual::{QualitativeSpecies, TransitionInputEffect};
use crate::xml::{XmlProperty, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

impl SbmlValidable for QualInput {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);
        apply_rule_qual_20509_and_20508(self, issues);

        Ok(())
    }
}

impl CanTypeCheck for QualInput {}

fn apply_rule_qual_20509_and_20508(element: &QualInput, issues: &mut Vec<SbmlIssue>) {
    // The attributes are read without the panic of `get`: a missing `qual:qualitativeSpecies` is
    // reported by the type check, and a value that is not an identifier reads as absent (see
    // `SId`'s `XmlPropertyType`), so the rules below only use readable values.
    let Some(species_id) = XmlProperty::get_checked(&element.qualitative_species())
        .ok()
        .flatten()
    else {
        return;
    };
    // The tag-name test is the same one `find_by_sid`'s unchecked cast needs: the identifier may
    // belong to an object of another class, and the rule asks for a QualitativeSpecies
    // specifically.
    let Some(species) = element.find_by_sid::<QualitativeSpecies>(&species_id) else {
        let message = "Attribute [qualitativeSpecies] does not refer to an existing QualitativeSpecies element!";
        issues.push(SbmlIssue::new("qual-20508", element, message));
        return;
    };
    if species.xml_element().tag_name() != "qualitativeSpecies" {
        let message = "Attribute [qualitativeSpecies] does not refer to an existing QualitativeSpecies element!";
        issues.push(SbmlIssue::new("qual-20508", element, message));
        return;
    }

    // `qual:constant` is required by the rule of a qualitative species, and a species without it
    // is reported by the type check of that element, so the check below only uses a readable value.
    let is_constant = XmlProperty::get_checked(&species.constant())
        .ok()
        .flatten()
        .unwrap_or(false);

    let effect = XmlProperty::get_checked(&element.transition_effect())
        .ok()
        .flatten();
    if is_constant && effect == Some(TransitionInputEffect::Consumption) {
        let message = "When the [constant] attribute of the referenced qualitativeSpecies is set to true, the [transitionEffect] attribute of this input can not be set to consumption!".to_string();
        issues.push(SbmlIssue::new("qual-20509", element, message));
    }
}
