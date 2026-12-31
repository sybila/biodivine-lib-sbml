use crate::cancellation::CancellationCheck;
use crate::constants::version::{document_level_version, LevelVersion};
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::sbo::{self, SboSubject};
use crate::core::validation::{
    apply_rule_10311, apply_rule_10313, compartment, event, reference_rules, species,
    undeclared_units, uniqueness, validate_list_of_objects, SbmlValidable,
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
        // Rule 10701: the sboTerm of the model, derived from the branch the
        // document's Level 3 version states (see `core::validation::sbo`).
        sbo::check_sbo_branch(self, SboSubject::Model, "10701", issues);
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

        // The container rules of the model: the order of the subelements (20202, Level 2), the
        // empty-list rule (20203) and the compartment implication of a species (20204).
        self.apply_rule_20202(issues);
        self.apply_rule_20203(issues);
        self.apply_rule_20204(issues);

        // The undeclared-unit family of the model: the four compartment rules (20511, 20512,
        // 20513, 20518), the species rule (20616), the parameter rule (20702) and, in Level 3
        // Version 2, the local-parameter rule (21174). Each asks one question - is the unit
        // attribute of the object written, and is the model-level attribute of the same kind
        // written - and reads the typed lists of the model in one pass.
        undeclared_units::apply_rules(self, issues, check)?;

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
        // The Level 2 compartment family (`20501` to `20506`, `20510`): the spatialDimensions-0
        // implications and the `outside`/`compartmentType` references. The function gates itself
        // to Level 2 and, per rule, to the versions whose text states it.
        compartment::apply_level_2_compartment_rules(self, issues);
        // The Level 2 species family (`20602` to `20607`, `20612`, `20613`): the
        // spatialSizeUnits and zero-dimensional implications and the speciesType references.
        // The function gates itself to Level 2 and, per rule, to the versions whose text
        // states it.
        species::apply_level_2_species_rules(self, issues);
        // Rule 21204 (Level 2 Versions 1 and 2): the events' timeUnits, with one unit resolver
        // for the model.
        event::apply_rule_21204(self, issues);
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
        // The two Level 2 type classes whose identifiers rule `10301` names: the core
        // `listOfCompartmentTypes` and `listOfSpeciesTypes` containers (the typed view above is
        // the multi package's species-type list, and the crate carries no typed class for the
        // core Level 2 ones), so the walk reads them as elements and runs the SBase checks of
        // every object it finds under them - the identifier uniqueness of `10301` among them,
        // whose Level 2 class list names the two classes. Level 3 keeps the reports it has: the
        // walk is the Level 2 reading, and the L3 class lists do not name these tags.
        //
        // The same walk runs the SBO branch rules of the two classes (`10714`, `10715`): the
        // table of `core::validation::sbo` carries their Level 2 rows (Version 3 states the
        // participant-physical-type branch, Versions 4 and 5 the material-entity one; Version 2
        // states no numbered rule and the table carries no row, so the check stays silent there).
        if document_level_version(self.xml_element()).is_some_and(|version| version.level() == 2) {
            for list_name in ["listOfCompartmentTypes", "listOfSpeciesTypes"] {
                if let Some(list) = self.xml_element().core_child(list_name) {
                    // A list wrapper is the one SBase view an arbitrary element has; it reads
                    // properties, not items, so the container's own checks are all it runs.
                    let container = crate::xml::XmlList::<XmlElement>::from(list.clone());
                    validate_sbase(&container, issues, identifiers, meta_ids);
                    for child in list.child_elements().into_iter().filter(|child| {
                        crate::constants::namespaces::is_core_namespace(&child.namespace_url())
                    }) {
                        let item = crate::xml::XmlList::<XmlElement>::from(child.clone());
                        validate_sbase(&item, issues, identifiers, meta_ids);
                        if list_name == "listOfCompartmentTypes" {
                            sbo::check_sbo_branch(
                                &item,
                                SboSubject::CompartmentType,
                                "10714",
                                issues,
                            );
                        } else {
                            sbo::check_sbo_branch(&item, SboSubject::SpeciesType, "10715", issues);
                        }
                    }
                }
            }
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

/// The twelve container elements rule `20203` names, by the level the document is read as.
///
/// The rule text states the ten Level 3 containers; the Level 2 texts add `listOfCompartmentTypes`
/// and `listOfSpeciesTypes`, which the Level 3 specification removed with the two classes.
fn containers_of_rule_20203(version: LevelVersion) -> Option<&'static [&'static str]> {
    Some(match version {
        LevelVersion::L3V1 => &[
            "listOfFunctionDefinitions",
            "listOfUnitDefinitions",
            "listOfCompartments",
            "listOfSpecies",
            "listOfParameters",
            "listOfInitialAssignments",
            "listOfRules",
            "listOfConstraints",
            "listOfReactions",
            "listOfEvents",
        ],
        LevelVersion::L2V2 | LevelVersion::L2V3 | LevelVersion::L2V4 | LevelVersion::L2V5 => &[
            "listOfFunctionDefinitions",
            "listOfUnitDefinitions",
            "listOfCompartmentTypes",
            "listOfSpeciesTypes",
            "listOfCompartments",
            "listOfSpecies",
            "listOfParameters",
            "listOfInitialAssignments",
            "listOfRules",
            "listOfConstraints",
            "listOfReactions",
            "listOfEvents",
        ],
        // The Level 2 Version 1 list is the eight-container one: the type containers, the
        // initial assignments and the constraints arrive with Version 2 (the Version 1
        // specification has none of them - the delta of the child tables says so, and an empty
        // one in a Version 1 document is an element the content model does not permit, which the
        // type check reports), and the Version 1 prose states the requirement through its
        // `[1..*]` notation, which the suite's Version 1 documents pin. The Level 3 Version 2 text
        // withdrew the rule, and a document the crate cannot resolve states nothing.
        LevelVersion::L2V1 => &[
            "listOfFunctionDefinitions",
            "listOfUnitDefinitions",
            "listOfCompartments",
            "listOfSpecies",
            "listOfParameters",
            "listOfRules",
            "listOfReactions",
            "listOfEvents",
        ],
        LevelVersion::L3V2 => return None,
    })
}

impl Model {
    /// ### Rule 20202
    /// The order of the subelements within a [Model] instance must follow the prescribed order of
    /// its container elements, each of them optional. The rule is stated by Level 2 Versions 2 to
    /// 5; the Version 1 prose shows a skeleton order but states no requirement, and the suite's
    /// Version 1 document of the rule is a known difference (W9.2). Level 3 states no order rule
    /// (the schema carries the order), and the check is silent there.
    ///
    /// Only the container elements of the rule take part: a package child of the model, or a
    /// child in another namespace, is not one of the listed subelements and its position is
    /// nobody's business here. A container that appears twice is the type check's document (its
    /// "each allowed child appears at most once" half), and the second appearance neither reports
    /// nor moves the order (task brief 3.5). The report sits on the misplaced element, one per
    /// element the prescribed order places after an element that precedes it.
    fn apply_rule_20202(&self, issues: &mut Vec<SbmlIssue>) {
        let Some(version) = document_level_version(self.xml_element()) else {
            return;
        };
        if version.level() != 2 || version == LevelVersion::L2V1 {
            return;
        }
        // The twelve containers of the Version 2 text, in the order it states them (the type
        // containers are in the list from Version 2 on, like the container rule's own list).
        const ORDER: &[&str] = &[
            "listOfFunctionDefinitions",
            "listOfUnitDefinitions",
            "listOfCompartmentTypes",
            "listOfSpeciesTypes",
            "listOfCompartments",
            "listOfSpecies",
            "listOfParameters",
            "listOfInitialAssignments",
            "listOfRules",
            "listOfConstraints",
            "listOfReactions",
            "listOfEvents",
        ];
        let xml_element = self.xml_element();
        let own_namespace = xml_element.namespace_url();
        let mut seen: HashSet<String> = HashSet::new();
        let mut furthest: Option<usize> = None;
        for child in xml_element.child_elements() {
            if child.namespace_url() != own_namespace {
                continue;
            }
            let tag = child.tag_name();
            let Some(position) = ORDER.iter().position(|it| *it == tag.as_str()) else {
                continue;
            };
            if !seen.insert(tag.to_string()) {
                continue;
            }
            if furthest.is_some_and(|furthest| position < furthest) {
                let message = format!(
                    "The <{tag}> element of the <model> appears after an element whose container \
                     the prescribed order places after it: the subelements of the model must follow \
                     the order listOfFunctionDefinitions, listOfUnitDefinitions, \
                     listOfCompartmentTypes, listOfSpeciesTypes, listOfCompartments, \
                     listOfSpecies, listOfParameters, listOfInitialAssignments, listOfRules, \
                     listOfConstraints, listOfReactions, listOfEvents."
                );
                issues.push(SbmlIssue::new("20202", &child, &message));
            }
            furthest = Some(furthest.map(|it| it.max(position)).unwrap_or(position));
        }
    }

    /// ### Rule 20203
    /// The `listOf_` container elements of a [Model] are optional, but if present, they must not
    /// be empty. The rule is stated by Level 3 Version 1 and by Level 2 Versions 2 to 5; the
    /// Level 3 Version 2 text withdrew it, and the suite's Version 2 pass document
    /// (`20203-pass-00-01-l3v2`) is an empty `listOfUnitDefinitions` that must not report.
    ///
    /// A container is *empty* when the element carries no child element at all: a list whose
    /// children are all elements the content model does not permit is reported by the type check
    /// as unknown children, and reading those children as filling the container reports the empty
    /// list a second time (task brief 3.5). The report sits on the model element, as the suite's
    /// document states it, one per empty container.
    fn apply_rule_20203(&self, issues: &mut Vec<SbmlIssue>) {
        let Some(version) = document_level_version(self.xml_element()) else {
            return;
        };
        let Some(containers) = containers_of_rule_20203(version) else {
            return;
        };
        let xml_element = self.xml_element();
        for container in containers {
            if let Some(list) = xml_element.core_child(container) {
                if list.child_elements().is_empty() {
                    let message = format!(
                        "The <{container}> container of the model is present but empty: the \
                         listOf_ containers of a model are optional, but if present, they must \
                         not be empty."
                    );
                    issues.push(SbmlIssue::new("20203", xml_element, message));
                }
            }
        }
    }

    /// ### Rule 20204
    /// If a model defines any [Species](crate::core::Species) object, then the model must also
    /// define at least one [Compartment](crate::core::Compartment) object: the `compartment`
    /// attribute of a species is not optional, so a model of species without a compartment
    /// cannot be read. The text is stated in every level the crate reads from Version 2 on, and
    /// the report sits on the model element. A species list whose children are all elements the
    /// content model does not permit defines no species the rule can mean, and the type check
    /// reports those children (task brief 3.5); the same reading applies to the compartment list.
    fn apply_rule_20204(&self, issues: &mut Vec<SbmlIssue>) {
        if document_level_version(self.xml_element()) == Some(LevelVersion::L2V1) {
            return;
        }
        let xml_element = self.xml_element();
        let defines = |container: &str| {
            xml_element
                .core_child(container)
                .is_some_and(|list| !list.child_elements().is_empty())
        };
        if defines("listOfSpecies") && !defines("listOfCompartments") {
            let message = "The model defines species but no compartment: the compartment \
                 attribute of a species is not optional, so a model of species must define at \
                 least one compartment."
                .to_string();
            issues.push(SbmlIssue::new("20204", xml_element, message));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::test_support::rules_of;

    /// A Level 3 document of the given version whose `<model>` carries `body`.
    fn document(version: &str, body: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="{version}">
  <model>{body}</model>
</sbml>"#
        )
    }

    /// Rule 20203: an empty `listOf_` container of the model is the fault at Level 3 Version 1;
    /// the same model is fine when the container carries an element, and the Version 2 text
    /// withdrew the rule (the suite's `20203-pass-00-01-l3v2` is exactly the empty container).
    #[test]
    fn a_model_container_is_not_empty_when_present() {
        let breaking = document("1", r#"<listOfUnitDefinitions></listOfUnitDefinitions>"#);
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("20203"),
            "the document breaks 20203: {rules:?}"
        );

        let fine = document(
            "1",
            r#"<listOfUnitDefinitions>
                 <unitDefinition id="x"><listOfUnits><unit kind="mole" exponent="1" scale="0" multiplier="1"/></listOfUnits></unitDefinition>
               </listOfUnitDefinitions>"#,
        );
        let rules = rules_of(&fine);
        assert!(
            !rules.contains("20203"),
            "a filled container is fine: {rules:?}"
        );

        let version_2 = document("2", r#"<listOfUnitDefinitions></listOfUnitDefinitions>"#);
        let rules = rules_of(&version_2);
        assert!(
            !rules.contains("20203"),
            "Version 2 withdrew the rule: {rules:?}"
        );
    }

    /// Rule 20203 at Level 2 Version 1 reads the Version 1 containers: an empty `listOfRules`
    /// reports, and an empty `listOfConstraints` - a Version 2 container the type check reports
    /// in a Version 1 document - does not report again.
    #[test]
    fn the_level_2_version_1_containers_are_its_own() {
        let document = |body: &str| {
            format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level2" level="2" version="1"><model>{body}</model></sbml>"#
            )
        };
        let rules = rules_of(&document("<listOfRules/>"));
        assert!(rules.contains("20203"), "an empty list of rules: {rules:?}");
        let rules = rules_of(&document("<listOfConstraints/>"));
        assert!(
            !rules.contains("20203"),
            "Version 1 has no list of constraints: {rules:?}"
        );
    }

    /// Rule 20204: a model of species without a compartment is the fault. The fault is inherent:
    /// a species of such a model names a compartment the model does not define, so rule 20601
    /// reports as well - the suite has no fail document of 20204 precisely because the two rules
    /// come as a pair.
    #[test]
    fn a_model_of_species_defines_a_compartment() {
        let species = r#"<listOfSpecies>
          <species id="s" compartment="c" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/>
        </listOfSpecies>"#;
        let breaking = document("1", species);
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("20204"),
            "the document breaks 20204: {rules:?}"
        );

        let fine = document(
            "1",
            &format!(
                r#"<listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>{species}"#
            ),
        );
        let rules = rules_of(&fine);
        assert!(
            !rules.contains("20204"),
            "the compartment is defined: {rules:?}"
        );

        // A model without species states no such implication, even without a compartment.
        let no_species = document("1", "");
        let rules = rules_of(&no_species);
        assert!(
            !rules.contains("20204"),
            "no species, no implication: {rules:?}"
        );
    }
}

/// The Level 2 documents of the order rule (20202): the suite's versions state it from Version 2
/// on, the Version 1 prose states no order requirement (its skeleton shows one), and Level 3
/// states no order rule at all.
#[cfg(test)]
mod order_tests {
    use crate::Sbml;

    /// The specification rules `document` reports, without the library's own diagnostics (the
    /// Level 2 documents carry the `partially-checked-level` lint).
    fn spec_rules(document: &str) -> Vec<String> {
        let sbml = Sbml::read_str(document).expect("the test document is well-formed XML");
        sbml.validate()
            .expect("validation runs")
            .iter()
            .map(|issue| issue.rule().to_string())
            .filter(|id| {
                crate::validation::RuleSet::CORE
                    .get(id)
                    .map(|rule| rule.kind != crate::validation::RuleKind::LibraryLint)
                    .unwrap_or(true)
            })
            .collect()
    }

    /// A Level 2 document of the given version whose model body is `body`.
    fn l2(version: &str, body: &str) -> String {
        let namespace = if version == "1" {
            "http://www.sbml.org/sbml/level2".to_string()
        } else {
            format!("http://www.sbml.org/sbml/level2/version{version}")
        };
        format!(
            r#"<sbml xmlns="{namespace}" level="2" version="{version}"><model>{body}</model></sbml>"#
        )
    }

    /// Rule 20202: the order of the model's containers, from Version 2 on.
    #[test]
    fn the_order_of_the_model_subelements_is_reported_when_broken() {
        for version in ["2", "3", "4", "5"] {
            // The suite's shape: the species list before the compartment list.
            let breaking = l2(
                version,
                r#"<listOfSpecies><species id="s" compartment="c" initialConcentration="1" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/></listOfSpecies><listOfCompartments><compartment id="c" size="1"/></listOfCompartments>"#,
            );
            assert_eq!(
                spec_rules(&breaking),
                vec!["20202".to_string()],
                "L2V{version}: the breaking document reports only 20202"
            );
            // The prescribed order: silent.
            let passing = l2(
                version,
                r#"<listOfCompartments><compartment id="c" size="1"/></listOfCompartments><listOfSpecies><species id="s" compartment="c" initialConcentration="1" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/></listOfSpecies>"#,
            );
            assert_eq!(
                spec_rules(&passing),
                Vec::<String>::new(),
                "L2V{version}: the prescribed order is silent"
            );
            // Two misplaced containers: two reports, one per element (the species list before
            // the compartment list, and the parameter list after a rule).
            let two_faults = l2(
                version,
                r#"<listOfSpecies><species id="s" compartment="c" initialConcentration="1" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/></listOfSpecies><listOfCompartments><compartment id="c" size="1"/></listOfCompartments><listOfRules><assignmentRule variable="p"><math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math></assignmentRule></listOfRules><listOfParameters><parameter id="p" value="1" constant="false"/></listOfParameters>"#,
            );
            assert_eq!(
                spec_rules(&two_faults),
                vec!["20202".to_string(), "20202".to_string()],
                "L2V{version}: the two misplaced containers report twice"
            );
            // A notes element between containers is not a container of the rule: silent.
            let with_notes = l2(
                version,
                r#"<listOfCompartments><compartment id="c" size="1"/></listOfCompartments><notes><p xmlns="http://www.w3.org/1999/xhtml">hi</p></notes><listOfSpecies><species id="s" compartment="c" initialConcentration="1" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/></listOfSpecies>"#,
            );
            assert_eq!(
                spec_rules(&with_notes),
                Vec::<String>::new(),
                "L2V{version}: a notes element does not break the order"
            );
        }
        // Version 1: silent (the prose states no order requirement; the suite's Version 1
        // document is a known difference).
        let version_1 = l2(
            "1",
            "<listOfSpecies><species id=\"s\" compartment=\"c\" initialConcentration=\"1\" \
             hasOnlySubstanceUnits=\"false\" boundaryCondition=\"false\" constant=\"false\"/></listOfSpecies>\
             <listOfCompartments><compartment id=\"c\" size=\"1\"/></listOfCompartments>",
        );
        assert_eq!(
            spec_rules(&version_1),
            Vec::<String>::new(),
            "L2V1: the rule is stated from Version 2 on"
        );
        // Level 3: silent (no order rule is stated there).
        let level_3 = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1">
  <model>
    <listOfSpecies><species id="s" compartment="c" initialConcentration="1" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/></listOfSpecies>
    <listOfCompartments><compartment id="c" size="1"/></listOfCompartments>
  </model>
</sbml>"#;
        let rules = spec_rules(level_3);
        assert!(
            !rules.contains(&"20202".to_string()),
            "Level 3 states no order rule: {rules:?}"
        );
    }
}
