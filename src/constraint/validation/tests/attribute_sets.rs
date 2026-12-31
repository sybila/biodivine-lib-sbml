//! The attribute-set rules of the Flux Balance Constraints classes.
//!
//! Every class of the package states its attribute set in **two** rules: the Core half ("A
//! `FluxObjective` object may have the optional SBML Level 3 Core attributes `metaid` and
//! `sboTerm`. No other attributes from the SBML Level 3 Core namespaces are permitted on a
//! `FluxObjective`" - `fbc-20601`) and the package half ("A `FluxObjective` object must have the
//! required attributes `fbc:reaction`, … No other attributes from the SBML Level 3 Flux Balance
//! Constraints namespace are permitted" - `fbc-20603`). The report of a stray attribute therefore
//! has to be attributed by whether the attribute is in the package's namespace, which is the
//! two-armed row of `type_check::tag_to_attribute_rule_id`; the corpus's `fbc-20501`-`fbc-21201`
//! directories are the documents that expect the Core half and the `fbc-20503`-`fbc-21203` ones the
//! package half.
//!
//! The sentence is the same in every published version of the package, but the *check* was not:
//! the typed walk hands out no typed view of a class of a version this crate does not model, so a
//! Version 1 or Version 3 document reported nothing at all. `crate::constraint::validation`'s
//! element walk is what asks the same two questions of those documents, and the tests below assert
//! both halves on all three versions so that neither can go quiet again.
//!
//! One rule of the family is a *value* rule and is pinned here too, because it was the only
//! attribute of a reaction the tables did not type: `fbc-20703` ("The attribute
//! `fbc:lowerFluxBound` of a `Reaction` must be of the data type `SIdRef`").
use crate::constants::namespaces::{FBC_NAMESPACE_URLS, URL_PACKAGE_FBC_V3};
use crate::Sbml;
use std::collections::BTreeSet;

/// The body of a document that reports nothing: one compartment, one reaction, one objective over
/// it and one gene product. `model_extra` is added to the `<model>` element and `inject` replaces
/// the default `<fbc:objective>`/`<fbc:fluxObjective>`/`<fbc:geneProduct>` attributes.
fn document(version: &str, model_extra: &str, inject: Header) -> String {
    format!(
        r#"<sbml xmlns="{core}" level="3" version="2"
                 xmlns:fbc="{version}" fbc:required="false">
             <model id="m" {model_extra}>
               <listOfCompartments><compartment id="c" constant="true" units="dimensionless"/></listOfCompartments>
               <fbc:listOfGeneProducts {list_of_gene_products}>
                 <fbc:geneProduct fbc:id="g" fbc:label="b" {gene_product}/>
               </fbc:listOfGeneProducts>
               <fbc:listOfObjectives fbc:activeObjective="o" {list_of_objectives}>
                 <fbc:objective fbc:id="o" fbc:type="maximize" {objective}>
                   <fbc:listOfFluxObjectives {list_of_flux_objectives}>
                     <fbc:fluxObjective fbc:reaction="r" fbc:coefficient="1" {flux_objective}/>
                   </fbc:listOfFluxObjectives>
                 </fbc:objective>
               </fbc:listOfObjectives>
               <listOfReactions>
                 <reaction id="r" reversible="false" {reaction}>
                   <fbc:geneProductAssociation fbc:id="a" {association}>
                     <fbc:geneProductRef fbc:geneProduct="g" {gene_product_ref}/>
                   </fbc:geneProductAssociation>
                 </reaction>
               </listOfReactions>
             </model>
           </sbml>"#,
        core = crate::URL_SBML_CORE,
        gene_product = inject.gene_product,
        list_of_gene_products = inject.list_of_gene_products,
        list_of_flux_objectives = inject.list_of_flux_objectives,
        list_of_objectives = inject.list_of_objectives,
        objective = inject.objective,
        flux_objective = inject.flux_objective,
        reaction = inject.reaction,
        association = inject.association,
        gene_product_ref = inject.gene_product_ref,
    )
}

/// The attributes a test injects into the otherwise clean document.
#[derive(Default)]
struct Header {
    gene_product: &'static str,
    list_of_gene_products: &'static str,
    list_of_flux_objectives: &'static str,
    list_of_objectives: &'static str,
    objective: &'static str,
    flux_objective: &'static str,
    reaction: &'static str,
    association: &'static str,
    gene_product_ref: &'static str,
}

/// The rules `document` reports, on the FBC `version`.
fn rules_of(version: &str, model_extra: &str, inject: Header) -> BTreeSet<String> {
    crate::test_support::rules_of(&document(version, model_extra, inject))
}

/// The clean document reports nothing in any version, so every report below is the injected
/// attribute and not the fixture.
#[test]
fn the_fixture_is_clean_in_every_version() {
    for version in FBC_NAMESPACE_URLS {
        let reported = rules_of(version, r#"fbc:strict="false""#, Header::default());
        assert!(
            reported.is_empty(),
            "the fixture of a document that binds {version}: {reported:?}"
        );
    }
}

/// One class of the package and the four names a test needs to vary its attribute set.
struct ClassRow {
    /// The rule that states the Core half of the class's attribute set.
    core_rule: &'static str,
    /// The rule that states the Flux Balance Constraints half of it.
    package_rule: &'static str,
    /// An attribute of the Core namespace the class does not permit.
    core_attribute: &'static str,
    /// An attribute of the package's namespace the class does not permit.
    package_attribute: &'static str,
    /// Puts an attribute into the document's element for this class.
    inject: fn(Header, &'static str) -> Header,
}

/// The four classes whose attributes the tests below vary.
const CLASSES: [ClassRow; 4] = [
    ClassRow {
        core_rule: "fbc-20501",
        package_rule: "fbc-20503",
        core_attribute: r#"compartment="c""#,
        package_attribute: r#"fbc:value="1""#,
        inject: |it, attribute| Header {
            objective: attribute,
            ..it
        },
    },
    ClassRow {
        core_rule: "fbc-20601",
        package_rule: "fbc-20603",
        core_attribute: r#"compartment="c""#,
        package_attribute: r#"fbc:value="1""#,
        inject: |it, attribute| Header {
            flux_objective: attribute,
            ..it
        },
    },
    ClassRow {
        core_rule: "fbc-20901",
        package_rule: "fbc-20903",
        core_attribute: r#"species="s""#,
        package_attribute: r#"fbc:value="1""#,
        inject: |it, attribute| Header {
            gene_product_ref: attribute,
            ..it
        },
    },
    ClassRow {
        core_rule: "fbc-21201",
        package_rule: "fbc-21203",
        core_attribute: r#"species="s""#,
        package_attribute: r#"fbc:value="1""#,
        inject: |it, attribute| Header {
            gene_product: attribute,
            ..it
        },
    },
];

/// A stray *Core* attribute on a class is reported under the class's Core-half rule, and a stray
/// attribute of the package's namespace under its package-half rule - on every published version of
/// the package.
#[test]
fn each_class_reports_its_two_attribute_set_halves_apart() {
    for version in FBC_NAMESPACE_URLS {
        for class in CLASSES {
            // The Core half. The package half of the same element is quiet: a class that permits
            // the attribute of one namespace and refuses the other must not report both.
            let header = (class.inject)(Header::default(), class.core_attribute);
            let reported = rules_of(version, r#"fbc:strict="false""#, header);
            assert!(
                reported.contains(class.core_rule),
                "`{}` on the class of {} in {version}: {reported:?}",
                class.core_attribute,
                class.core_rule
            );
            assert!(
                !reported.contains(class.package_rule),
                "`{}` is a Core attribute and not a violation of {} in {version}: {reported:?}",
                class.core_attribute,
                class.package_rule
            );

            // The package half, over the same element.
            let header = (class.inject)(Header::default(), class.package_attribute);
            let reported = rules_of(version, r#"fbc:strict="false""#, header);
            assert!(
                reported.contains(class.package_rule),
                "`{}` on the class of {} in {version}: {reported:?}",
                class.package_attribute,
                class.package_rule
            );
            assert!(
                !reported.contains(class.core_rule),
                "`{}` is a package attribute and not a violation of {} in {version}: {reported:?}",
                class.package_attribute,
                class.core_rule
            );
        }
    }
}

/// Rules `fbc-20501`, `-20601`, `-20901` and `-21201` permit exactly `metaid` and `sboTerm` of the
/// Core, so a Core `id` or `name` on one of the four classes is reported under the class's
/// Core-half rule - and the two names the sentences *do* permit stay silent. This is the test that
/// keeps the `ALLOWED_ATTRIBUTES` rows tight: a row built from `extended_sbase_attributes!` grants
/// the two names the sentence refuses, and then the Core-half rule has nothing left to report.
///
/// The document is a Level 3 Version 1 one: in a Version 2 document the core `id` and `name` of a
/// class that declares `fbc:id` and `fbc:name` *are* those two attributes
/// (`crate::constants::package_identity`, whose tests pin that half).
#[test]
fn the_core_half_of_every_class_permits_no_core_identifier() {
    for version in FBC_NAMESPACE_URLS {
        for class in CLASSES {
            for attribute in [r#"id="q""#, r#"name="q""#] {
                let header = (class.inject)(Header::default(), attribute);
                let document = document(version, r#"fbc:strict="false""#, header)
                    .replace(
                        crate::URL_SBML_CORE,
                        "http://www.sbml.org/sbml/level3/version1/core",
                    )
                    .replacen(r#"version="2""#, r#"version="1""#, 1);
                let reported = crate::test_support::rules_of(&document);
                assert!(
                    reported.contains(class.core_rule),
                    "`{attribute}` on the class of {} in {version}: {reported:?}",
                    class.core_rule
                );
            }
            for attribute in [r#"metaid="q""#, r#"sboTerm="SBO:0000001""#] {
                let header = (class.inject)(Header::default(), attribute);
                let reported = rules_of(version, r#"fbc:strict="false""#, header);
                assert!(
                    reported.is_empty(),
                    "`{attribute}` is permitted by the Core half of {} in {version}: {reported:?}",
                    class.core_rule
                );
            }
        }
    }
}

/// A required package attribute that is absent is reported by the class's package-half rule, on
/// every published version: the requirement is the same sentence in all three.
#[test]
fn the_required_package_attributes_are_reported_on_every_version() {
    for version in FBC_NAMESPACE_URLS {
        // An attribute cannot be removed by injection, so the clean document is rewritten without it.
        let without_type = document(version, r#"fbc:strict="false""#, Header::default())
            .replace(r#" fbc:type="maximize""#, "");
        let reported: BTreeSet<&'static str> = Sbml::read_str(&without_type)
            .expect("well-formed XML")
            .validate()
            .expect("validation cannot be cancelled")
            .into_iter()
            .map(|issue| issue.rule())
            .collect();
        assert!(
            reported.contains("fbc-20503"),
            "an <objective> without `fbc:type` in {version}: {reported:?}"
        );

        // The attribute cannot be removed by injection, so the document is rewritten without it.
        let without_coefficient = document(version, r#"fbc:strict="false""#, Header::default())
            .replace(
                r#" fbc:reaction="r" fbc:coefficient="1" "#,
                r#" fbc:reaction="r" "#,
            );
        let reported: BTreeSet<&'static str> = Sbml::read_str(&without_coefficient)
            .expect("well-formed XML")
            .validate()
            .expect("validation cannot be cancelled")
            .into_iter()
            .map(|issue| issue.rule())
            .collect();
        assert!(
            reported.contains("fbc-20603"),
            "a <fluxObjective> without `fbc:coefficient` in {version}: {reported:?}"
        );
    }
}

/// Rule `fbc-20703`: the value of `fbc:lowerFluxBound` is an `SIdRef`, so a bound that is not an
/// identifier is reported - on every published version, because a value rule reaches them all.
#[test]
fn fbc_20703_reports_a_lower_flux_bound_that_is_not_an_identifier() {
    for version in FBC_NAMESPACE_URLS {
        let header = Header {
            reaction: r#"fbc:lowerFluxBound="64""#,
            ..Header::default()
        };
        let reported = rules_of(version, r#"fbc:strict="false""#, header);
        assert!(
            reported.contains("fbc-20703"),
            "`fbc:lowerFluxBound=\"64\"` in {version}: {reported:?}"
        );
    }
}

/// Rule `fbc-20206` states the attribute set of a `<listOfObjectives>` in one sentence that names
/// both namespaces, so the Core `id` and `name` are *not* permitted on it and are reported under
/// that rule.
#[test]
fn a_list_of_objectives_permits_no_core_identifier() {
    for version in FBC_NAMESPACE_URLS {
        for (attribute, is_reported) in [(r#"id="l""#, true), (r#"metaid="l""#, false)] {
            let header = Header {
                list_of_objectives: attribute,
                ..Header::default()
            };
            let reported = rules_of(version, r#"fbc:strict="false""#, header);
            assert_eq!(
                reported.contains("fbc-20206"),
                is_reported,
                "`{attribute}` on a <listOfObjectives> of {version}: {reported:?}"
            );
        }
    }
}

/// Rule `fbc-20509` states the attribute set of a `<listOfFluxObjectives>` in one sentence that
/// names both namespaces: only `metaid` and `sboTerm` of the Core, and no attribute of the Flux
/// Balance Constraints namespace. Both halves are reported under the one rule, on every published
/// version of the package - including the Core half on a Version 1 or Version 3 document, where
/// the typed walk does not reach the container (it hangs below an `<objective>` whose namespace
/// is the modelled one) and the package's element walk has to ask the question instead. The
/// corpus's `fbc-20509-fail-01-02` (Version 1) and `-01-05` (Version 3) are the two documents
/// that write a Core attribute and expect this rule.
#[test]
fn a_list_of_flux_objectives_permits_only_metaid_and_sbo_term() {
    for version in FBC_NAMESPACE_URLS {
        for attribute in [
            r#"compartment="c""#,
            r#"id="l""#,
            r#"name="l""#,
            r#"fbc:value="1""#,
        ] {
            let header = Header {
                list_of_flux_objectives: attribute,
                ..Header::default()
            };
            let reported = rules_of(version, r#"fbc:strict="false""#, header);
            assert_eq!(
                reported,
                BTreeSet::from(["fbc-20509".to_string()]),
                "`{attribute}` on a <listOfFluxObjectives> of {version}: {reported:?}"
            );
        }
        for attribute in [r#"metaid="l""#, r#"sboTerm="SBO:0000001""#] {
            let header = Header {
                list_of_flux_objectives: attribute,
                ..Header::default()
            };
            let reported = rules_of(version, r#"fbc:strict="false""#, header);
            assert!(
                reported.is_empty(),
                "`{attribute}` is permitted on a <listOfFluxObjectives> of {version}: {reported:?}"
            );
        }
    }
}

/// Rule `fbc-20212` states the attribute set of a `<listOfGeneProducts>` in the same one-sentence
/// shape: only `metaid` and `sboTerm` of the Core, and no attribute of the Flux Balance
/// Constraints namespace. The Core half is reported under the rule itself, not under the generic
/// `10102` - the element's `ATTRIBUTE_RULES` row is what names it - on every published version.
#[test]
fn a_list_of_gene_products_permits_only_metaid_and_sbo_term() {
    for version in FBC_NAMESPACE_URLS {
        for attribute in [
            r#"compartment="c""#,
            r#"id="l""#,
            r#"name="l""#,
            r#"fbc:value="1""#,
        ] {
            let header = Header {
                list_of_gene_products: attribute,
                ..Header::default()
            };
            let reported = rules_of(version, r#"fbc:strict="false""#, header);
            assert_eq!(
                reported,
                BTreeSet::from(["fbc-20212".to_string()]),
                "`{attribute}` on a <listOfGeneProducts> of {version}: {reported:?}"
            );
        }
        for attribute in [r#"metaid="l""#, r#"sboTerm="SBO:0000001""#] {
            let header = Header {
                list_of_gene_products: attribute,
                ..Header::default()
            };
            let reported = rules_of(version, r#"fbc:strict="false""#, header);
            assert!(
                reported.is_empty(),
                "`{attribute}` is permitted on a <listOfGeneProducts> of {version}: {reported:?}"
            );
        }
    }
}

/// Rule `fbc-20201` makes each of the model's Flux Balance Constraints containers unique, and
/// `<listOfFluxBounds>` is one of them in the versions that have the construct. The element is a
/// *permitted* child of a model in those versions, so the second one is reported under the
/// package's cardinality rule and not as an unknown child of the model.
#[test]
fn a_second_list_of_flux_bounds_is_reported_by_fbc_20201() {
    let versions: Vec<&str> = FBC_NAMESPACE_URLS
        .iter()
        .copied()
        .filter(|it| *it != URL_PACKAGE_FBC_V3)
        .collect();
    assert_eq!(versions.len(), 2, "Version 1 and Version 2 state the rule");
    for version in versions {
        let twice = document(version, r#"fbc:strict="false""#, Header::default()).replace(
            r#"<listOfReactions>"#,
            r#"<fbc:listOfFluxBounds>
                 <fbc:fluxBound fbc:id="b1" fbc:reaction="r" fbc:operation="equal" fbc:value="1"/>
               </fbc:listOfFluxBounds>
               <fbc:listOfFluxBounds>
                 <fbc:fluxBound fbc:id="b2" fbc:reaction="r" fbc:operation="equal" fbc:value="2"/>
               </fbc:listOfFluxBounds>
               <listOfReactions>"#,
        );
        let reported: BTreeSet<&'static str> = Sbml::read_str(&twice)
            .expect("well-formed XML")
            .validate()
            .expect("validation cannot be cancelled")
            .into_iter()
            .map(|issue| issue.rule())
            .collect();
        assert!(
            reported.contains("fbc-20201"),
            "two <listOfFluxBounds> in {version}: {reported:?}"
        );
    }
}

/// Rule `fbc-20701` makes a reaction's `<fbc:geneProductAssociation>` unique, and a count of
/// children by local name is the same question in every published version of the package - which is
/// why the uniqueness half of the content model counts a class of a version this crate does not
/// model, while the *allowed*-children half does not.
#[test]
fn a_second_gene_product_association_is_reported_by_fbc_20701() {
    for version in FBC_NAMESPACE_URLS {
        let twice = document(version, r#"fbc:strict="false""#, Header::default()).replace(
            r#"</reaction>"#,
            r#"<fbc:geneProductAssociation fbc:id="a2">
                   <fbc:geneProductRef fbc:geneProduct="g"/>
                 </fbc:geneProductAssociation>
               </reaction>"#,
        );
        let reported: BTreeSet<&'static str> = Sbml::read_str(&twice)
            .expect("well-formed XML")
            .validate()
            .expect("validation cannot be cancelled")
            .into_iter()
            .map(|issue| issue.rule())
            .collect();
        assert!(
            reported.contains("fbc-20701"),
            "two gene product associations in {version}: {reported:?}"
        );
    }
}

/// The three classes of the gene-product association family state their Core half in one sentence
/// each - `fbc-20801` for the association, `fbc-21001` for a `GeneAnd`, `fbc-21101` for a `GeneOr` -
/// and the sentence is the same in every published version: only `metaid` and `sboTerm` of the Core
/// are permitted, so a stray Core attribute is reported under the class's own rule and not under
/// the package-half rule of the association (`fbc-20803`, which is about the attributes of the
/// package's namespace).
///
/// The typed walk reaches the three classes of a Version 2 document and the package's element walk
/// reaches them in every version, so the tests run the pair over all three published versions.
#[test]
fn the_association_family_reports_its_core_halves_on_every_version() {
    for version in FBC_NAMESPACE_URLS {
        // The association: a stray Core attribute is `fbc-20801`, and the two attributes the
        // sentence permits keep the document quiet.
        let header = Header {
            association: r#"species="s""#,
            ..Header::default()
        };
        let reported = rules_of(version, r#"fbc:strict="false""#, header);
        assert!(
            reported.contains("fbc-20801") && !reported.contains("fbc-20803"),
            "`species=\"s\"` on a gene product association in {version}: {reported:?}"
        );
        let header = Header {
            association: r#"metaid="q" sboTerm="SBO:0000001""#,
            ..Header::default()
        };
        let reported = rules_of(version, r#"fbc:strict="false""#, header);
        assert!(
            !reported.contains("fbc-20801"),
            "the permitted Core attributes of a gene product association in {version}: {reported:?}"
        );

        // The two operators: the same sentence, on a document whose association holds an `and` or
        // an `or` over two gene-product references.
        for (tag, rule) in [("and", "fbc-21001"), ("or", "fbc-21101")] {
            let operator = |extra: &str| {
                document(version, r#"fbc:strict="false""#, Header::default()).replace(
                    "<fbc:geneProductRef fbc:geneProduct=\"g\" />",
                    &format!(
                        "<fbc:{tag} {extra}>\n                   \
                         <fbc:geneProductRef fbc:geneProduct=\"g\"/>\n                   \
                         <fbc:geneProductRef fbc:geneProduct=\"g\"/>\n                 </fbc:{tag}>"
                    ),
                )
            };
            let reported = crate::test_support::rules_of(&operator(r#"id="q""#));
            assert!(
                reported.contains(rule),
                "`id=\"q\"` on a <{tag}> of {version}: {reported:?}"
            );
            let reported = crate::test_support::rules_of(&operator(r#"metaid="q""#));
            assert!(
                !reported.contains(rule),
                "the permitted Core attribute of a <{tag}> of {version}: {reported:?}"
            );
        }
    }
}
