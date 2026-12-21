use crate::cancellation::CancellationCheck;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::sbo::{self, SboSubject};
use crate::core::validation::{
    apply_rule_10311, apply_rule_10313, reference_rules, validate_list_of_objects, SbmlValidable,
};
use crate::core::{MetaId, Model, SId, Species};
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

// ---------------------------------------------------------------------------------------------
// The Level 2 species family: 20602 to 20607 and 20612 to 20613 (W9.4)
// ---------------------------------------------------------------------------------------------

/// The Level 2 rules of the species, run once per model.
///
/// The family is stated by the Level 2 appendices, and each rule runs only at the versions whose
/// text states it:
///
///  * `20602`, `20603`, `20605` to `20607`: the Version 5 text states them at Version 2 alone
///    and withdraws them from Version 3 on - the `spatialSizeUnits` attribute does not exist
///    from Version 3 (the content model removes it, and the type check owns a document that
///    writes it there) - and the suite's Version 1 documents of the rule directories expect the
///    reports without a caveat, so the check runs at Version 1 too (the W9.1 reading of the
///    Version 1 documents, as for the compartment family);
///  * `20604`: every Version states it (the suite has a fail document at each of the five);
///  * `20612`, `20613`: Version 2 on (the `speciesType` attribute and the `listOfSpeciesTypes`
///    container do not exist at Version 1).
///
/// The spatialDimensions the rules read is the *effective* value: the written attribute, or the
/// default of 3 the Level 2 specification states for every version where it is absent (the
/// reference implementation reads it the same way - an experiment over a compartment without the
/// attribute reports `20607` over a one-dimensional `spatialSizeUnits`). A written value the
/// type check reports keeps the species silent (brief 3.4), and so does a dangling `compartment`
/// reference (`20601` reports that shape, brief 3.5); the reference resolution uses the map the
/// pass collects from the model's own list, never `find_element_by_attribute`.
///
/// `20613` compares the written `compartment` and `speciesType` values of the species: the
/// condition (i) of the text asks for a compartment that exists, so a species whose `compartment`
/// names no compartment stays out of the comparison, and the `speciesType` value need not name an
/// existing `SpeciesType` (the reference implementation reports a collision of two dangling
/// values; `20612` reports the dangling value itself, and the two rules read different facts -
/// brief 3.5 leaves the collision to `20613`). A collision reports once per species that
/// duplicates an earlier one, the reading the suite's counts and the reference implementation
/// pin (two species of one type report once, four report three times).
pub(crate) fn apply_level_2_species_rules(model: &Model, issues: &mut Vec<SbmlIssue>) {
    use crate::constants::version::{document_level_version, LevelVersion};
    use crate::core::validation::declared_units::{l2_attribute_verdict, Verdict};
    use crate::core::validation::units::{UnitResolver, EXPONENT_ABSOLUTE_TOLERANCE};
    use std::collections::HashMap;

    let Some(version) = document_level_version(model.xml_element()) else {
        return;
    };
    if version.level() != 2 {
        return;
    }
    let at_least_v2 = version != LevelVersion::L2V1;
    // The versions whose text states the spatialSizeUnits rules: the attribute exists at
    // Versions 1 and 2 alone, and the suite's Version 1 documents expect the reports there.
    let spatial = version == LevelVersion::L2V1 || version == LevelVersion::L2V2;

    // One fact per compartment, first id of a duplicated identifier winning (10301 reports the
    // duplicate): the effective spatialDimensions, or `None` where the written value is one the
    // type check reports. The map is the model's set of compartments for the reference reads
    // (20613's condition (i), and the silence over a dangling compartment reference).
    let mut compartment_sd: HashMap<String, Option<f64>> = HashMap::new();
    if let Some(compartments) = model.compartments().get() {
        for compartment in compartments.as_vec() {
            let Ok(Some(id)) = XmlProperty::get_checked(&compartment.id()) else {
                continue;
            };
            if compartment_sd.contains_key(id.as_str()) {
                continue;
            }
            let sd = match XmlProperty::get_checked(&compartment.spatial_dimensions()) {
                Ok(Some(value)) => Some(value),
                // The default of every Level 2 version (the zero_dimensional helper of the
                // compartment family reads the same default).
                Ok(None) => Some(3.0),
                Err(_) => None,
            };
            compartment_sd.insert(id.as_str().to_string(), sd);
        }
    }

    // The identifiers of the model's SpeciesTypes, from the container the core owns (the typed
    // accessor reads the multi package's list; the same shape the compartment family uses for
    // listOfCompartmentTypes).
    let species_type_ids: HashSet<String> = if at_least_v2 {
        model
            .xml_element()
            .core_child("listOfSpeciesTypes")
            .map(|list| {
                list.child_elements()
                    .into_iter()
                    .filter(|child| {
                        crate::constants::namespaces::is_core_namespace(&child.namespace_url())
                    })
                    .filter_map(|child| child.get_attribute("id"))
                    .collect()
            })
            .unwrap_or_default()
    } else {
        HashSet::new()
    };

    // The resolver the spatialSizeUnits checks read through, built once for the model.
    let resolver = spatial.then(|| UnitResolver::of_model(model));

    let Some(list) = model.species().get() else {
        return;
    };
    // The (compartment, speciesType) pairs 20613 has seen, in document order.
    let mut seen_pairs: HashSet<(String, String)> = HashSet::new();

    for species in list.as_vec() {
        let element = species.xml_element();
        let written_id = XmlProperty::get_checked(&species.id()).ok().flatten();
        let id_label = written_id
            .as_ref()
            .map(|id| id.as_str().to_string())
            .unwrap_or_else(|| "?".to_string());
        let compartment = XmlProperty::get_checked(&species.compartment())
            .ok()
            .flatten();
        let spatial_units = spatial
            .then(|| element.get_attribute("spatialSizeUnits"))
            .flatten();

        // 20602: a species with hasOnlySubstanceUnits true must not set spatialSizeUnits.
        if spatial {
            let has_only = XmlProperty::get_checked(&species.has_only_substance_units())
                .ok()
                .flatten();
            if has_only == Some(true) {
                if let Some(units) = &spatial_units {
                    let message = format!(
                        "The <species> ('{id_label}') sets hasOnlySubstanceUnits to true and \
                         sets spatialSizeUnits to '{units}': a species that carries only a \
                         substance must not carry spatial size units."
                    );
                    issues.push(SbmlIssue::new("20602", element, &message));
                }
            }
        }

        // The effective spatialDimensions of the compartment: `None` over a dangling reference
        // (20601 reports it) and over a written value the type check reports.
        let sd = compartment
            .as_ref()
            .and_then(|id| compartment_sd.get(id.as_str()))
            .and_then(|written| written.as_ref())
            .copied();
        if let Some(sd) = sd {
            let zero = (sd - 0.0).abs() <= EXPONENT_ABSOLUTE_TOLERANCE;
            if zero {
                // 20603: no spatialSizeUnits in a zero-dimensional compartment.
                if spatial_units.is_some() {
                    let message = format!(
                        "The <species> ('{id_label}') is located in a <compartment> whose \
                         spatialDimensions is 0 and sets spatialSizeUnits: a compartment with \
                         no dimensions has no size whose units to set."
                    );
                    issues.push(SbmlIssue::new("20603", element, &message));
                }
                // 20604: no initialConcentration in a zero-dimensional compartment. Stated at
                // every Level 2 version (the suite has a fail document at each of the five).
                if XmlProperty::get_checked(&species.initial_concentration())
                    .ok()
                    .flatten()
                    .is_some()
                {
                    let message = format!(
                        "The <species> ('{id_label}') is located in a <compartment> whose \
                         spatialDimensions is 0 and sets initialConcentration: a compartment \
                         with no dimensions has no volume to concentrate into."
                    );
                    issues.push(SbmlIssue::new("20604", element, &message));
                }
            } else if spatial {
                // 20605 to 20607: the units of the spatial size of a one-, two- or
                // three-dimensional compartment. The rule ids are literals at the issue
                // constructor, one per dimension.
                if let (Some(units), Some(resolver)) = (&spatial_units, resolver.as_ref()) {
                    if (sd - 1.0).abs() <= EXPONENT_ABSOLUTE_TOLERANCE
                        && l2_attribute_verdict(resolver, units, &[("metre", 1.0)])
                            == Verdict::Violation
                    {
                        let message = format!(
                            "The <species> ('{id_label}') is located in a <compartment> \
                                 whose spatialDimensions is 1 and sets spatialSizeUnits to \
                                 '{units}': the value must be 'length', 'metre' or \
                                 'dimensionless', or the identifier of a UnitDefinition derived \
                                 from metre (with an exponent of 1) or dimensionless."
                        );
                        issues.push(SbmlIssue::new("20605", element, &message));
                    } else if (sd - 2.0).abs() <= EXPONENT_ABSOLUTE_TOLERANCE
                        && l2_attribute_verdict(resolver, units, &[("metre", 2.0)])
                            == Verdict::Violation
                    {
                        let message = format!(
                            "The <species> ('{id_label}') is located in a <compartment> \
                                 whose spatialDimensions is 2 and sets spatialSizeUnits to \
                                 '{units}': the value must be 'area' or 'dimensionless', or the \
                                 identifier of a UnitDefinition derived from metre (with an \
                                 exponent of 2) or dimensionless."
                        );
                        issues.push(SbmlIssue::new("20606", element, &message));
                    } else if (sd - 3.0).abs() <= EXPONENT_ABSOLUTE_TOLERANCE
                        && l2_attribute_verdict(resolver, units, &[("litre", 1.0), ("metre", 3.0)])
                            == Verdict::Violation
                    {
                        let message = format!(
                            "The <species> ('{id_label}') is located in a <compartment> \
                                 whose spatialDimensions is 3 and sets spatialSizeUnits to \
                                 '{units}': the value must be 'volume', 'litre' or \
                                 'dimensionless', or the identifier of a UnitDefinition derived \
                                 from litre, metre (with an exponent of 3) or dimensionless."
                        );
                        issues.push(SbmlIssue::new("20607", element, &message));
                    }
                }
            }
        }

        // 20612 and 20613: the speciesType rules, at Version 2 on (the attribute and the
        // container do not exist at Version 1, and a document that writes the attribute there
        // is the type check's document).
        if at_least_v2 {
            if let Some(species_type) = XmlProperty::get_checked(&species.species_type())
                .ok()
                .flatten()
            {
                // 20612: the speciesType must name an existing SpeciesType.
                if !species_type_ids.contains(species_type.as_str()) {
                    let message = format!(
                        "The <species> ('{id_label}') sets its speciesType to '{species_type}': \
                         the value must be the identifier of an existing SpeciesType."
                    );
                    issues.push(SbmlIssue::new("20612", element, &message));
                }
                // 20613: at most one species of a given speciesType per compartment. The
                // condition (i) of the text asks for a compartment that exists.
                if let Some(id) = &compartment {
                    if compartment_sd.contains_key(id.as_str()) {
                        let key = (id.as_str().to_string(), species_type.as_str().to_string());
                        if !seen_pairs.insert(key) {
                            let message = format!(
                                "The <species> ('{id_label}') shares the speciesType \
                                 '{species_type}' with another species of the compartment '{id}': \
                                 a compartment cannot carry more than one species of a given \
                                 speciesType."
                            );
                            issues.push(SbmlIssue::new("20613", element, &message));
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::test_support::rules_of;
    use std::collections::BTreeSet;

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

    /// A Level 2 document of the given version whose model carries `body`. The Version 1
    /// namespace is the one without a version suffix.
    fn l2_document(version: &str, body: &str) -> String {
        let namespace = if version == "1" {
            "http://www.sbml.org/sbml/level2".to_string()
        } else {
            format!("http://www.sbml.org/sbml/level2/version{version}")
        };
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="{namespace}" level="2" version="{version}">
  <model>{body}</model>
</sbml>"#
        )
    }

    /// The species document of one compartment and one species carrying `attributes`.
    fn species_document(version: &str, compartment: &str, attributes: &str) -> String {
        l2_document(
            version,
            &format!(
                r#"<listOfCompartments><compartment id="c" {compartment}/></listOfCompartments>
                   <listOfSpecies><species id="s" compartment="c" {attributes}/></listOfSpecies>"#
            ),
        )
    }

    /// The rule ids `document` reports as a set, the library lints taken out: the
    /// `partially-checked-level` lint fires on every Level 2 document, and the family's tests
    /// pin the specification rules alone.
    fn spec_rules_of(document: &str) -> BTreeSet<String> {
        rules_of(document)
            .into_iter()
            .filter(|it| it.chars().all(|c| c.is_ascii_digit() || c == '-'))
            .collect()
    }

    /// The rule ids `document` reports, in report order (the multiplicities the count tests of
    /// the family need; `rules_of` collapses them).
    fn rule_ids(document: &str) -> Vec<String> {
        use crate::Sbml;
        Sbml::read_str(document)
            .expect("the test document is well-formed XML")
            .validate()
            .expect("validation runs")
            .iter()
            .map(|issue| issue.rule().to_string())
            .filter(|it| it.chars().all(|c| c.is_ascii_digit() || c == '-'))
            .collect()
    }

    /// ### Rules 20602 and 20603
    /// A species with `hasOnlySubstanceUnits="true"` must not set `spatialSizeUnits`, and no
    /// species in a zero-dimensional compartment may set it. Both rules run at Versions 1 and 2
    /// (the attribute exists there, and the suite's Version 1 documents expect the reports).
    #[test]
    fn the_substance_only_and_zero_dimensional_shapes_report() {
        for version in ["1", "2"] {
            // 20602: the two attributes together.
            let breaking = species_document(
                version,
                "",
                r#"hasOnlySubstanceUnits="true" spatialSizeUnits="volume""#,
            );
            assert_eq!(
                spec_rules_of(&breaking),
                BTreeSet::from(["20602".to_string()]),
                "version {version}: substance-only species with spatial size units"
            );
            for fine in [
                r#"hasOnlySubstanceUnits="true""#,
                r#"hasOnlySubstanceUnits="false" spatialSizeUnits="volume""#,
                r#"spatialSizeUnits="volume""#,
            ] {
                let document = species_document(version, "", fine);
                assert!(
                    !spec_rules_of(&document).contains("20602"),
                    "version {version}: {fine} is fine"
                );
            }
            // 20603: spatialSizeUnits in a zero-dimensional compartment.
            let breaking = species_document(
                version,
                r#"spatialDimensions="0""#,
                r#"spatialSizeUnits="volume""#,
            );
            assert_eq!(
                spec_rules_of(&breaking),
                BTreeSet::from(["20603".to_string()]),
                "version {version}: spatial size units in a 0-D compartment"
            );
            let fine = species_document(version, r#"spatialDimensions="0""#, "");
            assert!(
                !spec_rules_of(&fine).contains("20603"),
                "version {version}: no spatial size units is fine"
            );
        }
    }

    /// ### Rule 20604
    /// A species in a zero-dimensional compartment cannot set `initialConcentration`. Every
    /// Level 2 version states the rule (the suite has a fail document at each of the five).
    #[test]
    fn the_zero_dimensional_concentration_reports_at_every_version() {
        for version in ["1", "2", "3", "4", "5"] {
            let breaking = species_document(
                version,
                r#"spatialDimensions="0""#,
                r#"initialConcentration="2.4""#,
            );
            assert_eq!(
                spec_rules_of(&breaking),
                BTreeSet::from(["20604".to_string()]),
                "version {version}: initialConcentration in a 0-D compartment"
            );
            for compartment in [r#"spatialDimensions="0""#, ""] {
                let fine = species_document(version, compartment, r#"initialAmount="1""#);
                assert!(
                    !spec_rules_of(&fine).contains("20604"),
                    "version {version}: initialAmount is fine"
                );
            }
            let fine = species_document(
                version,
                r#"spatialDimensions="3""#,
                r#"initialConcentration="2.4""#,
            );
            assert!(
                !spec_rules_of(&fine).contains("20604"),
                "version {version}: a three-dimensional compartment is fine"
            );
        }
        // Level 3 states no rule of this number.
        let document = document(
            r#"<listOfCompartments><compartment id="c" spatialDimensions="0" constant="true"/></listOfCompartments>
                <listOfSpecies><species id="s" compartment="c" initialConcentration="2.4" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/></listOfSpecies>"#,
        );
        assert!(
            !spec_rules_of(&document).contains("20604"),
            "Level 3 states no rule of this number"
        );
    }

    /// ### Rule 20606, a redefined role identifier
    /// A role identifier the model redefines names the model's definition: at Version 2 `length`
    /// may be redefined as dimensionless, and a dimensionless `spatialSizeUnits` is admitted in a
    /// two-dimensional compartment.
    #[test]
    fn a_redefined_role_identifier_names_its_definition() {
        let body = r#"<listOfUnitDefinitions><unitDefinition id="length"><listOfUnits><unit kind="dimensionless"/></listOfUnits></unitDefinition></listOfUnitDefinitions>
              <listOfCompartments><compartment id="c" spatialDimensions="2"/></listOfCompartments>
              <listOfSpecies><species id="s" compartment="c" spatialSizeUnits="length"/></listOfSpecies>"#;
        let rules = spec_rules_of(&l2_document("2", body));
        assert!(
            !rules.contains("20606"),
            "the redefined length is dimensionless: {rules:?}"
        );
    }

    /// ### Rules 20605 to 20607
    /// The `spatialSizeUnits` of a species in a one-, two- or three-dimensional compartment, and
    /// the dimension the rule enforces (the W9.4 unit algebra: the role identifiers and the
    /// predefined tokens resolve, a definition resolves through its dimensions, a dangling value
    /// is a violation and a present-but-empty definition stays silent - `20409` reports it).
    #[test]
    fn the_spatial_size_units_follow_the_compartment_dimensions() {
        let metre_ud = r#"<listOfUnitDefinitions><unitDefinition id="mm"><listOfUnits><unit kind="metre" exponent="1" scale="-3"/></listOfUnits></unitDefinition></listOfUnitDefinitions>"#;
        for version in ["1", "2"] {
            let with_ud = |attributes: &str| {
                format!(
                    r#"{metre_ud}
                      <listOfCompartments><compartment id="c" spatialDimensions="1"/></listOfCompartments>
                      <listOfSpecies><species id="s" compartment="c" {attributes}/></listOfSpecies>"#
                )
            };
            // 20605: one dimension.
            for breaking in [r#"spatialSizeUnits="area""#, r#"spatialSizeUnits="volume""#] {
                let document = l2_document(version, &with_ud(breaking));
                assert_eq!(
                    spec_rules_of(&document),
                    BTreeSet::from(["20605".to_string()]),
                    "version {version}: {breaking} in a 1-D compartment"
                );
            }
            for fine in [
                r#"spatialSizeUnits="length""#,
                r#"spatialSizeUnits="metre""#,
                r#"spatialSizeUnits="dimensionless""#,
                r#"spatialSizeUnits="mm""#,
            ] {
                let document = l2_document(version, &with_ud(fine));
                assert!(
                    !spec_rules_of(&document).contains("20605"),
                    "version {version}: {fine} is fine"
                );
            }
            // 20606: two dimensions.
            let body = format!(
                r#"{metre_ud}
                  <listOfCompartments><compartment id="c" spatialDimensions="2"/></listOfCompartments>
                  <listOfSpecies><species id="s" compartment="c" spatialSizeUnits="length"/></listOfSpecies>"#
            );
            let document = l2_document(version, &body);
            assert_eq!(
                spec_rules_of(&document),
                BTreeSet::from(["20606".to_string()]),
                "version {version}: length in a 2-D compartment"
            );
            let body = r#"<listOfCompartments><compartment id="c" spatialDimensions="2"/></listOfCompartments>
                  <listOfSpecies><species id="s" compartment="c" spatialSizeUnits="area"/></listOfSpecies>"#
                .to_string();
            assert!(
                !spec_rules_of(&l2_document(version, &body)).contains("20606"),
                "version {version}: area in a 2-D compartment is fine"
            );
            // 20607: three dimensions, and the default of an absent attribute (the reference
            // implementation reads the effective value).
            let body = r#"<listOfCompartments><compartment id="c" spatialDimensions="3"/></listOfCompartments>
                  <listOfSpecies><species id="s" compartment="c" spatialSizeUnits="length"/></listOfSpecies>"#
                .to_string();
            assert_eq!(
                spec_rules_of(&l2_document(version, &body)),
                BTreeSet::from(["20607".to_string()]),
                "version {version}: length in a 3-D compartment"
            );
            let body = r#"<listOfCompartments><compartment id="c"/></listOfCompartments>
                  <listOfSpecies><species id="s" compartment="c" spatialSizeUnits="length"/></listOfSpecies>"#
                .to_string();
            assert_eq!(
                spec_rules_of(&l2_document(version, &body)),
                BTreeSet::from(["20607".to_string()]),
                "version {version}: the absent attribute is the default 3"
            );
            let body = r#"<listOfCompartments><compartment id="c" spatialDimensions="3"/></listOfCompartments>
                  <listOfSpecies><species id="s" compartment="c" spatialSizeUnits="volume"/></listOfSpecies>"#
                .to_string();
            assert!(
                !spec_rules_of(&l2_document(version, &body)).contains("20607"),
                "version {version}: volume in a 3-D compartment is fine"
            );
        }
        // Version 3 withdraws the rules: the attribute is a type-check report there, and the
        // spatial rules stay silent.
        let document = species_document(
            "3",
            r#"spatialDimensions="1""#,
            r#"spatialSizeUnits="area""#,
        );
        let rules = spec_rules_of(&document);
        assert!(
            !rules.contains("20605") && !rules.contains("20606") && !rules.contains("20607"),
            "version 3: the spatial rules are withdrawn ({rules:?})"
        );
    }

    /// ### Rules 20612 and 20613
    /// The `speciesType` reference and the one-species-per-type-per-compartment uniqueness, at
    /// Version 2 on (the attribute and the container do not exist at Version 1).
    #[test]
    fn the_species_type_rules_report_at_version_2_on() {
        for version in ["2", "3", "4", "5"] {
            // 20612: a dangling speciesType.
            let document = l2_document(
                version,
                r#"<listOfSpeciesTypes><speciesType id="gg"/></listOfSpeciesTypes>
                   <listOfCompartments><compartment id="c"/></listOfCompartments>
                   <listOfSpecies><species id="s" compartment="c" speciesType="hh"/></listOfSpecies>"#,
            );
            assert_eq!(
                spec_rules_of(&document),
                BTreeSet::from(["20612".to_string()]),
                "version {version}: a dangling speciesType"
            );
            let document = l2_document(
                version,
                r#"<listOfSpeciesTypes><speciesType id="gg"/></listOfSpeciesTypes>
                   <listOfCompartments><compartment id="c"/></listOfCompartments>
                   <listOfSpecies><species id="s" compartment="c" speciesType="gg"/></listOfSpecies>"#,
            );
            assert!(
                spec_rules_of(&document).is_empty(),
                "version {version}: an existing speciesType is fine"
            );
            // 20613: two species of one type in one compartment report once, three report twice.
            let two = l2_document(
                version,
                r#"<listOfSpeciesTypes><speciesType id="gg"/></listOfSpeciesTypes>
                   <listOfCompartments><compartment id="c"/></listOfCompartments>
                   <listOfSpecies>
                     <species id="s" compartment="c" speciesType="gg"/>
                     <species id="s1" compartment="c" speciesType="gg"/>
                   </listOfSpecies>"#,
            );
            assert_eq!(
                rule_ids(&two).iter().filter(|it| *it == "20613").count(),
                1,
                "version {version}: one collision reports once"
            );
            let three = l2_document(
                version,
                r#"<listOfSpeciesTypes><speciesType id="gg"/></listOfSpeciesTypes>
                   <listOfCompartments><compartment id="c"/></listOfCompartments>
                   <listOfSpecies>
                     <species id="s" compartment="c" speciesType="gg"/>
                     <species id="s1" compartment="c" speciesType="gg"/>
                     <species id="s2" compartment="c" speciesType="gg"/>
                   </listOfSpecies>"#,
            );
            assert_eq!(
                rule_ids(&three).iter().filter(|it| *it == "20613").count(),
                2,
                "version {version}: three species of one type report twice"
            );
            // Different compartments and different types are fine.
            let fine = l2_document(
                version,
                r#"<listOfSpeciesTypes><speciesType id="gg"/><speciesType id="gg1"/></listOfSpeciesTypes>
                   <listOfCompartments><compartment id="c"/><compartment id="d"/></listOfCompartments>
                   <listOfSpecies>
                     <species id="s" compartment="c" speciesType="gg"/>
                     <species id="s1" compartment="d" speciesType="gg"/>
                     <species id="s2" compartment="c" speciesType="gg1"/>
                   </listOfSpecies>"#,
            );
            assert!(
                spec_rules_of(&fine).is_empty(),
                "version {version}: separate compartments and types are fine"
            );
            // A collision of two dangling values reports both rules (the collision is 20613's
            // fact, the dangling value 20612's; the reference implementation reports both).
            let dangling = l2_document(
                version,
                r#"<listOfCompartments><compartment id="c"/></listOfCompartments>
                   <listOfSpecies>
                     <species id="s" compartment="c" speciesType="x"/>
                     <species id="s1" compartment="c" speciesType="x"/>
                   </listOfSpecies>"#,
            );
            assert_eq!(
                spec_rules_of(&dangling),
                BTreeSet::from(["20612".to_string(), "20613".to_string()]),
                "version {version}: the collision reports beside the dangling value"
            );
        }
        // Version 1: the attribute does not exist; a document that writes it is the type
        // check's document, and the species rules stay silent.
        let document = l2_document(
            "1",
            r#"<listOfCompartments><compartment id="c"/></listOfCompartments>
               <listOfSpecies><species id="s" compartment="c" speciesType="hh"/></listOfSpecies>"#,
        );
        let rules = spec_rules_of(&document);
        assert!(
            !rules.contains("20612") && !rules.contains("20613"),
            "version 1: the speciesType rules do not exist ({rules:?})"
        );
    }
}
