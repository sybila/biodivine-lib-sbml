use crate::cancellation::CancellationCheck;
use crate::constants::namespaces::NS_FBC;
use crate::constraint::FbcReaction;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::{
    apply_rule_10311, apply_rule_10313, reference_rules, uniqueness, validate_list_of_objects,
    SbmlValidable,
};
use crate::core::{
    KineticLaw, LocalParameter, MetaId, ModifierSpeciesReference, Reaction, SBase, SId,
    SpeciesReference,
};
use crate::xml::{
    OptionalXmlChild, OptionalXmlProperty, XmlList, XmlProperty, XmlSubtype, XmlWrapper,
};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

impl SbmlValidable for Reaction {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);
        // Rule 21107: the optional compartment attribute must name a compartment of the model.
        // Rules 21121 and 21173 read the reaction's own lists and, for 21121, the index of the
        // model the walk registered.
        crate::validation::with_model_index_of(self.xml_element(), |index| {
            reference_rules::apply_rule_21107(self, index, issues);
            uniqueness::apply_rule_21121(self, index, issues);
        });
        uniqueness::apply_rule_21173(self, issues);
        if let Some(list_of_reactants) = self.reactants().get() {
            validate_list_of_objects(&list_of_reactants, issues, identifiers, meta_ids, check)?;
        }
        if let Some(list_of_products) = self.products().get() {
            validate_list_of_objects(&list_of_products, issues, identifiers, meta_ids, check)?;
        }
        if let Some(list_of_modifiers) = self.modifiers().get() {
            validate_list_of_objects(&list_of_modifiers, issues, identifiers, meta_ids, check)?;
        }
        if let Some(kinetic_law) = self.kinetic_law().get() {
            kinetic_law.validate(issues, identifiers, meta_ids, check)?;
        }
        // The *object walk* asks whether the document declares the package, not whether it declares
        // the version whose tables this crate holds: the rules of `FbcReaction` are statements about
        // the document (a bound names a parameter, a bound names a constant parameter, a strict
        // model's coefficient is finite), and each of them is the same sentence in every published
        // version of the package. The tables stay behind the narrower question, which is what the
        // type check below still asks. Both checks resolve the namespace independently of its
        // prefix.
        if self.sbml_root().declares_package(NS_FBC) {
            if let Some(fbc_reaction) = FbcReaction::try_cast_from_super(self) {
                fbc_reaction.validate(issues, identifiers, meta_ids, check)?;
            }
        }
        Ok(())
    }
}

impl SbmlValidable for SpeciesReference {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);
        // Rule 21111: the species attribute must name a species of the model.
        crate::validation::with_model_index_of(self.xml_element(), |index| {
            reference_rules::apply_rule_21111(self, index, issues);
        });
        if let Some(list_of_maps) = self.species_type_component_maps().get() {
            validate_list_of_objects(&list_of_maps, issues, identifiers, meta_ids, check)?;
        }
        Ok(())
    }
}

impl SbmlValidable for ModifierSpeciesReference {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);
        // Rule 21111: the suite expects the rule of a modifier reference too
        // (`21111-fail-01-19-sev2-l3v1`), and the Level 2 texts state it of every species
        // reference of a reaction.
        crate::validation::with_model_index_of(self.xml_element(), |index| {
            reference_rules::apply_rule_21111(self, index, issues);
        });
        Ok(())
    }
}

impl SbmlValidable for KineticLaw {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);

        if let Some(list_of_local_parameters) = self.local_parameters().get() {
            validate_list_of_objects(
                &list_of_local_parameters,
                issues,
                identifiers,
                meta_ids,
                check,
            )?;
            KineticLaw::apply_rule_10303(&list_of_local_parameters, issues);
        }
        if let Some(math) = self.math().get() {
            math.validate(issues, check)?;
        }
        Ok(())
    }
}

impl KineticLaw {
    /// ### Rule 10303
    /// The value of the attribute id of every [LocalParameter] object defined within a [KineticLaw]
    /// object must be unique across the set of all such parameter definitions within that
    /// particular [KineticLaw] instance.
    pub(crate) fn apply_rule_10303(
        list_of_local_parameters: &XmlList<LocalParameter>,
        issues: &mut Vec<SbmlIssue>,
    ) {
        let mut identifiers: HashSet<SId> = HashSet::new();

        for local_parameter in list_of_local_parameters.as_vec() {
            // A missing or unparsable `id` is reported by the type check of the element itself, so
            // the aggregation skips it instead of reading it as a required value.
            let Some(id) = XmlProperty::get_checked(&local_parameter.id())
                .ok()
                .flatten()
            else {
                continue;
            };
            if identifiers.contains(&id) {
                let message = format!(
                    "The identifier ('{id}') of <localParameter> is \
                already present in the <listOfLocalParameters>."
                );
                issues.push(SbmlIssue::new("10303", &local_parameter, message));
            } else {
                identifiers.insert(id);
            }
        }
    }
}

impl SbmlValidable for LocalParameter {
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
        Ok(())
    }
}
