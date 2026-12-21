use crate::cancellation::CancellationCheck;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::sbo::{self, SboSubject};
use crate::core::validation::{apply_rule_10311, apply_rule_10313, SbmlValidable};
use crate::core::{MetaId, Parameter, SId};
use crate::xml::{OptionalXmlProperty, XmlElement, XmlProperty, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

impl SbmlValidable for Parameter {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);
        // Rule 10703: the sboTerm of a parameter, derived from the
        // quantitative-parameter branch of the document's Level 3 version.
        sbo::check_sbo_branch(self, SboSubject::Parameter, "10703", issues);
        let xml_element = self.xml_element();
        let units = self.units();

        apply_rule_10311(units.simple_name(), units.get_raw(), xml_element, issues);
        apply_rule_10313(units.simple_name(), units.get(), xml_element, issues);
        apply_rule_20701(self.xml_element(), units.get(), issues);
        Ok(())
    }
}

/// ### Rule 20701
/// The units in a [Parameter] definition must be a value chosen from among
/// the following: a predefined unit (e.g. `substance`, `time`), the identifier of a
/// [UnitDefinition](crate::core::UnitDefinition) in the model, or one of the base units in SBML
/// (e.g. `litre`, `mole`, `metre`). The rule is stated by Level 2 Versions 1 to 5; at Level 2
/// Version 5 and at Level 3 the same requirement carries the number `10313`, whose check owns the
/// shape there (the suite's `10313-fail-01-03/04-sev2-l2v5` documents expect `10313` over an
/// unknown parameter unit, and the reference implementation answers `10313` at Level 2 Version 5
/// and at Level 3 Version 1 alike), so this check is silent there and runs at Versions 1 to 4.
///
/// The admitted tokens are the ones the sibling check uses at Level 2 Version 5 - the five
/// predefined role identifiers (`substance`, `volume`, `area`, `length`, `time`, which the suite's
/// `20701-pass-00-02/05/08/17` documents pass over) plus the Level 2 base-unit table (the Level 3
/// enum minus `avogadro`, which the Level 2 text does not list; the suite's pass documents list
/// the table's tokens) - and at Version 1 only, the two spellings of the then-predefined `Celsius`
/// (the suite's `20701-pass-00-01-sev1-l2v1` document passes `celsius`, and the reference
/// implementation admits both spellings at Version 1). An identifier that names no definition is
/// reported (the text states the admitted values closed, and the reference implementation reports
/// the dangling shape at every Level 2 version); a value that is not a valid `SId` is rule
/// `10311`'s document and stays silent (brief 3.5).
///
/// At Version 2 the two spellings of `Celsius` belong to rule `20412` (the removed predefined
/// unit), which reports them and this check stays silent on them (brief 3.5); at Versions 3 and 4
/// the rule text no longer states `20412`, and the spellings are ordinary unknown tokens here.
/// The reference implementation answers `20412` at Versions 3 to 5 for the uppercase spelling and
/// the lowercase one alike - a divergence the text decides against, recorded in
/// `core::validation::declared_units::check_celsius_references`.
///
/// At Level 2 the `<parameter>` items of a kinetic law's `listOfParameters` are [Parameter]
/// objects of the specification (Level 3 introduced `LocalParameter`), so the rule covers them
/// too; this crate validates them through its [LocalParameter](crate::core::LocalParameter)
/// wrapper, which calls this check.
pub(crate) fn apply_rule_20701(
    element: &XmlElement,
    value: Option<SId>,
    issues: &mut Vec<SbmlIssue>,
) {
    use crate::constants::version::{document_level_version, LevelVersion};
    use crate::core::{BaseUnit, Model};
    let Some(version) = document_level_version(element) else {
        return;
    };
    if version.level() != 2 || version == LevelVersion::L2V5 {
        return;
    }
    // A value that is not a valid SId is rule 10311's document (the attribute check above reports
    // it), so this check sees a value only through its parsed form.
    let Some(value) = value else {
        return;
    };
    let is_celsius = matches!(value.as_str(), "Celsius" | "celsius");
    if is_celsius && version == LevelVersion::L2V2 {
        // Rule 20412 owns the removed predefined unit at Version 2.
        return;
    }
    let admitted = is_celsius && version == LevelVersion::L2V1
        || matches!(
            value.as_str(),
            "substance" | "volume" | "area" | "length" | "time"
        )
        || (BaseUnit::try_from(value.as_str()).is_ok() && value.as_str() != "avogadro");
    if admitted {
        return;
    }
    // The unit definitions of the enclosing model: a value that names one is admitted. The
    // model index holds them, built once per model.
    if Model::for_child_element(element).is_none() {
        return;
    }
    if crate::validation::with_model_index_of(element, |index| {
        index.contains_unit_definition(value.as_str())
    }) {
        return;
    }
    let message = format!(
        "The value of the 'units' attribute on the <parameter> ('{value}') is not a predefined \
         unit, the identifier of a <unitDefinition> in the model, or one of the base units in \
         SBML.",
        value = value.as_str()
    );
    issues.push(SbmlIssue::new("20701", element, &message));
}

#[cfg(test)]
mod tests {
    use crate::Sbml;

    /// Whether `document` reports `id`.
    fn reports(document: &str, id: &str) -> bool {
        Sbml::read_str(document)
            .expect("the test document is well-formed XML")
            .validate()
            .expect("validation runs")
            .iter()
            .any(|issue| issue.rule() == id)
    }

    /// A Level 2 document of the given version carrying one `<parameter>` with `units`.
    fn l2(version: &str, units: &str) -> String {
        let namespace = if version == "1" {
            "http://www.sbml.org/sbml/level2".to_string()
        } else {
            format!("http://www.sbml.org/sbml/level2/version{version}")
        };
        format!(
            r#"<sbml xmlns="{namespace}" level="2" version="{version}">
                 <model>
                   <listOfParameters>
                     <parameter id="p" units="{units}" value="1"/>
                   </listOfParameters>
                 </model>
               </sbml>"#
        )
    }

    /// ### Rule 20701, the kinetic-law parameters
    /// At Level 2 a `<parameter>` of a kinetic law is a `Parameter` of the specification, so an
    /// unknown unit on it reports `20701` at Versions 1 to 4 too, and a unit definition of the
    /// model admits it.
    #[test]
    fn a_kinetic_law_parameter_unit_reports_20701_at_level_2() {
        let document = |version: &str, units: &str| {
            let namespace = if version == "1" {
                "http://www.sbml.org/sbml/level2".to_string()
            } else {
                format!("http://www.sbml.org/sbml/level2/version{version}")
            };
            format!(
                r#"<sbml xmlns="{namespace}" level="2" version="{version}">
                     <model>
                       <listOfUnitDefinitions>
                         <unitDefinition id="perSecond"><listOfUnits><unit kind="second" exponent="-1"/></listOfUnits></unitDefinition>
                       </listOfUnitDefinitions>
                       <listOfCompartments><compartment id="c"/></listOfCompartments>
                       <listOfSpecies><species id="s" compartment="c" initialAmount="1"/></listOfSpecies>
                       <listOfReactions><reaction id="r">
                         <listOfReactants><speciesReference species="s"/></listOfReactants>
                         <kineticLaw>
                           <math xmlns="http://www.w3.org/1998/Math/MathML"><ci>k</ci></math>
                           <listOfParameters><parameter id="k" value="1" units="{units}"/></listOfParameters>
                         </kineticLaw>
                       </reaction></listOfReactions>
                     </model>
                   </sbml>"#
            )
        };
        for version in ["1", "2", "3", "4"] {
            assert!(
                reports(&document(version, "bogomips"), "20701"),
                "L2V{version}: an unknown kinetic-law parameter unit reports 20701"
            );
            assert!(
                !reports(&document(version, "perSecond"), "20701"),
                "L2V{version}: a unit definition of the model is admitted"
            );
        }
        // Version 2: the removed Celsius is rule 20412's report, on the parameter itself.
        let celsius = document("2", "Celsius");
        assert!(
            reports(&celsius, "20412") && !reports(&celsius, "20701"),
            "L2V2: a kinetic-law parameter in Celsius reports 20412 alone"
        );
    }

    /// ### Rule 20701
    /// A parameter unit that is neither a predefined token nor the identifier of a unit definition
    /// of the model reports `20701`, at Level 2 Versions 1 to 4 - the versions whose text states
    /// the rule under this number. The suite's fail documents (`units="bogomips"` at every version
    /// they exist for) and pass documents (the base-unit table, the five role identifiers, the
    /// Version 1 `celsius`, a definition of the model) pin both sides.
    #[test]
    fn the_parameter_units_reference_reports_20701_at_versions_1_to_4() {
        for version in ["1", "2", "3", "4"] {
            assert!(
                reports(&l2(version, "bogomips"), "20701"),
                "version {version}: the unknown token reports"
            );
            assert!(
                reports(&l2(version, "nosuchunitdef"), "20701"),
                "version {version}: the dangling reference reports"
            );
            for admitted in [
                "litre",
                "mole",
                "dimensionless",
                "substance",
                "volume",
                "area",
                "length",
                "time",
            ] {
                assert!(
                    !reports(&l2(version, admitted), "20701"),
                    "version {version}: '{admitted}' is admitted"
                );
            }
        }
        // The Version 1 spellings of the then-predefined Celsius are legal units there.
        for units in ["Celsius", "celsius"] {
            assert!(
                !reports(&l2("1", units), "20701"),
                "version 1: '{units}' is a legal unit"
            );
        }
        // At Version 2 the two spellings belong to 20412 (the removed predefined unit), which
        // reports them; 20701 stays silent (brief 3.5). At Versions 3 and 4 they are ordinary
        // unknown tokens again.
        for units in ["Celsius", "celsius"] {
            let document = l2("2", units);
            assert!(
                !reports(&document, "20701") && reports(&document, "20412"),
                "version 2: '{units}' belongs to 20412"
            );
            for version in ["3", "4"] {
                assert!(
                    reports(&l2(version, units), "20701"),
                    "version {version}: '{units}' is an unknown token again"
                );
            }
        }
        // A definition of the model admits its identifier.
        let document = r#"<sbml xmlns="http://www.sbml.org/sbml/level2/version2" level="2" version="2">
             <model>
               <listOfUnitDefinitions>
                 <unitDefinition id="mmls"><listOfUnits><unit kind="metre"/></listOfUnits></unitDefinition>
               </listOfUnitDefinitions>
               <listOfParameters>
                 <parameter id="p" units="mmls" value="1"/>
               </listOfParameters>
             </model>
           </sbml>"#;
        assert!(
            !reports(document, "20701"),
            "the definition of the model admits its id"
        );
    }

    /// ### Rule 20701, the versions that state another number
    /// Level 2 Version 5 and Level 3 state the requirement under `10313`, whose check owns the
    /// shape (the suite's `10313-fail-01-03/04-sev2-l2v5` documents and the reference
    /// implementation's `10313` at Level 3 Version 1 pin it), so `20701` stays silent there.
    #[test]
    fn the_version_5_and_level_3_shapes_belong_to_10313() {
        let document = l2("5", "bogomips");
        assert!(
            !reports(&document, "20701") && reports(&document, "10313"),
            "version 5: 10313 reports the unknown token"
        );
        let document = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1">
             <model>
               <listOfParameters>
                 <parameter id="p" units="bogomips" constant="true"/>
               </listOfParameters>
             </model>
           </sbml>"#;
        assert!(
            !reports(document, "20701") && reports(document, "10313"),
            "level 3: 10313 reports the unknown token"
        );
    }
}
