use crate::Sbml;

#[test]
fn check_fbc_20716() {
    let doc = Sbml::read_path("test-inputs/test-fbc/strict_model.xml").unwrap();

    let issues = doc.validate().unwrap();

    assert_eq!(issues.len(), 1);
    assert_eq!(issues.first().unwrap().rule(), "fbc-20716")
}

/// Rule fbc-20716 is about an initial assignment that *targets* a species reference, which an
/// initial assignment does by the reference's `id` (`symbol` attribute) and not by the species the
/// reference points at. The fixture's reactant carries `id="the_reference"` and one initial
/// assignment names exactly that; the other targets the species `A`, which the core permits and
/// this rule is not about. The test above pins that the targeting one is reported; this one pins
/// that the species-targeting one is not what the rule asks about.
#[test]
fn a_reference_is_targeted_by_its_id_and_not_by_the_species_it_points_at() {
    // The species of the reactant is `A`, the same name the *other* initial assignment targets: a
    // check that compared the assignment's symbol with the reference's `species` would report this
    // document, which is the reading the rule's own suite documents reject.
    let document = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3"
                           version="1"
                           xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
                           fbc:required="false">
                       <model id="m" fbc:strict="true">
                         <listOfCompartments>
                           <compartment id="c" constant="true"/>
                         </listOfCompartments>
                         <listOfSpecies>
                           <species id="A" compartment="c" hasOnlySubstanceUnits="false"
                                    boundaryCondition="false" constant="false"/>
                         </listOfSpecies>
                         <listOfParameters>
                           <parameter id="low" value="0" constant="true"/>
                           <parameter id="up" value="10" constant="true"/>
                         </listOfParameters>
                         <listOfInitialAssignments>
                           <initialAssignment symbol="A"/>
                         </listOfInitialAssignments>
                         <listOfReactions>
                           <reaction id="r" reversible="false" fbc:lowerFluxBound="low"
                                     fbc:upperFluxBound="up">
                             <listOfReactants>
                               <speciesReference species="A" constant="true" stoichiometry="1"/>
                             </listOfReactants>
                           </reaction>
                         </listOfReactions>
                       </model>
                     </sbml>"#;
    let issues = Sbml::read_str(document).unwrap().validate().unwrap();
    assert!(
        !issues.iter().any(|it| it.rule() == "fbc-20716"),
        "an assignment to the species is not an assignment to the reference: {issues:?}"
    );
}

/// A strict reaction whose flux bound names no parameter is reported by the bound's own reference
/// rule (fbc-20705, fbc-20706) and by nothing else: the rules about the *parameter* a bound names
/// have no parameter to speak about.
///
/// The regression this pins: the strict block used to resolve the bound with `find_by_sid` and
/// unwrap the result, so the report of the reference rule was followed by a panic of the whole
/// validation instead of a report a caller could read.
#[test]
fn an_unresolved_flux_bound_of_a_strict_reaction_is_reported_and_does_not_panic() {
    let document = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3"
                           version="1"
                           xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
                           fbc:required="false">
                       <model id="m" fbc:strict="true">
                         <listOfCompartments>
                           <compartment id="c" constant="true"/>
                         </listOfCompartments>
                         <listOfParameters>
                           <parameter id="up" value="10" constant="true"/>
                         </listOfParameters>
                         <listOfReactions>
                           <reaction id="r" reversible="false" fast="false" fbc:lowerFluxBound="missing"
                                     fbc:upperFluxBound="up"/>
                         </listOfReactions>
                       </model>
                     </sbml>"#;
    let document = Sbml::read_str(document).unwrap();
    let issues = document.validate().unwrap();
    let reported: Vec<&str> = issues.iter().map(|it| it.rule()).collect();
    assert_eq!(reported, vec!["fbc-20705"], "{issues:#?}");
}

#[test]
fn check_fbc_20705() {
    let doc = Sbml::read_path("test-inputs/test-fbc/test_fbc_20705.xml").unwrap();

    let issues = doc.validate().unwrap();

    assert_eq!(
        issues.first().expect("the report is not empty").rule(),
        "fbc-20705",
        "{issues:#?}"
    )
}

#[test]
fn check_fbc_20707() {
    let doc = Sbml::read_path("test-inputs/test-fbc/test_fbc_20707.xml").unwrap();

    let issues = doc.validate().unwrap();

    assert_eq!(issues.len(), 1);
    assert_eq!(issues.first().unwrap().rule(), "fbc-20707")
}
#[test]
fn check_fbc_20708() {
    let doc = Sbml::read_path("test-inputs/test-fbc/test_fbc_20708.xml").unwrap();

    let issues = doc.validate().unwrap();

    assert_eq!(issues.len(), 1);
    assert_eq!(issues.first().unwrap().rule(), "fbc-20708")
}
#[test]
fn check_fbc_20709() {
    let doc = Sbml::read_path("test-inputs/test-fbc/test_fbc_20709.xml").unwrap();

    let issues = doc.validate().unwrap();

    assert_eq!(issues.len(), 1);
    assert_eq!(issues.first().unwrap().rule(), "fbc-20709")
}
#[test]
fn check_fbc_207011() {
    let doc = Sbml::read_path("test-inputs/test-fbc/test_fbc_20711.xml").unwrap();

    let issues = doc.validate().unwrap();

    assert_eq!(issues.len(), 1);
    assert_eq!(issues.first().unwrap().rule(), "fbc-20711")
}
#[test]
fn check_fbc_207012() {
    let doc = Sbml::read_path("test-inputs/test-fbc/test_fbc_20712.xml").unwrap();

    let issues = doc.validate().unwrap();

    assert_eq!(issues.len(), 1);
    assert_eq!(issues.first().unwrap().rule(), "fbc-20712")
}
#[test]
fn check_fbc_207013() {
    let doc = Sbml::read_path("test-inputs/test-fbc/test_fbc_20713.xml").unwrap();

    let issues = doc.validate().unwrap();

    assert_eq!(issues.len(), 1);
    assert_eq!(issues.first().unwrap().rule(), "fbc-20713")
}
#[test]
fn check_fbc_207010() {
    let doc = Sbml::read_path("test-inputs/test-fbc/test_fbc_20710.xml").unwrap();

    let issues = doc.validate().unwrap();

    assert_eq!(issues.len(), 1);
    assert_eq!(issues.first().unwrap().rule(), "fbc-20710")
}

/// The rule ids a corpus document reports, or `None` when the corpus is not unpacked.
///
/// The corpus is downloaded rather than committed (see `VALIDATION.md`), so a test that reads one of
/// its documents has to be able to skip, which is the convention of the whole-corpus gates: it
/// prints why and returns. The documents used below are the SBML test suite's own evidence for the
/// rules they are named after, which is what makes them a better fixture than a hand-written model:
/// each of them is the case the specification's rule is about.
fn corpus_rules(name: &str) -> Option<Vec<String>> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("syntactic")
        .join(name);
    let source = match std::fs::read_to_string(&path) {
        Ok(source) => source,
        Err(_) => {
            println!(
                "skipping: the document {} is not unpacked (see VALIDATION.md)",
                path.display()
            );
            return None;
        }
    };
    let document =
        Sbml::read_str(&source).unwrap_or_else(|error| panic!("cannot read {name}: {error}"));
    Some(
        document
            .validate()
            .unwrap_or_else(|error| panic!("cannot validate {name}: {error}"))
            .into_iter()
            .map(|issue| issue.rule().to_string())
            .collect(),
    )
}

/// Rule fbc-20711 is about the value `INF`, not about either infinity.
///
/// The specification is explicit ("the value of the Parameter object referred to by the attribute
/// `fbc:lowerFluxBound` may not have the value `INF`"), and the suite has both directions: a pass
/// document whose lower bound is `-INF` (the most permissive bound there is) and two fail documents
/// whose lower bound is `INF`. A check without the sign test reports the pass document, which is what
/// this test pins.
#[test]
fn the_lower_flux_bound_rule_is_about_inf_and_not_about_either_infinity() {
    let Some(pass) = corpus_rules("fbc-20711/fbc-20711-pass-00-01-sev1-l3v1.xml") else {
        return;
    };
    assert!(
        !pass.contains(&"fbc-20711".to_string()),
        "a lower bound of -INF is permitted: {pass:?}"
    );

    // `-fail-01-02` is deliberately absent: it declares the *version 3* FBC namespace
    // (`.../fbc/version3`), which this crate does not model (it models `.../fbc/version2`), so its
    // FBC content is not read at all. That is a scope-out of the FBC package support, not a
    // behavior of this rule, and it is recorded with the other package gaps.
    let Some(fail) = corpus_rules("fbc-20711/fbc-20711-fail-01-01-sev2-l3v1.xml") else {
        return;
    };
    assert!(
        fail.contains(&"fbc-20711".to_string()),
        "a lower bound of INF is not permitted: {fail:?}"
    );
}

/// The two flux-bound reference rules are separate rules about separate attributes: fbc-20705 is
/// about `fbc:lowerFluxBound` and fbc-20706 about `fbc:upperFluxBound`.
///
/// Both corpus documents name a parameter that the model does not define; they differ in which of
/// the two attributes does it, and each expects the rule of its own attribute.
#[test]
fn the_flux_bound_reference_rules_are_split_by_attribute() {
    let Some(lower) = corpus_rules("fbc-20705/fbc-20705-fail-01-01-sev2-l3v1.xml") else {
        return;
    };
    assert!(lower.contains(&"fbc-20705".to_string()), "{lower:?}");
    assert!(!lower.contains(&"fbc-20706".to_string()), "{lower:?}");

    let Some(upper) = corpus_rules("fbc-20706/fbc-20706-fail-01-01-sev2-l3v1.xml") else {
        return;
    };
    assert!(upper.contains(&"fbc-20706".to_string()), "{upper:?}");
    assert!(!upper.contains(&"fbc-20705".to_string()), "{upper:?}");
}

/// The three rules about the species references of a strict reaction are reported separately: the
/// `constant` attribute (fbc-20714), the finiteness of the `stoichiometry` (fbc-20715) and the
/// initial-assignment target (fbc-20716).
///
/// They used to share one report under fbc-20714, which turned the stoichiometry documents into a
/// report of a rule they do not break and hid the rule they do.
#[test]
fn the_strict_species_reference_rules_are_reported_separately() {
    let Some(non_constant) = corpus_rules("fbc-20714/fbc-20714-fail-01-01-sev2-l3v1.xml") else {
        return;
    };
    assert!(
        non_constant.contains(&"fbc-20714".to_string()),
        "{non_constant:?}"
    );
    assert!(
        !non_constant.contains(&"fbc-20715".to_string()),
        "{non_constant:?}"
    );

    for name in [
        "fbc-20715/fbc-20715-fail-01-01-sev2-l3v1.xml",
        "fbc-20715/fbc-20715-fail-01-02-sev2-l3v1.xml",
        "fbc-20715/fbc-20715-fail-01-03-sev2-l3v1.xml",
    ] {
        let Some(rules) = corpus_rules(name) else {
            return;
        };
        assert!(
            rules.contains(&"fbc-20715".to_string()),
            "a non-finite stoichiometry is fbc-20715: {name} reported {rules:?}"
        );
        assert!(
            !rules.contains(&"fbc-20714".to_string()),
            "the reference is constant, so fbc-20714 does not apply: {name} reported {rules:?}"
        );
    }
}

/// A `Reaction` that casts to `FbcReaction` is type-checked once, so a finding about its own element
/// is reported once.
///
/// The regression this pins: `Reaction`'s type check reported the element and then delegated to the
/// empty `impl CanTypeCheck for FbcReaction {}`, whose default body reports the same element again,
/// so every `SANITY_CHECK` and every element-local rule of an FBC reaction appeared twice. The
/// document below is a Level 3 Version 1 reaction without the `fast` attribute that Version 1
/// requires (rule 21110).
#[test]
fn an_fbc_reaction_is_type_checked_once() {
    let document = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3"
                           version="1"
                           xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
                           fbc:required="false">
                       <model id="m" fbc:strict="false">
                         <listOfCompartments>
                           <compartment id="c" constant="true"/>
                         </listOfCompartments>
                         <listOfReactions>
                           <reaction id="r" reversible="false"/>
                         </listOfReactions>
                       </model>
                     </sbml>"#;
    let issues = Sbml::read_str(document).unwrap().validate().unwrap();
    let reported: Vec<_> = issues.iter().filter(|it| it.rule() == "21110").collect();
    assert_eq!(reported.len(), 1, "{issues:?}");
    assert_eq!(reported[0].element().local_name().as_str(), "reaction");
}

/// The same document without the FBC declaration still reports the Version 1 requirement once.
#[test]
fn a_core_reaction_is_type_checked_once() {
    let document = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3"
                           version="1">
                       <model id="m">
                         <listOfCompartments>
                           <compartment id="c" constant="true"/>
                         </listOfCompartments>
                         <listOfReactions>
                           <reaction id="r" reversible="false"/>
                         </listOfReactions>
                       </model>
                     </sbml>"#;
    let issues = Sbml::read_str(document).unwrap().validate().unwrap();
    let reported: Vec<_> = issues.iter().filter(|it| it.rule() == "21110").collect();
    assert_eq!(reported.len(), 1, "{issues:?}");
}
