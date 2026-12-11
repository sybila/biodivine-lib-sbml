use crate::cancellation::CancellationCheck;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::type_check::{type_check_of_list, type_check_problems, CanTypeCheck};
use crate::core::validation::{
    apply_rule_10311, is_level_3_version_1, validate_list_of_objects, SbmlValidable,
};
use crate::core::{BaseUnit, MetaId, SBase, SId, UnitDefinition};
use crate::xml::{OptionalXmlChild, OptionalXmlProperty, XmlList, XmlProperty, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;
use std::str::FromStr;

impl SbmlValidable for UnitDefinition {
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
        let id = self.id();

        apply_rule_10311("id", id.get_raw(), xml_element, issues);
        self.apply_rule_20401(issues);
        self.apply_rule_20413(issues);

        if let Some(list_of_units) = self.units().get() {
            validate_list_of_objects(&list_of_units, issues, identifiers, meta_ids, check)?;
        }
        Ok(())
    }
}

impl CanTypeCheck for UnitDefinition {
    fn type_check(
        &self,
        issues: &mut Vec<SbmlIssue>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        issues.extend(type_check_problems(self.xml_element()));

        if let Some(list_of_units) = self.units().get() {
            type_check_of_list(&list_of_units, issues, check)?;
        }
        Ok(())
    }
}

impl UnitDefinition {
    /// ### Rule 20401
    /// The value of the attribute *id* in a [UnitDefinition] must not be identical to any unit
    /// predefined in SBML; that is, it must not name a [BaseUnit]. (The Version 1 text opens with
    /// a sentence that requires the id to be a `UnitSId` as well, which rule 10311 reports.) The
    /// half about the predefined units is the same in Level 3 Version 1 and Version 2, so the
    /// check asks no version.
    pub(crate) fn apply_rule_20401(&self, issues: &mut Vec<SbmlIssue>) {
        // An id that is absent or is not an SId is reported by rule 10311 and by the attribute
        // checks of the element, so this check sees an id only through its parsed form.
        let Some(id) = self.id().get() else {
            return;
        };
        if BaseUnit::from_str(id.as_str()).is_ok() {
            let message = format!(
                "The identifier ('{id}') of <unitDefinition> is a unit predefined in SBML. \
                 A <unitDefinition> id must not be the name of a base unit."
            );
            issues.push(SbmlIssue::new("20401", self, message));
        }
    }

    /// ### Rule 20413
    /// The *listOfUnits* container of a [UnitDefinition] is optional, but if present, it must not
    /// be empty. The specification removed this rule in Level 3 Version 2, where an empty list is
    /// legal, so the check asks the document's version first: a Version 2 document is not checked
    /// against a rule its specification no longer states.
    pub(crate) fn apply_rule_20413(&self, issues: &mut Vec<SbmlIssue>) {
        if !is_level_3_version_1(self.xml_element()) {
            return;
        }
        let Some(list_of_units) = self.units().get() else {
            return;
        };
        if list_of_units.is_empty() {
            let message = "The <listOfUnits> of <unitDefinition> is present but empty. \
                In a Level 3 Version 1 document it must contain at least one <unit> element."
                .to_string();
            issues.push(SbmlIssue::new("20413", &list_of_units, message));
        }
    }

    pub(crate) fn apply_rule_10302(
        list_of_unit_definitions: &XmlList<UnitDefinition>,
        issues: &mut Vec<SbmlIssue>,
    ) {
        let mut identifiers: HashSet<SId> = HashSet::new();

        for unit_definition in list_of_unit_definitions.iter() {
            let Some(id) = unit_definition.id().get() else {
                continue;
            };

            if identifiers.contains(&id) {
                let message = format!("The identifier ('{id}') of <unitDefinition> is already present in the <listOfUnitDefinitions>.");
                issues.push(SbmlIssue::new("10302", &unit_definition, message));
            } else {
                identifiers.insert(id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::Sbml;

    /// The rules of a document, as a sorted set.
    fn rules_of(document: &str) -> Vec<String> {
        let mut rules = Sbml::read_str(document)
            .expect("the test document is well-formed XML")
            .validate()
            .expect("validation cannot be cancelled")
            .into_iter()
            .map(|issue| issue.rule().to_string())
            .collect::<Vec<_>>();
        rules.sort();
        rules
    }

    /// A Level 3 document of the given version whose model carries one `<unitDefinition>`.
    ///
    /// The namespace is the one the specification of that version defines, which is also the shape
    /// of the corpus's `l3v1` documents: the suite ships them in the Version 1 namespace with
    /// `version="1"`, and the object model resolves both namespaces.
    fn document_with_unit_definition(version: &str, unit_definition: &str) -> String {
        let namespace = match version {
            "1" => "http://www.sbml.org/sbml/level3/version1/core",
            _ => "http://www.sbml.org/sbml/level3/version2/core",
        };
        format!(
            r#"<sbml xmlns="{namespace}" level="3" version="{version}">
                 <model>
                   <listOfUnitDefinitions>{unit_definition}</listOfUnitDefinitions>
                 </model>
               </sbml>"#
        )
    }

    /// ### Rule 20401
    /// A `<unitDefinition>` that names a predefined unit reports the rule, in a Version 1 document
    /// and in a Version 2 one alike: the rule text is the same in both specifications.
    #[test]
    fn a_predefined_unit_name_is_reported_as_a_unit_definition_id() {
        for version in ["1", "2"] {
            let litre = document_with_unit_definition(
                version,
                r#"<unitDefinition id="litre"><listOfUnits>
                     <unit kind="second" exponent="1" scale="0" multiplier="1"/>
                   </listOfUnits></unitDefinition>"#,
            );
            assert_eq!(
                rules_of(&litre),
                vec!["20401".to_string()],
                "version {version}: the id names the base unit `litre`"
            );
        }
    }

    /// ### Rule 20401, the legal case
    /// An id that is no base unit's name is not reported, and an id that is absent or is not an
    /// SId belongs to the rules that report it (20419, 10311), not to this one.
    #[test]
    fn an_id_that_names_no_base_unit_is_not_reported() {
        let valid = document_with_unit_definition(
            "1",
            r#"<unitDefinition id="mmls"><listOfUnits>
                 <unit kind="second" exponent="1" scale="0" multiplier="1"/>
               </listOfUnits></unitDefinition>"#,
        );
        assert_eq!(rules_of(&valid), Vec::<String>::new());
    }

    /// ### Rule 20413, the version difference
    /// An empty `<listOfUnits>` is a Version 1 violation, and the same document as Version 2 is
    /// legal: the rule is one the Version 2 specification removed.
    #[test]
    fn an_empty_list_of_units_is_reported_in_a_version_1_document_only() {
        let empty = r#"<unitDefinition id="time"><listOfUnits></listOfUnits></unitDefinition>"#;
        assert_eq!(
            rules_of(&document_with_unit_definition("1", empty)),
            vec!["20413".to_string()],
            "the Version 1 rule states the container must not be empty"
        );
        assert_eq!(
            rules_of(&document_with_unit_definition("2", empty)),
            Vec::<String>::new(),
            "the Version 2 specification removed the rule"
        );
    }

    /// ### Rule 20413, the optional case
    /// A `<unitDefinition>` without a `<listOfUnits>` at all is legal in every version, which is
    /// the other half of the rule's "optional, but if present" sentence.
    #[test]
    fn a_missing_list_of_units_is_not_reported() {
        let bare = r#"<unitDefinition id="time"></unitDefinition>"#;
        for version in ["1", "2"] {
            assert_eq!(
                rules_of(&document_with_unit_definition(version, bare)),
                Vec::<String>::new(),
                "version {version}"
            );
        }
    }
}
