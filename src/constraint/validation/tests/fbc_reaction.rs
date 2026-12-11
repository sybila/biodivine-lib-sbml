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
fn a_flux_bound_must_resolve_to_a_parameter_of_the_enclosing_model() {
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
    let payload = document.replace(
        "<listOfParameters>",
        r#"<annotation><example:parameter xmlns:example="urn:example" id="missing"/>
            <parameter id="missing" value="0" constant="true"/></annotation><listOfParameters>"#,
    );
    let alias = payload
        .replace("fbc:", "flux:")
        .replace("xmlns:fbc", "xmlns:flux");
    for source in [document, payload.as_str(), alias.as_str()] {
        let issues = Sbml::read_str(source).unwrap().validate().unwrap();
        assert!(
            issues.iter().any(|issue| issue.rule() == "fbc-20705"),
            "{issues:#?}"
        );
    }

    let non_constant = document.replace(
        r#"id="up" value="10" constant="true""#,
        r#"id="up" value="10" constant="false""#,
    );
    let issues = Sbml::read_str(&non_constant).unwrap().validate().unwrap();
    assert!(
        issues.iter().any(|issue| issue.rule() == "fbc-20708"),
        "{issues:#?}"
    );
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

#[test]
fn bound_order_and_initial_assignments_are_checked_independently() {
    let source = std::fs::read_to_string("test-inputs/test-fbc/test_fbc_20710.xml").unwrap();
    let source = source
        .replace(
            r#"fbc:lowerFluxBound="LB_R1""#,
            r#"fbc:lowerFluxBound="UB_R1""#,
        )
        .replace(
            r#"fbc:upperFluxBound="UB_R1""#,
            r#"fbc:upperFluxBound="LB_R1""#,
        );
    let issues = Sbml::read_str(&source).unwrap().validate().unwrap();
    for rule in ["fbc-20710", "fbc-20713"] {
        assert!(
            issues.iter().any(|issue| issue.rule() == rule),
            "missing {rule}: {issues:#?}"
        );
    }
}

#[test]
fn both_prohibited_infinities_are_reported() {
    let source = std::fs::read_to_string("test-inputs/test-fbc/test_fbc_20710.xml").unwrap();
    let source = source
        .replace(
            r#"id="LB_R1" constant="true" value="0""#,
            r#"id="LB_R1" constant="true" value="INF""#,
        )
        .replace(
            r#"id="UB_R1" constant="true" value="1000""#,
            r#"id="UB_R1" constant="true" value="-INF""#,
        );
    let issues = Sbml::read_str(&source).unwrap().validate().unwrap();
    for rule in ["fbc-20710", "fbc-20711", "fbc-20712"] {
        assert!(
            issues.iter().any(|issue| issue.rule() == rule),
            "missing {rule}: {issues:#?}"
        );
    }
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
/// The regression this pins: the type check of a reaction reported the element through the core
/// view and then again through the FBC view of the same element, so every `SANITY_CHECK` and every
/// element-local rule of an FBC reaction appeared twice. The walk now reports an FBC reaction
/// through the FBC view alone. The document below is a Level 3 Version 1 reaction without the
/// `fast` attribute that Version 1 requires (rule 21110).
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

/// A flux bound whose value is not an identifier names no parameter, so the reference rules report
/// it: the typed read of the attribute answers "no value" for such a value, and a rule that only
/// looked at the typed read would be silent on exactly the documents that break it.
///
/// The corpus has one document per bound (`fbc-20703-fail-01-01-fbc-20705-…` writes
/// `fbc:lowerFluxBound="64"`, `fbc-20704-fail-01-01-fbc-20706-…` writes `fbc:upperFluxBound="65"`),
/// and each expects the reference rule next to the rule about the value's syntax.
#[test]
fn a_flux_bound_that_is_not_an_identifier_is_reported_by_the_reference_rule() {
    let document = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3"
                           version="1"
                           xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
                           fbc:required="false">
                       <model id="m" fbc:strict="false">
                         <listOfCompartments>
                           <compartment id="c" constant="true"/>
                         </listOfCompartments>
                         <listOfReactions>
                           <reaction id="r" reversible="false" fast="false"
                                     fbc:lowerFluxBound="64" fbc:upperFluxBound="65"/>
                         </listOfReactions>
                       </model>
                     </sbml>"#;
    let issues = Sbml::read_str(document).unwrap().validate().unwrap();
    let reported: Vec<&str> = issues.iter().map(|it| it.rule()).collect();
    // `fbc-20703` is the data type of the *lower* bound and is reported for a value that is no
    // `SIdRef`; the upper bound's data type is `fbc-20704`, a rule this crate's table does not hold
    // (`VALIDATION.md` and `review-notes.md` record it), so only the lower one joins the two
    // reference rules here.
    assert_eq!(
        reported,
        vec!["fbc-20703", "fbc-20705", "fbc-20706"],
        "{issues:#?}"
    );
}

/// A strict model's species reference whose `stoichiometry` is not set has no real value, which is
/// what rule fbc-20715 requires of it: the sentence names `NaN`, `-INF` and `INF`, and a value the
/// document does not state at all is the case the suite's own documents for the rule include
/// (`fbc-20715-fail-01-04` and `-01-05` write a `<speciesReference>` without the attribute).
///
/// The strict companion rule is what makes the reading coherent: a strict model may not set a
/// stoichiometry through an initial assignment either (fbc-20716), so a strict model's references
/// are the ones whose stoichiometry is a number written in the document.
#[test]
fn a_species_reference_without_a_stoichiometry_is_not_real_valued_in_a_strict_model() {
    let document = |stoichiometry: &str| {
        format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                    xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
                    fbc:required="false">
                 <model id="m" fbc:strict="true">
                   <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <listOfSpecies>
                     <species id="A" compartment="c" hasOnlySubstanceUnits="false"
                              boundaryCondition="false" constant="false"/>
                   </listOfSpecies>
                   <listOfParameters>
                     <parameter id="low" value="0" constant="true"/>
                     <parameter id="up" value="10" constant="true"/>
                   </listOfParameters>
                   <listOfReactions>
                     <reaction id="r" reversible="false" fast="false" fbc:lowerFluxBound="low"
                               fbc:upperFluxBound="up">
                       <listOfReactants>
                         <speciesReference species="A" constant="true"{stoichiometry}/>
                       </listOfReactants>
                     </reaction>
                   </listOfReactions>
                 </model>
               </sbml>"#
        )
    };
    for missing in [true, false] {
        let attribute = if missing {
            String::new()
        } else {
            r#" stoichiometry="1""#.to_string()
        };
        let issues = Sbml::read_str(&document(&attribute))
            .unwrap()
            .validate()
            .unwrap();
        let reports = issues.iter().filter(|it| it.rule() == "fbc-20715").count();
        assert_eq!(
            reports,
            usize::from(missing),
            "a stoichiometry of {} is reported {} time(s): {issues:#?}",
            if missing { "no value" } else { "1" },
            usize::from(missing)
        );
    }
}

/// The strict block of a reaction does not panic on an attribute it cannot read, in any published
/// version of the package.
///
/// `validate_strict_references` reaches a species reference through its reactant/product list and
/// the bounds' parameters through `find_by_sid`, not through those objects' own
/// `SbmlValidable::validate`, so the element-local guard has not run for them when the block reads
/// their attributes. Every read there is therefore the checked one: a missing or malformed
/// `constant`, a `value` or a `stoichiometry` that is not a number, and an `id` that is not an
/// identifier are reported by the type check of the element that carries them, and the strict rules
/// stay silent instead of aborting the whole validation. The regression is real and was introduced
/// by the reach of the walk itself: the block used to run only for a document that binds the
/// modelled (Version 2) namespace, so a Version 1 or Version 3 document with the same defect
/// reported and did not abort.
#[test]
fn the_strict_block_does_not_panic_in_any_published_version_of_the_package() {
    // The document is value-clean apart from the one attribute the variant breaks, so the only
    // finding of a variant is the type check's own.
    let document = |namespace: &str, bounds: &str, reference: &str, parameters: &str| {
        format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" xmlns:fbc="{namespace}"
                    level="3" version="2" fbc:required="false">
                 <model id="m" fbc:strict="true">
                   <listOfCompartments><compartment id="c" size="1" constant="true"/></listOfCompartments>
                   <listOfSpecies>
                     <species id="S" compartment="c" hasOnlySubstanceUnits="false"
                              boundaryCondition="false" constant="false"/>
                   </listOfSpecies>
                   <listOfParameters>{parameters}</listOfParameters>
                   <listOfReactions>
                     <reaction id="r" reversible="false" {bounds}>
                       <listOfReactants><speciesReference species="S"{reference}/></listOfReactants>
                     </reaction>
                   </listOfReactions>
                 </model>
               </sbml>"#
        )
    };
    let bounds = r#"fbc:lowerFluxBound="low" fbc:upperFluxBound="up""#;
    let parameters = r#"<parameter id="low" value="0" constant="true"/>
                        <parameter id="up" value="10" constant="true"/>"#;
    let variants = [
        // Both bound attributes are set and their *values* are what the strict block reads next:
        // neither is an identifier here, which `fbc-20705`/`fbc-20706` report and which must not
        // abort the block.
        (
            r#"fbc:lowerFluxBound="64" fbc:upperFluxBound="65""#,
            r#" id="a1" constant="true""#,
            parameters,
        ),
        // The reference's `constant` is required by the core, so a missing one is rule 21116's.
        (bounds, r#" id="a1""#, parameters),
        (bounds, r#" id="a1" constant="maybe""#, parameters),
        // The reference's `stoichiometry` is optional: absent is rule fbc-20715's (see the test
        // above), and a value that does not parse is the syntax rule's (21114).
        (
            bounds,
            r#" id="a1" constant="true" stoichiometry="abc""#,
            parameters,
        ),
        // An `id` that is not an identifier is the value rule's, and `fbc-20716` has nothing to
        // compare it with.
        (bounds, r#" id="1bad" constant="true""#, parameters),
        // The bounds' parameters: a `value` that does not parse, and a `constant` the type check
        // has to report.
        (
            bounds,
            r#" id="a1" constant="true""#,
            r#"<parameter id="low" value="abc" constant="true"/>
               <parameter id="up" value="10" constant="true"/>"#,
        ),
        (
            bounds,
            r#" id="a1" constant="true""#,
            r#"<parameter id="low" value="0"/>
               <parameter id="up" value="10" constant="true"/>"#,
        ),
        // The bound names nothing at all, which `fbc-20705` reports and the strict block must not
        // read as a parameter.
        (
            bounds,
            r#" id="a1" constant="true""#,
            r#"<parameter id="up" value="10" constant="true"/>"#,
        ),
    ];
    for namespace in crate::FBC_NAMESPACE_URLS {
        for (index, (bounds, reference, parameters)) in variants.iter().enumerate() {
            let source = document(namespace, bounds, reference, parameters);
            let outcome = std::panic::catch_unwind(|| {
                Sbml::read_str(&source)
                    .expect("the variant is well formed")
                    .validate()
            });
            assert!(
                matches!(outcome, Ok(Ok(_))),
                "variant {index} of {namespace} did not produce a report"
            );
        }
    }
}
