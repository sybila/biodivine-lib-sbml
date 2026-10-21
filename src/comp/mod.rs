//! The **Hierarchical Model Composition** package (`comp`): one model, built from other models.
//!
//! A document that uses this package contains more than one model. Some of those models are
//! *definitions* - complete models that exist before anything uses them - and some are *uses* of a
//! definition inside another model. The specification is explicit about the two words, and the
//! accessors of this module follow it:
//!
//!  * a **model definition** is a [`ModelDefinition`](crate::comp::ModelDefinition), a [`ExternalModelDefinition`](crate::comp::ExternalModelDefinition) (a definition
//!    that lives in another file) or the `<model>` of the document itself;
//!  * a **submodel** is a [`Submodel`](crate::comp::Submodel): an instantiation of one of those definitions inside a
//!    model.
//!
//! The point of the package is that a large model can be assembled from tested submodels, and that
//! one definition can be instantiated several times. Two mechanisms adapt an instantiation: a
//! submodel may [delete](crate::comp::Deletion) components of the model it instantiates, and an object of the
//! containing model may state that it [replaces](crate::comp::ReplacedElement) a component of a submodel (or that
//! it [is replaced by](crate::comp::ReplacedBy) one). A [`Port`](crate::comp::Port) is the modeler's declared interface to a
//! submodel, and every one of those constructs names what it refers to through [`SBaseRef`](crate::comp::SBaseRef).
//!
//! ## The object model
//!
//! | type | element | where it lives | what it is |
//! | --- | --- | --- | --- |
//! | [`ModelDefinition`](crate::comp::ModelDefinition) | `<modelDefinition>` | `<listOfModelDefinitions>` under `<sbml>` | a model, defined for later use |
//! | [`ExternalModelDefinition`](crate::comp::ExternalModelDefinition) | `<externalModelDefinition>` | `<listOfExternalModelDefinitions>` under `<sbml>` | a definition in another document |
//! | [`Submodel`](crate::comp::Submodel) | `<submodel>` | `<listOfSubmodels>` of a model | the use of a definition |
//! | [`Port`](crate::comp::Port) | `<port>` | `<listOfPorts>` of a model | an interface to a component |
//! | [`Deletion`](crate::comp::Deletion) | `<deletion>` | `<listOfDeletions>` of a submodel | a component to leave out |
//! | [`ReplacedElement`](crate::comp::ReplacedElement) | `<replacedElement>` | `<listOfReplacedElements>` of any object | "I replace that" |
//! | [`ReplacedBy`](crate::comp::ReplacedBy) | `<replacedBy>` | `<replacedBy>` of any object | "that replaces me" |
//! | [`SBaseRef`](crate::comp::SBaseRef) | `<sBaseRef>` | `<sBaseRef>` of a port, deletion or replacement | what a reference refers to |
//!
//! Two of the lists are children of the `<sbml>` container rather than of a model, which is the
//! package's largest structural change to the core object model: a document holds definitions
//! *beside* its model. They are read with [`Sbml::model_definitions`] and
//! [`Sbml::external_model_definitions`]; the lists of a model are [`Model::submodels`] and
//! [`Model::ports`].
//!
//! ## Walking a composed model
//!
//! ```
//! use biodivine_lib_sbml::comp::ModelDefinition;
//! use biodivine_lib_sbml::core::SBase;
//! use biodivine_lib_sbml::xml::{
//!     OptionalXmlChild, OptionalXmlProperty, RequiredXmlProperty, XmlSubtype,
//! };
//! use biodivine_lib_sbml::Sbml;
//!
//! let document = Sbml::read_path("test-inputs/comp/comp-example1.xml")
//!     .expect("The example is a readable document.");
//!
//! // The definitions of the document, and then the model that uses them.
//! let definitions = document.model_definitions();
//! let model = document.model().get().expect("The example has a model");
//! let submodels = model.submodels().get().expect("The example has two submodels");
//! assert_eq!(submodels.len(), 2);
//!
//! // A submodel names its definition by identifier; this crate resolves the name by hand.
//! let definition_id = submodels.get(0).model_ref().get();
//! let definition = definitions
//!     .get()
//!     .expect("The document defines the model it uses")
//!     .as_vec()
//!     .into_iter()
//!     .find(|it: &ModelDefinition| it.upcast().id().get() == Some(definition_id.clone()))
//!     .expect("The submodel refers to a definition of this document");
//!
//! // The content of a definition is the content of a model.
//! let enzyme = definition.upcast();
//! assert_eq!(enzyme.species().get().expect("four species").len(), 4);
//! ```
//!
//! ## Which of the package's rules are checked
//!
//! The package defines 101 validation rules (`sbml-level-3/version-1/comp/spec/apdx-validation.tex`).
//! This crate checks **59** of them, and the rest are not checked at all - no check reports them,
//! and no report says they were skipped. The 59 are the rules that a reader of one element can
//! answer, without a flattened model:
//!
//! | what the rules are about | rules | where the check lives |
//! | --- | --- | --- |
//! | the attributes a class permits, and the attributes it requires | `comp-20103`, `comp-20209`, `comp-20210`, `comp-20301`, `comp-20303`, `comp-20505`, `comp-20506`, `comp-20601`, `comp-20606`, `comp-20607`, `comp-20803`, `comp-20903`, `comp-21003`, `comp-21103` | the package-rule tables (the permitted sets, as data) and the comp validation pass (the required ones and the core half) |
//! | the data type of an attribute the package defines | `comp-10304`, `comp-10308`, `comp-10309`, `comp-10310`, `comp-20308`, `comp-20608`, `comp-20613`, `comp-20614`, `comp-20706`, `comp-20707`, `comp-20708`, `comp-20709` | the value-rule table in `constants::package_value_rules`, applied once per element by the document pass; a rule is one row there whose `elements` list names every element that carries the attribute, so six of these twelve rules (10304, 10308 and 20706-20709) name more than one element and each of them is still counted once |
//! | at most one of a child that is not a list | `comp-20101` (a `listOfReplacedElements`), `comp-20105` (a `replacedBy`), `comp-20205` (a `listOfModelDefinitions`), `comp-20211` (a `listOfExternalModelDefinitions`), `comp-20501` (a model's two lists), `comp-20603` (a submodel's `listOfDeletions`) | `UNIQUE_CHILDREN`, with the rule id in `tag_to_unique_child_rule_id` |
//! | the only children a container or a class permits | `comp-20102`, `comp-20207`, `comp-20208`, `comp-20302`, `comp-20503`, `comp-20504`, `comp-20602`, `comp-20605` | `ALLOWED_CHILDREN`, with the rule id in `tag_to_allowed_child_rule_id` |
//! | a container that must not be empty | `comp-20104`, `comp-20206`, `comp-20502`, `comp-20604` | `REQUIRED_CHILDREN`, with the rule id in `tag_to_required_child_rule_id` |
//! | a single `SBaseRef` child, counted over the two spellings | `comp-20710` | the comp validation pass, because no per-name table row can express a sum |
//! | the single target each pointing class must name (`>= 1` and `<= 1`) | `comp-20712`, `comp-20713`, `comp-20801`, `comp-20802`, `comp-20901`, `comp-20902`, `comp-21001`, `comp-21002`, `comp-21101`, `comp-21102` | the comp validation pass |
//! | the declaration of the package on the `<sbml>` container | `comp-20201` (the attribute is present), `comp-20202` and `comp-20212` (its value is a boolean, and `true`) | the comp validation pass (the presence) and the value-rule table, applied by the same pass as the other packages' value rules |
//! | the resolution of a submodel's `comp:modelRef` | `comp-20615` | the comp validation pass |
//!
//! ## The 42 rules this crate does not check, per id
//!
//! The list below is the complement of the table above, one row per rule, with the reason and the
//! mechanism the rule would need. It is the maintained statement of the gap: the count (59 checked,
//! 42 not, 101 defined) and the two lists are pinned by `tests::the_rule_lists_add_up`, so a rule
//! that is wired without being moved from one list to the other fails the build.
//!
//! Every rule is a rule of **comp Version 1**, the version whose tables this crate holds. Version 2
//! withdraws five of the 101 (`comp-10304`, `comp-20104`, `comp-20206`, `comp-20502`, `comp-20604`,
//! all of them checked here for Version 1), which is the only place where a rule of this table is
//! not the same in both versions.
//!
//! | reason | rules | what the check would need |
//! | --- | --- | --- |
//! | the value is `xs:string` or `xs:anyURI`, so no XML text violates it | `comp-10311`, `comp-20307`, `comp-20309` | nothing to check; the crate's only `string` matcher rejects characters `xs:string` admits (see the note below) |
//! | the released appendix does not define the rule: it is commented out | `comp-20401` (`apdx-validation.tex:513`, inside a `%` block) | nothing: there is no rule text to check against |
//! | the appendix records the rule as removed, because the interpretation of `required` changed | `comp-20203`, `comp-20204` (`apdx-validation.tex:381`, `:383`) | nothing: the editors withdrew it rather than moving it |
//! | the appendix records the rule as removed, because it duplicated another rule | `comp-21007`, `comp-21008`, `comp-21009` (duplicates of `comp-10308`, `:881`-`:887`), `comp-21105` (the same, `:934`) | nothing: the rule it duplicated is the one that is checked |
//! | the rule is about the declaration of the namespace itself | `comp-10101`, `comp-10102` | a check of the *declaration* on the root; the crate reports core rule 10102 for an element in a namespace no specification defines, which is the half it can answer |
//! | identifier uniqueness across the objects of a document | `comp-10301`, `comp-10302`, `comp-10303` | a wider set of objects for the pass core rule 10301 already runs: that pass collects the `id` of every object of a model, and these three rules add the `comp:id` of a submodel and a deletion (in the model), the `id` and `comp:id` of the models and external definitions (in the document) and the `comp:id` of a port (in the model). The mechanism exists; what the rules need is the second identifier attribute in the collection, not a new pass |
//! | the rule reads a second document | `comp-20304`, `comp-20305`, `comp-20306`, `comp-20310` | the document the `comp:source` attribute names, which this crate never opens (it does not do I/O outside the document it was given) |
//! | the rule needs the composed model | `comp-20616`, `comp-20617`, `comp-20622`, `comp-20623`, `comp-20701`-`comp-20705`, `comp-20714`, `comp-20804`, `comp-21004`-`comp-21006`, `comp-21010`, `comp-21011`, `comp-21104`, `comp-21201`-`comp-21204` | the model the package describes, with every submodel instantiated and every reference resolved: this is the flattening step the specification describes and this crate does not build |
//! | the rule is a consistency (`should`) rule rather than a validation rule | `comp-10501`, `comp-20711` | the crate does not report consistency rules at all (the README roadmap has that as a separate item); `comp-20711` is the deprecated spelling, which the crate accepts and writes in the canonical form |
//!
//! Two of the groups are worth a sentence more than a row. The `string` ids cannot be violated
//! rather than not being implemented: each states that an attribute "must have a value of data type
//! `string`", and `xs:string` is the value space of every character sequence XML admits, so a
//! document the parser accepted has no way to break one (core rule `10312` is the same sentence for
//! a core `name`, and it is documented as a disabled rule for the same reason). The flattened-model
//! group is the largest and the most expensive: it is 21 rules, half of them about whether a
//! reference names an object of the submodel it points into, and the crate reads a document rather
//! than a composition.
//! The generated coverage page ([`crate::documentation::rule_coverage`]) is the maintained version
//! of this count, per level and package.
//!
//! The measurement on the syntactic corpus (`scripts/full_corpus_parity.sh` against the recorded
//! baseline) agrees rule by rule: for every one of the 59 ids the crate reports the rule on exactly
//! the documents whose expectation file lists it (64 events over the corpus), and no document gains
//! a report the suite does not expect - including the 463 documents whose name says `pass`, none of
//! which reports anything it did not report before. Twenty-one of the 59 are exercised by no corpus
//! document and are pinned by a test that breaks exactly one rule per document, in
//! `comp::validation` for the rules of this package and in `constants::package_value_rules` for the
//! data types, so no enabled id is "wired on paper only". A rule can appear in two rows of the table above (`comp-20713`, `comp-20903`, `comp-21003`
//! and `comp-21103` state both the permitted set and the single target of their class), so the cells
//! add up to more than 59; the table counts rules, not cells.
//!
//! Registering the package also changes what the rest of the crate says about a comp document: the
//! `unmodelled-package` lint stops naming it, and `comp:required` on `<sbml>` is type-checked for
//! every document, because the root is the one element the type check always reaches.
//!
//! ### Why the child checks of a comp element are made by the validation pass
//!
//! The three child checks (`ALLOWED_CHILDREN`, `UNIQUE_CHILDREN` and `REQUIRED_CHILDREN`) are
//! called by the type check, and the type check never reaches an element of this package: there is
//! no `CanTypeCheck` implementation under `src/comp/`. `comp::validation::check_content_model`
//! therefore makes the three checks for a comp element, from the pass that visits every element
//! once, and the rows of the tables are live data rather than documentation. The elements of FBC,
//! Layout and Qual are not checked there: the typed walk reaches them, and a second call would
//! report one mistake twice.
//!
//! ### The `SBase` children, and why no element row lists them
//!
//! The package extends `SBase`, so *every* SBML object may carry a `<listOfReplacedElements>` and a
//! `<replacedBy>` child ([`SBase::replaced_elements`], [`SBase::replaced_by`]). The
//! `ALLOWED_CHILDREN` and `UNIQUE_CHILDREN` tables therefore ought to list the two names on every
//! row, and they do not: the only consumer of those tables skips a comp-namespaced child, because
//! comp is not a package whose content model the tables describe
//! (`crate::core::validation::type_check::is_package_of_the_modelled_version`), so the rows would be
//! inert data. The unit that makes the tables describe the package's content model adds them, and
//! the crate's own element-name scan (`src/xml/xml_object/tests.rs`) is what will fail if it forgets.
//!
//! ## The `sBaseRef` spelling
//!
//! The package declares its recursive reference element under two names. Both are legal, and the
//! lower-case `sbaseRef` is deprecated by rule `comp-20711` ("it is expected that future versions of
//! this specification will only allow `sBaseRef`"). This crate writes `sBaseRef` and reads either
//! spelling through the same accessor ([`SBaseRef::s_base_ref`](crate::comp::SBaseRef::s_base_ref)). The element tables are keyed by
//! the name a document actually uses, so the deprecated spelling has no *attribute* or *child* row
//! of its own; that residual under-check is the price of not duplicating every row, and the rules
//! unit is where it is closed.
//!
//! ## What this module does not do
//!
//! It does not resolve references, and that is deliberate rather than missing by accident:
//! `modelRef` of a submodel, `submodelRef` of a replacement and `deletion` of a replacement are read
//! as identifiers, and a caller finds the object they name in the lists this module hands out. The
//! rules that decide whether such a reference *is* resolvable, and whether the composed model is
//! valid, are `comp-20303`-`comp-20310`, `comp-20601`-`comp-20623` and `comp-21001`-`comp-21205`, and
//! they belong to the flattening step the specification describes rather than to a typed reader.
//!
//! ## Where to read next
//!
//! The package specification is *SBML Level 3 Package Specification: Hierarchical Model Composition,
//! Version 1 Release 3*. Section 3.1 introduces the `<sbml>` extension and the external definition,
//! Section 3.2 the ports, Section 3.3 the submodels, Section 3.4 replacements and Section 3.6
//! `SBaseRef`. For the crate, [`crate::core::Model`] and [`crate::core::SBase`] are the two types
//! this module extends, and [`Sbml::model_definitions`] is the entry
//! point of a composed document.

mod deletion;
mod external_model_definition;
mod model_definition;
mod port;
mod replaced_by;
mod replaced_element;
mod s_base_ref;
mod submodel;
pub(crate) mod validation;

pub use deletion::Deletion;
pub use external_model_definition::ExternalModelDefinition;
pub use model_definition::ModelDefinition;
pub use port::Port;
pub use replaced_by::ReplacedBy;
pub use replaced_element::ReplacedElement;
pub use s_base_ref::SBaseRef;
pub use submodel::Submodel;

#[cfg(test)]
mod tests {
    use crate::comp::{
        Deletion, ExternalModelDefinition, ModelDefinition, Port, ReplacedBy, ReplacedElement,
        SBaseRef, Submodel,
    };
    use crate::core::{Model, SBase, SId, Species};
    use crate::xml::{
        OptionalXmlChild, OptionalXmlProperty, RequiredXmlProperty, SbmlObject, XmlChild,
        XmlChildDefault, XmlList, XmlSubtype, XmlWrapper,
    };
    use crate::Sbml;

    /// The comp rules this crate checks, one id per entry.
    ///
    /// The list is the code's own claim about its coverage, so that the count in the module
    /// documentation and the rule table cannot drift apart: `the_rule_lists_add_up` compares it with
    /// the rule table and with `validated-rules.txt`, and it cannot be edited without the count
    /// changing in the same commit.
    const CHECKED_RULES: &[&str] = &[
        "comp-10304",
        "comp-10308",
        "comp-10309",
        "comp-10310",
        "comp-20101",
        "comp-20102",
        "comp-20103",
        "comp-20104",
        "comp-20105",
        "comp-20201",
        "comp-20202",
        "comp-20205",
        "comp-20206",
        "comp-20207",
        "comp-20208",
        "comp-20209",
        "comp-20210",
        "comp-20211",
        "comp-20212",
        "comp-20301",
        "comp-20302",
        "comp-20303",
        "comp-20308",
        "comp-20501",
        "comp-20502",
        "comp-20503",
        "comp-20504",
        "comp-20505",
        "comp-20506",
        "comp-20601",
        "comp-20602",
        "comp-20603",
        "comp-20604",
        "comp-20605",
        "comp-20606",
        "comp-20607",
        "comp-20608",
        "comp-20613",
        "comp-20614",
        "comp-20615",
        "comp-20706",
        "comp-20707",
        "comp-20708",
        "comp-20709",
        "comp-20710",
        "comp-20712",
        "comp-20713",
        "comp-20801",
        "comp-20802",
        "comp-20803",
        "comp-20901",
        "comp-20902",
        "comp-20903",
        "comp-21001",
        "comp-21002",
        "comp-21003",
        "comp-21101",
        "comp-21102",
        "comp-21103",
    ];

    /// The comp rules this crate does not check, grouped and justified in the module documentation.
    const UNCHECKED_RULES: &[&str] = &[
        "comp-10101",
        "comp-10102",
        "comp-10301",
        "comp-10302",
        "comp-10303",
        "comp-10311",
        "comp-10501",
        "comp-20203",
        "comp-20204",
        "comp-20304",
        "comp-20305",
        "comp-20306",
        "comp-20307",
        "comp-20309",
        "comp-20310",
        "comp-20401",
        "comp-20616",
        "comp-20617",
        "comp-20622",
        "comp-20623",
        "comp-20701",
        "comp-20702",
        "comp-20703",
        "comp-20704",
        "comp-20705",
        "comp-20711",
        "comp-20714",
        "comp-20804",
        "comp-21004",
        "comp-21005",
        "comp-21006",
        "comp-21007",
        "comp-21008",
        "comp-21009",
        "comp-21010",
        "comp-21011",
        "comp-21104",
        "comp-21105",
        "comp-21201",
        "comp-21202",
        "comp-21203",
        "comp-21204",
    ];

    /// The two lists are the whole package, they do not overlap, and they are the rule table.
    #[test]
    fn the_rule_lists_add_up() {
        assert_eq!(CHECKED_RULES.len(), 59);
        assert_eq!(UNCHECKED_RULES.len(), 42);
        assert_eq!(CHECKED_RULES.len() + UNCHECKED_RULES.len(), 101);
        let checked = CHECKED_RULES
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(
            checked.len(),
            CHECKED_RULES.len(),
            "a rule id is listed twice"
        );
        let unchecked = UNCHECKED_RULES
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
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
            .filter(|rule| rule.id.starts_with("comp-"))
            .map(|rule| rule.id)
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(
            described, checked,
            "the rule table and the checked list differ"
        );
        let enabled_rules = std::fs::read_to_string("validated-rules.txt")
            .expect("the corpus gate reads this file from the crate root");
        let enabled = enabled_rules
            .lines()
            .filter(|line| line.starts_with("comp-"))
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(
            enabled, checked,
            "validated-rules.txt and the checked list differ"
        );
    }

    /// Reads a document of `test-inputs/comp/`; see `test-inputs/README.md` for its provenance.
    fn fixture(name: &str) -> Sbml {
        Sbml::read_path(&format!("test-inputs/comp/{name}"))
            .unwrap_or_else(|error| panic!("The fixture {name} is a readable document: {error}"))
    }

    /// The identifier `value` as an `SId`.
    fn sid(value: &str) -> SId {
        SId::try_from(value).unwrap_or_else(|error| panic!("{value} is an identifier: {error}"))
    }

    /// The model definitions of a document, as a vector.
    fn definitions(document: &Sbml) -> Vec<ModelDefinition> {
        document
            .model_definitions()
            .get()
            .map(|it| it.as_vec())
            .unwrap_or_default()
    }

    /// The model of a document.
    fn document_model(document: &Sbml) -> Model {
        document.model().get().expect("The document has a model.")
    }

    #[test]
    fn a_document_without_the_package_has_no_comp_content() {
        // A bare core document: the accessors of the package are silent rather than panicking, and
        // an empty list is not created by a read.
        let document = Sbml::read_path("test-inputs/model.sbml").expect("A readable document.");
        assert!(document.model_definitions().get().is_none());
        assert!(document.external_model_definitions().get().is_none());
        if let Some(model) = document.model().get() {
            assert!(model.submodels().get().is_none());
            assert!(model.ports().get().is_none());
        }
    }

    /// The package's own example: one model definition, two submodels that instantiate it, and the
    /// core content of the definition reached through the supertype view.
    #[test]
    fn the_example_defines_a_model_and_instantiates_it_twice() {
        let document = fixture("comp-example1.xml");
        let definitions = definitions(&document);
        assert_eq!(definitions.len(), 1);
        let enzyme = definitions.first().expect("The example defines one model.");

        // The definition *is* a model: its content is read through the `Model` view.
        let enzyme_model: Model = enzyme.upcast();
        assert_eq!(
            enzyme_model.id().get().map(String::from),
            Some("enzyme".to_string())
        );
        assert_eq!(enzyme_model.species().get().expect("four species").len(), 4);
        assert_eq!(
            enzyme_model.reactions().get().expect("two reactions").len(),
            2
        );

        // The model instantiates the definition twice, under two identifiers.
        let model = document_model(&document);
        let submodels = model.submodels().get().expect("two submodels");
        assert_eq!(submodels.len(), 2);
        let ids = submodels
            .as_vec()
            .into_iter()
            .map(|it| it.id().get().to_string())
            .collect::<Vec<_>>();
        assert_eq!(ids, vec!["ff".to_string(), "gg".to_string()]);
        for submodel in submodels.as_vec() {
            // A submodel names its definition by identifier; resolving it is the caller's job.
            assert_eq!(
                submodel.model_ref().get().to_string(),
                "enzyme",
                "Both submodels instantiate the one definition."
            );
        }

        // The example has no ports, deletions or replacements.
        assert!(model.ports().get().is_none());
        let submodel: Submodel = submodels.get(0);
        assert!(submodel.deletions().get().is_none());
    }

    /// The specification's port example: ports, replacements in both directions, a deletion, an
    /// external definition and the model definition it belongs to.
    #[test]
    fn the_ports_example_reads_ports_replacements_and_deletions() {
        let document = fixture("eg-ports.xml");
        let model = document_model(&document);
        assert_eq!(
            model.id().get().map(String::from),
            Some("complexified".to_string())
        );

        // Two submodels: one of an external definition, one of a definition of this document.
        let submodels = model.submodels().get().expect("two submodels");
        assert_eq!(submodels.len(), 2);
        assert_eq!(submodels.get(0).id().get().to_string(), "A");
        assert_eq!(submodels.get(0).model_ref().get().to_string(), "ExtMod1");
        assert_eq!(submodels.get(1).id().get().to_string(), "B");
        assert_eq!(submodels.get(1).model_ref().get().to_string(), "simple");

        // Submodel B deletes one reaction of the model it instantiates, through a port.
        let deletions = submodels.get(1).deletions().get().expect("one deletion");
        assert_eq!(deletions.len(), 1);
        let deletion: Deletion = deletions.get(0);
        assert!(deletion.id().get().is_none());
        let deletion_ref: SBaseRef = deletion.upcast();
        assert_eq!(
            deletion_ref.port_ref().get().map(String::from),
            Some("J0_port".to_string())
        );
        assert!(deletion_ref.id_ref().get().is_none());

        // The external definition names a file and a model inside it.
        let external = document
            .external_model_definitions()
            .get()
            .expect("one external definition");
        assert_eq!(external.len(), 1);
        let external: ExternalModelDefinition = external.get(0);
        assert_eq!(external.id().get().to_string(), "ExtMod1");
        assert_eq!(
            external.source().get(),
            "enzyme_model.xml".to_string(),
            "The example refers to the file `enzyme_model.xml` by name."
        );
        assert_eq!(
            external.model_ref().get().map(String::from),
            Some("enzyme".to_string())
        );
        // The schema of the release omits `md5`; the specification's rules do not.
        assert!(external.md5().get().is_none());

        // The definition exposes four ports, one per component.
        let definitions = definitions(&document);
        assert_eq!(definitions.len(), 1);
        let ports = definitions
            .first()
            .expect("one definition")
            .upcast()
            .ports()
            .get()
            .expect("four ports");
        assert_eq!(ports.len(), 4);
        let port_ids = ports
            .as_vec()
            .into_iter()
            .map(|it| it.id().get().to_string())
            .collect::<Vec<_>>();
        assert_eq!(
            port_ids,
            vec![
                "S_port".to_string(),
                "D_port".to_string(),
                "compartment_port".to_string(),
                "J0_port".to_string()
            ]
        );

        // The compartment of the model replaces a component of each submodel, once by identifier and
        // once through a port.
        let compartments = model.compartments().get().expect("one compartment");
        let replaced = compartments.get(0).replaced_elements().get().expect("two");
        assert_eq!(replaced.len(), 2);
        let first: ReplacedElement = replaced.get(0);
        assert_eq!(first.submodel_ref().get().to_string(), "A");
        assert!(first.deletion().get().is_none());
        assert!(first.conversion_factor().get().is_none());
        assert_eq!(
            first.upcast().id_ref().get().map(String::from),
            Some("compartment".to_string())
        );
        let second: ReplacedElement = replaced.get(1);
        assert_eq!(second.submodel_ref().get().to_string(), "B");
        assert_eq!(
            second.upcast().port_ref().get().map(String::from),
            Some("compartment_port".to_string())
        );

        // Species `S` both replaces and is replaced: the two directions are two children.
        let species = model.species().get().expect("two species");
        let s: Species = species.get(0);
        assert_eq!(s.replaced_elements().get().expect("one").len(), 1);
        let replaced_by: ReplacedBy = s.replaced_by().get().expect("a `replacedBy` child");
        assert_eq!(replaced_by.submodel_ref().get().to_string(), "B");
        assert_eq!(
            replaced_by.upcast().port_ref().get().map(String::from),
            Some("S_port".to_string())
        );
        // Species `D` is replaced by a port as well, and has no replacement of its own beyond one.
        let d: Species = species.get(1);
        assert!(d.replaced_by().get().is_some());
    }

    /// The specification's replacement example: the `deletion` attribute of a `replacedElement`, and
    /// a definition whose port list is longer than the other example's.
    #[test]
    fn the_replacement_example_reads_replacements_of_deletions() {
        let document = fixture("eg-replacement.xml");
        let model = document_model(&document);

        // `J0` replaces something that submodel `B` deleted: the `deletion` attribute names it.
        let reactions = model.reactions().get().expect("two reactions");
        assert_eq!(reactions.len(), 2);
        let j0 = reactions.get(0);
        let replaced = j0.replaced_elements().get().expect("one replaced element");
        let replaced: ReplacedElement = replaced.get(0);
        assert_eq!(replaced.submodel_ref().get().to_string(), "B");
        assert_eq!(
            replaced.deletion().get().map(String::from),
            Some("oldrxn".to_string())
        );
        assert!(
            replaced.upcast().id_ref().get().is_none(),
            "The `deletion` attribute replaces the reference rather than complementing it."
        );

        // The deletion it names belongs to submodel `B`.
        let submodels = model.submodels().get().expect("two submodels");
        let deletions = submodels.get(1).deletions().get().expect("one deletion");
        let deletion: Deletion = deletions.get(0);
        assert_eq!(
            deletion.id().get().map(String::from),
            Some("oldrxn".to_string())
        );
        assert_eq!(
            deletion.upcast().port_ref().get().map(String::from),
            Some("J0_port".to_string())
        );

        // Two definitions, with seven and four ports.
        let definitions = definitions(&document);
        assert_eq!(definitions.len(), 2);
        let port_counts = definitions
            .iter()
            .map(|it| {
                it.upcast()
                    .ports()
                    .get()
                    .expect("every definition has ports")
                    .len()
            })
            .collect::<Vec<_>>();
        assert_eq!(port_counts, vec![7, 4]);
    }

    /// The specification's external-import example: two submodels of one external definition.
    #[test]
    fn the_import_example_instantiates_one_external_definition_twice() {
        let document = fixture("eg-import-external.xml");
        assert!(
            document.model_definitions().get().is_none(),
            "The example defines no model of its own."
        );
        let external = document
            .external_model_definitions()
            .get()
            .expect("one external definition");
        let external: ExternalModelDefinition = external.get(0);
        assert_eq!(external.source().get(), "enzyme_model.xml".to_string());
        assert_eq!(
            external.model_ref().get().map(String::from),
            Some("enzyme".to_string())
        );

        let model = document_model(&document);
        let submodels = model.submodels().get().expect("two submodels");
        assert_eq!(submodels.len(), 2);
        for submodel in submodels.as_vec() {
            assert_eq!(submodel.model_ref().get().to_string(), "ExtMod1");
        }
        // The compartment replaces one component in each of the two instantiations.
        let compartments = model.compartments().get().expect("one compartment");
        let replaced = compartments.get(0).replaced_elements().get().expect("two");
        let refs = replaced
            .as_vec()
            .into_iter()
            .map(|it| (it.submodel_ref().get().to_string(), it))
            .collect::<Vec<_>>();
        assert_eq!(refs[0].0, "A");
        assert_eq!(refs[1].0, "B");
    }

    /// The external file of the import example, read as a document of its own: it is the model the
    /// example refers to by name, and its own composition is typed just as well.
    #[test]
    fn the_external_model_file_is_a_composed_document_in_its_own_right() {
        let document = fixture("enzyme_model.xml");
        let model = document_model(&document);
        assert_eq!(
            model.id().get().map(String::from),
            Some("aggregate".to_string())
        );
        assert_eq!(model.submodels().get().expect("two submodels").len(), 2);
        let definitions = definitions(&document);
        assert_eq!(definitions.len(), 1);
        let enzyme = definitions.first().expect("one definition").upcast();
        assert_eq!(enzyme.species().get().expect("four species").len(), 4);
    }

    /// The three corpus documents, each read through the typed objects: a deletion and a replacement
    /// with a conversion factor, a port with both replacement directions, and an external
    /// definition.
    #[test]
    fn the_corpus_documents_read_their_comp_content() {
        // A submodel with a deletion, a replacement and a time conversion factor.
        let document = fixture("comp-21001-pass-00-01-sev1-l3v1.xml");
        let model = document_model(&document);
        let submodel = model.submodels().get().expect("one submodel").get(0);
        assert_eq!(submodel.model_ref().get().to_string(), "moddef1");
        assert_eq!(
            submodel.time_conversion_factor().get().map(String::from),
            Some("p".to_string())
        );
        assert!(submodel.extent_conversion_factor().get().is_none());
        let deletion = submodel.deletions().get().expect("one deletion").get(0);
        assert_eq!(deletion.id().get().map(String::from), Some("d".to_string()));
        assert_eq!(
            deletion.upcast().meta_id_ref().get().map(String::from),
            Some("p80_raterule".to_string()),
            "The deletion refers to the rate rule by meta identifier."
        );
        let parameter = model.parameters().get().expect("two parameters").get(0);
        let replaced: ReplacedElement = parameter
            .replaced_elements()
            .get()
            .expect("one replaced element")
            .get(0);
        assert_eq!(replaced.submodel_ref().get().to_string(), "sub1");
        assert_eq!(
            replaced.upcast().id_ref().get().map(String::from),
            Some("p80".to_string())
        );

        // A port, both replacement directions and a definition with a submodel of its own.
        let document = fixture("comp-21101-pass-00-01-sev1-l3v1.xml");
        let model = document_model(&document);
        let port: Port = model.ports().get().expect("one port").get(0);
        assert_eq!(port.id().get().to_string(), "C_port");
        assert_eq!(
            port.upcast().id_ref().get().map(String::from),
            Some("C".to_string())
        );
        let definitions = definitions(&document);
        assert_eq!(definitions.len(), 2);
        let nested = definitions.get(1).expect("two definitions").upcast();
        assert_eq!(
            nested.submodels().get().expect("one nested submodel").len(),
            1,
            "A model definition may contain submodels of its own."
        );

        // An external definition, and the submodel that uses it.
        let document = fixture("comp-20305-pass-00-01-sev1-l3v1.xml");
        let external = document
            .external_model_definitions()
            .get()
            .expect("one external definition");
        let external: ExternalModelDefinition = external.get(0);
        assert_eq!(external.id().get().to_string(), "EM1");
        assert_eq!(external.source().get(), "new_aggregate.xml".to_string());
        assert_eq!(
            external.model_ref().get().map(String::from),
            Some("aggregate".to_string())
        );
        assert_eq!(
            document_model(&document)
                .submodels()
                .get()
                .expect("one submodel")
                .get(0)
                .model_ref()
                .get()
                .to_string(),
            "EM1"
        );
    }

    /// Every fixture survives an edit of its comp content: a submodel is added, the document is
    /// written, and the result reads back with the new submodel and with everything it had before.
    #[test]
    fn every_fixture_survives_an_edit_and_a_write() {
        for name in [
            "comp-example1.xml",
            "eg-ports.xml",
            "eg-replacement.xml",
            "eg-import-external.xml",
            "enzyme_model.xml",
            "comp-21001-pass-00-01-sev1-l3v1.xml",
            "comp-21101-pass-00-01-sev1-l3v1.xml",
            "comp-20305-pass-00-01-sev1-l3v1.xml",
        ] {
            let document = fixture(name);
            let model = document_model(&document);
            let before = model.submodels().get().map(|it| it.len()).unwrap_or(0);
            let definitions_before = definitions(&document).len();
            let external_before = document
                .external_model_definitions()
                .get()
                .map(|it| it.len())
                .unwrap_or(0);

            // The edit: one more instantiation of `added_model`, with a name of its own.
            let added = Submodel::new(
                model.xml_element().document(),
                sid("added_by_the_test"),
                sid("added_model"),
            );
            added.name().set_some(&"Added by the test".to_string());
            model.submodels().get_or_create().push(added);

            let written = document
                .to_xml_string()
                .unwrap_or_else(|error| panic!("{name} serializes: {error}"));
            let reread = Sbml::read_str(&written)
                .unwrap_or_else(|error| panic!("{name} reads back: {error}"));
            let model = document_model(&reread);

            let submodels = model
                .submodels()
                .get()
                .unwrap_or_else(|| panic!("{name} still has a list of submodels"));
            assert_eq!(
                submodels.len(),
                before + 1,
                "{name}: the added submodel is the only change."
            );
            let added = submodels.get(before);
            assert_eq!(added.id().get().to_string(), "added_by_the_test");
            assert_eq!(added.model_ref().get().to_string(), "added_model");
            assert_eq!(
                added.name().get(),
                Some("Added by the test".to_string()),
                "{name}: the name of the new submodel survives the write."
            );
            assert_eq!(
                definitions(&reread).len(),
                definitions_before,
                "{name}: the model definitions are unchanged."
            );
            assert_eq!(
                reread
                    .external_model_definitions()
                    .get()
                    .map(|it| it.len())
                    .unwrap_or(0),
                external_before,
                "{name}: the external model definitions are unchanged."
            );
        }
    }

    /// The deprecated spelling of the recursive reference is read by the one accessor, at any depth,
    /// and a write produces the canonical spelling.
    #[test]
    fn both_spellings_of_the_recursive_reference_are_read() {
        for child in ["sBaseRef", "sbaseRef"] {
            // The specification's own nesting example, twice: three levels, written in one of the
            // two spellings at every level.
            let document = format!(
                r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                        xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                        level="3" version="1" comp:required="true">
                     <model>
                       <comp:listOfSubmodels>
                         <comp:submodel comp:id="sub_m3" comp:modelRef="m3">
                           <comp:listOfDeletions>
                             <comp:deletion comp:idRef="sub_m2">
                               <comp:{child} comp:idRef="sub_m1">
                                 <comp:{child} comp:idRef="p1"/>
                               </comp:{child}>
                             </comp:deletion>
                           </comp:listOfDeletions>
                         </comp:submodel>
                       </comp:listOfSubmodels>
                     </model>
                   </sbml>"#
            );
            let document = Sbml::read_str(&document).expect("A well-formed document.");
            let submodel = document_model(&document)
                .submodels()
                .get()
                .expect("one")
                .get(0);
            let deletion: Deletion = submodel.deletions().get().expect("one").get(0);

            let level_one: SBaseRef = deletion.upcast();
            assert_eq!(
                level_one.id_ref().get().map(String::from),
                Some("sub_m2".to_string())
            );
            let level_two = level_one
                .s_base_ref()
                .get()
                .unwrap_or_else(|| panic!("The <{child}> child is read."));
            assert_eq!(
                level_two.id_ref().get().map(String::from),
                Some("sub_m1".to_string())
            );
            let level_three = level_two.s_base_ref().get().expect("The third level.");
            assert_eq!(
                level_three.id_ref().get().map(String::from),
                Some("p1".to_string())
            );
            assert!(level_three.s_base_ref().get().is_none());

            // The identity of the type accepts either spelling, which is what makes the child
            // readable at all.
            assert!(SBaseRef::matches_element(level_three.xml_element()));

            // A write is a verbatim view of the tree, so the spelling the document used is the
            // spelling it keeps: this crate does not rewrite a document it only read.
            let written = document.to_xml_string().expect("The document serializes.");
            assert!(
                written.contains(&format!("<comp:{child} comp:idRef=\"sub_m1\">")),
                "The document keeps the spelling it was written with: {written}"
            );

            // An element the crate *creates* uses the canonical spelling, so a document this crate
            // wrote never gains the deprecated one. The new child is added to the innermost level,
            // which had none.
            let fresh = SBaseRef::new(level_three.xml_element().document(), sid("fresh"));
            level_three
                .s_base_ref()
                .set_raw(fresh.xml_element().clone());
            let created = level_three
                .s_base_ref()
                .get()
                .expect("The child written through the accessor is read back.");
            assert_eq!(created.xml_element().tag_name().as_str(), "sBaseRef");
            assert_eq!(
                created.id_ref().get().map(String::from),
                Some("fresh".to_string())
            );

            let written = document.to_xml_string().expect("The document serializes.");
            assert!(
                written.contains("comp:idRef=\"fresh\""),
                "The created child is written: {written}"
            );
            assert!(
                written.contains(r#"<comp:sBaseRef xmlns:comp="#),
                "A created element carries the canonical name: {written}"
            );
        }
    }

    /// A derived class reads the reference attributes of its supertype through `upcast`, and its
    /// own `id` is the package's, not the core one.
    #[test]
    fn a_derived_class_reaches_the_supertype_and_keeps_its_own_identifier() {
        let document = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                                xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                                level="3" version="1" comp:required="true">
             <model>
               <comp:listOfPorts>
                 <comp:port comp:id="port_id" comp:idRef="S"/>
               </comp:listOfPorts>
             </model>
           </sbml>"#;
        let document = Sbml::read_str(document).expect("A well-formed document.");
        let port: Port = document_model(&document)
            .ports()
            .get()
            .expect("one port")
            .get(0);

        // `id()` is the package's attribute: a port carries `comp:id` and no core `id` at all.
        assert_eq!(port.id().get().to_string(), "port_id");
        assert_eq!(SBase::id(&port).get(), None);
        // The reference of the port is read through the supertype view.
        assert_eq!(
            port.upcast().id_ref().get().map(String::from),
            Some("S".to_string())
        );

        // A document that writes *both* attributes is one the package forbids (`comp-20615`: a
        // `Port` may carry `metaid` and `sboTerm` of the core namespace and nothing else), and the
        // crate resolves the ambiguity the way it resolves it for every package: an unprefixed
        // attribute wins over a prefixed one of the same local name on a same-package element
        // (`SbmlProperty::qualified_name`). Both accessors therefore read `core_id` there, which is
        // pinned so that a change of that rule is a decision.
        let both = document
            .to_xml_string()
            .expect("The document serializes.")
            .replace(
                r#"<comp:port comp:id="port_id""#,
                r#"<comp:port id="core_id" comp:id="port_id""#,
            );
        let both = Sbml::read_str(&both).expect("A well-formed document.");
        let port: Port = document_model(&both)
            .ports()
            .get()
            .expect("one port")
            .get(0);
        assert_eq!(port.id().get().to_string(), "core_id");
        assert_eq!(
            SBase::id(&port).get().map(String::from),
            Some("core_id".to_string())
        );
    }

    /// A composed document is read as objects, and the rules this crate checks accept it: the
    /// document is not named by the `unmodelled-package` lint, and no `comp-*` rule is reported for
    /// it. The test pins both halves, so a unit that wires a rule which reports this document has to
    /// change it deliberately.
    ///
    /// A valid document is the right negative case for the whole wired set, because every one of
    /// these rules is about a document that breaks it. The three rules that are *not* wired and
    /// would report a document like this one are the ones the module documentation lists as needing
    /// a flattened model (`comp-20701`-`comp-20705`, a reference that must resolve) and the
    /// content-model family (`comp-20206`, an empty list).
    #[test]
    fn a_composed_document_is_typed_and_the_wired_rules_accept_it() {
        // The specification's own ports example: the package is typed, so the lint no longer names
        // it, and the rules of `crate::comp::validation` accept the document as the specification
        // says it should. A rule of the package that fires here would mean the unit that wired it
        // reports a valid document; the corpus gate is the wider version of this assertion.
        let document = fixture("eg-ports.xml");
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
                !issue.rule().starts_with("comp-"),
                "The specification's example must satisfy every comp rule the crate checks: \
                 {issue:?}"
            );
        }
    }

    /// The types of the package are reachable as objects, and a new object of each kind is created
    /// with the element its declaration names.
    #[test]
    fn the_package_types_can_be_created() {
        let document = fixture("comp-example1.xml");
        let model = document_model(&document);
        let root = model.xml_element().document();

        let definition = ModelDefinition::new(root.clone(), sid("new_definition"));
        assert_eq!(
            definition.upcast().id().get().map(String::from),
            Some("new_definition".to_string())
        );

        let external = ExternalModelDefinition::new(
            root.clone(),
            sid("new_external"),
            "other.xml".to_string(),
        );
        assert_eq!(external.source().get(), "other.xml".to_string());

        let submodel = Submodel::new(root.clone(), sid("new_submodel"), sid("new_definition"));
        let port = Port::new(root.clone(), sid("new_port"), sid("S"));
        let deletion = Deletion::new(root.clone(), sid("S"));
        let replaced = ReplacedElement::new(root.clone(), sid("new_submodel"), sid("S"));
        let replaced_by = ReplacedBy::new(root.clone(), sid("new_submodel"), sid("new_port"));
        let reference = SBaseRef::new(root, sid("S"));

        // Each object knows the element it is, and the lists of a model accept one of them.
        assert!(submodel.is_element());
        assert!(port.is_element());
        assert!(deletion.is_element());
        assert!(replaced.is_element());
        assert!(replaced_by.is_element());
        assert!(reference.is_element());
        assert!(definition.is_element());
        assert!(external.is_element());

        model.submodels().get_or_create().push(submodel);
        model.ports().get_or_create().push(port);
        assert_eq!(model.submodels().get_or_create().len(), 3);
        assert_eq!(model.ports().get_or_create().len(), 1);

        // The `SBase` extension of the package is reachable from any object, and its lists are
        // created on demand. The species used here is the one of the model definition: the example's
        // own model is a pure composition and has none.
        let enzyme = definitions(&document)
            .into_iter()
            .next()
            .expect("The example defines one model.")
            .upcast();
        let species = enzyme.species().get().expect("four species").get(0);
        species.replaced_elements().get_or_create().push(replaced);
        assert_eq!(
            species
                .replaced_elements()
                .get_or_create()
                .get(0)
                .submodel_ref()
                .get()
                .to_string(),
            "new_submodel"
        );
        species
            .replaced_by()
            .set_raw(replaced_by.xml_element().clone());
        assert!(species.replaced_by().get().is_some());

        // The list of a document is an `XmlList` of the definition type, not of raw elements.
        let definitions: XmlList<ModelDefinition> = document
            .model_definitions()
            .get()
            .expect("the example defines one model");
        assert_eq!(definitions.len(), 1);
        assert!(definitions.get(0).is_element());
    }
}
