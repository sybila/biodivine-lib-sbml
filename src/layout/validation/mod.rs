use crate::cancellation::CancellationCheck;
use crate::core::sbase::SbmlUtils;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::type_check::{type_check_of_list, type_check_problems, CanTypeCheck};
use crate::core::validation::{
    matches_sid_pattern, matches_xml_id_pattern, validate_list_of_objects, SbmlValidable,
};
use crate::core::{Compartment, MetaId, Reaction, SBase, SId, Species, SpeciesReference};
use crate::layout::{
    CompartmentGlyph, GeneralGlyph, GraphicalObject, Layout, ReactionGlyph, ReferenceGlyph,
    SpeciesGlyph, SpeciesReferenceGlyph, TextGlyph,
};
use crate::xml::{
    OptionalSbmlProperty, OptionalXmlChild, OptionalXmlProperty, RequiredXmlChild, XmlChild,
    XmlElement, XmlProperty, XmlSubtype, XmlWrapper,
};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

mod bounding_box;
pub(crate) mod curve;
mod dimensions;
mod point;

#[cfg(test)]
mod tests;

impl SbmlValidable for Layout {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);

        self.dimensions()
            .get()
            .validate(issues, identifiers, meta_ids, check)?;

        if let Some(list_of_compartment_glyphs) = self.compartment_glyphs().get() {
            validate_list_of_objects(
                &list_of_compartment_glyphs,
                issues,
                identifiers,
                meta_ids,
                check,
            )?;
        }

        if let Some(list_of_additional_graph_obj) = self.additional_graph_obj().get() {
            validate_list_of_objects(
                &list_of_additional_graph_obj,
                issues,
                identifiers,
                meta_ids,
                check,
            )?;
        }

        if let Some(list_of_species_glyphs) = self.species_glyphs().get() {
            validate_list_of_objects(
                &list_of_species_glyphs,
                issues,
                identifiers,
                meta_ids,
                check,
            )?;
        }

        if let Some(list_of_reaction_glyphs) = self.reaction_glyphs().get() {
            validate_list_of_objects(
                &list_of_reaction_glyphs,
                issues,
                identifiers,
                meta_ids,
                check,
            )?;
        }

        if let Some(list_of_text_glyphs) = self.text_glyphs().get() {
            validate_list_of_objects(&list_of_text_glyphs, issues, identifiers, meta_ids, check)?;
        }
        Ok(())
    }
}

impl CanTypeCheck for Layout {
    fn type_check(
        &self,
        issues: &mut Vec<SbmlIssue>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        issues.extend(type_check_problems(self.xml_element()));
        if self.dimensions().get_raw().is_some() {
            self.dimensions().get().type_check(issues, check)?;
        }

        if let Some(list_of_compartment_glyphs) = self.compartment_glyphs().get() {
            type_check_of_list(&list_of_compartment_glyphs, issues, check)?;
        }

        if let Some(list_of_additional_graph_obj) = self.additional_graph_obj().get() {
            type_check_of_list(&list_of_additional_graph_obj, issues, check)?;
        }

        if let Some(list_of_species_glyphs) = self.species_glyphs().get() {
            type_check_of_list(&list_of_species_glyphs, issues, check)?;
        }

        if let Some(list_of_reaction_glyphs) = self.reaction_glyphs().get() {
            type_check_of_list(&list_of_reaction_glyphs, issues, check)?;
        }

        if let Some(list_of_text_glyphs) = self.text_glyphs().get() {
            type_check_of_list(&list_of_text_glyphs, issues, check)?;
        }
        Ok(())
    }
}

impl SbmlValidable for CompartmentGlyph {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);

        let metaid_ref = self.meta_id_ref();
        let compartment = self.compartment();

        if self.bounding_box().is_set() {
            self.bounding_box()
                .get()
                .unwrap()
                .validate(issues, identifiers, meta_ids, check)?;
        }

        apply_metaid_ref_rules(&metaid_ref, "layout-20505", "layout-20506", self, issues);

        if let Some(raw) = compartment.get_raw() {
            apply_sid_ref_syntax(&raw, "layout-20507", "compartment", self, issues);
            let found = self.find_element_by_attribute("id", raw.as_str());
            if !found
                .as_ref()
                .is_some_and(|it| it.tag_name() == "compartment")
            {
                let message =
                    "Attribute [compartment] does not refer to an existing Compartment element!";
                issues.push(SbmlIssue::new("layout-20508", self.xml_element(), message));
            }

            // The same-element rule asks about two elements, so it is only asked when both
            // attributes hold values the crate can read: a value that is not a readable
            // identifier names none, and the class's syntax and existence rules above have
            // already reported it.
            if let Some(metaid_ref) = metaid_ref.get() {
                let element = found.map(|it| Compartment::from(it.clone()));
                apply_rule_20509(
                    &element,
                    &metaid_ref,
                    "layout-20509",
                    "compartment",
                    self.xml_element(),
                    issues,
                );
            }
        }
        Ok(())
    }
}

impl CanTypeCheck for CompartmentGlyph {
    fn type_check(
        &self,
        issues: &mut Vec<SbmlIssue>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        issues.extend(type_check_problems(self.xml_element()));
        if self.bounding_box().is_set() {
            let bb = self.bounding_box().get().unwrap();
            bb.type_check(issues, check)?;
        }
        Ok(())
    }
}

impl SbmlValidable for SpeciesGlyph {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);

        let metaid_ref = self.meta_id_ref();
        let species = self.species();

        if self.bounding_box().is_set() {
            self.bounding_box()
                .get()
                .unwrap()
                .validate(issues, identifiers, meta_ids, check)?;
        }

        apply_metaid_ref_rules(&metaid_ref, "layout-20605", "layout-20606", self, issues);

        if let Some(raw) = species.get_raw() {
            apply_sid_ref_syntax(&raw, "layout-20607", "species", self, issues);
            // The rule names the element type the reference must have (`layout-20608`: "must be
            // of the id of an existing Species in the Model"), so an id that belongs to an
            // element of another type is as much a violation as an id that belongs to nothing.
            let found = self.find_element_by_attribute("id", raw.as_str());
            if !found.as_ref().is_some_and(|it| it.tag_name() == "species") {
                let message = "Attribute [species] does not refer to an existing Species element!";
                issues.push(SbmlIssue::new("layout-20608", self.xml_element(), message));
            }

            if let Some(metaid_ref) = metaid_ref.get() {
                let element = found.map(|it| Species::from(it.clone()));
                apply_rule_20509(
                    &element,
                    &metaid_ref,
                    "layout-20609",
                    "species",
                    self.xml_element(),
                    issues,
                );
            }
        }
        Ok(())
    }
}

impl CanTypeCheck for SpeciesGlyph {
    fn type_check(
        &self,
        issues: &mut Vec<SbmlIssue>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        issues.extend(type_check_problems(self.xml_element()));
        if self.bounding_box().is_set() {
            let bb = self.bounding_box().get().unwrap();
            bb.type_check(issues, check)?;
        }
        Ok(())
    }
}

impl SbmlValidable for ReactionGlyph {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);

        let metaid_ref = self.meta_id_ref();
        let reaction = self.reaction();

        if self.bounding_box().is_set() {
            self.bounding_box()
                .get()
                .unwrap()
                .validate(issues, identifiers, meta_ids, check)?;
        }

        if let Some(curve) = self.curve().get() {
            curve.validate(issues, identifiers, meta_ids, check)?;
        }

        apply_metaid_ref_rules(&metaid_ref, "layout-20705", "layout-20706", self, issues);

        if let Some(raw) = reaction.get_raw() {
            apply_sid_ref_syntax(&raw, "layout-20707", "reaction", self, issues);
            let found = self.find_element_by_attribute("id", raw.as_str());
            if !found.as_ref().is_some_and(|it| it.tag_name() == "reaction") {
                let message =
                    "Attribute [reaction] does not refer to an existing Reaction element!";
                issues.push(SbmlIssue::new("layout-20708", self.xml_element(), message));
            }

            if let Some(metaid_ref) = metaid_ref.get() {
                let element = found.map(|it| Reaction::from(it.clone()));
                apply_rule_20509(
                    &element,
                    &metaid_ref,
                    "layout-20709",
                    "reaction",
                    self.xml_element(),
                    issues,
                );
            }
        }

        validate_list_of_objects(
            &self.species_reference_glyphs().get(),
            issues,
            identifiers,
            meta_ids,
            check,
        )?;
        Ok(())
    }
}

impl CanTypeCheck for ReactionGlyph {
    fn type_check(
        &self,
        issues: &mut Vec<SbmlIssue>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        issues.extend(type_check_problems(self.xml_element()));
        if self.bounding_box().is_set() {
            let bb = self.bounding_box().get().unwrap();
            bb.type_check(issues, check)?;
        }

        if let Some(curve) = self.curve().get() {
            curve.type_check(issues, check)?;
        }

        if self.species_reference_glyphs().get_raw().is_some() {
            type_check_of_list(&self.species_reference_glyphs().get(), issues, check)?;
        }
        Ok(())
    }
}

impl SbmlValidable for SpeciesReferenceGlyph {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);

        let metaid_ref = self.meta_id_ref();
        let species_ref = self.species_reference();
        let species_glyph = self.species_glyph();

        if self.bounding_box().is_set() {
            self.bounding_box()
                .get()
                .unwrap()
                .validate(issues, identifiers, meta_ids, check)?;
        }

        if let Some(curve) = self.curve().get() {
            curve.validate(issues, identifiers, meta_ids, check)?;
        }

        apply_metaid_ref_rules(&metaid_ref, "layout-21005", "layout-21006", self, issues);

        if let Some(raw) = species_ref.get_raw() {
            apply_sid_ref_syntax(&raw, "layout-21007", "speciesReference", self, issues);

            // Rule 21008: the attribute must name a `SpeciesReference` **or** a
            // `ModifierSpeciesReference` of the model - Layout Section 3.10.1 defines it as "an
            // optional attribute of type SIdRef that allows modelers to connect the
            // SpeciesReferenceGlyph with a particular SpeciesReference (or
            // ModifierSpeciesReference) of the containing model". The element's own name is what
            // decides, and the message says which of the two cases it is: an id that names
            // nothing and an id that names something of another type are different modelling
            // mistakes.
            let found = self.find_element_by_attribute("id", raw.as_str());
            let found_name = found.as_ref().map(|it| it.tag_name());
            if !matches!(
                found_name.as_deref(),
                Some("speciesReference" | "modifierSpeciesReference")
            ) {
                let message = match found_name {
                    Some(found_name) => format!(
                        "The value of the attribute [speciesReference] of a <speciesReferenceGlyph> \
                         must be the identifier of an existing <speciesReference> or \
                         <modifierSpeciesReference> object of the enclosing <model>; \
                         '{raw}' is the identifier of a <{found_name}>."
                    ),
                    None => format!(
                        "The value of the attribute [speciesReference] of a <speciesReferenceGlyph> \
                         must be the identifier of an existing <speciesReference> or \
                         <modifierSpeciesReference> object of the enclosing <model>; \
                         '{raw}' is the identifier of no element of the document."
                    ),
                };
                issues.push(SbmlIssue::new("layout-21008", self.xml_element(), message));
            }

            if let Some(metaid_ref) = metaid_ref.get() {
                let element = found.map(|it| SpeciesReference::from(it.clone()));
                apply_rule_20509(
                    &element,
                    &metaid_ref,
                    "layout-21009",
                    "speciesReference",
                    self.xml_element(),
                    issues,
                );
            }
        }

        // The `speciesGlyph` reference: the same pair of rules as `speciesReference` has, in the
        // ids of this class (`layout-21010` for the syntax and `layout-21011` for the target).
        // The raw value is checked, so an identifier that is not lexically valid is reported
        // under the syntax rule instead of silently reading as "no reference"; a *missing*
        // attribute is the type check's report (the required-attribute rule of the class).
        if let Some(raw) = species_glyph.get_raw() {
            apply_sid_ref_syntax(&raw, "layout-21010", "speciesGlyph", self, issues);
            let found = self.find_element_by_attribute("id", raw.as_str());
            if !found
                .as_ref()
                .is_some_and(|it| it.tag_name() == "speciesGlyph")
            {
                let message =
                    "Attribute [speciesGlyph] does not refer to an existing SpeciesGlyph element!";
                issues.push(SbmlIssue::new("layout-21011", self.xml_element(), message));
            }
        }
        Ok(())
    }
}

impl CanTypeCheck for SpeciesReferenceGlyph {
    fn type_check(
        &self,
        issues: &mut Vec<SbmlIssue>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        issues.extend(type_check_problems(self.xml_element()));
        if self.bounding_box().is_set() {
            let bb = self.bounding_box().get().unwrap();
            bb.type_check(issues, check)?;
        }

        if let Some(curve) = self.curve().get() {
            curve.type_check(issues, check)?;
        }
        Ok(())
    }
}

impl SbmlValidable for GeneralGlyph {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);

        let metaid_ref = self.meta_id_ref();
        let reference = self.reference();

        if self.bounding_box().is_set() {
            self.bounding_box()
                .get()
                .unwrap()
                .validate(issues, identifiers, meta_ids, check)?;
        }

        if let Some(curve) = self.curve().get() {
            curve.validate(issues, identifiers, meta_ids, check)?;
        }

        apply_metaid_ref_rules(&metaid_ref, "layout-20805", "layout-20806", self, issues);

        // Rule `layout-20807` types the reference and `layout-20808` demands that it name an
        // element - any element of the model, which is why the check is not the tag-checking
        // shape the glyphs with a typed target use.
        if let Some(raw) = reference.get_raw() {
            apply_sid_ref_syntax(&raw, "layout-20807", "reference", self, issues);
            if self.find_element_by_attribute("id", raw.as_str()).is_none() {
                let message = "Attribute [reference] does not refer to an existing element!";
                issues.push(SbmlIssue::new("layout-20808", self.xml_element(), message));
            }
        }

        if let (Some(metaid_ref), Some(reference)) = (metaid_ref.get(), reference.get()) {
            apply_rule_20809(
                self,
                &metaid_ref,
                &reference,
                "layout-20809",
                "reference",
                issues,
            );
        }

        if let Some(list_of_sub_glyphs) = self.sub_glyphs().get() {
            validate_list_of_objects(&list_of_sub_glyphs, issues, identifiers, meta_ids, check)?;
        }

        if let Some(list_of_reference_glyphs) = self.reference_glyphs().get() {
            validate_list_of_objects(
                &list_of_reference_glyphs,
                issues,
                identifiers,
                meta_ids,
                check,
            )?;
        }
        Ok(())
    }
}

impl CanTypeCheck for GeneralGlyph {
    fn type_check(
        &self,
        issues: &mut Vec<SbmlIssue>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        issues.extend(type_check_problems(self.xml_element()));
        if self.bounding_box().is_set() {
            let bb = self.bounding_box().get().unwrap();
            bb.type_check(issues, check)?;
        }

        if let Some(curve) = self.curve().get() {
            curve.type_check(issues, check)?;
        }

        if let Some(list_of_sub_glyphs) = self.sub_glyphs().get() {
            type_check_of_list(&list_of_sub_glyphs, issues, check)?;
        }

        if let Some(list_of_reference_glyphs) = self.reference_glyphs().get() {
            type_check_of_list(&list_of_reference_glyphs, issues, check)?;
        }
        Ok(())
    }
}

impl SbmlValidable for ReferenceGlyph {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);

        let metaid_ref = self.meta_id_ref();
        let reference = self.reference();
        let glyph = self.glyph();

        if self.bounding_box().is_set() {
            self.bounding_box()
                .get()
                .unwrap()
                .validate(issues, identifiers, meta_ids, check)?;
        }

        if let Some(curve) = self.curve().get() {
            curve.validate(issues, identifiers, meta_ids, check)?;
        }

        apply_metaid_ref_rules(&metaid_ref, "layout-21105", "layout-21106", self, issues);

        // The `reference` pair in this class's ids: `layout-21107` types the attribute and
        // `layout-21108` demands that it name an element of the model, any element.
        if let Some(raw) = reference.get_raw() {
            apply_sid_ref_syntax(&raw, "layout-21107", "reference", self, issues);
            if self.find_element_by_attribute("id", raw.as_str()).is_none() {
                let message = "Attribute [reference] does not refer to an existing element!";
                issues.push(SbmlIssue::new("layout-21108", self.xml_element(), message));
            }
        }

        if let (Some(metaid_ref), Some(reference)) = (metaid_ref.get(), reference.get()) {
            apply_rule_20809(
                self,
                &metaid_ref,
                &reference,
                "layout-21109",
                "reference",
                issues,
            );
        }

        // The `glyph` reference names a GraphicalObject or one of its subclasses, so the found
        // element's name is part of the answer (`layout-21111`: "must be of the id of an existing
        // GraphicalObject (or derived) element in the Layout"). The raw value is checked, so an
        // identifier that is not lexically valid is reported under the syntax rule
        // (`layout-21110`) instead of silently reading as "no reference"; a *missing* attribute is
        // the type check's report (the required-attribute rule of the class).
        if let Some(raw) = glyph.get_raw() {
            apply_sid_ref_syntax(&raw, "layout-21110", "glyph", self, issues);
            let found = self.find_element_by_attribute("id", raw.as_str());
            if !found
                .as_ref()
                .map(|it| GLYPH_TAGS.contains(&it.tag_name().as_str()))
                .unwrap_or(false)
            {
                let message =
                    "Attribute [glyph] does not refer to an existing GraphicalObject element!";
                issues.push(SbmlIssue::new("layout-21111", self.xml_element(), message));
            }
        }
        Ok(())
    }
}

impl CanTypeCheck for ReferenceGlyph {
    fn type_check(
        &self,
        issues: &mut Vec<SbmlIssue>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        issues.extend(type_check_problems(self.xml_element()));
        if self.bounding_box().is_set() {
            let bb = self.bounding_box().get().unwrap();
            bb.type_check(issues, check)?;
        }

        if let Some(curve) = self.curve().get() {
            curve.type_check(issues, check)?;
        }
        Ok(())
    }
}

impl SbmlValidable for TextGlyph {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);

        let metaid_ref = self.meta_id_ref();
        let origin_of_text = self.origin_of_text();
        let graphical_object = self.graphical_object();

        if self.bounding_box().is_set() {
            self.bounding_box()
                .get()
                .unwrap()
                .validate(issues, identifiers, meta_ids, check)?;
        }

        apply_metaid_ref_rules(&metaid_ref, "layout-20905", "layout-20906", self, issues);

        // The `originOfText` pair in this class's ids: `layout-20907` types the attribute and
        // `layout-20908` demands that it name an element of the model, any element.
        if let Some(raw) = origin_of_text.get_raw() {
            apply_sid_ref_syntax(&raw, "layout-20907", "originOfText", self, issues);
            if self.find_element_by_attribute("id", raw.as_str()).is_none() {
                let message = "Attribute [originOfText] does not refer to an existing element!";
                issues.push(SbmlIssue::new("layout-20908", self.xml_element(), message));
            }
        }

        if let (Some(metaid_ref), Some(origin_of_text)) = (metaid_ref.get(), origin_of_text.get()) {
            apply_rule_20809(
                self,
                &metaid_ref,
                &origin_of_text,
                "layout-20909",
                "originOfText",
                issues,
            );
        }

        // The `graphicalObject` reference names a GraphicalObject or one of its subclasses, so
        // the found element's name is part of the answer (`layout-20911`: "must be of the id of
        // an existing GraphicalObject (or derived) element in the Layout"). The raw value is
        // checked, so an identifier that is not lexically valid is reported under the syntax
        // rule (`layout-20910`) instead of silently reading as "no reference".
        if let Some(raw) = graphical_object.get_raw() {
            apply_sid_ref_syntax(&raw, "layout-20910", "graphicalObject", self, issues);
            let found = self.find_element_by_attribute("id", raw.as_str());
            if !found
                .as_ref()
                .map(|it| GLYPH_TAGS.contains(&it.tag_name().as_str()))
                .unwrap_or(false)
            {
                let message =
                    "Attribute [graphicalObject] does not refer to an existing GraphicalObject element!";
                issues.push(SbmlIssue::new("layout-20911", self.xml_element(), message));
            }
        }
        Ok(())
    }
}

impl CanTypeCheck for TextGlyph {
    fn type_check(
        &self,
        issues: &mut Vec<SbmlIssue>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        issues.extend(type_check_problems(self.xml_element()));
        if self.bounding_box().is_set() {
            let bb = self.bounding_box().get().unwrap();
            bb.type_check(issues, check)?;
        }
        Ok(())
    }
}

impl SbmlValidable for GraphicalObject {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;

        // Exactly one of the variants matches, and each of them validates its own element (they are
        // the same XML element seen through a narrower wrapper), so the walk of an element is
        // handed to its variant and the base-class walk below runs only for the element that has no
        // variant: a bare `<layout:graphicalObject>`. Validating both would report every issue of the
        // element twice, and the second id of an element would be reported as a duplicate.
        // `listOfSubGlyphs` and `listOfAdditionalGraphicalObjects` are the two lists whose items
        // arrive here, and the Layout package permits every glyph class in them (rule
        // `layout-20812` for the sub-glyph list), which is why all seven casts are tried.
        if let Some(glyph) = GeneralGlyph::try_cast_from_super(self) {
            return glyph.validate(issues, identifiers, meta_ids, check);
        }
        if let Some(glyph) = TextGlyph::try_cast_from_super(self) {
            return glyph.validate(issues, identifiers, meta_ids, check);
        }
        if let Some(glyph) = CompartmentGlyph::try_cast_from_super(self) {
            return glyph.validate(issues, identifiers, meta_ids, check);
        }
        if let Some(glyph) = SpeciesGlyph::try_cast_from_super(self) {
            return glyph.validate(issues, identifiers, meta_ids, check);
        }
        if let Some(glyph) = ReactionGlyph::try_cast_from_super(self) {
            return glyph.validate(issues, identifiers, meta_ids, check);
        }
        if let Some(glyph) = SpeciesReferenceGlyph::try_cast_from_super(self) {
            return glyph.validate(issues, identifiers, meta_ids, check);
        }
        if let Some(glyph) = ReferenceGlyph::try_cast_from_super(self) {
            return glyph.validate(issues, identifiers, meta_ids, check);
        }

        validate_sbase(self, issues, identifiers, meta_ids);
        apply_metaid_ref_rules(
            &self.meta_id_ref(),
            "layout-20405",
            "layout-20406",
            self,
            issues,
        );

        // The bounding box is required (rule `layout-20407`), but a document that violates the
        // requirement must not make the walk panic: the missing child is reported by the type
        // check, and the guard here keeps the walk working on the object itself.
        if self.bounding_box().get_raw().is_some() {
            self.bounding_box()
                .get()
                .validate(issues, identifiers, meta_ids, check)?;
        }
        Ok(())
    }
}

impl CanTypeCheck for GraphicalObject {
    fn type_check(
        &self,
        issues: &mut Vec<SbmlIssue>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        if self.bounding_box().get_raw().is_some() {
            self.bounding_box().get().type_check(issues, check)?;
        }

        // Every typed variant of this element runs the element check itself (they are the same
        // XML element seen through a narrower wrapper), so running it here as well would report
        // the same element twice. The case that has no typed variant is a bare
        // `<layout:graphicalObject>` - the item of `listOfSubGlyphs` and of
        // `listOfAdditionalGraphicalObjects` - and its own rows of the element tables are inert
        // without this call. The variants that can appear in those lists (rule `layout-20812`
        // permits every glyph class in a sub-glyph list) are dispatched to their own type check,
        // so their lists and curves are checked as well.
        if let Some(glyph) = GeneralGlyph::try_cast_from_super(self) {
            glyph.type_check(issues, check)?;
        } else if let Some(glyph) = TextGlyph::try_cast_from_super(self) {
            glyph.type_check(issues, check)?;
        } else if let Some(glyph) = CompartmentGlyph::try_cast_from_super(self) {
            glyph.type_check(issues, check)?;
        } else if let Some(glyph) = SpeciesGlyph::try_cast_from_super(self) {
            glyph.type_check(issues, check)?;
        } else if let Some(glyph) = ReactionGlyph::try_cast_from_super(self) {
            glyph.type_check(issues, check)?;
        } else if let Some(glyph) = SpeciesReferenceGlyph::try_cast_from_super(self) {
            glyph.type_check(issues, check)?;
        } else if let Some(glyph) = ReferenceGlyph::try_cast_from_super(self) {
            glyph.type_check(issues, check)?;
        } else {
            issues.extend(type_check_problems(self.xml_element()));
        }
        Ok(())
    }
}

/// The tag names of the Layout package's glyph classes: the elements a `GraphicalObject` reference
/// (`layout-20911` for a TextGlyph's `graphicalObject`, `layout-21111` for a ReferenceGlyph's
/// `glyph`) may name, because "a GraphicalObject (or derived) element" is one of these names.
const GLYPH_TAGS: &[&str] = &[
    "graphicalObject",
    "compartmentGlyph",
    "speciesGlyph",
    "reactionGlyph",
    "speciesReferenceGlyph",
    "generalGlyph",
    "referenceGlyph",
    "textGlyph",
];

/// The `metaidRef` rules of one glyph class: the appendix numbers the same two questions about the
/// attribute per class - `layout-20405` and `layout-20406` for a GraphicalObject, `layout-20505`
/// and `layout-20506` for a CompartmentGlyph, `layout-20605`/`layout-20606` for a SpeciesGlyph,
/// `layout-20705`/`layout-20706` for a ReactionGlyph, `layout-20805`/`layout-20806` for a
/// GeneralGlyph, `layout-20905`/`layout-20906` for a TextGlyph, `layout-21005`/`layout-21006` for
/// a SpeciesReferenceGlyph and `layout-21105`/`layout-21106` for a ReferenceGlyph - so the checks
/// live here once and the ids travel with the caller: a report lands under the rule whose text
/// names the class.
///
/// Both checks read the raw attribute value. A value that is not even a lexically valid `IDREF`
/// cannot be the `metaid` of an existing element either, so both rules are violated at once, and
/// the suite's expectation files list both reports for such a value (`layout-20505-fail-01-01`
/// lists `layout-20505` and `layout-20506` alike). The syntax rule is the reason a `metaidRef`
/// value is checked against the XML `ID` lexical space at all: the two datatypes share it, and the
/// core rule `10309` that would otherwise be used describes the `metaid` attribute of an SBML
/// object, not this reference.
pub(crate) fn apply_metaid_ref_rules<T: SBase>(
    metaid_ref: &OptionalSbmlProperty<MetaId>,
    syntax_rule: &'static str,
    existence_rule: &'static str,
    element: &T,
    issues: &mut Vec<SbmlIssue>,
) {
    let Some(raw) = metaid_ref.get_raw() else {
        return;
    };
    if !matches_xml_id_pattern(Some(raw.as_str())) {
        let message = format!(
            "The [metaidRef] attribute value ('{raw}') does not conform to the syntax of the IDREF data type."
        );
        issues.push(SbmlIssue::new(syntax_rule, element.xml_element(), message));
    }
    if element
        .find_element_by_attribute("metaid", raw.as_str())
        .is_none()
    {
        let message = "Attribute [metaidRef] does not refer to an existing element!";
        issues.push(SbmlIssue::new(
            existence_rule,
            element.xml_element(),
            message,
        ));
    }
}

/// The SIdRef-syntax rule of one glyph's reference attribute: the appendix types each class's
/// reference with a rule of its own (`layout-20507` for a CompartmentGlyph's `compartment`,
/// `layout-20607` for a SpeciesGlyph's `species`, `layout-20707` for a ReactionGlyph's `reaction`,
/// `layout-20807` for a GeneralGlyph's `reference`, `layout-20907` for a TextGlyph's
/// `originOfText` and `layout-20910` for its `graphicalObject`, `layout-21007` for a
/// SpeciesReferenceGlyph's `speciesReference` and `layout-21010` for its `speciesGlyph`, and
/// `layout-21107` for a ReferenceGlyph's `reference` and `layout-21110` for its `glyph`), and the
/// value must conform to the `SId` lexical space those rules demand.
///
/// The raw value is checked, so an identifier that is not lexically valid is reported under the
/// class's own rule instead of the core rule `10310` (which describes an `id` attribute) or
/// silently reading as "no reference".
pub(crate) fn apply_sid_ref_syntax<T: SBase>(
    raw: &str,
    rule: &'static str,
    attribute: &str,
    element: &T,
    issues: &mut Vec<SbmlIssue>,
) {
    if !matches_sid_pattern(Some(raw)) {
        let message = format!(
            "The [{attribute}] attribute value ('{raw}') does not conform to the syntax of the SId data type."
        );
        issues.push(SbmlIssue::new(rule, element.xml_element(), message));
    }
}

/// ### Rules 20509, 20609, 20709 and 21009
/// If both the `metaidRef` attribute and the class's SId reference attribute are specified, they
/// have to reference the same specific element of the model.
///
/// `element` is what the SId reference names when it names something, and `metaid_ref` the typed
/// value of `metaidRef`. The caller only asks the question when both attributes hold values the
/// crate can read, because the rule compares two elements and a value that is not a readable
/// identifier names none - the class's syntax and existence rules have already reported it. The
/// comparison is the `metaid` of the one element against the `metaidRef` value: the element that
/// carries the referenced `metaid` is the referenced element, so the two references agree exactly
/// when the SId-referenced element's own `metaid` is the `metaidRef` value.
pub fn apply_rule_20509<T: SBase>(
    element: &Option<T>,
    metaid_ref: &MetaId,
    rule: &'static str,
    sid_attribute: &str,
    xml_element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
) {
    if let Some(element) = element {
        if element.meta_id().get().as_ref() == Some(metaid_ref) {
            return;
        }
    }
    let message = format!(
        "The attributes [metaidRef] and [{sid_attribute}] do not reference the same element!"
    );
    issues.push(SbmlIssue::new(rule, xml_element, message))
}

/// ### Rules 20809, 20909 and 21109
/// Same principle as in the rules `apply_rule_20509` answers, asked the way the classes whose
/// reference names no particular element type need it asked: neither the `reference` of a
/// GeneralGlyph, nor the `originOfText` of a TextGlyph, nor the `reference` of a ReferenceGlyph
/// names a class, so the two referenced elements are looked up independently and compared.
pub fn apply_rule_20809<T: SBase>(
    element: &T,
    metaid_ref: &MetaId,
    sid_ref: &SId,
    rule: &'static str,
    sid_attribute: &str,
    issues: &mut Vec<SbmlIssue>,
) {
    let found_mid = element.find_element_by_meta_id(metaid_ref);
    let found_sid = element.find_element_by_sid(sid_ref);

    if found_mid.is_some() && found_sid.is_some() && found_mid != found_sid {
        let message = format!(
            "The attributes [metaidRef] and [{sid_attribute}] do not reference the same element!"
        );
        issues.push(SbmlIssue::new(rule, element.xml_element(), message))
    }
}
