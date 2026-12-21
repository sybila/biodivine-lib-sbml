use crate::cancellation::CancellationCheck;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::sbo::{self, SboSubject};
use crate::core::validation::{reference_rules, SbmlValidable};
use crate::core::{InitialAssignment, MetaId, SId};
use crate::xml::{OptionalXmlChild, XmlProperty, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

impl SbmlValidable for InitialAssignment {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);
        // Rule 10704: the sboTerm of an initial assignment is a term
        // derived from the mathematical-expression branch.
        sbo::check_sbo_branch(self, SboSubject::InitialAssignment, "10704", issues);
        // Rule 20801: the symbol must name a variable-target object of the model.
        crate::validation::with_model_index_of(self.xml_element(), |index| {
            reference_rules::apply_rule_20801(self, index, issues);
        });
        // Rule 20806 (Level 2 Version 5 alone): the symbol may not name a zero-dimensional
        // compartment. The check gates itself.
        apply_rule_20806(self, issues);
        if let Some(math) = self.math().get() {
            math.validate(issues, check)?;
            // Rule 10217: the formula of an initial assignment must yield a numeric value (a
            // Level 3 Version 1 rule; the check gates itself).
            crate::core::validation::formula_type::apply_rule_10217(math.xml_element(), issues);
        }
        Ok(())
    }
}

/// ### Rule 20806
/// The identifier given as the value of the `symbol` attribute of an [InitialAssignment] may not
/// be the identifier of a [Compartment](crate::core::Compartment) with a `spatialDimensions`
/// value of 0. The rule is stated by Level 2 Version 5 alone - the Version 5 text, its single
/// suite document - and the check is silent at every other level and version.
///
/// A zero-dimensional compartment has no size (the family of rules 20501 and 20502 states as
/// much), so an initial value assigned to it has nothing to determine. The check reads the
/// written `symbol` and the written `spatialDimensions` of the model's compartments (the helper
/// of `core::validation::compartment`, shared with rule 10222): a symbol the model cannot place,
/// or a compartment whose value the type check reports, states nothing and stays silent (brief
/// 3.4). The report sits on the initial assignment, one per assignment whose symbol names such a
/// compartment.
fn apply_rule_20806(assignment: &InitialAssignment, issues: &mut Vec<SbmlIssue>) {
    use crate::constants::version::{document_level_version, LevelVersion};
    let Some(version) = document_level_version(assignment.xml_element()) else {
        return;
    };
    if version != LevelVersion::L2V5 {
        return;
    }
    if crate::core::Model::for_child_element(assignment.xml_element()).is_none() {
        return;
    }
    let Ok(Some(symbol)) = XmlProperty::get_checked(&assignment.symbol()) else {
        return;
    };
    let zero = crate::validation::with_model_index_of(assignment.xml_element(), |index| {
        index
            .zero_dimensional_compartments()
            .contains(symbol.as_str())
    });
    if zero {
        let message = format!(
            "The symbol ('{symbol}') of the <initialAssignment> names a <compartment> with a \
             spatialDimensions of 0: a compartment with no dimensions has no size to assign an \
             initial value to."
        );
        issues.push(SbmlIssue::new("20806", assignment.xml_element(), &message));
    }
}

/// The Level 2 Version 5 documents of the initial-assignment rule (20806): stated by the Version 5
/// text alone, its single suite document among them.
#[cfg(test)]
mod tests {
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

    /// The suite's shape: an initial assignment whose symbol is a zero-dimensional compartment.
    fn suite_shape(version: &str) -> String {
        l2(
            version,
            r#"<listOfCompartments>
                 <compartment id="c" spatialDimensions="0" constant="true"/>
                 <compartment id="d" spatialDimensions="2" size="1"/>
               </listOfCompartments>
               <listOfParameters>
                 <parameter id="p" value="1" constant="false"/>
                 <parameter id="p1" value="1" constant="false"/>
               </listOfParameters>
               <listOfInitialAssignments>
                 <initialAssignment symbol="c">
                   <math xmlns="http://www.w3.org/1998/Math/MathML">
                     <apply><times/><ci>p1</ci><ci>p</ci></apply>
                   </math>
                 </initialAssignment>
               </listOfInitialAssignments>"#,
        )
    }

    /// Rule 20806: the symbol of an initial assignment may not name a zero-dimensional
    /// compartment.
    #[test]
    fn the_symbol_may_not_name_a_zero_dimensional_compartment() {
        // The suite's document (Version 5): the breaking shape reports only 20806.
        let breaking = suite_shape("5");
        assert_eq!(
            spec_rules(&breaking),
            vec!["20806".to_string()],
            "L2V5: the suite's shape reports only 20806"
        );
        // The same assignment over a parameter: silent.
        let passing = l2(
            "5",
            r#"<listOfCompartments><compartment id="c" spatialDimensions="0" constant="true"/></listOfCompartments>
               <listOfParameters><parameter id="p" value="1" constant="false"/></listOfParameters>
               <listOfInitialAssignments>
                 <initialAssignment symbol="p">
                   <math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math>
                 </initialAssignment>
               </listOfInitialAssignments>"#,
        );
        assert_eq!(
            spec_rules(&passing),
            Vec::<String>::new(),
            "L2V5: a symbol the rule permits is silent"
        );
        // Versions 2 to 4 and Level 3: silent (the rule is stated by Version 5 alone).
        for version in ["2", "3", "4"] {
            let rules = spec_rules(&suite_shape(version));
            assert!(
                !rules.contains(&"20806".to_string()),
                "L2V{version}: the rule is stated by Version 5 alone: {rules:?}"
            );
        }
        let level_3 = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1">
  <model>
    <listOfCompartments><compartment id="c" spatialDimensions="0" constant="true"/></listOfCompartments>
    <listOfInitialAssignments>
      <initialAssignment symbol="c">
        <math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math>
      </initialAssignment>
    </listOfInitialAssignments>
  </model>
</sbml>"#;
        let rules = spec_rules(level_3);
        assert!(
            !rules.contains(&"20806".to_string()),
            "Level 3 states no 20806: {rules:?}"
        );
    }
}
