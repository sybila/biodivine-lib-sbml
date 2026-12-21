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
            // Rule 21131 (Level 2): the species of a stoichiometryMath formula must be declared
            // by the reaction's own references; the check gates itself.
            uniqueness::apply_rule_21131(self, index, issues);
        });
        uniqueness::apply_rule_21173(self, issues);
        apply_rules_21101_and_21103(self, issues);
        // Rule 21102 (Level 2 Versions 2 and up): the order of the reaction's subelements; the
        // check gates itself.
        apply_rule_21102(self, issues);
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
        // Rule 21113 (Level 2 only): stoichiometry and stoichiometryMath are mutually exclusive;
        // the check gates itself.
        apply_rule_21113(self, issues);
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
        // Rules 21122 and 21124 (Level 2): the order of the kinetic law's subelements and the
        // constant attribute of its local parameters; the checks gate themselves.
        apply_rule_21122(self, issues);
        apply_rule_21124(self, issues);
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

/// ### Rule 21102
/// The order of the subelements within a [Reaction] instance must be the following, where
/// every one is optional: `listOfReactants`, `listOfProducts`, `listOfModifiers`,
/// `kineticLaw`. The rule is stated by Level 2 Versions 2 to 5; the Version 1 prose shows the
/// structure in its figure but states no ordering requirement (the same reading the model
/// order rule `20202` carries), and the suite's Version 1 documents of the rule are known
/// differences. Level 3 states no order rule for the reaction (the schema carries the order),
/// and the check is silent there.
///
/// Only the four listed subelements take part: a package child of the reaction, or a child in
/// another namespace, is not one of them and its position is nobody's business here. A
/// subelement that appears twice is the type check's document, and the second appearance
/// neither reports nor moves the order (task brief 3.5), as in the model order rule `20202`.
/// The report sits on the misplaced element, one per element the prescribed order places after
/// an element that precedes it - the shape the suite's counts pin (its documents carry one,
/// two and three misplaced elements with one, two and three expected reports).
fn apply_rule_21102(reaction: &Reaction, issues: &mut Vec<SbmlIssue>) {
    use crate::constants::version::{document_level_version, LevelVersion};
    let Some(version) = document_level_version(reaction.xml_element()) else {
        return;
    };
    if version.level() != 2 || version == LevelVersion::L2V1 {
        return;
    }
    const ORDER: &[&str] = &[
        "listOfReactants",
        "listOfProducts",
        "listOfModifiers",
        "kineticLaw",
    ];
    let xml_element = reaction.xml_element();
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
                "The <{tag}> element of the <reaction> appears after an element whose \
                 subelement the prescribed order places after it: the subelements of the \
                 reaction must follow the order listOfReactants, listOfProducts, \
                 listOfModifiers, kineticLaw."
            );
            issues.push(SbmlIssue::new("21102", &child, &message));
        }
        furthest = Some(furthest.map(|it| it.max(position)).unwrap_or(position));
    }
}

/// The order of the subelements within a [KineticLaw] instance must be the following, where
/// every one is optional: `math`, `listOfParameters`. The rule is stated by Level 2 Versions 2
/// to 5; the Version 1 prose shows the structure but states no ordering requirement, and the
/// suite's Version 1 document of the rule expects the report without a caveat, so the check
/// runs at Version 1 too (the W9.1 reading of the Version 1 documents, as for the compartment
/// family). Level 3 states no order rule for the kinetic law (the schema carries the order),
/// and the check is silent there.
///
/// The shape is the reaction order rule `21102`'s: only the two listed subelements take part,
/// a subelement that appears twice is the type check's document and the second appearance
/// neither reports nor moves the order (task brief 3.5), and the report sits on the misplaced
/// element, one per element the prescribed order places after an element that precedes it. The
/// kinetic law admits at most one misplacement (the list before the formula), so the count the
/// suite's documents pin and the per-element reading agree here.
///
/// The `math` subelement is a MathML element: a document gives it the MathML namespace or lets
/// it inherit the core namespace, and both count - the order is about the subelement's position,
/// not its namespace declaration. A child in any other namespace is not one of the two and its
/// position is nobody's business here, as in `21102`.
fn apply_rule_21122(kinetic_law: &KineticLaw, issues: &mut Vec<SbmlIssue>) {
    use crate::constants::version::document_level_version;
    let Some(version) = document_level_version(kinetic_law.xml_element()) else {
        return;
    };
    if version.level() != 2 {
        return;
    }
    const ORDER: &[&str] = &["math", "listOfParameters"];
    let xml_element = kinetic_law.xml_element();
    let own_namespace = xml_element.namespace_url();
    let mut seen: HashSet<String> = HashSet::new();
    let mut furthest: Option<usize> = None;
    for child in xml_element.child_elements() {
        let namespace = child.namespace_url();
        if namespace != own_namespace && namespace != crate::constants::namespaces::URL_MATHML {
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
                "The <{tag}> element of the <kineticLaw> appears after an element whose \
                 subelement the prescribed order places after it: the subelements of the \
                 kinetic law must follow the order math, listOfParameters."
            );
            issues.push(SbmlIssue::new("21122", &child, &message));
        }
        furthest = Some(furthest.map(|it| it.max(position)).unwrap_or(position));
    }
}

/// The `constant` attribute on a [LocalParameter] local to a
/// [KineticLaw] cannot have a value other than true: the values of the parameters local to a
/// kinetic law cannot be changed, and therefore they are always constant. The rule is stated
/// by Level 2 Versions 2 to 5 (the Version 5 appendix states the Version 2 text with the word
/// "field" and the later ones with the word "attribute"); the suite's Version 1 document of
/// the rule expects the report with the bracketed note that the Version 1 text does not define
/// the shape as an error - the severity the exception table states for Version 1 (the W9.1
/// reading of the Version 1 documents, as for the compartment family). Level 3 states no rule
/// of this number - its kinetic law carries no such attribute - and the check is silent there.
///
/// The written attribute is the fact the rule reads (an absent attribute is fine - the
/// default is the rule's concern, not a violation), and a value the type check reports stays
/// invisible here (brief 3.4): the boolean type reads `0` and `1` as false and true, so both
/// spellings of false report and the rest stay silent. The report sits on the parameter, one
/// per violating parameter.
fn apply_rule_21124(kinetic_law: &KineticLaw, issues: &mut Vec<SbmlIssue>) {
    use crate::constants::version::document_level_version;
    let Some(version) = document_level_version(kinetic_law.xml_element()) else {
        return;
    };
    if version.level() != 2 {
        return;
    }
    let xml_element = kinetic_law.xml_element();
    // Level 2 states the local parameters as `<parameter>` children of `<listOfParameters>`.
    let Some(list) = xml_element.core_child("listOfParameters") else {
        return;
    };
    let own_namespace = xml_element.namespace_url();
    for child in list.child_elements() {
        if child.tag_name() != "parameter" || child.namespace_url() != own_namespace {
            continue;
        }
        let written_false = matches!(
            child.get_attribute("constant").as_deref(),
            Some("false") | Some("0")
        );
        if written_false {
            let message = "The <parameter> local to the <kineticLaw> carries a constant value \
                 other than true: the values of the parameters local to a kinetic law cannot \
                 be changed, and therefore they are always constant."
                .to_string();
            issues.push(SbmlIssue::new("21124", &child, &message));
        }
    }
}
/// ### Rule 21113
/// A [SpeciesReference] must not have a value for both `stoichiometry` and `stoichiometryMath`;
/// they are mutually exclusive. The rule is stated by Level 2 Versions 1 to 5: the Version 1
/// prose states the requirement ("Only one of the stoichiometry and stoichiometryMath fields
/// should be used on a given SpeciesReference structure") and the suite's Version 1 documents
/// expect the reports, so the check runs at Version 1 too (the W9.1 reading of the Version 1
/// prose, as for the unit-redefinition family). Level 3 states no rule of this number - its
/// suite documents of the rule directory are Level 2 documents alone - and the check is silent
/// there.
///
/// "Having a value" is the written attribute and the present child element: a reference that
/// carries `stoichiometryMath` and no written `stoichiometry` is legal (the formula gives the
/// stoichiometry), and one that carries neither takes the default of 1. A `stoichiometry` value
/// the type check reports (`21114`) stays invisible here (brief 3.4), as does a
/// `stoichiometryMath` element the content model does not permit (the type check's document).
/// The report sits on the reference, one per reference that carries both.
fn apply_rule_21113(reference: &SpeciesReference, issues: &mut Vec<SbmlIssue>) {
    use crate::constants::version::document_level_version;
    let Some(version) = document_level_version(reference.xml_element()) else {
        return;
    };
    if version.level() != 2 {
        return;
    }
    // A written stoichiometry the type check reports stays silent (brief 3.4).
    let Ok(Some(_)) = XmlProperty::get_checked(&reference.stoichiometry()) else {
        return;
    };
    // The stoichiometryMath child: the content model admits it at Level 2 (the version delta
    // adds it), and the walk never reads its formula (no typed class carries it).
    if reference
        .xml_element()
        .core_child("stoichiometryMath")
        .is_none()
    {
        return;
    }
    let message = "The <speciesReference> carries both a stoichiometry value and a \
         stoichiometryMath subelement: the two are mutually exclusive."
        .to_string();
    issues.push(SbmlIssue::new("21113", reference.xml_element(), &message));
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
        // Rule 20701: at Level 2 a kinetic-law parameter is a `Parameter` of the specification
        // (the check is silent at Level 3, where `10313` owns the shape).
        crate::core::validation::parameter::apply_rule_20701(xml_element, units.get(), issues);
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

    /// A Level 2 document of the given version whose `<model>` carries `body`.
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

    const L2_BOILERPLATE: &str = r#"<listOfCompartments><compartment id="c" constant="false"/></listOfCompartments>
    <listOfSpecies><species id="s" compartment="c" initialConcentration="1" boundaryCondition="false" constant="false"/></listOfSpecies>"#;

    fn l2_reaction(content: &str) -> String {
        format!(
            r#"{L2_BOILERPLATE}
    <listOfReactions>
      <reaction id="r" reversible="true" fast="false">{content}</reaction>
    </listOfReactions>"#
        )
    }

    /// The specification rule ids `document` reports, with multiplicity (`rules_of` returns a
    /// set, and the order rules report once per misplaced element).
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

    /// ### Rule 21102
    /// The order of the reaction's subelements, from Version 2 on (the Version 1 prose states no
    /// ordering requirement - the reading the model order rule `20202` carries - and the suite's
    /// Version 1 documents are known differences); the prescribed order and Level 3 state no
    /// report. The counts follow the suite's documents: one report per element the prescribed
    /// order places after an element that precedes it.
    #[test]
    fn the_reaction_subelement_order_is_reported_from_version_2_on() {
        let reactants = r#"<listOfReactants><speciesReference species="s" stoichiometry="1"/></listOfReactants>"#;
        let products =
            r#"<listOfProducts><speciesReference species="s" stoichiometry="1"/></listOfProducts>"#;
        let modifiers =
            r#"<listOfModifiers><modifierSpeciesReference species="s"/></listOfModifiers>"#;
        let law = r#"<kineticLaw><math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math></kineticLaw>"#;
        for version in ["2", "3", "4", "5"] {
            // One misplaced element: products before reactants.
            let breaking = l2_document(
                version,
                &l2_reaction(&format!("{products}{reactants}{law}")),
            );
            let rules = rule_ids(&breaking);
            assert_eq!(
                rules.iter().filter(|it| *it == "21102").count(),
                1,
                "version {version}: one misplaced element reports 21102 once"
            );
            // The suite's fail-02 shape: modifiers, products, reactants, kineticLaw - two of the
            // four sit before the furthest position the order has seen.
            let breaking = l2_document(
                version,
                &l2_reaction(&format!("{modifiers}{products}{reactants}{law}")),
            );
            let rules = rule_ids(&breaking);
            assert_eq!(
                rules.iter().filter(|it| *it == "21102").count(),
                2,
                "version {version}: two misplaced elements report 21102 twice"
            );
            // The prescribed order reports nothing.
            let fine = l2_document(
                version,
                &l2_reaction(&format!("{reactants}{products}{modifiers}{law}")),
            );
            assert!(
                !rules_of(&fine).contains("21102"),
                "version {version}: the prescribed order reports nothing"
            );
        }
        // Version 1: the prose states no ordering requirement.
        let v1 = l2_document("1", &l2_reaction(&format!("{products}{reactants}")));
        assert!(
            !rules_of(&v1).contains("21102"),
            "version 1: the prose states no ordering requirement"
        );
        // Level 3 states no order rule for the reaction.
        let l3_products = r#"<listOfProducts><speciesReference species="s" stoichiometry="1" constant="false"/></listOfProducts>"#;
        let l3_reactants = r#"<listOfReactants><speciesReference species="s" stoichiometry="1" constant="false"/></listOfReactants>"#;
        let l3 = document("2", &reaction(&format!("{l3_products}{l3_reactants}")));
        assert!(
            !rules_of(&l3).contains("21102"),
            "level 3: the schema carries the order, the text states no rule"
        );
    }

    /// ### Rule 21113
    /// A species reference that carries both a written `stoichiometry` and a `stoichiometryMath`
    /// subelement reports the rule, at every Level 2 version (the Version 1 prose states the
    /// requirement and the suite's Version 1 documents expect it); either field alone is legal,
    /// and Level 3 states no rule of this number.
    #[test]
    fn a_species_reference_with_both_stoichiometry_fields_reports_21113() {
        let both = r#"<listOfReactants><speciesReference species="s" stoichiometry="2"><stoichiometryMath><math xmlns="http://www.w3.org/1998/Math/MathML"><ci>c</ci></math></stoichiometryMath></speciesReference></listOfReactants>"#;
        let stoichiometry_only = r#"<listOfReactants><speciesReference species="s" stoichiometry="2"/></listOfReactants>"#;
        let math_only = r#"<listOfReactants><speciesReference species="s"><stoichiometryMath><math xmlns="http://www.w3.org/1998/Math/MathML"><ci>c</ci></math></stoichiometryMath></speciesReference></listOfReactants>"#;
        for version in ["1", "2", "3", "4", "5"] {
            let breaking = l2_document(version, &l2_reaction(both));
            let rules = rule_ids(&breaking);
            assert_eq!(
                rules.iter().filter(|it| *it == "21113").count(),
                1,
                "version {version}: the reference carrying both fields reports 21113 once"
            );
            for passing in [stoichiometry_only, math_only] {
                let fine = l2_document(version, &l2_reaction(passing));
                assert!(
                    !rules_of(&fine).contains("21113"),
                    "version {version}: one field alone is legal"
                );
            }
        }
        // Level 3 states no rule of this number.
        // Level 3 states no rule of this number (and its content model carries no
        // `stoichiometryMath` child at all, so the shape does not even arise there).
        let l3_both = r#"<listOfReactants><speciesReference species="s" stoichiometry="2" constant="false"/></listOfReactants>"#;
        let l3 = document("2", &reaction(l3_both));
        assert!(
            !rules_of(&l3).contains("21113"),
            "level 3: the text states no rule of this number"
        );
    }

    /// ### Rule 21122
    /// The order of the kinetic law's subelements: `math`, then `listOfParameters`. Stated at
    /// every Level 2 version (the suite's Version 1 document expects the report without a
    /// caveat); the kinetic law admits at most one misplacement, so the count is one per
    /// document however the per-element reading counts.
    #[test]
    fn the_kinetic_law_subelement_order_is_reported() {
        let math = r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math>"#;
        let params = r#"<listOfParameters><parameter id="k" value="1"/></listOfParameters>"#;
        for version in ["1", "2", "3", "4", "5"] {
            // The list before the formula: the formula is the misplaced element.
            let breaking = l2_document(
                version,
                &l2_reaction(&format!("<kineticLaw>{params}{math}</kineticLaw>")),
            );
            assert_eq!(
                rule_ids(&breaking)
                    .iter()
                    .filter(|it| *it == "21122")
                    .count(),
                1,
                "version {version}: the list before the formula reports 21122 once"
            );
            // The prescribed order, and the formula alone, report nothing.
            for fine in [
                format!("<kineticLaw>{math}{params}</kineticLaw>"),
                format!("<kineticLaw>{math}</kineticLaw>"),
            ] {
                let document = l2_document(version, &l2_reaction(&fine));
                assert!(
                    !rules_of(&document).contains("21122"),
                    "version {version}: {fine} is fine"
                );
            }
        }
        // Level 3 states no order rule for the kinetic law (the schema carries the order).
        let l3 = document(
            "1",
            &format!(
                r#"<listOfReactions><reaction id="r" reversible="false" fast="false"><kineticLaw>{params}{math}</kineticLaw></reaction></listOfReactions>"#
            ),
        );
        assert!(
            !rules_of(&l3).contains("21122"),
            "level 3: the text states no rule of this number"
        );
    }

    /// ### Rule 21124
    /// The `constant` attribute of a local parameter of the kinetic law: false (in either
    /// spelling the boolean type admits) violates, true and absent are fine, at every Level 2
    /// version. The Version 1 severity is the exception table's Warning; the suite's Version 1
    /// document and the Versions 2 to 5 documents state the Error.
    #[test]
    fn the_local_parameter_constant_reports_21124() {
        let math = r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math>"#;
        let law = |parameter: &str| {
            format!(
                r#"<kineticLaw>{math}<listOfParameters><parameter id="k" value="1" {parameter}/></listOfParameters></kineticLaw>"#
            )
        };
        for version in ["1", "2", "3", "4", "5"] {
            for false_spelling in [r#"constant="false""#, r#"constant="0""#] {
                let breaking = l2_document(version, &l2_reaction(&law(false_spelling)));
                assert_eq!(
                    rule_ids(&breaking)
                        .iter()
                        .filter(|it| *it == "21124")
                        .count(),
                    1,
                    "version {version}: {false_spelling} reports 21124 once"
                );
            }
            for fine_spelling in [r#"constant="true""#, r#"constant="1""#, ""] {
                let fine = l2_document(version, &l2_reaction(&law(fine_spelling)));
                assert!(
                    !rules_of(&fine).contains("21124"),
                    "version {version}: {fine_spelling} is fine"
                );
            }
        }
        // A model-level parameter carrying constant="false" is not the rule's subject.
        let model_parameter = l2_document(
            "2",
            &format!(
                r#"{L2_BOILERPLATE}<listOfParameters><parameter id="p" value="1" constant="false"/></listOfParameters><listOfReactions><reaction id="r" reversible="true" fast="false"><kineticLaw>{math}</kineticLaw></reaction></listOfReactions>"#
            ),
        );
        assert!(
            !rules_of(&model_parameter).contains("21124"),
            "the model-level parameter is not local to a kinetic law"
        );
    }

    /// A Level 2 document of the given version: species `s` and `h` in one compartment, a
    /// model-level parameter `p`, and one reaction whose reactant reference `s` carries a
    /// stoichiometryMath formula with `body` as its MathML content.
    fn stoichiometry_l2(version: &str, body: &str, modifiers: &str) -> String {
        let namespace = if version == "1" {
            "http://www.sbml.org/sbml/level2".to_string()
        } else {
            format!("http://www.sbml.org/sbml/level2/version{version}")
        };
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="{namespace}" level="2" version="{version}">
  <model>
    <listOfCompartments><compartment id="c" constant="false"/></listOfCompartments>
    <listOfSpecies>
      <species id="s" compartment="c" initialConcentration="1" boundaryCondition="false" constant="false"/>
      <species id="h" compartment="c" initialConcentration="1" boundaryCondition="false" constant="false"/>
    </listOfSpecies>
    <listOfParameters><parameter id="p" value="1" constant="false"/></listOfParameters>
    <listOfReactions>
      <reaction id="r" reversible="true" fast="false">
        <listOfReactants>
          <speciesReference species="s">
            <stoichiometryMath>
              <math xmlns="http://www.w3.org/1998/Math/MathML">{body}</math>
            </stoichiometryMath>
          </speciesReference>
        </listOfReactants>
        {modifiers}
      </reaction>
    </listOfReactions>
  </model>
</sbml>"#
        )
    }

    /// ### Rule 21131
    /// The species of a stoichiometryMath formula must be declared by the reaction's own
    /// references: the `21121` question asked of the stoichiometryMath children. The reference
    /// implementation reports a species named twice in one formula twice, and stays silent on an
    /// identifier that names no species (a parameter, nothing at all) and on one the reaction
    /// declares (a reactant, a product or a modifier).
    #[test]
    fn the_stoichiometry_math_species_are_reported() {
        for version in ["1", "2", "3", "4", "5"] {
            // An undeclared species of the model: one report per ci occurrence.
            let breaking = stoichiometry_l2(version, r#"<ci> h </ci>"#, "");
            assert_eq!(
                rule_ids(&breaking)
                    .iter()
                    .filter(|it| *it == "21131")
                    .count(),
                1,
                "version {version}: an undeclared species reports 21131"
            );
            let twice = stoichiometry_l2(
                version,
                r#"<apply><plus/><ci> h </ci><ci> h </ci></apply>"#,
                "",
            );
            assert_eq!(
                rule_ids(&twice).iter().filter(|it| *it == "21131").count(),
                2,
                "version {version}: a species named twice reports twice"
            );
            // The declared species, a parameter, an unknown identifier and a modifier: silent.
            for body in [r#"<ci> s </ci>"#, r#"<ci> p </ci>"#, r#"<ci> zzz </ci>"#] {
                let fine = stoichiometry_l2(version, body, "");
                assert!(
                    !rules_of(&fine).contains("21131"),
                    "version {version}: {body} is not a species of the reaction"
                );
            }
            let modifier =
                r#"<listOfModifiers><modifierSpeciesReference species="h"/></listOfModifiers>"#;
            let fine = stoichiometry_l2(version, r#"<ci> h </ci>"#, modifier);
            assert!(
                !rules_of(&fine).contains("21131"),
                "version {version}: a modifier reference declares the species"
            );
        }
        // Level 3 states no rule of this number (and its content model carries no
        // stoichiometryMath child at all).
        let l3 = document(
            "1",
            r#"<listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
               <listOfSpecies><species id="s" compartment="c" initialConcentration="1" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/><species id="h" compartment="c" initialConcentration="1" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/></listOfSpecies>
               <listOfReactions><reaction id="r" reversible="false" fast="false"><listOfReactants><speciesReference species="s" stoichiometry="1" constant="false"/></listOfReactants></reaction></listOfReactions>"#,
        );
        assert!(
            !rules_of(&l3).contains("21131"),
            "level 3: the text states no rule of this number"
        );
    }
}
