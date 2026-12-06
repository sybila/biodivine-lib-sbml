//! The **Required Elements** package (`req`): whether a model component still makes sense to a reader
//! who does not understand another package.
//!
//! SBML Level 3 lets a package change what a model *means*, and a consumer that does not implement that
//! package then reads a document that is complete and wrong: a submodel may contain an event that
//! assigns a new value, a spatial package may turn a compartment into a bounded region whose size is
//! implied by its boundaries. This package is how a document says so, in one place, in a form any
//! consumer can read. It adds two elements: a [`ChangedMath`](crate::req::ChangedMath) names the package
//! or annotation that changes the meaning of the object it hangs off, and says whether a consumer
//! without that package still has a usable interpretation, and the `listOfChangedMaths` container holds
//! them. The container hangs off `SBase`, so every object may carry one.
//!
//! The package is not itself required, and cannot be: it states a fact about the model rather than
//! changing it, so a document declares it with `req:required="false"` (rule `req-10103`).
//!
//! This page adapts the draft *SBML Level 3 Package Specification for Required Elements, Version 1*,
//! Version 1 Release 0.5 (30 May 2013), by Lucian P. Smith and Michael Hucka; the checkout carries
//! the draft's sources and no released specification of the package, and the text is reused with the
//! permission of the SBML Editors, whose attribution is on the [crate root](crate).
//!
//! ## Example
//!
//! ```
//! use biodivine_lib_sbml::core::SBase;
//! use biodivine_lib_sbml::xml::{OptionalXmlChild, OptionalXmlProperty, RequiredXmlProperty};
//! use biodivine_lib_sbml::Sbml;
//!
//! let document = Sbml::read_path("test-inputs/req/changed-math.sbml")
//!     .expect("The example is a readable document.");
//! let model = document.model().get().expect("The example has a model");
//! let species = model.species().get().expect("species").get(0);
//!
//! // The statements of an object, and what each of them says.
//! let changed = species.changed_maths().get().expect("The first species is marked");
//! assert_eq!(changed.len(), 1);
//! let statement = changed.get(0);
//! assert_eq!(
//!     statement.changed_by().get(),
//!     "http://www.sbml.org/sbml/level3/version1/distrib/version1".to_string()
//! );
//! assert!(statement.viable_without_change().get());
//!
//! // A component that no package changes has no such child: that absence is the whole of the answer.
//! let untouched = model.species().get().expect("two species").get(1);
//! assert!(untouched.changed_maths().get().is_none());
//! ```
//!
//! ## Rule coverage
//!
//! Which of the package's rules this crate reports, and which it does not, is [the package's row on the
//! coverage page](crate::documentation::package_coverage#package-req). The reference section names the
//! five the crate does not check, and the one constraint the specification states without giving it a
//! rule id.
//!
//! ## Gaps
//!
//!  * **The URL is not interpreted.** A `changedBy` names a namespace, and what that namespace means is
//!    that package's business; the crate does not decide whether anybody implements it.
//!  * **Several statements are not added up.** Two packages may change the mathematics of one component
//!    in two ways, and each statement is about its own aspect of the change.
//!  * **The container is not restricted to `SBase`.** The crate implements `SBase` for the document
//!    handle too, so a `listOfChangedMaths` on `<sbml>` is reachable; the specification does not permit
//!    it there, and a document that carries one is reported by core rule `10102`.
//!
//! ## Where to read next
//!
//! Read [`ChangedMath`](crate::req::ChangedMath) first, and [`SBase::changed_maths`] for the container it
//! hangs in. [`crate::distrib`] is the package the example's `changedBy` names, and [`crate::arrays`] is
//! the other package whose children hang off every object rather than off the model.
//!
//! ## Outside this crate
//!
//! The book chapter on the packages of SBML is `biodivine-book/src/sbml/levels-versions-and-packages.md`, and
//! what a consumer may assume about a document is `biodivine-book/src/sbml/limitations.md`.
//!
//! ## The rules this module reports
//!
//! ### The rules the crate checks, and where the check lives
//!
//! A rule is checked when a reader of one element can answer it. The rules the crate does not check
//! follow, with the reason and with what a later batch would need, and no report claims they were
//! checked.
//!
//! | what the rules are about | rules | where the check lives |
//! | --- | --- | --- |
//! | the declaration of the package on the `<sbml>` container | `req-10103` (its value must be `false`) | the value-rule table in `constants::package_value_rules`, applied once per element by the document pass |
//! | the data type of an attribute the package defines | `req-10202` (`req:id` is an `SId`), `req-10205` (`req:viableWithoutChange` is a boolean) | the value-rule table |
//! | the value space of `req:changedBy` | `req-20204` (a package namespace URL, or the URL of a custom annotation namespace) | the value-rule table, whose constraint accepts any URL that is not an SBML one |
//! | the attributes a class permits | `req-20103` (a `listOfChangedMaths` permits no attribute of the package), `req-20201` (a `changedMath` permits only `metaid` and `sboTerm` of the core) | the package-rule table for the package half, and the element table for the core half |
//! | the attributes a class requires, and the set of package attributes it permits | `req-20203` (`req:changedBy` and `req:viableWithoutChange` are required) | `REQUIRED_ATTRIBUTES`, read by the pass, and one row of the package-rule table |
//! | the only children a class permits | `req-20102` (a `listOfChangedMaths` holds only `changedMath`), `req-20202` (a `changedMath` holds no other subobject) | `ALLOWED_CHILDREN`, read by the pass, with the rule ids in `tag_to_allowed_child_rule_id` |
//! | a container that must not be empty | `req-20104` | `REQUIRED_CHILDREN`, read by the pass |
//! | at most one container on any object | `req-20101` | `UNIQUE_CHILDREN`, reported by the **parent's** type check |
//! | a `changedBy` that names a package that cannot change a model | `req-20205` | the package's document pass, which reads the root's declarations. It reports the two literals that are a boolean *false*; a `required` value that is not a boolean at all is left to the rule that states that package's data type (its own `required` rule if the crate models it, and no rule of this crate if it does not) |
//!
//! The division of labour is comp's, not groups': the two elements of this package are reachable
//! only through a child that *any* object may carry, so no walk visits them, and the pass in
//! `src/req/validation` is what consults their table rows. `req-20101` is the exception in the other
//! direction: the container hangs off the parent, so the parent's own type check sees it and the
//! unique-children row reports it, and the pass does not report it a second time.
//!
//! ### The rules this crate does not check, per id
//!
//! | reason | rules | what a later batch would need |
//! | --- | --- | --- |
//! | the rule is about the declaration of the namespace itself | `req-10101`, `req-10102` | nothing to add: the crate reports core rule 10102 for an element in a namespace no specification defines, which is the half it can answer, and `Sbml::declared_package_prefix` resolves the declaration |
//! | the value is `xs:string`, so no XML text violates it | `req-10203` (`req:name`), `req-10204` (`req:changedBy`'s type) | nothing: each states that the value "must always conform to the syntax of type `string`", and `xs:string` admits every character sequence a parsed document can hold, so no check of it can fail; neither id is in `validated-rules.txt`, whose req lines are the checked rules of this table (the module's tests pin that an unchecked id stays out of the file) |
//! | identifier uniqueness across the model | `req-10201` | a second identifier rule in the package's pass over the index `src/groups/validation` already builds for `groups-10301`. The mechanism exists; what it needs is the same batch that would generalize that index, not a design change. It is not wired here because the package has no corpus document to pin it and the crate's identifier rules are counted per rule id, so an untested addition would be a claim rather than a check |
//!
//! The count (12 checked, 5 not, 17 defined) and the two lists are pinned by
//! `tests::the_rule_lists_add_up`, so a rule that is wired without being moved from one list to the
//! other fails the build. The generated coverage page ([`crate::documentation::rule_coverage`]) is
//! the maintained version of the same count per level and package.
//!
//!
//! ### A constraint the package states without a rule id
//!
//! The specification's section on the `changedBy` attribute states one requirement the validation
//! appendix gives no id to: "No two child `ChangedMath` elements of any single `SBase` object may have
//! the same `changedBy` value" (`syntax.tex`, the section on the attribute). The crate does not check
//! it, because there is no rule id to report it under and a library lint for it would be a rule the
//! crate invented. A reader who needs the constraint should compare the `changed_by` values of an
//! object's statements, which is three lines over [`SBase::changed_maths`].
//!
//!
//! ### The `<sbml required>` attribute, clause by clause
//!
//! The package changes the meaning of the one attribute every Level 3 document carries, so its
//! treatment is worth stating in full:
//!
//!  * **the value must be `false`** (rule `req-10103`): checked, as a value row on `<sbml>`. The
//!    package cannot change a model's mathematics, so a document that declares it as required is
//!    wrong about its own content;
//!  * **the attribute must be present**: *not checked*, because the package states no such rule. Its
//!    RelaxNG schema makes the attribute mandatory, but a schema requirement without a rule id is not
//!    something this crate reports - the crate reports specification rules - so a document that binds
//!    the package and omits the attribute is accepted. The consequence is small and worth knowing:
//!    such a document says nothing about whether the package is required;
//!  * **the value must be a boolean**: *not reported under a rule*, because no req rule states the
//!    type either. A value that is not a boolean is reported by the type check as the library's own
//!    `SANITY_CHECK` lint (the `sbml` row of `ATTRIBUTE_TYPES` types the attribute), which is a
//!    diagnostic about the document rather than a verdict on conformance.
//!
//! A consumer that needs the declaration decides it itself: [`Sbml`] reads the attribute (see
//! [`Sbml::declared_package_prefix`] for how a package is
//! resolved, and the `required` attribute of any namespace the document declares through
//! `Sbml::sbml_root`), and the package's rules give no answer of
//! their own beyond the value rule above.
//!
//!
//! ### The document this crate implements
//!
//! The specification checkout this crate was written against carries the draft's sources — the
//! `.tex` files this page quotes, whose built document is
//! `sbml-level-3/version-1/req/specification/sbml-req-draft-2013-05-30.pdf`, "Required Elements,
//! Version 1 Release 0.5 (Draft)", dated 30 May 2013 — and no released specification of the
//! package. The header of the RelaxNG schema says the same ("current schema reflects Req
//! Specification Version 1 Release 0.5 XX May 2013"). The crate implements the draft: its
//! namespace, its two elements and the 17 rules of its appendix. A later release may change them,
//! and this paragraph is where that would be recorded.
//!
//!

mod changed_math;
pub(crate) mod validation;

pub use changed_math::ChangedMath;

#[cfg(test)]
mod tests {
    use crate::core::{SBase, Species};
    use crate::req::ChangedMath;
    use crate::xml::{
        OptionalXmlChild, OptionalXmlProperty, RequiredXmlProperty, SbmlObject, XmlChildDefault,
        XmlWrapper,
    };
    use crate::Sbml;
    use std::collections::BTreeSet;

    /// The req rules this crate checks, one id per entry.
    ///
    /// The list is the code's own claim about its coverage, so that the count in the module
    /// documentation and the rule table cannot drift apart: `the_rule_lists_add_up` compares it with
    /// the rule table and with `validated-rules.txt`, and it cannot be edited without the count
    /// changing in the same commit.
    const CHECKED_RULES: &[&str] = &[
        "req-10103",
        "req-10202",
        "req-10205",
        "req-20101",
        "req-20102",
        "req-20103",
        "req-20104",
        "req-20201",
        "req-20202",
        "req-20203",
        "req-20204",
        "req-20205",
    ];

    /// The req rules this crate does not check, grouped and justified in the module documentation.
    const UNCHECKED_RULES: &[&str] = &[
        "req-10101",
        "req-10102",
        "req-10201",
        "req-10203",
        "req-10204",
    ];

    /// The two lists are the whole package, they do not overlap, and they are the rule table.
    #[test]
    fn the_rule_lists_add_up() {
        assert_eq!(CHECKED_RULES.len(), 12);
        assert_eq!(UNCHECKED_RULES.len(), 5);
        assert_eq!(CHECKED_RULES.len() + UNCHECKED_RULES.len(), 17);
        let checked = CHECKED_RULES.iter().copied().collect::<BTreeSet<_>>();
        assert_eq!(
            checked.len(),
            CHECKED_RULES.len(),
            "a rule id is listed twice"
        );
        let unchecked = UNCHECKED_RULES.iter().copied().collect::<BTreeSet<_>>();
        assert_eq!(
            unchecked.len(),
            UNCHECKED_RULES.len(),
            "a rule id is listed twice"
        );
        assert!(
            checked.is_disjoint(&unchecked),
            "a rule is both checked and not: {:?}",
            checked.intersection(&unchecked).collect::<Vec<_>>()
        );

        // The checked list is what the rule table describes and what the corpus gate enables.
        let described = crate::RuleSet::CORE
            .rules()
            .iter()
            .filter(|rule| rule.id.starts_with("req-"))
            .map(|rule| rule.id)
            .collect::<BTreeSet<_>>();
        assert_eq!(
            described, checked,
            "the rule table and the checked list differ"
        );
        let enabled_rules = std::fs::read_to_string("validated-rules.txt")
            .expect("the corpus gate reads this file from the crate root");
        let enabled = enabled_rules
            .lines()
            .filter(|line| line.starts_with("req-"))
            .collect::<BTreeSet<_>>();
        assert_eq!(
            enabled, checked,
            "validated-rules.txt and the checked list differ"
        );
        // An unwired id is not in the comparison set either: an id in `validated-rules.txt` is one
        // the corpus gate compares, and there is no req document to compare against. The ids are
        // absent rather than commented out: a `#` line would state the crate documents-but-not-
        // compares them, which is how the `dyn` package records the same situation, not this one.
        for rule in UNCHECKED_RULES {
            assert!(!enabled.contains(rule));
            assert!(
                !enabled_rules.contains(&format!("#{rule}")),
                "the unchecked rule {rule} is marked as documented-but-not-compared"
            );
        }
    }

    /// Reads a document of `test-inputs/req/`; see `test-inputs/README.md` for its provenance.
    fn fixture(name: &str) -> Sbml {
        Sbml::read_path(&format!("test-inputs/req/{name}"))
            .unwrap_or_else(|error| panic!("The fixture {name} is a readable document: {error}"))
    }

    /// The req rules a document reports, as a sorted set.
    fn reported_rules(document: &str) -> BTreeSet<String> {
        Sbml::read_str(document)
            .expect("The document is well-formed XML.")
            .validate()
            .expect("Validation cannot be cancelled.")
            .into_iter()
            .map(|issue| issue.rule().to_string())
            .collect()
    }

    /// A Level 3 Version 1 document with the given body inside its model, declaring the package.
    fn document(body: &str) -> String {
        format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                    xmlns:req="http://www.sbml.org/sbml/level3/version1/req/version1"
                    level="3" version="1" req:required="false">
                 <model>
                   <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <listOfSpecies>
                     <species id="s" compartment="c" constant="false"
                              hasOnlySubstanceUnits="false" boundaryCondition="false">
                       {body}
                     </species>
                     <species id="plain" compartment="c" constant="false"
                              hasOnlySubstanceUnits="false" boundaryCondition="false"/>
                   </listOfSpecies>
                 </model>
               </sbml>"#
        )
    }

    /// A `listOfChangedMaths` child with one well-formed statement.
    fn one_statement() -> String {
        r#"<req:listOfChangedMaths>
             <req:changedMath req:changedBy="http://www.sbml.org/sbml/level3/version1/distrib/version1"
                              req:viableWithoutChange="false"/>
           </req:listOfChangedMaths>"#
            .to_string()
    }

    /// The document the module documentation's example reads: two species, one of which is marked.
    #[test]
    fn the_example_marks_one_of_two_species() {
        let document = fixture("changed-math.sbml");
        let model = document.model().get().expect("The example has a model");
        let species = model.species().get().expect("The example has two species");
        let marked: Species = species.get(0);
        let changed = marked
            .changed_maths()
            .get()
            .expect("The first species is marked");
        assert_eq!(changed.len(), 1);
        let statement = changed.get(0);
        assert_eq!(
            statement.changed_by().get(),
            "http://www.sbml.org/sbml/level3/version1/distrib/version1".to_string()
        );
        assert!(statement.viable_without_change().get());
        assert!(statement.id().get().is_none());

        let untouched: Species = species.get(1);
        assert!(untouched.changed_maths().get().is_none());
    }

    /// The specification's own example binds two packages: it is kept as the preservation test, that
    /// a read, an edit and a write keep the content of the package this crate does not type.
    #[test]
    fn the_specification_example_keeps_its_untyped_package_content() {
        let document = fixture("req_example1.xml");
        let model = document.model().get().expect("The example has a model");
        let function = model
            .function_definitions()
            .get()
            .expect("The example defines a function")
            .get(0);
        let changed = function
            .changed_maths()
            .get()
            .expect("The function is marked as changed");
        assert_eq!(changed.len(), 1);
        assert_eq!(
            changed.get(0).changed_by().get(),
            "http://www.sbml.org/sbml/level3/version1/distrib/version1".to_string()
        );

        // The edit: one more statement, through the typed accessor.
        let fresh = ChangedMath::new(
            function.xml_element().document(),
            "http://example.org/a-custom-annotation".to_string(),
        );
        fresh.viable_without_change().set(&false);
        changed.push(fresh);

        let written = document.to_xml_string().expect("The document serializes.");
        assert!(
            written.contains("drawFromDistribution"),
            "The content of the package this crate does not type survives the write."
        );
        assert!(written.contains("http://example.org/a-custom-annotation"));
        let reread = Sbml::read_str(&written).expect("The written document reads back.");
        let model = reread.model().get().expect("The model survives.");
        let function = model
            .function_definitions()
            .get()
            .expect("definitions")
            .get(0);
        assert_eq!(
            function.changed_maths().get().expect("statements").len(),
            2,
            "The new statement and the example's own are both there."
        );
    }

    /// The types of the package can be created, and the container a new statement lives in is created
    /// on demand.
    #[test]
    fn the_package_types_can_be_created() {
        let document = fixture("changed-math.sbml");
        let model = document.model().get().expect("The example has a model");
        let species = model.species().get().expect("two species").get(1);
        assert!(species.changed_maths().get().is_none());

        let statement = ChangedMath::new(
            species.xml_element().document(),
            "http://example.org/another".to_string(),
        );
        statement.viable_without_change().set(&true);
        assert!(statement.is_element());
        species.changed_maths().get_or_create().push(statement);
        let stored = species.changed_maths().get().expect("created").get(0);
        assert_eq!(
            stored.changed_by().get(),
            "http://example.org/another".to_string()
        );
        assert!(stored.viable_without_change().get());
    }

    /// A valid document reports no req rule, and the package is no longer named by the
    /// `unmodelled-package` lint.
    #[test]
    fn a_valid_document_is_not_reported_and_the_package_is_typed() {
        let document = fixture("changed-math.sbml");
        let issues = document
            .validate()
            .expect("This validation is not cancelled.");
        for issue in issues.iter() {
            assert_ne!(
                issue.rule(),
                "unmodelled-package",
                "The package is typed, so the lint no longer names it: {issue:?}"
            );
            assert!(
                !issue.rule().starts_with("req-"),
                "The example must satisfy every req rule the crate checks: {issue:?}"
            );
        }
    }

    /// A document without the package has no req content, and the accessor creates nothing.
    #[test]
    fn a_document_without_the_package_has_no_req_content() {
        let document = Sbml::read_path("test-inputs/model.sbml").expect("A readable document.");
        if let Some(model) = document.model().get() {
            if let Some(species) = model.species().get() {
                for species in species.as_vec() {
                    assert!(species.changed_maths().get().is_none());
                }
            }
        }
    }

    // -----------------------------------------------------------------------------------------
    // One test per wired rule: a document that breaks it and reports it, with the valid document
    // above as the negative case of the whole set.
    // -----------------------------------------------------------------------------------------

    #[test]
    fn the_empty_document_template_is_valid() {
        let rules = reported_rules(&document(&one_statement()));
        let req_rules = rules
            .iter()
            .filter(|it| it.starts_with("req-"))
            .cloned()
            .collect::<Vec<_>>();
        assert!(req_rules.is_empty(), "{req_rules:?}");
    }

    #[test]
    fn req_10103_reports_a_document_that_declares_the_package_as_required() {
        let rules = reported_rules(
            &document(&one_statement())
                .replace(r#"req:required="false""#, r#"req:required="true""#),
        );
        assert!(rules.contains("req-10103"), "{rules:?}");
        // A value that is not a boolean at all is the type check's diagnostic, not the rule.
        let garbage = reported_rules(
            &document(&one_statement())
                .replace(r#"req:required="false""#, r#"req:required="-3.4""#),
        );
        assert!(!garbage.contains("req-10103"), "{garbage:?}");
        assert!(garbage.contains("SANITY_CHECK"), "{garbage:?}");
    }

    #[test]
    fn req_10202_reports_an_identifier_that_is_no_sid() {
        let body = one_statement().replace(
            r#"<req:changedMath req:changedBy"#,
            r#"<req:changedMath req:id="1bad" req:changedBy"#,
        );
        assert!(reported_rules(&document(&body)).contains("req-10202"));
    }

    #[test]
    fn req_10205_reports_a_viability_that_is_no_boolean() {
        let body = one_statement().replace(
            r#"req:viableWithoutChange="false""#,
            r#"req:viableWithoutChange="perhaps""#,
        );
        assert!(reported_rules(&document(&body)).contains("req-10205"));
    }

    #[test]
    fn req_20101_reports_a_second_list_of_statements_on_one_object() {
        let body = format!("{}{}", one_statement(), one_statement());
        assert!(reported_rules(&document(&body)).contains("req-20101"));
    }

    #[test]
    fn req_20102_reports_a_child_of_the_list_that_is_no_changed_math() {
        let body = r#"<req:listOfChangedMaths>
                         <req:changedMath req:changedBy="http://example.org/a"
                                          req:viableWithoutChange="true"/>
                         <species id="s2" compartment="c" constant="false"/>
                       </req:listOfChangedMaths>"#;
        assert!(reported_rules(&document(body)).contains("req-20102"));
    }

    #[test]
    fn req_20103_reports_an_attribute_the_list_permits_not() {
        let body = one_statement().replace(
            "<req:listOfChangedMaths>",
            r#"<req:listOfChangedMaths req:id="l">"#,
        );
        assert!(reported_rules(&document(&body)).contains("req-20103"));
        // The two core attributes the class permits are permitted.
        let permitted = one_statement().replace(
            "<req:listOfChangedMaths>",
            r#"<req:listOfChangedMaths metaid="m" sboTerm="SBO:0000001">"#,
        );
        let rules = reported_rules(&document(&permitted));
        assert!(!rules.contains("req-20103"), "{rules:?}");
    }

    #[test]
    fn req_20104_reports_an_empty_list_of_statements() {
        let body = r#"<req:listOfChangedMaths></req:listOfChangedMaths>"#;
        assert!(reported_rules(&document(body)).contains("req-20104"));
    }

    #[test]
    fn req_20201_reports_a_core_attribute_a_changed_math_permits_not() {
        let body = one_statement().replace(
            r#"<req:changedMath req:changedBy"#,
            r#"<req:changedMath id="x" req:changedBy"#,
        );
        assert!(reported_rules(&document(&body)).contains("req-20201"));
    }

    #[test]
    fn req_20202_reports_a_subobject_a_changed_math_permits_not() {
        // A `changedMath` may not carry a `listOfChangedMaths` of its own: the specification says the
        // element "has no mathematical meaning and no child Math object", so it may not itself have a
        // ChangedMath child.
        let body = r#"<req:listOfChangedMaths>
                         <req:changedMath req:changedBy="http://example.org/a"
                                          req:viableWithoutChange="true">
                           <req:listOfChangedMaths>
                             <req:changedMath req:changedBy="http://example.org/b"
                                              req:viableWithoutChange="true"/>
                           </req:listOfChangedMaths>
                         </req:changedMath>
                       </req:listOfChangedMaths>"#;
        assert!(reported_rules(&document(body)).contains("req-20202"));
    }

    #[test]
    fn req_20203_reports_a_missing_required_attribute_and_an_extra_one() {
        let missing = one_statement().replace(r#" req:viableWithoutChange="false""#, "");
        assert!(reported_rules(&document(&missing)).contains("req-20203"));
        let both_missing = one_statement().replace(
            r#"req:changedBy="http://www.sbml.org/sbml/level3/version1/distrib/version1""#,
            r#"req:changedBy="http://example.org/a""#,
        );
        // A well-formed statement with a custom annotation namespace is fine.
        assert!(!reported_rules(&document(&both_missing)).contains("req-20203"));
        let extra = one_statement().replace(
            r#"<req:changedMath req:changedBy"#,
            r#"<req:changedMath req:foo="x" req:changedBy"#,
        );
        assert!(reported_rules(&document(&extra)).contains("req-20203"));
    }

    #[test]
    fn req_20204_reports_a_changed_by_that_names_no_package_namespace() {
        // An SBML URL that is not the namespace of a package is neither a package nor a custom
        // annotation: the core namespace is the shape the rule forbids.
        let body = one_statement().replace(
            r#"http://www.sbml.org/sbml/level3/version1/distrib/version1"#,
            r#"http://www.sbml.org/sbml/level3/version1/core"#,
        );
        assert!(reported_rules(&document(&body)).contains("req-20204"));
        // A custom annotation namespace is a legal value, and so is a package namespace the crate
        // does not model.
        for url in [
            "http://example.org/my-annotation",
            "http://www.sbml.org/sbml/level3/version1/multi/version1",
        ] {
            let body = one_statement().replace(
                r#"http://www.sbml.org/sbml/level3/version1/distrib/version1"#,
                url,
            );
            let rules = reported_rules(&document(&body));
            assert!(!rules.contains("req-20204"), "{url}: {rules:?}");
        }
    }

    #[test]
    fn req_20205_reports_a_changed_by_that_names_an_optional_package() {
        // The document declares the Distributions package as optional and then says that package
        // changes a species' mathematics; a package that is not required cannot do that. The same
        // document also violates `distrib-20103`, because the Distributions package's own rule
        // requires its `required` attribute to be `true`: a package that must always be required is
        // the clearest case of one that cannot be optional, and the two reports are about two
        // different requirements.
        let base = document(&one_statement());
        let declared = base.replace(
            r#"xmlns:req="http://www.sbml.org/sbml/level3/version1/req/version1""#,
            r#"xmlns:req="http://www.sbml.org/sbml/level3/version1/req/version1"
                    xmlns:distrib="http://www.sbml.org/sbml/level3/version1/distrib/version1"
                    distrib:required="false""#,
        );
        assert!(reported_rules(&declared).contains("req-20205"));
        // The same document with the package declared as required is what the rule wants.
        let required =
            declared.replace(r#"distrib:required="false""#, r#"distrib:required="true""#);
        let rules = reported_rules(&required);
        assert!(!rules.contains("req-20205"), "{rules:?}");
        // A value that is not a boolean at all is not the rule's condition ("if the value of that
        // package's required attribute is false"), so the statement is left alone: the malformed
        // value belongs to the rule that states the data type of that package's attribute.
        for malformed in ["bogus", "2"] {
            let document_text = declared.replace(
                r#"distrib:required="false""#,
                &format!(r#"distrib:required="{malformed}""#),
            );
            let rules = reported_rules(&document_text);
            assert!(
                !rules.contains("req-20205"),
                "'{malformed}' is not false, so 20205 must not report it: {rules:?}"
            );
        }
        // And the two spellings of a boolean false both report.
        for spelling in ["false", "0"] {
            let document_text = declared.replace(
                r#"distrib:required="false""#,
                &format!(r#"distrib:required="{spelling}""#),
            );
            let rules = reported_rules(&document_text);
            assert!(
                rules.contains("req-20205"),
                "'{spelling}' is false, so 20205 reports it: {rules:?}"
            );
        }
    }
}
