//! The version of a *package* a document declares, and what the read path does with it.
//!
//! A package has one namespace URL per published version (`FBC_NAMESPACE_URLS`), while the crate's
//! accessors, tables and requirements are written against one version of it. The subsections of the
//! crate's documentation call the resulting split three questions with two different answers, and
//! these tests pin each of them:
//!
//!  * **reading follows the document**: a property read resolves the package to the namespace the
//!    document binds, so the FBC attributes of a Version 1 document are found even though the crate
//!    writes the Version 2 URL (`FbcSpecies::formula`, and the same resolution in the child layer);
//!  * **the content model and the requirements follow the model**: the element tables and the
//!    required attributes are the ones of the version this crate describes, so a document that
//!    declares another published version of the package is not checked against them -
//!    `model@fbc:strict` is required by Version 2 alone, and the crate does not require it of a
//!    Version 1 or a Version 3 document ([`Sbml::declares_modelled_package`];
//!    `a_document_that_binds_another_package_version_is_not_checked_against_these_tables`);
//!  * **rule applicability follows the document**: the package's *value rules* reach the documents of
//!    every published version of the package, except the rules that version's appendix withdraws
//!    (`crate::constants::packages::is_withdrawn`; Flux Balance Constraints Version 3 retires four,
//!    `fbc-20202`, `fbc-20203`, `fbc-20205` and `fbc-20302`) -
//!    `a_value_rule_reaches_a_non_modelled_version`; and the same is true of the rules that read an
//!    attribute of one object and an object of another class (a bound that names a parameter, the
//!    parameters and species references of a strict model, a coefficient that is not finite), which
//!    are the `fbc:strict` family and the reference rules - `the_cross_element_rules_reach_a_non_modelled_version`.
//!    Those rules are the object walk's, whose dispatch asks `Sbml::declares_package` rather than
//!    `Sbml::declares_modelled_package`, so the two questions are asked at the two places the answer
//!    differs.
use crate::constraint::FbcSpecies;
use crate::xml::{OptionalXmlChild, OptionalXmlProperty, XmlSubtype};
use crate::{Sbml, FBC_NAMESPACE_URLS, URL_SBML_CORE};

/// A document that declares FBC Version `version` under the conventional prefix, and carries one
/// species with an FBC formula, in the crate's own Level 3 Version 2 core namespace.
///
/// The corpus writes its package documents against the Level 3 Version 1 core; this fixture uses
/// [`URL_SBML_CORE`] instead, so that the only reports a document of it can carry are the ones a test
/// is about (see [`fbc_document`]).
fn document_with_fbc_version(version: &str, extra_model_attributes: &str) -> String {
    fbc_document(version, "fbc", extra_model_attributes)
}

/// The same document, with the prefix of the package declaration given explicitly.
///
/// The core namespace is [`URL_SBML_CORE`] (Level 3 Version 2) and the root declares that version, so
/// a document of this fixture is reported for nothing but the rules the test is about: the
/// caller-supplied `extra_model_attributes` (a `fbc:strict` value) and, on the modelled version, the
/// requirement of the attribute itself.
fn fbc_document(version: &str, prefix: &str, extra_model_attributes: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
           <sbml xmlns="{URL_SBML_CORE}" xmlns:{prefix}="{version}" level="3" version="2"
                 {prefix}:required="false">
             <model id="m" {extra_model_attributes}>
               <listOfCompartments><compartment id="c" size="1" constant="true"/></listOfCompartments>
               <listOfSpecies>
                 <species id="s" compartment="c" initialAmount="1" constant="false"
                          hasOnlySubstanceUnits="false" boundaryCondition="false"
                          {prefix}:charge="2" {prefix}:chemicalFormula="C6H12O6"/>
               </listOfSpecies>
             </model>
           </sbml>"#
    )
}

#[test]
fn an_fbc_property_is_read_in_the_namespace_the_document_binds() {
    // The accessors are written against `NS_FBC` (the Version 2 URL). A Version 1 document keeps the
    // same attribute in the Version 1 URL, so a lookup in the written URL finds nothing; the read
    // path resolves the package through the document instead.
    for version in FBC_NAMESPACE_URLS {
        let document = Sbml::read_str(&document_with_fbc_version(version, "")).unwrap();
        let model = document.model().get().unwrap();
        let species = model.species().get().unwrap().get(0);
        let species = FbcSpecies::try_cast_from_super(&species)
            .expect("A species of a document that declares FBC is an FBC species.");

        assert_eq!(
            species.formula().get(),
            Some("C6H12O6".to_string()),
            "The formula of a document that binds {version} must be readable."
        );
        assert_eq!(species.charge().get(), Some(2), "charge of {version}");
    }
}

#[test]
fn a_document_that_binds_another_package_version_is_not_checked_against_these_tables() {
    // `model@fbc:strict` is required by FBC Version 2 and by neither Version 1 nor Version 3, and
    // the crate's table states the Version 2 requirement. A document that uses another version is
    // therefore not reported for it: reporting it would state every requirement of this version on
    // every other version of the package. The assertions below pin both directions.
    let modelled = Sbml::read_str(&document_with_fbc_version(FBC_NAMESPACE_URLS[1], "")).unwrap();
    assert!(modelled.declares_modelled_package(crate::NS_FBC));
    let reported = issues_of(&modelled);
    assert!(
        reported.contains(&"20222".to_string()),
        "The modelled version does require the attribute: {reported:?}"
    );

    for version in [FBC_NAMESPACE_URLS[0], FBC_NAMESPACE_URLS[2]] {
        let document = Sbml::read_str(&document_with_fbc_version(version, "")).unwrap();
        // The package is declared all the same - it is just another version of it.
        assert!(document.declared_package_prefix(crate::NS_FBC).is_ok());
        assert!(!document.declares_modelled_package(crate::NS_FBC));
        // Nothing else either: this fixture's only package content is a value-clean species
        // (`fbc:charge="2"` is an integer *and* a double, `fbc:chemicalFormula="C6H12O6"` is a
        // formula in every version), so a report here would have to be a requirement or a typed read
        // of the modelled version - which is exactly what must be absent. A *value* rule is the
        // exception, and `a_value_rule_reaches_a_non_modelled_version` below pins that direction.
        let reported = issues_of(&document);
        assert!(
            reported.is_empty(),
            "A value-clean document that binds {version} must report nothing: {reported:?}"
        );
    }
}

/// A value rule reaches the documents of every published version of the package, except the ones the
/// document's own version's appendix withdraws.
///
/// This is the other half of the split the module documentation states, and the half the crate's
/// tables cannot answer: the sentence of `fbc-20303` ("the attribute `fbc:chemicalFormula` on a
/// Species must have a value of data type `string`", with the grammar the package states for it) is
/// the same in all three versions, so a Version 1 and a Version 3 document are reported for it alike
/// while the *requirements* of the modelled version are not imposed on either.
#[test]
fn a_value_rule_reaches_a_non_modelled_version() {
    for version in [FBC_NAMESPACE_URLS[0], FBC_NAMESPACE_URLS[2]] {
        let document = Sbml::read_str(&fbc_document(version, "fbc", "").replace(
            r#"fbc:chemicalFormula="C6H12O6""#,
            r#"fbc:chemicalFormula="S2o1""#,
        ))
        .unwrap();
        let reported = issues_of(&document);
        assert!(
            reported.contains(&"fbc-20303".to_string()),
            "a formula no version admits is `fbc-20303` in every version: {reported:?}"
        );
    }
}

/// The cross-element rules of the package reach the documents of every published version of it,
/// while the *content model and the requirements* still do not.
///
/// The document is the same in all three versions: a strict model, a reaction whose
/// `fbc:lowerFluxBound` names no parameter, and a flux objective whose coefficient is `INF`. The
/// two halves of the assertion are what the split is: the reference rule and the coefficient rule
/// are reported in Version 1, Version 2 and Version 3 alike, and core rule `20222` (the Version 2
/// requirement that `<model>` carry `fbc:strict`) is reported in none of them - not even in the
/// document that *does* carry the attribute, whose version does not require it.
#[test]
fn the_cross_element_rules_reach_a_non_modelled_version() {
    for version in FBC_NAMESPACE_URLS {
        let document = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
               <sbml xmlns="{URL_SBML_CORE}" xmlns:fbc="{version}" level="3" version="2"
                     fbc:required="false">
                 <model id="m" fbc:strict="true">
                   <listOfCompartments>
                     <compartment id="c" size="1" constant="true"/>
                   </listOfCompartments>
                   <listOfReactions>
                     <reaction id="r" reversible="false" fast="false" fbc:lowerFluxBound="missing"/>
                   </listOfReactions>
                   <fbc:listOfObjectives fbc:activeObjective="o">
                     <fbc:objective fbc:id="o" fbc:type="maximize">
                       <fbc:listOfFluxObjectives>
                         <fbc:fluxObjective fbc:reaction="r" fbc:coefficient="INF"/>
                       </fbc:listOfFluxObjectives>
                     </fbc:objective>
                   </fbc:listOfObjectives>
                 </model>
               </sbml>"#
        );
        let reported = issues_of(&Sbml::read_str(&document).unwrap());
        for rule in ["fbc-20705", "fbc-20608"] {
            assert!(
                reported.contains(&rule.to_string()),
                "{rule} is one sentence in every version and is reported for {version}: {reported:?}"
            );
        }
        assert!(
            !reported.contains(&"20222".to_string()),
            "the Version 2 requirement is not imposed on {version}: {reported:?}"
        );
    }
}

#[test]
fn the_prefix_of_the_declaration_is_the_documents_own() {
    // The declaration may use any prefix; the read path is namespace-aware, so the reported prefix
    // is what the document wrote and the checks are the same.
    let document = Sbml::read_str(&fbc_document(FBC_NAMESPACE_URLS[1], "flux", "")).unwrap();
    // The document binds the *Version 2* URL under `flux`, so `fbc` itself is not the declared
    // prefix: this crate validates the packaged version only under its conventional prefix.
    assert_eq!(
        document.declared_package_prefix(crate::NS_FBC),
        Ok("flux".to_string())
    );
    assert!(!document.declares_modelled_package(crate::NS_FBC));
    let model = document.model().get().unwrap();
    let species = model.species().get().unwrap().get(0);
    let species = FbcSpecies::try_cast_from_super(&species).unwrap();
    // Reading still finds the attribute: the resolution compares URLs, not prefixes.
    assert_eq!(species.formula().get(), Some("C6H12O6".to_string()));
}

/// The rule ids of a document's issues, for the tests that ask about a rule.
fn issues_of(document: &Sbml) -> Vec<String> {
    document
        .validate()
        .expect("The tests register no cancellation trigger.")
        .into_iter()
        .map(|issue| issue.rule().to_string())
        .collect()
}

/// An FBC species is type-checked once, so a finding about its own element is reported once.
///
/// The regression this pins is the one `an_fbc_reaction_is_type_checked_once` describes: `Species`
/// reported the element and then delegated to the empty `impl CanTypeCheck for FbcSpecies {}`.
#[test]
fn an_fbc_species_is_type_checked_once() {
    let document = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3"
                           version="1"
                           xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
                           fbc:required="false">
                       <model id="m" fbc:strict="false">
                         <listOfCompartments>
                           <compartment id="c" constant="true"/>
                         </listOfCompartments>
                         <listOfSpecies>
                           <species compartment="c" hasOnlySubstanceUnits="false"
                                    boundaryCondition="false" constant="false" fbc:charge="heavy"/>
                         </listOfSpecies>
                       </model>
                     </sbml>"#;
    let issues = Sbml::read_str(document).unwrap().validate().unwrap();
    // One report of the missing `id` on the species, and the element is skipped once.
    let sanity: Vec<_> = issues.iter().filter(|it| it.rule() == "20623").collect();
    assert_eq!(sanity.len(), 1, "{issues:?}");
    assert_eq!(sanity[0].element().local_name().as_str(), "species");
    let skipped: Vec<_> = issues
        .iter()
        .filter(|it| it.rule() == "not-validated")
        .collect();
    assert_eq!(skipped.len(), 1, "{issues:?}");
}
