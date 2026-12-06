use crate::cancellation::CancellationCheck;
use crate::core::sbase::SbmlUtils;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::type_check::CanTypeCheck;
use crate::core::validation::SbmlValidable;
use crate::core::{MetaId, SId};
use crate::qual::{QualOutput, QualitativeSpecies, TransitionOutputEffect};
use crate::xml::{XmlProperty, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

impl SbmlValidable for QualOutput {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);
        // The attributes are read without the panic of `get`: a missing value is reported by the
        // type check, and an identifier that is not one reads as absent (see `SId`'s
        // `XmlPropertyType`), so each rule below only runs on a readable value.
        if let Some(species_id) = XmlProperty::get_checked(&self.qualitative_species())
            .ok()
            .flatten()
        {
            apply_rule_qual_20607_and_20608(self, issues, species_id);
        }

        let effect = XmlProperty::get_checked(&self.transition_effect())
            .ok()
            .flatten();
        if effect == Some(TransitionOutputEffect::Production) && !self.output_level().is_set() {
            let message =
                "TransitionEffect attribute is set to 'production' but the outputLevel is not set."
                    .to_string();
            issues.push(SbmlIssue::new("qual-20609", self, message))
        }
        Ok(())
    }
}

impl CanTypeCheck for QualOutput {}

fn apply_rule_qual_20607_and_20608(
    element: &QualOutput,
    issues: &mut Vec<SbmlIssue>,
    qualitative_species: SId,
) {
    // The tag-name test is the same one `find_by_sid`'s unchecked cast needs: the identifier may
    // belong to an object of another class, and the rule asks for a QualitativeSpecies
    // specifically.
    let Some(species) = element.find_by_sid::<QualitativeSpecies>(&qualitative_species) else {
        let message = "Attribute [qualitativeSpecies] does not refer to an existing QualitativeSpecies element!";
        issues.push(SbmlIssue::new("qual-20607", element, message));
        return;
    };
    if species.xml_element().tag_name() != "qualitativeSpecies" {
        let message = "Attribute [qualitativeSpecies] does not refer to an existing QualitativeSpecies element!";
        issues.push(SbmlIssue::new("qual-20607", element, message));
        return;
    }

    // `qual:constant` is required by the rule of a qualitative species, and a species without a
    // readable one is reported by the type check of that element.
    let is_constant = XmlProperty::get_checked(&species.constant())
        .ok()
        .flatten()
        .unwrap_or(false);

    if is_constant {
        let message =
            "The [constant] attribute of the referenced qualitativeSpecies has to be set to false!"
                .to_string();
        issues.push(SbmlIssue::new("qual-20608", element, message));
    }
}
