use crate::cancellation::CancellationCheck;
use crate::constants::namespaces::NS_FBC;
use crate::constraint::FbcReaction;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::sbo::{self, SboSubject};
use crate::core::validation::{
    apply_rule_10311, apply_rule_10313, reference_rules, uniqueness, validate_list_of_objects,
    SbmlValidable,
};
use crate::core::{
    KineticLaw, LocalParameter, MetaId, ModifierSpeciesReference, Reaction, SBase, SId,
    SpeciesReference,
};
use crate::xml::{
    OptionalXmlChild, OptionalXmlProperty, XmlElement, XmlList, XmlProperty, XmlSubtype, XmlWrapper,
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
        // Rules 10707 and 10708: the branch of the reaction's own sboTerm, and the branch of
        // every species reference of its three lists (see `core::validation::sbo`).
        sbo::check_sbo_branch(self, SboSubject::Reaction, "10707", issues);
        sbo::apply_rule_10708(self, issues);
        // Rule 21107: the optional compartment attribute must name a compartment of the model.
        // Rules 21121 and 21173 read the reaction's own lists and, for 21121, the index of the
        // model the walk registered.
        crate::validation::with_model_index_of(self.xml_element(), |index| {
            reference_rules::apply_rule_21107(self, index, issues);
            uniqueness::apply_rule_21121(self, index, issues);
        });
        uniqueness::apply_rule_21173(self, issues);
        apply_rules_21101_and_21103(self, issues);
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

        // Rule 10709: the sboTerm of a kinetic law is a term derived from the rate-law branch.
        sbo::check_sbo_branch(self, SboSubject::KineticLaw, "10709", issues);
        // Rule 21123: the list of local parameters of a kinetic law is optional, but if present,
        // it must not be empty. The report sits on the kinetic law, as the suite's document
        // states it. The list is read at every level: Level 2 states it as `<listOfParameters>`.
        if crate::constants::version::is_container_rule_level(self.xml_element()) {
            if let Some(list) = self.local_parameter_list_element() {
                if list.child_elements().is_empty() {
                    let message = format!(
                        "The <{}> container of the kinetic law is \
                         present but empty: the list is optional, but if present, it must not be \
                         empty.",
                        list.tag_name()
                    );
                    issues.push(SbmlIssue::new("21123", self.xml_element(), message));
                }
            }
        }

        if let Some(list) = self.local_parameter_list_element() {
            // The typed view reads the Level 3 name; the Level 2 list is validated through the
            // same per-object checks, by wrapping each item in the local-parameter view (the
            // wrapper binds properties, not the element name, and the items of both shapes carry
            // the same properties). The container's own SBase checks - the metaid uniqueness that
            // rule `10307` reads, among them - run through a list wrapper over the Level 2
            // element; its items are the `<parameter>` elements the wrapper does not match, so
            // the per-object walk below owns them.
            if let Some(typed) = self.local_parameters().get() {
                validate_list_of_objects(&typed, issues, identifiers, meta_ids, check)?;
            } else {
                let list_wrapper = XmlList::<LocalParameter>::from(list.clone());
                validate_sbase(&list_wrapper, issues, identifiers, meta_ids);
                for item in list.child_elements().into_iter().filter(|child| {
                    child.tag_name() == "parameter"
                        && crate::constants::namespaces::is_core_namespace(&child.namespace_url())
                }) {
                    LocalParameter::from(item).validate(issues, identifiers, meta_ids, check)?;
                }
            }
            KineticLaw::apply_rule_10303(&list, issues);
        }
        if let Some(math) = self.math().get() {
            math.validate(issues, check)?;
            // Rule 10217: the formula of a kinetic law must yield a numeric value (a Level 3
            // Version 1 rule; the check gates itself).
            crate::core::validation::formula_type::apply_rule_10217(math.xml_element(), issues);
        }
        Ok(())
    }
}

/// ### Rules 21101 and 21103
/// A [Reaction] must contain at least one
/// [SpeciesReference] in its `listOfReactants` or its
/// `listOfProducts` (rule `21101` - a reaction of modifiers only is not permitted), and every
/// container the reaction carries - `listOfReactants`, `listOfProducts`, `listOfModifiers` and
/// `kineticLaw` - must not be empty when present (rule `21103`). Both rules are stated by Level 3
/// Version 1 and by Level 2 Versions 2 to 5; the Level 3 Version 2 text withdrew them.
///
/// A container is *empty* when the element carries no child element at all: children the content
/// model does not permit are the type check's report, and reading them as filling the container
/// would report the empty container a second time (task brief 3.5). The reports sit on the
/// reaction element, as the suite's documents state them, one per empty container.
fn apply_rules_21101_and_21103(reaction: &Reaction, issues: &mut Vec<SbmlIssue>) {
    if !crate::constants::version::is_container_rule_level(reaction.xml_element()) {
        return;
    }
    let reactants = reaction.reactants().get();
    let products = reaction.products().get();
    let modifiers = reaction.modifiers().get();
    let kinetic_law = reaction.kinetic_law().get();

    // Rule 21101: at least one species reference of the reactants or the products.
    let has_reference = [reactants.as_ref(), products.as_ref()]
        .into_iter()
        .flatten()
        .any(|list| !list.xml_element().child_elements().is_empty());
    if !has_reference {
        let message = "The reaction contains neither a reactant nor a product: a reaction must \
             contain at least one <speciesReference>, regardless of whether it has any modifier \
             species."
            .to_string();
        issues.push(SbmlIssue::new("21101", reaction.xml_element(), message));
    }

    // Rule 21103: every container the reaction carries is non-empty.
    for (tag, list) in [
        ("listOfReactants", reactants.as_ref()),
        ("listOfProducts", products.as_ref()),
    ] {
        if let Some(list) = list {
            if list.xml_element().child_elements().is_empty() {
                let message = format!(
                    "The <{tag}> container of the reaction is present but empty: the containers \
                     of a reaction are optional, but if present, they must not be empty."
                );
                issues.push(SbmlIssue::new("21103", reaction.xml_element(), message));
            }
        }
    }
    if let Some(list) = modifiers.as_ref() {
        if list.xml_element().child_elements().is_empty() {
            let message = "The <listOfModifiers> container of the reaction is present but empty: \
                 the containers of a reaction are optional, but if present, they must not be \
                 empty."
                .to_string();
            issues.push(SbmlIssue::new("21103", reaction.xml_element(), message));
        }
    }
    if let Some(law) = kinetic_law.as_ref() {
        if law.xml_element().child_elements().is_empty() {
            let message = "The <kineticLaw> container of the reaction is present but empty: the \
                 containers of a reaction are optional, but if present, they must not be empty."
                .to_string();
            issues.push(SbmlIssue::new("21103", reaction.xml_element(), message));
        }
    }
}

impl KineticLaw {
    /// ### Rule 10303
    /// The value of the attribute id of every [LocalParameter] object defined within a [KineticLaw]
    /// object must be unique across the set of all such parameter definitions within that
    /// particular [KineticLaw] instance.
    ///
    /// The list is the container element, not a typed list: Level 2 states the local parameters of
    /// a kinetic law as `<parameter>` children of `<listOfParameters>`, a shape no typed wrapper
    /// of the crate carries, and the rule applies to the item name of each container.
    pub(crate) fn apply_rule_10303(
        list_of_local_parameters: &XmlElement,
        issues: &mut Vec<SbmlIssue>,
    ) {
        let mut identifiers: HashSet<SId> = HashSet::new();
        let list_name = list_of_local_parameters.tag_name();
        // Each container holds its own item name: `parameter` in the Level 2 `listOfParameters`,
        // `localParameter` in the Level 3 `listOfLocalParameters`. A child of the other name is
        // an element the content model does not permit, which the type check reports; reading it
        // as a local parameter would report it a second time (brief 3.5).
        let item_name = if list_name == "listOfParameters" {
            "parameter"
        } else {
            "localParameter"
        };

        for local_parameter in list_of_local_parameters
            .child_elements()
            .into_iter()
            .filter(|child| child.tag_name() == item_name)
        {
            // A missing or unparsable `id` is reported by the type check of the element itself, so
            // the aggregation skips it instead of reading it as a required value.
            let Some(id) = local_parameter
                .get_attribute("id")
                .and_then(|value| SId::try_from(value.as_str()).ok())
            else {
                continue;
            };
            if identifiers.contains(&id) {
                let message = format!(
                    "The identifier ('{id}') of <{}> is \
                already present in the <{list_name}>.",
                    local_parameter.tag_name()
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
        // Rule 10718: the sboTerm of a local parameter, derived from the quantitative-parameter
        // branch of the document's Level 3 version (both versions; see `core::validation::sbo`).
        sbo::check_sbo_branch(self, SboSubject::LocalParameter, "10718", issues);
        apply_rule_10313(units.simple_name(), units.get(), xml_element, issues);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::test_support::rules_of;

    const MATH: &str = "http://www.w3.org/1998/Math/MathML";

    /// A Level 3 document of the given version whose `<model>` carries `body`.
    fn document(version: &str, body: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="{version}">
  <model>{body}</model>
</sbml>"#
        )
    }

    const BOILERPLATE: &str = r#"<listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
    <listOfSpecies><species id="s" compartment="c" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/></listOfSpecies>"#;

    fn reaction(content: &str) -> String {
        format!(
            r#"{BOILERPLATE}
    <listOfReactions>
      <reaction id="r" reversible="true" fast="false">{content}</reaction>
    </listOfReactions>"#
        )
    }

    /// Rule 10303 reads the item name of its container: two `localParameter`s sharing an id in
    /// a `listOfLocalParameters` report, while two `parameter` children there - elements the
    /// content model does not permit, which the type check reports - do not report again.
    #[test]
    fn the_local_parameter_check_reads_its_container_item_name() {
        let kinetic_law = |item: &str| {
            reaction(&format!(
                r#"<listOfReactants><speciesReference species="s" stoichiometry="1" constant="true"/></listOfReactants>
                   <kineticLaw><math xmlns="{MATH}"><cn>1</cn></math>
                     <listOfLocalParameters><{item} id="p" value="1"/><{item} id="p" value="2"/></listOfLocalParameters>
                   </kineticLaw>"#
            ))
        };
        let duplicated = rules_of(&document("1", &kinetic_law("localParameter")));
        assert!(
            duplicated.contains("10303"),
            "two local parameters share an id: {duplicated:?}"
        );
        let misplaced = rules_of(&document("1", &kinetic_law("parameter")));
        assert!(
            !misplaced.contains("10303"),
            "a `parameter` is not an item of `listOfLocalParameters`: {misplaced:?}"
        );
    }

    /// Rule 21101: a reaction of neither reactants nor products is the fault, a modifier-only
    /// reaction included; a reaction with a reference is not.
    #[test]
    fn a_reaction_has_a_reactant_or_a_product() {
        for content in [
            "",
            r#"<listOfModifiers><modifierSpeciesReference species="s"/></listOfModifiers>"#,
        ] {
            let breaking = document("1", &reaction(content));
            let rules = rules_of(&breaking);
            assert!(
                rules.contains("21101"),
                "the document breaks 21101: {rules:?}"
            );
        }
        let fine = document(
            "1",
            &reaction(
                r#"<listOfReactants><speciesReference species="s" stoichiometry="1" constant="true"/></listOfReactants>"#,
            ),
        );
        let rules = rules_of(&fine);
        assert!(
            !rules.contains("21101"),
            "the reaction has a reactant: {rules:?}"
        );

        // The Version 2 text withdrew the rule.
        let version_2 = document(
            "2",
            &reaction(
                r#"<listOfModifiers><modifierSpeciesReference species="s"/></listOfModifiers>"#,
            ),
        );
        let rules = rules_of(&version_2);
        assert!(
            !rules.contains("21101"),
            "Version 2 withdrew the rule: {rules:?}"
        );
    }

    /// Rule 21103: an empty container of the reaction is the fault, one report per empty
    /// container; a reaction whose containers are all filled is not.
    #[test]
    fn a_reaction_container_is_not_empty_when_present() {
        let reactant = r#"<speciesReference species="s" stoichiometry="1" constant="true"/>"#;
        let law = format!(r#"<kineticLaw><math xmlns="{MATH}"><cn>1</cn></math></kineticLaw>"#);
        let breaking = document(
            "1",
            &reaction(&format!(
                r#"<listOfReactants></listOfReactants>
        <listOfProducts>{reactant}</listOfProducts>"#
            )),
        );
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("21103"),
            "the document breaks 21103: {rules:?}"
        );

        let two_empty = document(
            "1",
            &reaction(&format!(
                r#"<listOfReactants></listOfReactants>
        <listOfProducts>{reactant}</listOfProducts>
        <listOfModifiers></listOfModifiers>"#
            )),
        );
        // The set hides the second report of the two empty containers, so this one assertion
        // keeps an ordered variant (the suite's `21103-fail-02-21-sev2-l3v1` expects two).
        let reports: Vec<String> = crate::Sbml::read_str(&two_empty)
            .expect("well formed")
            .validate_profile(&crate::ValidationProfile::complete(), &[])
            .expect("validation finishes")
            .into_iter()
            .map(|issue| issue.rule().to_string())
            .collect();
        assert_eq!(
            reports.iter().filter(|it| it.as_str() == "21103").count(),
            2,
            "two empty containers report twice: {reports:?}"
        );

        let fine = document(
            "1",
            &reaction(&format!(
                r#"<listOfReactants>{reactant}</listOfReactants>{law}"#
            )),
        );
        let rules = rules_of(&fine);
        assert!(
            !rules.contains("21103"),
            "the containers are filled: {rules:?}"
        );

        // The Version 2 text withdrew the rule.
        let version_2 = document("2", &reaction("<listOfReactants></listOfReactants>"));
        let rules = rules_of(&version_2);
        assert!(
            !rules.contains("21103"),
            "Version 2 withdrew the rule: {rules:?}"
        );
    }

    /// Rule 21123: an empty `listOfLocalParameters` of the kinetic law is the fault; a filled
    /// list or no list at all is not.
    #[test]
    fn a_kinetic_law_local_parameter_list_is_not_empty() {
        let reactant = r#"<speciesReference species="s" stoichiometry="1" constant="true"/>"#;
        let law = |content: &str| {
            format!(r#"<kineticLaw><math xmlns="{MATH}"><ci>s</ci></math>{content}</kineticLaw>"#)
        };
        let breaking = document(
            "1",
            &reaction(&format!(
                r#"<listOfReactants>{reactant}</listOfReactants>{}"#,
                law("<listOfLocalParameters></listOfLocalParameters>")
            )),
        );
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("21123"),
            "the document breaks 21123: {rules:?}"
        );

        let fine = document(
            "1",
            &reaction(&format!(
                r#"<listOfReactants>{reactant}</listOfReactants>{}"#,
                law(
                    r#"<listOfLocalParameters><localParameter id="k" value="1"/></listOfLocalParameters>"#
                )
            )),
        );
        let rules = rules_of(&fine);
        assert!(!rules.contains("21123"), "the list is filled: {rules:?}");

        // The Version 2 text withdrew the rule.
        let version_2 = document(
            "2",
            &reaction(&format!(
                r#"<listOfReactants>{reactant}</listOfReactants>{}"#,
                law("<listOfLocalParameters></listOfLocalParameters>")
            )),
        );
        let rules = rules_of(&version_2);
        assert!(
            !rules.contains("21123"),
            "Version 2 withdrew the rule: {rules:?}"
        );
    }
}
