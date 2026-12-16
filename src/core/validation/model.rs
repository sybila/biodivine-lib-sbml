use crate::cancellation::CancellationCheck;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::{
    apply_rule_10311, apply_rule_10313, reference_rules, uniqueness, validate_list_of_objects,
    SbmlValidable,
};
use crate::core::{AbstractRule, MetaId, Model, SId, UnitDefinition};
use crate::xml::{
    OptionalXmlChild, OptionalXmlProperty, XmlElement, XmlProperty, XmlSupertype, XmlWrapper,
};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

impl SbmlValidable for Model {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        // The math checks of rules 10214, 10215 and 10216 ask the index of this model, and the
        // walk is what builds it: once per model per validation call, for as long as this walk
        // runs (`Model::validate_object` is the entry of every model, a `<comp:modelDefinition>`
        // included - it is a model with identifiers of its own).
        let _index = crate::validation::register_for_walk(self.xml_element());
        validate_sbase(self, issues, identifiers, meta_ids);
        let xml_element = self.xml_element();

        // The two conversion-factor rules of the model: the attribute must name a parameter of
        // the model (rule 20216), and that parameter must be constant (rule 20705). Both read the
        // index the walk registered for this model.
        crate::validation::with_model_index_of(xml_element, |index| {
            reference_rules::apply_rule_20216(self, index, issues);
            if let Ok(Some(factor)) = self.conversion_factor().get_checked() {
                reference_rules::apply_rule_20705(xml_element, &factor, index, issues);
            }
        });

        self.apply_rule_10311(xml_element, issues);
        self.apply_rule_10313(xml_element, issues);

        // The uniqueness family of the model: a species determined by both a reaction and a
        // rule (20610), a reference to a constant non-boundary species (20611), one initial
        // assignment per identifier (20802) and an initial assignment competing with an
        // assignment rule (20803). Each reads the typed lists of the model in one pass.
        uniqueness::apply_rule_20610(self, issues);
        uniqueness::apply_rule_20611(self, issues);
        uniqueness::apply_rule_20802(self, issues);
        uniqueness::apply_rule_20803(self, issues);

        if let Some(list_of_function_definition) = self.function_definitions().get() {
            validate_list_of_objects(
                &list_of_function_definition,
                issues,
                identifiers,
                meta_ids,
                check,
            )?;
        }
        if let Some(list_of_unit_definitions) = self.unit_definitions().get() {
            validate_list_of_objects(
                &list_of_unit_definitions,
                issues,
                identifiers,
                meta_ids,
                check,
            )?;
            UnitDefinition::apply_rule_10302(&list_of_unit_definitions, issues);
        }
        if let Some(list_of_compartments) = self.compartments().get() {
            validate_list_of_objects(&list_of_compartments, issues, identifiers, meta_ids, check)?;
        }
        if let Some(list_of_species) = self.species().get() {
            validate_list_of_objects(&list_of_species, issues, identifiers, meta_ids, check)?;
        }
        if let Some(list_of_parameters) = self.parameters().get() {
            validate_list_of_objects(&list_of_parameters, issues, identifiers, meta_ids, check)?;
        }
        if let Some(list_of_initial_assignment) = self.initial_assignments().get() {
            validate_list_of_objects(
                &list_of_initial_assignment,
                issues,
                identifiers,
                meta_ids,
                check,
            )?;
        }
        if let Some(list_of_rules) = self.rules().get() {
            validate_list_of_objects(&list_of_rules, issues, identifiers, meta_ids, check)?;
            AbstractRule::apply_rule_10304(&list_of_rules, issues);
        }
        if let Some(list_of_constraint) = self.constraints().get() {
            validate_list_of_objects(&list_of_constraint, issues, identifiers, meta_ids, check)?;
        }
        if let Some(list_of_reactions) = self.reactions().get() {
            validate_list_of_objects(&list_of_reactions, issues, identifiers, meta_ids, check)?;
        }
        if let Some(list_of_events) = self.events().get() {
            validate_list_of_objects(&list_of_events, issues, identifiers, meta_ids, check)?;
        }
        if let Some(list_of_objectives) = self.objectives().get() {
            validate_list_of_objects(&list_of_objectives, issues, identifiers, meta_ids, check)?;
        }
        if let Some(list_of_gene_products) = self.gene_products().get() {
            validate_list_of_objects(&list_of_gene_products, issues, identifiers, meta_ids, check)?;
        }
        if let Some(list_of_transitions) = self.transitions().get() {
            validate_list_of_objects(&list_of_transitions, issues, identifiers, meta_ids, check)?
        }
        if let Some(list_of_qual_species) = self.qual_species().get() {
            validate_list_of_objects(&list_of_qual_species, issues, identifiers, meta_ids, check)?;
        }
        if let Some(list_of_groups) = self.groups().get() {
            validate_list_of_objects(&list_of_groups, issues, identifiers, meta_ids, check)?;
        }
        if let Some(list_of_species_types) = self.species_types().get() {
            validate_list_of_objects(&list_of_species_types, issues, identifiers, meta_ids, check)?;
        }
        if let Some(reactions) = self.reactions().get() {
            for reaction in reactions.as_vec() {
                if let Some(intra) = reaction.try_downcast::<crate::multi::IntraSpeciesReaction>() {
                    intra.validate(issues, identifiers, meta_ids, check)?;
                }
            }
        }
        if let Some(list_of_layouts) = self.layouts().get() {
            validate_list_of_objects(&list_of_layouts, issues, identifiers, meta_ids, check)?;
        }
        Ok(())
    }
}

impl Model {
    /// ### Rule 10311
    /// Checks the six unit attributes of the [Model] against the UnitSId syntax. Full description
    /// of the rule [here](crate::core::validation::apply_rule_10311).
    pub(crate) fn apply_rule_10311(&self, xml_element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
        // All six attributes are the same view type, so one loop checks them all.
        let unit_attributes = [
            self.substance_units(),
            self.volume_units(),
            self.area_units(),
            self.length_units(),
            self.time_units(),
            self.extent_units(),
        ];
        for units in unit_attributes {
            apply_rule_10311(units.simple_name(), units.get_raw(), xml_element, issues);
        }
    }

    /// ### Rule 10313
    /// Checks the six unit attributes of the [Model] against the unit identifiers of the model and
    /// the predefined units. Full description of the rule
    /// [here](crate::core::validation::apply_rule_10313).
    pub(crate) fn apply_rule_10313(&self, xml_element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
        // The same six attributes as rule 10311 above, read through their typed form this time.
        let unit_attributes = [
            self.substance_units(),
            self.volume_units(),
            self.area_units(),
            self.length_units(),
            self.time_units(),
            self.extent_units(),
        ];
        for units in unit_attributes {
            apply_rule_10313(units.simple_name(), units.get(), xml_element, issues);
        }
    }
}
