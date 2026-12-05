use crate::cancellation::CancellationCheck;
use crate::core::sbase::SbmlUtils;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::type_check::CanTypeCheck;
use crate::core::validation::SbmlValidable;
use crate::core::{Compartment, MetaId, Model, SId};
use crate::qual::QualitativeSpecies;
use crate::xml::{XmlProperty, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

impl SbmlValidable for QualitativeSpecies {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);

        // The attributes of the rules below are read without the panic of `get`: a missing or
        // malformed value is reported by the type check, and a rule only runs on a readable one.
        if let Some(compartment) = XmlProperty::get_checked(&self.compartment()).ok().flatten() {
            apply_rule_qual_20308(self, issues, compartment);
        }
        apply_rule_qual_20309(self, issues);
        apply_rule_qual_20310(self, issues);
        Ok(())
    }
}

impl CanTypeCheck for QualitativeSpecies {}

pub fn apply_rule_qual_20308(
    element: &QualitativeSpecies,
    issues: &mut Vec<SbmlIssue>,
    compartment: SId,
) {
    let comp = element.find_by_sid::<Compartment>(&compartment);

    if comp.is_none() || comp.unwrap().xml_element().tag_name() != "compartment" {
        let message = "Attribute [compartment] does not refer to an existing Compartment element!";
        issues.push(SbmlIssue::new("qual-20308", element, message));
    }
}

pub fn apply_rule_qual_20309(element: &QualitativeSpecies, issues: &mut Vec<SbmlIssue>) {
    let initial = XmlProperty::get_checked(&element.initial_level())
        .ok()
        .flatten();
    let max_level = XmlProperty::get_checked(&element.max_level())
        .ok()
        .flatten();

    if initial.is_some() && max_level.is_some() && initial.unwrap() > max_level.unwrap() {
        let message = "Value of attribute [initialLevel] can not be greater than value of attribute [maximumLevel]!";
        issues.push(SbmlIssue::new("qual-20309", element, message));
    }
}

pub fn apply_rule_qual_20310(element: &QualitativeSpecies, issues: &mut Vec<SbmlIssue>) {
    let model = Model::for_child_element(element.xml_element());
    let outputs = model.unwrap().get_all_transition_outputs();

    let is_constant = XmlProperty::get_checked(&element.constant())
        .ok()
        .flatten()
        .unwrap_or(false);
    let Some(id) = XmlProperty::get_checked(&element.id()).ok().flatten() else {
        return;
    };
    if !is_constant {
        return;
    }

    for output in outputs {
        let target = XmlProperty::get_checked(&output.qualitative_species())
            .ok()
            .flatten();
        if target.as_ref() == Some(&id) {
            let message = "When the [constant] element is set to true, qualitativeSpecies element can not be referenced by output!".to_string();
            issues.push(SbmlIssue::new("qual-20310", element.xml_element(), message));
        }
    }
}
