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

fn apply_rule_qual_20308(
    element: &QualitativeSpecies,
    issues: &mut Vec<SbmlIssue>,
    compartment: SId,
) {
    // The tag-name test is the same one `find_by_sid`'s unchecked cast needs: the identifier may
    // belong to an object of another class, and the rule asks for a Compartment specifically.
    let Some(comp) = element.find_by_sid::<Compartment>(&compartment) else {
        let message = "Attribute [compartment] does not refer to an existing Compartment element!";
        issues.push(SbmlIssue::new("qual-20308", element, message));
        return;
    };
    if comp.xml_element().tag_name() != "compartment" {
        let message = "Attribute [compartment] does not refer to an existing Compartment element!";
        issues.push(SbmlIssue::new("qual-20308", element, message));
    }
}

fn apply_rule_qual_20309(element: &QualitativeSpecies, issues: &mut Vec<SbmlIssue>) {
    let initial = XmlProperty::get_checked(&element.initial_level())
        .ok()
        .flatten();
    let max_level = XmlProperty::get_checked(&element.max_level())
        .ok()
        .flatten();

    if initial.is_some_and(|initial| max_level.is_some_and(|max| initial > max)) {
        let message =
            "Value of attribute [initialLevel] can not be greater than value of attribute [maxLevel]!";
        issues.push(SbmlIssue::new("qual-20309", element, message));
    }
}

fn apply_rule_qual_20310(element: &QualitativeSpecies, issues: &mut Vec<SbmlIssue>) {
    // The outputs are collected only for a species the rule is about: a species that is not
    // constant, or whose id is not readable, has nothing the walk below could report.
    let Some(id) = XmlProperty::get_checked(&element.id()).ok().flatten() else {
        return;
    };
    let is_constant = XmlProperty::get_checked(&element.constant())
        .ok()
        .flatten()
        .unwrap_or(false);
    if !is_constant {
        return;
    }

    let Some(model) = Model::for_child_element(element.xml_element()) else {
        // The rule asks about the outputs of the enclosing model's transitions; a species the
        // model does not contain has none. (The walk only reaches a species inside a model, so
        // this is the not-validated report's object, not a live path.)
        return;
    };
    for output in model.get_all_transition_outputs() {
        let target = XmlProperty::get_checked(&output.qualitative_species())
            .ok()
            .flatten();
        if target.as_ref() == Some(&id) {
            let message = "The [constant] attribute of this qualitativeSpecies is set to true, so it can not be the subject of an output of a transition!".to_string();
            issues.push(SbmlIssue::new("qual-20310", element.xml_element(), message));
        }
    }
}
