//! The tests of the branch rules: the table, the ancestry walk, and one breaking and one passing
//! document per rule.

use crate::test_support::rules_of;

use super::{branches_for, is_derived_from, SboSubject};
use crate::constants::version::LevelVersion;

/// The branches a subject states, for the tests that pin the table.
fn branches(subject: SboSubject, version: LevelVersion) -> Option<Vec<String>> {
    branches_for(subject, version).map(|it| it.iter().map(|s| s.to_string()).collect())
}

// ---------------------------------------------------------------------------------------------
// The branch table
// ---------------------------------------------------------------------------------------------

#[test]
fn the_table_states_the_level_3_branch_of_every_rule() {
    // The branches the rule texts of both Level 3 versions state, read from
    // `sbml-level-3/version-2/core/spec/validation-rules/` (the work list's `spec:` files). The
    // three rules whose text moved between the versions are the ones that pin: the parameter
    // (`SBO:0000002` before Version 2, `SBO:0000545` in it), the compartment and the species
    // (`SBO:0000240` before, `SBO:0000236` in it), and the model (Version 2 added the
    // modeling-framework branch).
    assert_eq!(
        branches(SboSubject::Model, LevelVersion::L3V1),
        Some(vec!["SBO:0000231".to_string()])
    );
    assert_eq!(
        branches(SboSubject::Model, LevelVersion::L3V2),
        Some(vec!["SBO:0000231".to_string(), "SBO:0000004".to_string()])
    );
    for subject in [
        SboSubject::FunctionDefinition,
        SboSubject::InitialAssignment,
        SboSubject::Rule,
        SboSubject::Constraint,
        SboSubject::EventAssignment,
        SboSubject::Trigger,
        SboSubject::Delay,
    ] {
        for version in [LevelVersion::L3V1, LevelVersion::L3V2] {
            assert_eq!(
                branches(subject, version),
                Some(vec!["SBO:0000064".to_string()]),
                "{subject:?} states the mathematical-expression branch in {version:?}"
            );
        }
    }
    assert_eq!(
        branches(SboSubject::Parameter, LevelVersion::L3V1),
        Some(vec!["SBO:0000002".to_string()])
    );
    assert_eq!(
        branches(SboSubject::Parameter, LevelVersion::L3V2),
        Some(vec!["SBO:0000545".to_string()])
    );
    assert_eq!(
        branches(SboSubject::Reaction, LevelVersion::L3V1),
        Some(vec!["SBO:0000231".to_string()])
    );
    assert_eq!(
        branches(SboSubject::Reaction, LevelVersion::L3V2),
        Some(vec!["SBO:0000231".to_string()])
    );
    // The species references: the participant role in both Level 3 versions (the role sentence of
    // the text is guidance; see the module documentation).
    for subject in [
        SboSubject::Reactant,
        SboSubject::Product,
        SboSubject::Modifier,
    ] {
        for version in [LevelVersion::L3V1, LevelVersion::L3V2] {
            assert_eq!(
                branches(subject, version),
                Some(vec!["SBO:0000003".to_string()]),
                "{subject:?} states the participant-role branch in {version:?}"
            );
        }
    }
    assert_eq!(
        branches(SboSubject::KineticLaw, LevelVersion::L3V1),
        Some(vec!["SBO:0000001".to_string()])
    );
    assert_eq!(
        branches(SboSubject::KineticLaw, LevelVersion::L3V2),
        Some(vec!["SBO:0000001".to_string()])
    );
    assert_eq!(
        branches(SboSubject::Event, LevelVersion::L3V1),
        Some(vec!["SBO:0000231".to_string()])
    );
    assert_eq!(
        branches(SboSubject::Event, LevelVersion::L3V2),
        Some(vec!["SBO:0000231".to_string()])
    );
    assert_eq!(
        branches(SboSubject::Compartment, LevelVersion::L3V1),
        Some(vec!["SBO:0000240".to_string()])
    );
    assert_eq!(
        branches(SboSubject::Compartment, LevelVersion::L3V2),
        Some(vec!["SBO:0000236".to_string()])
    );
    assert_eq!(
        branches(SboSubject::Species, LevelVersion::L3V1),
        Some(vec!["SBO:0000240".to_string()])
    );
    assert_eq!(
        branches(SboSubject::Species, LevelVersion::L3V2),
        Some(vec!["SBO:0000236".to_string()])
    );
    // The local parameter: both Level 3 versions (see the module documentation), the
    // quantitative-parameter branch of each version's vocabulary.
    assert_eq!(
        branches(SboSubject::LocalParameter, LevelVersion::L3V1),
        Some(vec!["SBO:0000002".to_string()])
    );
    assert_eq!(
        branches(SboSubject::LocalParameter, LevelVersion::L3V2),
        Some(vec!["SBO:0000545".to_string()])
    );
    // The container element: Version 2 alone.
    assert_eq!(
        branches(SboSubject::SbmlRoot, LevelVersion::L3V2),
        Some(vec!["SBO:0000004".to_string()])
    );
    assert_eq!(branches(SboSubject::SbmlRoot, LevelVersion::L3V1), None);
}

#[test]
fn the_table_carries_the_level_2_branches_for_w9() {
    // The Level 2 rows are data: W9 turns the Level 2 checks on and consumes them, and the check
    // itself is gated to Level 3 until then. The rows are the branches the Level 2 texts state
    // (the Version 3 macros resolve through the `config.tex` of each version; see the module
    // documentation), with the two documented disagreements recorded there.
    // 10714/10715, the CompartmentType and SpeciesType rules: the participant-physical branch in
    // Version 3, the material-entity branch in Versions 4 and 5.
    for subject in [SboSubject::CompartmentType, SboSubject::SpeciesType] {
        assert_eq!(
            branches(subject, LevelVersion::L2V3),
            Some(vec!["SBO:0000236".to_string()]),
            "{subject:?} in L2V3"
        );
        for version in [LevelVersion::L2V4, LevelVersion::L2V5] {
            assert_eq!(
                branches(subject, version),
                Some(vec!["SBO:0000240".to_string()]),
                "{subject:?} in {version:?}"
            );
        }
        assert_eq!(branches(subject, LevelVersion::L2V2), None);
        // The Level 2 classes have no Level 3 row: the rules are Level 2 only.
        assert_eq!(branches(subject, LevelVersion::L3V1), None);
        assert_eq!(branches(subject, LevelVersion::L3V2), None);
    }
    // The reaction and the event: the event branch (`sboevent` = SBO:0000231) in every Level 2
    // version, the Version 2 prose's modeling-framework reading recorded in the module
    // documentation.
    for subject in [SboSubject::Reaction, SboSubject::Event] {
        for version in [
            LevelVersion::L2V2,
            LevelVersion::L2V3,
            LevelVersion::L2V4,
            LevelVersion::L2V5,
        ] {
            assert_eq!(
                branches(subject, version),
                Some(vec!["SBO:0000231".to_string()]),
                "{subject:?} in {version:?}"
            );
        }
    }
    // The species references: the role hierarchies in Versions 2 and 3 (the text is explicit),
    // the participant role in Versions 4 and 5 (the Level 3 shape).
    for (subject, role) in [
        (SboSubject::Reactant, "SBO:0000010"),
        (SboSubject::Product, "SBO:0000011"),
        (SboSubject::Modifier, "SBO:0000019"),
    ] {
        for version in [LevelVersion::L2V2, LevelVersion::L2V3] {
            assert_eq!(
                branches(subject, version),
                Some(vec![role.to_string()]),
                "{subject:?} in {version:?}"
            );
        }
        for version in [LevelVersion::L2V4, LevelVersion::L2V5] {
            assert_eq!(
                branches(subject, version),
                Some(vec!["SBO:0000003".to_string()]),
                "{subject:?} in {version:?}"
            );
        }
    }
    // The compartment and the species: the participant-physical branch in Versions 2 and 3, the
    // material-entity branch in Versions 4 and 5.
    for subject in [SboSubject::Compartment, SboSubject::Species] {
        for version in [LevelVersion::L2V2, LevelVersion::L2V3] {
            assert_eq!(
                branches(subject, version),
                Some(vec!["SBO:0000236".to_string()]),
                "{subject:?} in {version:?}"
            );
        }
        for version in [LevelVersion::L2V4, LevelVersion::L2V5] {
            assert_eq!(
                branches(subject, version),
                Some(vec!["SBO:0000240".to_string()]),
                "{subject:?} in {version:?}"
            );
        }
    }
    // The model: the framework branch in Versions 2 and 3, the interaction branch in 4 and 5.
    for version in [LevelVersion::L2V2, LevelVersion::L2V3] {
        assert_eq!(
            branches(SboSubject::Model, version),
            Some(vec!["SBO:0000004".to_string()]),
            "model in {version:?}"
        );
    }
    for version in [LevelVersion::L2V4, LevelVersion::L2V5] {
        assert_eq!(
            branches(SboSubject::Model, version),
            Some(vec!["SBO:0000231".to_string()]),
            "model in {version:?}"
        );
    }
    // The parameter, the rate law and the mathematical-expression classes: one branch in every
    // Level 2 version.
    for version in [
        LevelVersion::L2V2,
        LevelVersion::L2V3,
        LevelVersion::L2V4,
        LevelVersion::L2V5,
    ] {
        assert_eq!(
            branches(SboSubject::Parameter, version),
            Some(vec!["SBO:0000002".to_string()])
        );
        assert_eq!(
            branches(SboSubject::KineticLaw, version),
            Some(vec!["SBO:0000001".to_string()])
        );
        for subject in [
            SboSubject::FunctionDefinition,
            SboSubject::InitialAssignment,
            SboSubject::Rule,
            SboSubject::Constraint,
            SboSubject::EventAssignment,
            SboSubject::Trigger,
            SboSubject::Delay,
        ] {
            assert_eq!(
                branches(subject, version),
                Some(vec!["SBO:0000064".to_string()]),
                "{subject:?} in {version:?}"
            );
        }
    }
    // The local parameter and the container element have no Level 2 row: neither the Level 2
    // specifications nor the suite state a branch for them.
    assert_eq!(
        branches(SboSubject::LocalParameter, LevelVersion::L2V3),
        None
    );
    assert_eq!(branches(SboSubject::SbmlRoot, LevelVersion::L2V3), None);
}

#[test]
fn every_branch_of_the_table_is_a_term_of_the_ontology() {
    // A branch that the ontology table does not hold would make the rule unsatisfiable (no term
    // can be derived from a term the check cannot place), so every branch is a term of the table.
    for row in super::SBO_BRANCHES {
        for branch in row.branches {
            assert!(
                crate::constants::sbo::sbo_term(branch).is_some(),
                "the branch {branch} of {:?} in {:?} is not a term of the ontology table",
                row.subject,
                row.level_version
            );
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The ancestry walk
// ---------------------------------------------------------------------------------------------

#[test]
fn a_term_with_two_parents_is_derived_when_any_chain_reaches_the_branch() {
    // `SBO:0000243` ("gene") has two parents, `SBO:0000240` ("material entity") and
    // `SBO:0000404` ("unit of genetic information"), and only the first of the two chains
    // reaches `SBO:0000240`: the chain through `SBO:0000404` runs
    // `SBO:0000241` -> `SBO:0000236` -> the root and stops there. A check that followed one
    // parent chain only would report a species whose term is `SBO:0000243` in a Level 3
    // Version 1 document; the walk follows every parent.
    assert!(is_derived_from("SBO:0000243", &["SBO:0000240"]));
    assert!(is_derived_from("SBO:0000243", &["SBO:0000236"]));
    assert!(!is_derived_from("SBO:0000243", &["SBO:0000004"]));
    // `SBO:0000225` is the suite's own calibration: the pass document
    // `10703-pass-00-04-sev1-l3v1` carries it on a parameter and expects no report, and both
    // of its parent chains (`SBO:0000346` and `SBO:0000002`) reach the parameter branches.
    assert!(is_derived_from("SBO:0000225", &["SBO:0000545"]));
    assert!(is_derived_from("SBO:0000225", &["SBO:0000002"]));
    // A term whose parents never reach the branch is not derived from it.
    assert!(!is_derived_from(
        "SBO:0000225",
        &["SBO:0000231", "SBO:0000004"]
    ));
}

#[test]
fn the_branch_itself_counts_as_derived() {
    assert!(is_derived_from("SBO:0000231", &["SBO:0000231"]));
    assert!(is_derived_from("SBO:0000240", &["SBO:0000240"]));
    // A term one step below the branch is derived from it.
    assert!(is_derived_from("SBO:0000010", &["SBO:0000003"]));
    // A term whose ancestry stops above the branch is not.
    assert!(!is_derived_from("SBO:0000064", &["SBO:0000003"]));
}

#[test]
fn a_term_of_another_branch_is_not_derived() {
    // The rate law is a mathematical expression, and the mathematical expression is not a rate
    // law: the branch of the kinetic law rejects it.
    assert!(is_derived_from("SBO:0000001", &["SBO:0000064"]));
    assert!(!is_derived_from("SBO:0000064", &["SBO:0000001"]));
    // The material entity is a physical entity representation, and not the other way round.
    assert!(is_derived_from("SBO:0000240", &["SBO:0000236"]));
    assert!(!is_derived_from("SBO:0000236", &["SBO:0000240"]));
    // A term the ontology does not hold is derived from nothing.
    assert!(!is_derived_from("SBO:0009999", &["SBO:0000003"]));
}

// ---------------------------------------------------------------------------------------------
// The end-to-end documents: one that breaks the rule and one that is fine, per rule
// ---------------------------------------------------------------------------------------------

const MATHML: &str = "http://www.w3.org/1998/Math/MathML";

/// A Level 3 document of the given version whose root carries `root_attributes`, whose model
/// carries `model_attributes` and whose model body is `body`.
fn document(version: u8, root_attributes: &str, model_attributes: &str, body: &str) -> String {
    let root = if root_attributes.is_empty() {
        String::new()
    } else {
        format!(" {root_attributes}")
    };
    let model = if model_attributes.is_empty() {
        String::new()
    } else {
        format!(" {model_attributes}")
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version{version}/core" level="3" version="{version}"{root}>
  <model{model}>{body}</model>
</sbml>"#
    )
}

/// The species block with `attributes` on its `<species>`.
fn species(attributes: &str) -> String {
    format!(
        r#"<listOfCompartments><compartment id="c" size="1" constant="true"/></listOfCompartments>
    <listOfSpecies><species id="s" compartment="c" initialConcentration="1"
      hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false" {attributes}/></listOfSpecies>"#
    )
}

/// Rule 10701: the model's own term.
#[test]
fn the_model_term_must_be_derived_from_its_branch() {
    // Version 1 states the interaction branch; `SBO:0000375` is a child of it and passes,
    // `SBO:0000225` (a quantitative parameter) breaks the rule.
    let passing = document(1, "", r#"sboTerm="SBO:0000375""#, "");
    assert!(!rules_of(&passing).contains("10701"));
    let breaking = document(1, "", r#"sboTerm="SBO:0000225""#, "");
    assert!(rules_of(&breaking).contains("10701"));
    // Version 2 added the modeling-framework branch: the same model passes there with
    // `SBO:0000004`, and the branch term itself counts as derived.
    let framework = document(2, "", r#"sboTerm="SBO:0000004""#, "");
    assert!(!rules_of(&framework).contains("10701"));
    let interaction = document(2, "", r#"sboTerm="SBO:0000231""#, "");
    assert!(!rules_of(&interaction).contains("10701"));
    // The suite's pass document for Version 1 with the framework term (`10701-pass-00-08-sev1-l3v1`)
    // is a known difference: the Version 1 text states the single interaction branch.
    let version_1_framework = document(1, "", r#"sboTerm="SBO:0000004""#, "");
    assert!(rules_of(&version_1_framework).contains("10701"));
}

/// Rule 10702: the function definition's term.
#[test]
fn the_function_definition_term_must_be_derived_from_its_branch() {
    let function = |term: &str| {
        document(
            2,
            "",
            "",
            &format!(
                r#"<listOfFunctionDefinitions>
      <functionDefinition id="f" sboTerm="{term}">
        <math xmlns="{MATHML}"><apply><plus/><ci>1</ci><ci>2</ci></apply></math>
      </functionDefinition>
    </listOfFunctionDefinitions>"#
            ),
        )
    };
    // `SBO:0000005` is a child of the mathematical expression; `SBO:0000236` is not.
    assert!(!rules_of(&function("SBO:0000005")).contains("10702"));
    assert!(rules_of(&function("SBO:0000236")).contains("10702"));
}

/// Rule 10703: the parameter's term, and the branch that moved between the two versions.
#[test]
fn the_parameter_term_must_be_derived_from_its_branch() {
    let parameter = |version: u8, term: &str| {
        document(
            version,
            "",
            "",
            &format!(
                r#"<listOfParameters><parameter id="p" value="1" constant="true" sboTerm="{term}"/></listOfParameters>"#
            ),
        )
    };
    // `SBO:0000006` is a child of `SBO:0000002`, and `SBO:0000002` is a child of `SBO:0000545`:
    // the term satisfies both versions' branches.
    for version in [1, 2] {
        assert!(!rules_of(&parameter(version, "SBO:0000006")).contains("10703"));
    }
    // `SBO:0000546` is a child of `SBO:0000545` that is **not** under `SBO:0000002`: it satisfies
    // the Version 2 branch and breaks the Version 1 one.
    assert!(!rules_of(&parameter(2, "SBO:0000546")).contains("10703"));
    assert!(rules_of(&parameter(1, "SBO:0000546")).contains("10703"));
    // `SBO:0000010` (reactant) is under neither branch.
    assert!(rules_of(&parameter(1, "SBO:0000010")).contains("10703"));
    assert!(rules_of(&parameter(2, "SBO:0000010")).contains("10703"));
}

/// Rule 10704: the initial assignment's term.
#[test]
fn the_initial_assignment_term_must_be_derived_from_its_branch() {
    let initial = |term: &str| {
        document(
            2,
            "",
            "",
            &format!(
                r#"<listOfParameters><parameter id="p" value="1" constant="true"/></listOfParameters>
      <listOfInitialAssignments>
        <initialAssignment symbol="p" sboTerm="{term}">
          <math xmlns="{MATHML}"><cn>1</cn></math>
        </initialAssignment>
      </listOfInitialAssignments>"#
            ),
        )
    };
    assert!(!rules_of(&initial("SBO:0000001")).contains("10704"));
    assert!(rules_of(&initial("SBO:0000236")).contains("10704"));
}

/// Rule 10705: the rules' term.
#[test]
fn the_rule_term_must_be_derived_from_its_branch() {
    let rule = |tag: &str, term: &str| {
        document(
            2,
            "",
            "",
            &format!(
                r#"<listOfParameters><parameter id="p" value="1" constant="true"/></listOfParameters>
      <listOfRules>
        <{tag} variable="p" sboTerm="{term}">
          <math xmlns="{MATHML}"><cn>1</cn></math>
        </{tag}>
      </listOfRules>"#
            ),
        )
    };
    for tag in ["algebraicRule", "rateRule", "assignmentRule"] {
        assert!(
            !rules_of(&rule(tag, "SBO:0000192")).contains("10705"),
            "{tag} with a rate-law term (a child of the branch) passes"
        );
        assert!(
            rules_of(&rule(tag, "SBO:0000236")).contains("10705"),
            "{tag} with an out-of-branch term reports"
        );
    }
}

/// Rule 10706: the constraint's term.
#[test]
fn the_constraint_term_must_be_derived_from_its_branch() {
    let constraint = |term: &str| {
        document(
            2,
            "",
            "",
            &format!(
                r#"<listOfConstraints>
        <constraint id="k" message="m" sboTerm="{term}">
          <math xmlns="{MATHML}"><eq/><ci>p</ci><cn>1</cn></math>
        </constraint>
      </listOfConstraints>"#
            ),
        )
    };
    assert!(!rules_of(&constraint("SBO:0000391")).contains("10706"));
    assert!(rules_of(&constraint("SBO:0000010")).contains("10706"));
}

/// Rule 10707: the reaction's term.
#[test]
fn the_reaction_term_must_be_derived_from_its_branch() {
    let reaction = |term: &str, version: u8| {
        let fast = if version == 1 { " fast=\"true\"" } else { "" };
        document(
            version,
            "",
            "",
            &format!(
                r#"{}
      <listOfReactions>
        <reaction id="r" reversible="false"{fast} sboTerm="{term}">
          <listOfReactants><speciesReference species="s" stoichiometry="1" constant="true"/></listOfReactants>
        </reaction>
      </listOfReactions>"#,
                species("")
            ),
        )
    };
    // `SBO:0000375` is a child of the interaction branch and passes in both versions;
    // `SBO:0000064` (a mathematical expression) breaks it in both.
    for version in [1, 2] {
        assert!(!rules_of(&reaction("SBO:0000375", version)).contains("10707"));
        assert!(rules_of(&reaction("SBO:0000064", version)).contains("10707"));
    }
}

/// Rule 10708: the species references' terms.
#[test]
fn the_species_reference_terms_must_be_derived_from_the_participant_role() {
    let references = |reactants: &str, products: &str, modifiers: &str, version: u8| {
        let fast = if version == 1 { " fast=\"true\"" } else { "" };
        document(
            version,
            "",
            "",
            &format!(
                r#"{}
      <listOfReactions>
        <reaction id="r" reversible="false"{fast}>
          <listOfReactants>{reactants}</listOfReactants>
          <listOfProducts>{products}</listOfProducts>
          <listOfModifiers>{modifiers}</listOfModifiers>
        </reaction>
      </listOfReactions>"#,
                species("")
            ),
        )
    };
    // The participant role in Level 3 is one branch for the three roles: `SBO:0000010`,
    // `SBO:0000011` and `SBO:0000013` are all under it and pass wherever the reference sits
    // (the suite's `10523-pass-00-10-l3v1` is a reactant carrying the product term and expects
    // no report), while `SBO:0000064` is under none of them.
    for version in [1, 2] {
        let passing = references(
            r#"<speciesReference species="s" stoichiometry="1" constant="true" sboTerm="SBO:0000010"/>"#,
            r#"<speciesReference species="s" stoichiometry="1" constant="true" sboTerm="SBO:0000011"/>"#,
            r#"<modifierSpeciesReference species="s" sboTerm="SBO:0000013"/>"#,
            version,
        );
        assert!(!rules_of(&passing).contains("10708"));
        let breaking = references(
            r#"<speciesReference species="s" stoichiometry="1" constant="true" sboTerm="SBO:0000064"/>"#,
            "",
            r#"<modifierSpeciesReference species="s" sboTerm="SBO:0000064"/>"#,
            version,
        );
        assert!(rules_of(&breaking).contains("10708"));
    }
}

/// Rule 10709: the kinetic law's term.
#[test]
fn the_kinetic_law_term_must_be_derived_from_its_branch() {
    let kinetic = |term: &str, version: u8| {
        let fast = if version == 1 { " fast=\"true\"" } else { "" };
        document(
            version,
            "",
            "",
            &format!(
                r#"{}
      <listOfReactions>
        <reaction id="r" reversible="false"{fast}>
          <kineticLaw sboTerm="{term}">
            <math xmlns="{MATHML}"><cn>1</cn></math>
          </kineticLaw>
        </reaction>
      </listOfReactions>"#,
                species("")
            ),
        )
    };
    // `SBO:0000192` is a child of the rate law and passes; `SBO:0000002` (a parameter) breaks it.
    for version in [1, 2] {
        assert!(!rules_of(&kinetic("SBO:0000192", version)).contains("10709"));
        assert!(rules_of(&kinetic("SBO:0000002", version)).contains("10709"));
    }
}

/// Rules 10710, 10711, 10716 and 10717: the event family.
#[test]
fn the_event_terms_must_be_derived_from_their_branches() {
    let event = |event_term: &str, trigger_term: &str, assignment_term: &str| {
        document(
            2,
            "",
            "",
            &format!(
                r#"{}
      <listOfEvents>
        <event id="e" useValuesFromTriggerTime="true" sboTerm="{event_term}">
          <listOfEventAssignments>
            <eventAssignment variable="s" sboTerm="{assignment_term}">
              <math xmlns="{MATHML}"><cn>1</cn></math>
            </eventAssignment>
          </listOfEventAssignments>
          <trigger persistent="true" initialValue="true" sboTerm="{trigger_term}">
            <math xmlns="{MATHML}"><apply><eq/><cn>1</cn><cn>1</cn></apply></math>
          </trigger>
        </event>
      </listOfEvents>"#,
                species("")
            ),
        )
    };
    // The event and the trigger sit in different branches: the event in the interaction branch
    // (`SBO:0000167` is a child of it), the trigger in the mathematical-expression one
    // (`SBO:0000192` is a child of it).
    let passing = event("SBO:0000167", "SBO:0000192", "SBO:0000005");
    let rules = rules_of(&passing);
    assert!(!rules.contains("10710"));
    assert!(!rules.contains("10711"));
    assert!(!rules.contains("10716"));
    // Break each of the three at once: the document reports all three rules.
    let breaking = event("SBO:0000062", "SBO:0000236", "SBO:0000010");
    let rules = rules_of(&breaking);
    assert!(rules.contains("10710"));
    assert!(rules.contains("10711"));
    assert!(rules.contains("10716"));
}

/// Rule 10717 alone: the delay of a trigger.
#[test]
fn the_delay_term_must_be_derived_from_its_branch() {
    let delay = |term: &str| {
        document(
            2,
            "",
            "",
            &format!(
                r#"{}
      <listOfEvents>
        <event id="e" useValuesFromTriggerTime="true">
          <listOfEventAssignments>
            <eventAssignment variable="s">
              <math xmlns="{MATHML}"><cn>1</cn></math>
            </eventAssignment>
          </listOfEventAssignments>
          <trigger persistent="true" initialValue="true">
            <math xmlns="{MATHML}"><apply><eq/><cn>1</cn><cn>1</cn></apply></math>
          </trigger>
          <delay sboTerm="{term}">
            <math xmlns="{MATHML}"><cn>1</cn></math>
          </delay>
        </event>
      </listOfEvents>"#,
                species("")
            ),
        )
    };
    assert!(!rules_of(&delay("SBO:0000005")).contains("10717"));
    assert!(rules_of(&delay("SBO:0000236")).contains("10717"));
}

/// Rule 10712: the compartment's term, and the branch that moved between the two versions.
#[test]
fn the_compartment_term_must_be_derived_from_its_branch() {
    let compartment = |version: u8, term: &str| {
        document(
            version,
            "",
            "",
            &format!(
                r#"<listOfCompartments><compartment id="c" size="1" constant="true" sboTerm="{term}"/></listOfCompartments>"#
            ),
        )
    };
    // `SBO:0000240` is the Version 1 branch and a child of the Version 2 one: it passes both.
    assert!(!rules_of(&compartment(1, "SBO:0000240")).contains("10712"));
    assert!(!rules_of(&compartment(2, "SBO:0000240")).contains("10712"));
    // `SBO:0000236` is the Version 2 branch itself (the branch term counts as derived) and not
    // under the Version 1 branch: it passes Version 2 and breaks Version 1. This is the reading
    // the module documentation records: libSBML still applies `SBO:0000240` in Version 2.
    assert!(!rules_of(&compartment(2, "SBO:0000236")).contains("10712"));
    assert!(rules_of(&compartment(1, "SBO:0000236")).contains("10712"));
    // `SBO:0000064` is under neither.
    assert!(rules_of(&compartment(1, "SBO:0000064")).contains("10712"));
    assert!(rules_of(&compartment(2, "SBO:0000064")).contains("10712"));
}

/// Rule 10713: the species' term, and the same two-version move as the compartment's.
#[test]
fn the_species_term_must_be_derived_from_its_branch() {
    let document_of = |term: &str, version: u8| {
        let body = species(&format!(r#"sboTerm="{term}""#));
        document(version, "", "", &body)
    };
    assert!(!rules_of(&document_of("SBO:0000240", 1)).contains("10713"));
    assert!(!rules_of(&document_of("SBO:0000240", 2)).contains("10713"));
    // `SBO:0000241` is a child of `SBO:0000236` that is not under `SBO:0000240`: the Version 2
    // branch accepts it, the Version 1 one rejects it (the suite's `20623-pass-00-04-sev1-l3v2`
    // is the Version 2 case of the `SBO:0000236` term, a known difference under this reading).
    assert!(!rules_of(&document_of("SBO:0000241", 2)).contains("10713"));
    assert!(rules_of(&document_of("SBO:0000241", 1)).contains("10713"));
    assert!(!rules_of(&document_of("SBO:0000236", 2)).contains("10713"));
    assert!(rules_of(&document_of("SBO:0000236", 1)).contains("10713"));
    // `SBO:0000243` ("gene") reaches the branch through one of its two parents only; the walk
    // follows every parent, so the term passes both versions (see the multi-parent test).
    assert!(!rules_of(&document_of("SBO:0000243", 1)).contains("10713"));
    assert!(!rules_of(&document_of("SBO:0000243", 2)).contains("10713"));
    assert!(rules_of(&document_of("SBO:0000064", 1)).contains("10713"));
    assert!(rules_of(&document_of("SBO:0000064", 2)).contains("10713"));
}

/// Rule 10718: the local parameter's term, in both Level 3 versions.
#[test]
fn the_local_parameter_term_must_be_derived_from_its_branch() {
    let local = |term: &str, version: u8| {
        let fast = if version == 1 { " fast=\"true\"" } else { "" };
        document(
            version,
            "",
            "",
            &format!(
                r#"{}
      <listOfReactions>
        <reaction id="r" reversible="false"{fast}>
          <kineticLaw>
            <math xmlns="{MATHML}"><ci>p</ci></math>
            <listOfLocalParameters>
              <localParameter id="p" value="1" sboTerm="{term}"/>
            </listOfLocalParameters>
          </kineticLaw>
        </reaction>
      </listOfReactions>"#,
                species("")
            ),
        )
    };
    // `SBO:0000002` is the Version 1 branch and a child of the Version 2 one: it passes both.
    assert!(!rules_of(&local("SBO:0000002", 1)).contains("10718"));
    assert!(!rules_of(&local("SBO:0000002", 2)).contains("10718"));
    // `SBO:0000546` is under the Version 2 branch only; `SBO:0000010` (reactant) under neither.
    assert!(!rules_of(&local("SBO:0000546", 2)).contains("10718"));
    assert!(rules_of(&local("SBO:0000546", 1)).contains("10718"));
    assert!(rules_of(&local("SBO:0000010", 1)).contains("10718"));
    assert!(rules_of(&local("SBO:0000010", 2)).contains("10718"));
}

/// Rule 10719: the container element's term, a Version 2 rule.
#[test]
fn the_container_term_must_be_derived_from_its_branch() {
    let root = |version: u8, term: &str| document(version, &format!(r#"sboTerm="{term}""#), "", "");
    // `SBO:0000062` is a child of the modeling-framework branch and passes; `SBO:0000001` (a rate
    // law) breaks the rule. The rule is Version 2 alone: the same document in Version 1 states no
    // report for it (the container's own rules report the attribute there).
    assert!(!rules_of(&root(2, "SBO:0000062")).contains("10719"));
    assert!(rules_of(&root(2, "SBO:0000001")).contains("10719"));
    assert!(!rules_of(&root(1, "SBO:0000001")).contains("10719"));
}

// ---------------------------------------------------------------------------------------------
// The silence of the check: unknown terms, absent attributes, other levels
// ---------------------------------------------------------------------------------------------

/// A term the ontology table does not hold is reported nowhere (task brief 3.4).
#[test]
fn an_unknown_term_causes_no_report() {
    let species_document = document(2, "", "", &species(r#"sboTerm="SBO:0009999""#));
    let rules = rules_of(&species_document);
    assert!(!rules.contains("10713"));
    let parameter_document = document(
        1,
        "",
        "",
        r#"<listOfParameters><parameter id="p" value="1" constant="true" sboTerm="SBO:0009999"/></listOfParameters>"#,
    );
    assert!(!rules_of(&parameter_document).contains("10703"));
    let root_document = document(2, r#"sboTerm="SBO:0009999""#, "", "");
    assert!(!rules_of(&root_document).contains("10719"));
    // The same term on a reference: no report either.
    let reference_document = document(
        2,
        "",
        "",
        &format!(
            r#"{}
      <listOfReactions>
        <reaction id="r" reversible="false">
          <listOfReactants><speciesReference species="s" stoichiometry="1" constant="true" sboTerm="SBO:0009999"/></listOfReactants>
        </reaction>
      </listOfReactions>"#,
            species("")
        ),
    );
    assert!(!rules_of(&reference_document).contains("10708"));
}

/// An absent attribute states nothing, and a malformed one is reported by `10308` alone.
#[test]
fn an_absent_or_malformed_term_causes_no_branch_report() {
    let absent = document(2, "", "", &species(""));
    assert!(!rules_of(&absent).contains("10713"));
    let malformed = document(2, "", "", &species(r#"sboTerm="not-a-term""#));
    let rules = rules_of(&malformed);
    assert!(
        rules.contains("10308"),
        "the syntax rule reports the malformed value"
    );
    assert!(
        !rules.contains("10713"),
        "the branch check stays silent on it"
    );
}

/// Stage W9 turned the levels on: a Level 2 document is checked against the branches of its own
/// version, and W9.2 gave the two Level 2 type classes their call sites, so `10714`/`10715`
/// report here like the rest of the family.
#[test]
fn a_level_2_document_is_checked_against_its_own_branches() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level2/version3" level="2" version="3">
  <model sboTerm="SBO:0000064">
    <listOfCompartmentTypes><compartmentType id="ct" sboTerm="SBO:0000064"/></listOfCompartmentTypes>
    <listOfSpeciesTypes><speciesType id="st" sboTerm="SBO:0000064"/></listOfSpeciesTypes>
    <listOfCompartments><compartment id="c" compartmentType="ct" constant="true" sboTerm="SBO:0000064"/></listOfCompartments>
    <listOfSpecies>
      <species id="s" compartment="c" speciesType="st" initialConcentration="1" boundaryCondition="false" constant="false" sboTerm="SBO:0000064"/>
    </listOfSpecies>
  </model>
</sbml>"#;
    let rules = rules_of(document);
    // The Level 2 branches of the emitted rules report the term `SBO:0000064`, which is derived
    // from neither the Level 2 Version 3 model branch (`SBO:0000004`) nor the compartment and
    // species branch (`SBO:0000236`).
    for id in ["10701", "10712", "10713", "10714", "10715"] {
        assert!(
            rules.contains(id),
            "the Level 2 check of {id} reports the violating term, but the document does not"
        );
    }
    // `10718` states no Level 2 branch (the table has no row for it).
    assert!(
        !rules.contains("10718"),
        "10718 must not fire at Level 2, but the document reports it"
    );
    // A document whose terms sit on the Level 2 Version 3 branches reports none of them.
    let compliant = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level2/version3" level="2" version="3">
  <model sboTerm="SBO:0000004">
    <listOfCompartmentTypes><compartmentType id="ct" sboTerm="SBO:0000236"/></listOfCompartmentTypes>
    <listOfSpeciesTypes><speciesType id="st" sboTerm="SBO:0000236"/></listOfSpeciesTypes>
    <listOfCompartments><compartment id="c" compartmentType="ct" constant="true" sboTerm="SBO:0000236"/></listOfCompartments>
    <listOfSpecies>
      <species id="s" compartment="c" speciesType="st" initialConcentration="1" boundaryCondition="false" constant="false" sboTerm="SBO:0000236"/>
    </listOfSpecies>
  </model>
</sbml>"#;
    let rules = rules_of(compliant);
    for id in ["10701", "10712", "10713", "10714", "10715"] {
        assert!(!rules.contains(id), "the compliant document reports {id}");
    }
}

// ---------------------------------------------------------------------------------------------
// The two Level 2 type classes: 10714 and 10715 (W9.2)
// ---------------------------------------------------------------------------------------------

/// The severities the document reports, as (rule, severity) pairs.
fn issues_of(document: &str) -> Vec<(String, String)> {
    use crate::Sbml;
    let sbml = Sbml::read_str(document).expect("the test document is well-formed XML");
    sbml.validate()
        .expect("validation runs")
        .iter()
        .map(|issue| (issue.rule().to_string(), format!("{:?}", issue.severity())))
        .collect()
}

/// A Level 2 document of the given version whose model carries the two type lists, each holding
/// one object whose `sboTerm` is `term`.
fn l2_type_document(version: &str, term: &str) -> String {
    let namespace = if version == "1" {
        "http://www.sbml.org/sbml/level2".to_string()
    } else {
        format!("http://www.sbml.org/sbml/level2/version{version}")
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="{namespace}" level="2" version="{version}">
  <model>
    <listOfCompartmentTypes><compartmentType id="ct" sboTerm="{term}"/></listOfCompartmentTypes>
    <listOfSpeciesTypes><speciesType id="st" sboTerm="{term}"/></listOfSpeciesTypes>
  </model>
</sbml>"#
    )
}

/// Rules `10714` and `10715`: the `sboTerm` of the two Level 2 type classes, derived from the
/// branch its version states - the participant physical type `SBO:0000236` in Version 3, the
/// material entity `SBO:0000240` in Versions 4 and 5. Version 2 states no numbered rule and the
/// table carries no row, and Level 3 has neither class nor row: the check is silent there.
#[test]
fn the_two_level_2_type_classes_report_their_branch_rules() {
    // Version 3: a term of neither branch reports both rules.
    let breaking = l2_type_document("3", "SBO:0000064");
    let rules = rules_of(&breaking);
    assert!(
        rules.contains("10714") && rules.contains("10715"),
        "the Version 3 document reports both rules: {rules:?}"
    );
    // The suite states the Version 3 severity as an Error.
    for (rule, severity) in issues_of(&breaking) {
        if rule == "10714" || rule == "10715" {
            assert_eq!(
                severity, "Error",
                "the Version 3 report of {rule} is an Error"
            );
        }
    }
    // The Version 3 branch itself: silent.
    let compliant = l2_type_document("3", "SBO:0000236");
    let rules = rules_of(&compliant);
    assert!(
        !rules.contains("10714") && !rules.contains("10715"),
        "the compliant Version 3 document is silent: {rules:?}"
    );
    // Versions 4 and 5: the material-entity branch. The suite states these severities as
    // Warnings (the exception table of `src/validation/severity_exceptions.rs`).
    for version in ["4", "5"] {
        let breaking = l2_type_document(version, "SBO:0000064");
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("10714") && rules.contains("10715"),
            "the Version {version} document reports both rules: {rules:?}"
        );
        for (rule, severity) in issues_of(&breaking) {
            if rule == "10714" || rule == "10715" {
                assert_eq!(
                    severity, "Warning",
                    "the Version {version} report of {rule} is a Warning"
                );
            }
        }
        let compliant = l2_type_document(version, "SBO:0000240");
        let rules = rules_of(&compliant);
        assert!(
            !rules.contains("10714") && !rules.contains("10715"),
            "the compliant Version {version} document is silent: {rules:?}"
        );
        // The Version 3 branch does not satisfy the Versions 4 and 5 text.
        let wrong_branch = l2_type_document(version, "SBO:0000236");
        let rules = rules_of(&wrong_branch);
        assert!(
            rules.contains("10714") && rules.contains("10715"),
            "the Version {version} document with the Version 3 branch reports both: {rules:?}"
        );
    }
    // Version 2 states no numbered rule and the table carries no row: silent.
    let version_2 = l2_type_document("2", "SBO:0000064");
    let rules = rules_of(&version_2);
    assert!(
        !rules.contains("10714") && !rules.contains("10715"),
        "the Version 2 document is silent (no row, no numbered rule): {rules:?}"
    );
    // Level 3 has neither class: the model walk is the Level 2 reading and stays silent.
    let level_3 = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1">
  <model>
    <listOfCompartmentTypes><compartmentType id="ct" sboTerm="SBO:0000064"/></listOfCompartmentTypes>
    <listOfSpeciesTypes><speciesType id="st" sboTerm="SBO:0000064"/></listOfSpeciesTypes>
  </model>
</sbml>"#;
    let rules = rules_of(level_3);
    assert!(
        !rules.contains("10714") && !rules.contains("10715"),
        "the Level 3 document is silent (the classes do not exist there): {rules:?}"
    );
}
