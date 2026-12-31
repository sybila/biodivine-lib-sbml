//! The value rules of the Flux Balance Constraints package: one document that breaks a single rule
//! and the same document with the well-formed value, on every published version of the package.
//!
//! The rules under test are the rows of
//! [`PACKAGE_VALUE_RULES`](crate::constants::package_value_rules) that this stage's rules added -
//! the syntax of the `fbc:id` of the identifier-carrying classes (`fbc-10302`), the `fbc:required`
//! of the document root (`fbc-20102`, `fbc-20103`), the `fbc:activeObjective` of the objectives
//! container (`fbc-20207`), the `fbc:reaction` and the `fbc:variableType` of a flux objective
//! (`fbc-20605`, `fbc-20609`), the upper flux bound of a reaction (`fbc-20704`), and the two
//! identifiers of the gene-product classes (`fbc-20804`, `fbc-20904`). A value rule is bound by
//! every published version of its package (the module documentation of the table states the
//! reach), so every test runs the pair over [`FBC_NAMESPACE_URLS`].
use crate::constants::namespaces::FBC_NAMESPACE_URLS;
use crate::Sbml;
use crate::SbmlIssue;
use std::collections::BTreeSet;

/// A document that reports nothing: one compartment, one reaction with a gene-product association
/// over one gene product, and one objective over the reaction. `root_extra` replaces the `fbc:required`
/// attribute of the `<sbml>` element, and the four `inject` strings replace the default attributes
/// of the objectives container, the flux objective, the reaction and the gene-product reference.
fn document(version: &str, root_required: &str, inject: Inject) -> String {
    format!(
        r#"<sbml xmlns="{core}" level="3" version="2"
                 xmlns:fbc="{version}" fbc:required="{root_required}">
             <model id="m" fbc:strict="false">
               <listOfCompartments><compartment id="c" constant="true" units="dimensionless"/></listOfCompartments>
               <fbc:listOfGeneProducts>
                 <fbc:geneProduct fbc:id="g" fbc:label="b"/>
               </fbc:listOfGeneProducts>
               <fbc:listOfObjectives {list_of_objectives}>
                 <fbc:objective fbc:id="o" fbc:type="maximize">
                   <fbc:listOfFluxObjectives>
                     <fbc:fluxObjective fbc:coefficient="1" {flux_objective}/>
                   </fbc:listOfFluxObjectives>
                 </fbc:objective>
               </fbc:listOfObjectives>
               <listOfReactions>
                 <reaction id="r" reversible="false" {reaction}>
                   <fbc:geneProductAssociation fbc:id="a">
                     <fbc:geneProductRef {gene_product_ref}/>
                   </fbc:geneProductAssociation>
                 </reaction>
               </listOfReactions>
             </model>
           </sbml>"#,
        core = crate::URL_SBML_CORE,
        list_of_objectives = inject.list_of_objectives,
        flux_objective = inject.flux_objective,
        reaction = inject.reaction,
        gene_product_ref = inject.gene_product_ref,
    )
}

/// The attributes a test injects into the otherwise clean document; the clean value of each slot
/// is what the fixture writes, so a test that varies a slot replaces the attribute whole and
/// never duplicates it.
#[derive(Default)]
struct Inject {
    list_of_objectives: &'static str,
    flux_objective: &'static str,
    reaction: &'static str,
    gene_product_ref: &'static str,
}

impl Inject {
    /// The clean document: the fixture's own attributes.
    fn clean() -> Self {
        Self {
            list_of_objectives: r#"fbc:activeObjective="o""#,
            flux_objective: r#"fbc:reaction="r""#,
            reaction: "",
            gene_product_ref: r#"fbc:geneProduct="g""#,
        }
    }

    /// Replaces the slot `field` names with `attribute`.
    fn with(mut self, field: fn(&mut Self) -> &mut &'static str, attribute: &'static str) -> Self {
        *field(&mut self) = attribute;
        self
    }
}

/// The rules `document(version, root_required, inject)` reports, as a sorted set.
fn rules(version: &str, root_required: &str, inject: Inject) -> BTreeSet<String> {
    crate::test_support::rules_of(&document(version, root_required, inject))
}

/// The clean document reports nothing in any version, so every report below is the injected value
/// and not the fixture.
#[test]
fn the_fixture_is_clean_in_every_version() {
    for version in FBC_NAMESPACE_URLS {
        let reported = rules(version, "false", Inject::clean());
        assert!(
            reported.is_empty(),
            "the fixture of a document that binds {version}: {reported:?}"
        );
    }
}

/// One value rule of an element the fixture varies: the rule a broken value reports, the value
/// that breaks it, the slot it is written to, and the well-formed value of the same slot that
/// reports nothing.
struct ValueRule {
    /// The rule the broken value reports.
    rule: &'static str,
    /// A value the rule does not admit.
    broken: &'static str,
    /// The slot of the document the broken value is written to.
    slot: fn(&mut Inject) -> &mut &'static str,
    /// The well-formed value of the same slot: the document must be silent about the rule.
    fine: &'static str,
}

const VALUE_RULES: &[ValueRule] = &[
    ValueRule {
        rule: "fbc-10302",
        broken: r#"fbc:reaction="r" fbc:id="2bad""#,
        slot: |it| &mut it.flux_objective,
        fine: r#"fbc:reaction="r""#,
    },
    ValueRule {
        rule: "fbc-20207",
        broken: r#"fbc:activeObjective="1obj""#,
        slot: |it| &mut it.list_of_objectives,
        fine: r#"fbc:activeObjective="o""#,
    },
    ValueRule {
        rule: "fbc-20605",
        broken: r#"fbc:reaction="8""#,
        slot: |it| &mut it.flux_objective,
        fine: r#"fbc:reaction="r""#,
    },
    ValueRule {
        rule: "fbc-20609",
        broken: r#"fbc:variableType="cubic""#,
        slot: |it| &mut it.flux_objective,
        fine: r#"fbc:variableType="quadratic""#,
    },
    ValueRule {
        rule: "fbc-20704",
        broken: r#"fbc:upperFluxBound="64""#,
        slot: |it| &mut it.reaction,
        // The well-formed bound names no parameter of the fixture, so `fbc-20706` (the reference
        // rule) reports it; this test is about the syntax rule alone.
        fine: r#"fbc:upperFluxBound="p""#,
    },
    ValueRule {
        rule: "fbc-20904",
        broken: r#"fbc:geneProduct="64""#,
        slot: |it| &mut it.gene_product_ref,
        fine: r#"fbc:geneProduct="g""#,
    },
];

/// A value the rule does not admit is reported under the rule, on every published version of the
/// package, and the well-formed value of the same attribute reports nothing.
#[test]
fn a_broken_value_is_reported_under_its_rule_and_a_well_formed_one_is_silent() {
    for version in FBC_NAMESPACE_URLS {
        for case in VALUE_RULES {
            let broken = rules(
                version,
                "false",
                Inject::clean().with(case.slot, case.broken),
            );
            assert!(
                broken.contains(case.rule),
                "`{}` does not report {} on {version}: {broken:?}",
                case.broken,
                case.rule
            );
            let fine = rules(version, "false", Inject::clean().with(case.slot, case.fine));
            assert!(
                !fine.contains(case.rule),
                "the well-formed `{}` reports {} on {version}: {fine:?}",
                case.fine,
                case.rule
            );
        }
    }
}

/// `fbc-20102` and `fbc-20103` are about the `fbc:required` attribute of the `<sbml>` root: the
/// value that is not a boolean reports `fbc-20102` only, and the boolean that is not `false`
/// reports `fbc-20103` only - the partition the two constraints make between them.
#[test]
fn the_required_attribute_of_the_root_is_partitioned_between_20102_and_20103() {
    for version in FBC_NAMESPACE_URLS {
        // "2" is not a boolean: the type rule reports it, the value rule stays out.
        let reported = rules(version, "2", Inject::clean());
        assert!(
            reported.contains("fbc-20102") && !reported.contains("fbc-20103"),
            "fbc:required=\"2\" on {version}: {reported:?}"
        );
        // A boolean that is not false: the value rule reports it, the type rule stays out.
        let reported = rules(version, "true", Inject::clean());
        assert!(
            reported.contains("fbc-20103") && !reported.contains("fbc-20102"),
            "fbc:required=\"true\" on {version}: {reported:?}"
        );
        // The value the rule requires reports nothing.
        let reported = rules(version, "false", Inject::clean());
        assert!(
            !reported.contains("fbc-20102") && !reported.contains("fbc-20103"),
            "fbc:required=\"false\" on {version}: {reported:?}"
        );
    }
}

/// `fbc-20101`: a document that uses the package must carry `fbc:required` on the `<sbml>` root.
///
/// The sentence is the same in every published version of the package and the corpus's documents
/// for it bind all three, so the check is version-independent; a document that declares no version
/// of the package at all is not a document that uses it, and reports nothing.
#[test]
fn a_document_that_uses_the_package_must_carry_the_required_attribute() {
    for version in FBC_NAMESPACE_URLS {
        let document = format!(
            r#"<sbml xmlns="{core}" level="3" version="2" xmlns:fbc="{version}">
                 <model id="m"/>
               </sbml>"#,
            core = crate::URL_SBML_CORE,
        );
        let reported = crate::test_support::rules_of(&document);
        assert!(reported.contains("fbc-20101"), "on {version}: {reported:?}");

        let document = format!(
            r#"<sbml xmlns="{core}" level="3" version="2" xmlns:fbc="{version}"
                     fbc:required="false">
                 <model id="m"/>
               </sbml>"#,
            core = crate::URL_SBML_CORE,
        );
        let reported = crate::test_support::rules_of(&document);
        assert!(
            !reported.contains("fbc-20101"),
            "on {version}: {reported:?}"
        );
    }

    // A document that declares no version of the package has no content the crate reads as the
    // package's, and the rule about the missing attribute never fires.
    let document = format!(
        r#"<sbml xmlns="{core}" level="3" version="2"><model id="m"/></sbml>"#,
        core = crate::URL_SBML_CORE,
    );
    let reported = crate::test_support::rules_of(&document);
    assert!(!reported.contains("fbc-20101"), "{reported:?}");
}

/// `fbc-20650`: a flux objective that defines `fbc:reaction2` must set `fbc:variableType` to
/// `quadratic`. The rule has no suite document; the four cases below are the partition the text
/// and the two neighbouring rules make: the report is for a `fbc:variableType` the document writes
/// and that is not `quadratic`, and the attribute's absence is `fbc-20603`'s and `fbc-20609`'s.
#[test]
fn a_quadratic_objective_requires_the_quadratic_variable_type() {
    for version in FBC_NAMESPACE_URLS {
        // reaction2 under a linear variableType: the violation, in every published version (the
        // crate's `fbc-20603` row permits both attributes in every version, the union the row
        // documents; the reference implementation admits them in Version 3 alone).
        let reported = rules(
            version,
            "false",
            Inject::clean().with(
                |it| &mut it.flux_objective,
                r#"fbc:reaction="r" fbc:reaction2="r" fbc:variableType="linear""#,
            ),
        );
        assert!(reported.contains("fbc-20650"), "on {version}: {reported:?}");

        // The value the rule requires reports nothing.
        let reported = rules(
            version,
            "false",
            Inject::clean().with(
                |it| &mut it.flux_objective,
                r#"fbc:reaction="r" fbc:reaction2="r" fbc:variableType="quadratic""#,
            ),
        );
        assert!(
            !reported.contains("fbc-20650"),
            "on {version}: {reported:?}"
        );

        // No reaction2: the rule is not armed, and a linear variableType is the value `fbc-20609`
        // admits.
        let reported = rules(
            version,
            "false",
            Inject::clean().with(
                |it| &mut it.flux_objective,
                r#"fbc:reaction="r" fbc:variableType="linear""#,
            ),
        );
        assert!(
            !reported.contains("fbc-20650"),
            "on {version}: {reported:?}"
        );

        // reaction2 and no variableType: the absence is the attribute-set rule's and the syntax
        // rule's business, and this one stays silent.
        let reported = rules(
            version,
            "false",
            Inject::clean().with(
                |it| &mut it.flux_objective,
                r#"fbc:reaction="r" fbc:reaction2="r""#,
            ),
        );
        assert!(
            !reported.contains("fbc-20650"),
            "on {version}: {reported:?}"
        );
    }
}

/// `fbc-20804` is the `fbc:id` of the gene-product association: a malformed one is reported once,
/// on the association, and the well-formed one the fixture writes reports nothing.
#[test]
fn a_malformed_identifier_of_the_association_is_reported_under_fbc_20804() {
    for version in FBC_NAMESPACE_URLS {
        let document = document(version, "false", Inject::clean()).replace(
            r#"<fbc:geneProductAssociation fbc:id="a">"#,
            r#"<fbc:geneProductAssociation fbc:id="2gg">"#,
        );
        let issues = Sbml::read_str(&document).unwrap().validate().unwrap();
        let reported: Vec<&SbmlIssue> = issues
            .iter()
            .filter(|issue| issue.rule() == "fbc-20804")
            .collect();
        assert_eq!(reported.len(), 1, "fbc-20804 on {version}: {reported:?}");
        assert_eq!(
            reported[0].element().local_name().as_str(),
            "geneProductAssociation"
        );
    }
}

/// The four rules whose subject is a reference report the syntax rule on a value that is not an
/// identifier, because such a value names no object either (the reference check resolves the raw
/// value); the reference rules join them in the document pass, and the pairing test below
/// (`a_malformed_reference_value_reports_the_syntax_rule_and_the_reference_rule`) pins the pair.
#[test]
fn a_malformed_reference_value_reports_its_syntax_rule() {
    for version in FBC_NAMESPACE_URLS {
        let reported = rules(
            version,
            "false",
            Inject::clean().with(
                |it| &mut it.list_of_objectives,
                r#"fbc:activeObjective="1obj""#,
            ),
        );
        assert!(reported.contains("fbc-20207"), "on {version}: {reported:?}");

        let reported = rules(
            version,
            "false",
            Inject::clean().with(|it| &mut it.flux_objective, r#"fbc:reaction="8""#),
        );
        assert!(reported.contains("fbc-20605"), "on {version}: {reported:?}");

        let reported = rules(
            version,
            "false",
            Inject::clean().with(|it| &mut it.gene_product_ref, r#"fbc:geneProduct="64""#),
        );
        assert!(reported.contains("fbc-20904"), "on {version}: {reported:?}");
    }
}

/// `fbc-20208` and `fbc-20606` are the two references the package's document walk resolves: a
/// well-formed identifier that names no objective, respectively no reaction, is reported, and the
/// identifier the fixture resolves reports nothing. The attribute's absence is the attribute-set
/// rule's (`fbc-20206`, `fbc-20603`) and not this one's, so a document that writes no
/// `fbc:activeObjective`, respectively no `fbc:reaction`, stays silent here.
#[test]
fn a_dangling_reference_is_reported_and_a_resolved_one_is_silent() {
    for version in FBC_NAMESPACE_URLS {
        // A well-formed identifier that names no objective of the model (the fixture's one
        // objective is `o`).
        let reported = rules(
            version,
            "false",
            Inject::clean().with(
                |it| &mut it.list_of_objectives,
                r#"fbc:activeObjective="nope""#,
            ),
        );
        assert!(reported.contains("fbc-20208"), "on {version}: {reported:?}");

        // The fixture's own reference resolves, and the clean document reports nothing.
        let reported = rules(version, "false", Inject::clean());
        assert!(
            !reported.contains("fbc-20208"),
            "on {version}: {reported:?}"
        );

        // A well-formed identifier that names no reaction of the model (the fixture's one
        // reaction is `r`).
        let reported = rules(
            version,
            "false",
            Inject::clean().with(|it| &mut it.flux_objective, r#"fbc:reaction="nope""#),
        );
        assert!(reported.contains("fbc-20606"), "on {version}: {reported:?}");

        let reported = rules(version, "false", Inject::clean());
        assert!(
            !reported.contains("fbc-20606"),
            "on {version}: {reported:?}"
        );

        // The absence of the attribute is the attribute-set rule's business: a document that
        // writes neither attribute reports neither reference rule (the two attributes are absent,
        // and `fbc-20206` and `fbc-20603` own that mistake).
        let reported = rules(
            version,
            "false",
            Inject::clean()
                .with(|it| &mut it.list_of_objectives, "")
                .with(|it| &mut it.flux_objective, ""),
        );
        assert!(
            !reported.contains("fbc-20208") && !reported.contains("fbc-20606"),
            "on {version}: {reported:?}"
        );
    }
}

/// The syntax rule and the reference rule of a malformed reference report together: the corpus's
/// `fbc-20207`, `fbc-20605`, `fbc-20704` and `fbc-20904` documents each expect both, and a value
/// that is not an identifier names no object either.
#[test]
fn a_malformed_reference_value_reports_the_syntax_rule_and_the_reference_rule() {
    for version in FBC_NAMESPACE_URLS {
        let reported = rules(
            version,
            "false",
            Inject::clean().with(
                |it| &mut it.list_of_objectives,
                r#"fbc:activeObjective="1obj""#,
            ),
        );
        assert!(
            reported.contains("fbc-20207") && reported.contains("fbc-20208"),
            "fbc-20207 and its reference rule on {version}: {reported:?}"
        );

        let reported = rules(
            version,
            "false",
            Inject::clean().with(|it| &mut it.flux_objective, r#"fbc:reaction="8""#),
        );
        assert!(
            reported.contains("fbc-20605") && reported.contains("fbc-20606"),
            "fbc-20605 and its reference rule on {version}: {reported:?}"
        );

        let reported = rules(
            version,
            "false",
            Inject::clean().with(|it| &mut it.reaction, r#"fbc:upperFluxBound="64""#),
        );
        assert!(
            reported.contains("fbc-20704") && reported.contains("fbc-20706"),
            "fbc-20704 and its reference rule on {version}: {reported:?}"
        );

        let reported = rules(
            version,
            "false",
            Inject::clean().with(|it| &mut it.gene_product_ref, r#"fbc:geneProduct="64""#),
        );
        assert!(
            reported.contains("fbc-20904") && reported.contains("fbc-20908"),
            "fbc-20904 and its reference rule on {version}: {reported:?}"
        );
    }
}
