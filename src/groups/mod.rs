//! The **Groups** package (`groups`): a set of model components that belong together.
//!
//! A model has one namespace of identifiers and no notion of a *set*: a species, a reaction and a
//! compartment are three objects, and a question like "which components belong to glycolysis" has no
//! answer inside the model. The Groups package answers it. A model may declare
//! [`groups::Group`] objects, each with a [`Group::kind`](crate::groups::Group::kind) that
//! says how its members belong to it, and each member of a group is a
//! [`groups::Member`]: a *reference* to one object of the model.
//!
//! The package is deliberately semantics-free, and that is the fact a reader should take from this
//! page: membership changes nothing about the mathematics of the model. Nothing is merged, summed or
//! otherwise computed because two species share a group; an interpreter that ignores the package
//! reads a valid model. That is why a document using it declares the package with
//! `groups:required="false"` (rule `groups-20103`), and why the crate checks that value.
//!
//! What the package gives a reader or an editor is a way to *name* a set once and annotate it once.
//! A model of a metabolic network can put every species and reaction of one pathway into a group,
//! colour the group with one SBO term or one annotation, and let a tool ask for the members of the
//! group instead of matching names. Groups nest (a member may name another group or the
//! `listOfMembers` container of another group), so larger sets are built from smaller ones. The
//! specification's own section on the meaning of groups (Groups Package, Section 4, "The semantics
//! of groups") is the authority for what a member does and does not include: the children of a
//! referenced object are not members, and a member that references a group includes the group, not
//! the group's members.
//!
//! ## The object model
//!
//! | type | element | where it lives | what it is |
//! | --- | --- | --- | --- |
//! | [`groups::Group`] | `<groups:group>` | `<groups:listOfGroups>` of a model | a set of components, with a kind |
//! | [`groups::Member`] | `<groups:member>` | `<groups:listOfMembers>` of a group | one reference that makes an object a member |
//! | [`groups::GroupKind`] | the values of `groups:kind` | the `kind` attribute of a group | classification, partonomy or collection |
//!
//! Two containers are part of the package and are handed out as lists rather than as types of their
//! own, which is the crate's convention for every `listOf*` element:
//! [`Model::groups`] returns the groups of a model, and
//! [`Group::members`](crate::groups::Group::members) the members of a group. The `listOfMembers`
//! container carries an optional identifier and name of its own, which a member of another group may
//! name to include every member of the list at once; read them with
//! [`Group::member_list_id`](crate::groups::Group::member_list_id) and
//! [`Group::member_list_name`](crate::groups::Group::member_list_name).
//!
//! ## Reading the membership of a group
//!
//! A member names its object and the crate does not resolve the name, because the object a member
//! refers to may be of a package this crate does not model: the resolution rules of the specification
//! (`groups-20405`, `groups-20406`) ask whether the *document* defines the object, and a caller who
//! wants the object has to look it up in the model it already holds. The example below is the whole
//! recipe: read the members of a group, and look each name up among the species, reactions and
//! compartments of the model.
//!
//! ```
//! use biodivine_lib_sbml::core::{SBase, Species};
//! use biodivine_lib_sbml::groups::GroupKind;
//! use biodivine_lib_sbml::xml::{
//!     OptionalXmlChild, OptionalXmlProperty, RequiredXmlProperty, XmlWrapper,
//! };
//! use biodivine_lib_sbml::Sbml;
//!
//! let document = Sbml::read_path("test-inputs/groups/groups_example1.xml")
//!     .expect("The example is a readable document.");
//! let model = document.model().get().expect("The example has a model");
//! let groups = model.groups().get().expect("The example declares one group");
//! assert_eq!(groups.len(), 1);
//!
//! let group = groups.get(0);
//! assert_eq!(group.kind().get(), GroupKind::Classification);
//! assert_eq!(group.id().get().map(String::from), Some("ATP".to_string()));
//!
//! // The members are references, so the membership is what they name among the objects of the model.
//! let species = model.species().get().expect("The example has two species");
//! let mut members: Vec<String> = Vec::new();
//! if let Some(list_of_members) = group.members().get() {
//!     for member in list_of_members.as_vec() {
//!         // The example names its members by identifier; a member may also name a meta identifier,
//!         // which is the way to refer to an object that has no identifier of its own.
//!         let Some(id_ref) = member.id_ref().get() else {
//!             continue;
//!         };
//!         let found = species
//!             .as_vec()
//!             .into_iter()
//!             .find(|it: &Species| it.id().get() == id_ref);
//!         if let Some(found) = found {
//!             members.push(found.id().get().to_string());
//!         }
//!     }
//! }
//! assert_eq!(members, vec!["ATPc".to_string(), "ATPm".to_string()]);
//! ```
//!
//! ## Which of the package's rules are checked
//!
//! The package defines 32 validation rules (`sbml-level-3/version-1/groups/specification/
//! apdx-validation.tex`). This crate checks **26** of them; the rules it does not check are listed
//! below with the reason, and no report claims they were checked.
//!
//! | what the rules are about | rules | where the check lives |
//! | --- | --- | --- |
//! | the declaration of the package on the `<sbml>` container | `groups-20101` (the attribute is present) | `src/groups/validation`, because the element is the root rather than an element of the package |
//! | the data type of `groups:required` | `groups-20102` (a boolean), `groups-20103` (the value must be `false`) | the value-rule table in `constants::package_value_rules`, applied once per element by the document pass |
//! | the attributes a class permits, and the attributes it requires | `groups-20204`, `groups-20301`, `groups-20303`, `groups-20309`, `groups-20310`, `groups-20401`, `groups-20403` | `ALLOWED_ATTRIBUTES`, `REQUIRED_ATTRIBUTES` and the package-rule table in `constants::package_rules`, read by the type check and by the document pass |
//! | the only children a class permits | `groups-20203`, `groups-20302`, `groups-20308`, `groups-20402` | `ALLOWED_CHILDREN`, with the rule id in `tag_to_allowed_child_rule_id` |
//! | a child a class may have at most once | `groups-20201` (a model's `listOfGroups`), `groups-20304` (a group's `listOfMembers`) | `UNIQUE_CHILDREN`, with the rule id in `tag_to_unique_child_rule_id` |
//! | a container that must not be empty | `groups-20202`, `groups-20307` | `REQUIRED_CHILDREN`, with the rule id in `tag_to_required_child_rule_id` |
//! | the value of `groups:kind` | `groups-20305` | the value-rule table, one row with the three values of the type |
//! | the syntax of the two references | `groups-20407`, `groups-20408` | the value-rule table |
//! | a member that names exactly one target | `groups-20403` | `src/groups/validation`, because a whitelist of permitted attributes cannot say "one of these two, and only one" |
//! | identifier uniqueness across the model | `groups-10301`, `groups-10302` | `groups-10302` is a value row; `groups-10301` is `src/groups/validation`, because it needs the identifiers of the whole model |
//! | a reference that must resolve | `groups-20405`, `groups-20406` | `src/groups/validation`, because the objects a member may name are the whole model |
//! | membership that must not be circular | `groups-20313` | `src/groups/validation`, because the rule spans the reference graph of the model |
//!
//! ### The six rules this crate does not check, per id
//!
//! | reason | rules |
//! | --- | --- |
//! | the rule is about the declaration of the namespace itself | `groups-10101`, `groups-10102`: the crate reports core rule 10102 for an element in a namespace no specification defines, which is the half it can answer, and `Sbml::declared_package_prefix` resolves the declaration |
//! | the value is `xs:string`, so no XML text violates it | `groups-20306`, `groups-20311`, `groups-20404`: each states that a `groups:name` "must have a value of data type `string`", and `xs:string` admits every character sequence a parsed document can hold, so no check of it can fail; the three ids are documented as disabled in `validated-rules.txt` for that reason |
//! | the rule is a consistency (`should`) rule rather than a validation rule | `groups-20312`: the crate does not report consistency rules at all |
//!
//! The count (26 checked, 6 not, 32 defined) and the two lists are pinned by
//! `tests::the_rule_lists_add_up`, so a rule that is wired without being moved from one list to the
//! other fails the build. The generated coverage page ([`crate::documentation::rule_coverage`]) is
//! the maintained version of the same count per level and package.
//!
//! ### What the declaration has to be for the package's own rules to run
//!
//! Rules `groups-20101`, `groups-20102` and `groups-20103` are about the declaration on the `<sbml>`
//! container, and the type check reads a package attribute only for a document that declares the
//! package the way the specification requires: a document whose root binds the namespace without a
//! `groups:required` attribute is reported by `groups-20101`, and the required attributes and typed
//! values of the package's own elements are checked once that attribute is there. The rule rows that
//! are applied to every element of the document regardless (the permitted attribute sets, the
//! content model, the value rules) need no declaration, because an attribute in the package's
//! namespace is evidence of the package on its own.
//!
//! ### Which rule reports an attribute or a child a class does not permit
//!
//! The rules of the package split the attribute set of a class in two ways, and which id reports a
//! violation depends on which half the attribute belongs to:
//!
//!  * an attribute in the **core** namespace that the class does not permit is reported under the
//!    rule that states the core half (`groups-20204` for a `listOfGroups`, `groups-20301` for a
//!    `group`, `groups-20309` for a `listOfMembers`, `groups-20401` for a `member`);
//!  * an attribute in the **groups** namespace that the class does not permit is reported under the
//!    rule that states the package half (`groups-20303` for a `group`, `groups-20310` for a
//!    `listOfMembers`, `groups-20403` for a `member`).
//!
//! `listOfGroups` is the one class with no second half: rule `groups-20204` states that the class
//! permits `metaid` and `sboTerm` and no other *core* attribute, and no rule of the package says
//! which attributes of the groups namespace a `listOfGroups` may carry. The package-rule table has no
//! row for it, so a `groups:`-namespaced attribute on a `listOfGroups` is accepted rather than
//! reported; the class has no attribute of its own in the specification, and inventing a constraint
//! the rule text does not state would be a false positive.
//!
//! The child rules are split the same way, and the split is the reason `groups-20302` and
//! `groups-20304` are both about the children of a `group`. The allowed-children table is keyed by
//! the *parent* element and cannot tell a core child from a package child, so an unlisted child of a
//! `group` is reported under `groups-20302` (the rule that states the core half: "may have the
//! optional SBML Level 3 Core subobjects for notes and annotations. No other elements from the SBML
//! Level 3 Core namespaces are permitted"). The package half, a second `listOfMembers` in one group,
//! is a matter of *cardinality* rather than of permission, and `groups-20304` states it ("may contain
//! one and only one instance of the ListOfMembers element"); the unique-children row reports it. The
//! corpus pins both: `groups-20304-fail-01-01` is a group with two `listOfMembers` children, and the
//! rule it expects is `groups-20304`.
//!
//! ## What this module does not do
//!
//! It does not resolve membership for you: [`Member::id_ref`](crate::groups::Member::id_ref) and [`Member::meta_id_ref`](crate::groups::Member::meta_id_ref) are read as
//! identifiers, and the object they name is found in the model by the caller (see the example
//! above). It also does not compute set operations: a group is a set of references, and the union
//! that nesting expresses is the only operation the package defines.
//!
//! ## Where to read next
//!
//! The package specification is *SBML Level 3 Package Specification: Groups, Version 1 Release 1*.
//! Section 3.2 introduces the `Group` class and the three kinds, Section 3.3 the `ListOfMembers`
//! container, Section 3.4 the `Member` class, Section 3.5 nesting, and Section 4 the semantics of
//! membership. For the crate, [`Model`] is the type this package extends, every rule of the package
//! is reported through [`Sbml::validate`], and a report is an [`SbmlIssue`]: its `rule()` says which
//! rule failed and its `element()` which element it was found on.
//!
mod group;
mod member;
pub(crate) mod validation;

pub use group::{Group, GroupKind};
pub use member::Member;

#[cfg(test)]
mod tests {
    use crate::core::SBase;
    use crate::groups::{Group, GroupKind, Member};
    use crate::xml::{
        OptionalXmlChild, OptionalXmlProperty, RequiredXmlProperty, SbmlObject, XmlChildDefault,
        XmlWrapper,
    };
    use crate::Sbml;
    use std::collections::BTreeSet;

    /// The groups rules this crate checks, one id per entry.
    ///
    /// The list is the code's own claim about its coverage, so that the count in the module
    /// documentation and the rule table cannot drift apart: `the_rule_lists_add_up` compares it with
    /// the rule table and with `validated-rules.txt`, and it cannot be edited without the count
    /// changing in the same commit.
    const CHECKED_RULES: &[&str] = &[
        "groups-10301",
        "groups-10302",
        "groups-20101",
        "groups-20102",
        "groups-20103",
        "groups-20201",
        "groups-20202",
        "groups-20203",
        "groups-20204",
        "groups-20301",
        "groups-20302",
        "groups-20303",
        "groups-20304",
        "groups-20305",
        "groups-20307",
        "groups-20308",
        "groups-20309",
        "groups-20310",
        "groups-20313",
        "groups-20401",
        "groups-20402",
        "groups-20403",
        "groups-20405",
        "groups-20406",
        "groups-20407",
        "groups-20408",
    ];

    /// The groups rules this crate does not check, grouped and justified in the module documentation.
    const UNCHECKED_RULES: &[&str] = &[
        "groups-10101",
        "groups-10102",
        "groups-20306",
        "groups-20311",
        "groups-20312",
        "groups-20404",
    ];

    /// The two lists are the whole package, they do not overlap, and they are the rule table.
    #[test]
    fn the_rule_lists_add_up() {
        assert_eq!(CHECKED_RULES.len(), 26);
        assert_eq!(UNCHECKED_RULES.len(), 6);
        assert_eq!(CHECKED_RULES.len() + UNCHECKED_RULES.len(), 32);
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
            .filter(|rule| rule.id.starts_with("groups-"))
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
            .filter(|line| line.starts_with("groups-"))
            .collect::<BTreeSet<_>>();
        assert_eq!(
            enabled, checked,
            "validated-rules.txt and the checked list differ"
        );
        // The rules the crate does not check are not in the comparison set either: an id in
        // `validated-rules.txt` is one the corpus gate compares, and comparing a rule nothing
        // reports would be an empty check. The reasons are this module's list and `VALIDATION.md`.
        for rule in UNCHECKED_RULES {
            assert!(
                !enabled_rules.contains(&format!("#{rule}")),
                "the unchecked rule {rule} is marked as documented-but-not-compared, which is the \
                 state of a rule that is implemented and not compared against the corpus"
            );
        }
    }

    /// Reads a document of `test-inputs/groups/`; see `test-inputs/README.md` for its provenance.
    fn fixture(name: &str) -> Sbml {
        Sbml::read_path(&format!("test-inputs/groups/{name}"))
            .unwrap_or_else(|error| panic!("The fixture {name} is a readable document: {error}"))
    }

    /// The groups rules a document reports, as a sorted set.
    fn reported_rules(document: &str) -> BTreeSet<String> {
        Sbml::read_str(document)
            .expect("The document is well-formed XML.")
            .validate()
            .expect("Validation cannot be cancelled.")
            .into_iter()
            .map(|issue| issue.rule().to_string())
            .collect()
    }

    /// The specification's group example: one group whose two members are the two species.
    #[test]
    fn the_example_declares_one_classification_group() {
        let document = fixture("groups_example1.xml");
        let model = document.model().get().expect("The example has a model");
        let groups = model.groups().get().expect("The example declares a list");
        assert_eq!(groups.len(), 1);
        let group: Group = groups.get(0);
        assert_eq!(group.kind().get(), GroupKind::Classification);
        assert_eq!(group.id().get().map(String::from), Some("ATP".to_string()));
        assert_eq!(
            group.sbo_term().get().map(String::from),
            Some("SBO:0000252".to_string()),
            "The group carries one annotation of its own."
        );

        let members = group.members().get().expect("The group has members");
        assert_eq!(members.len(), 2);
        let names = members
            .as_vec()
            .into_iter()
            .map(|it| it.id_ref().get().map(String::from))
            .collect::<Vec<_>>();
        assert_eq!(
            names,
            vec![Some("ATPc".to_string()), Some("ATPm".to_string())]
        );
        // The example's members name the species by identifier and carry no meta identifier.
        assert!(members
            .as_vec()
            .into_iter()
            .all(|it| it.meta_id_ref().get().is_none()));
    }

    /// The rule example is the second way to name a member: both of its members refer to a rule,
    /// which has no identifier, so they name it by meta identifier.
    #[test]
    fn the_rule_example_refers_to_rules_by_meta_identifier() {
        let document = fixture("groups_rule_example.xml");
        let model = document.model().get().expect("The example has a model");
        let groups = model.groups().get().expect("The example declares a group");
        assert_eq!(groups.len(), 1);
        let group = groups.get(0);
        assert_eq!(
            group.id().get().map(String::from),
            Some("effectB".to_string())
        );
        assert_eq!(group.kind().get(), GroupKind::Collection);
        assert!(
            group.notes().get().is_some(),
            "The group explains itself in its notes, which is what a grouping is for."
        );

        let members = group.members().get().expect("The group has members");
        assert_eq!(members.len(), 2);
        for member in members.as_vec() {
            assert!(
                member.id_ref().get().is_none(),
                "A rule has no identifier, so it cannot be named by one."
            );
            assert!(member.meta_id_ref().get().is_some());
        }
    }

    /// The nesting example: a group whose member names the `listOfMembers` container of another
    /// group, which is how the package expresses "and all of those too".
    #[test]
    fn the_nesting_example_names_the_container_of_another_group() {
        let document = fixture("groups-nested-example.xml");
        let model = document.model().get().expect("The example has a model");
        let groups = model
            .groups()
            .get()
            .expect("The example declares two groups");
        assert_eq!(groups.len(), 2);
        let outer = groups.get(1);
        assert_eq!(
            outer.id().get().map(String::from),
            Some("ATP_all".to_string())
        );

        let nested = outer.members().get().expect("The outer group has members");
        let names = nested
            .as_vec()
            .into_iter()
            .filter_map(|it| it.id_ref().get().map(String::from))
            .collect::<Vec<_>>();
        assert!(
            names.contains(&"ATP_organelle_list".to_string()),
            "The first member names the container, not a group: {names:?}"
        );
        // The identifier the member names is the identifier of the *container* of the inner group.
        let inner = groups.get(0);
        assert_eq!(
            inner.member_list_id().map(String::from),
            Some("ATP_organelle_list".to_string())
        );
    }

    /// The `listOfMembers` container's own identifier is readable, which is what makes the "all the
    /// members of this group at once" shorthand usable.
    #[test]
    fn a_group_reads_the_identifier_of_its_member_list() {
        let document = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                                xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1"
                                level="3" version="1" groups:required="false">
             <model>
               <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
               <listOfSpecies><species id="s" compartment="c" constant="false"
                                       hasOnlySubstanceUnits="false"
                                       boundaryCondition="false"/></listOfSpecies>
               <groups:listOfGroups>
                 <groups:group groups:kind="collection">
                   <groups:listOfMembers groups:id="all_species" groups:name="All species">
                     <groups:member groups:idRef="s"/>
                   </groups:listOfMembers>
                 </groups:group>
               </groups:listOfGroups>
             </model>
           </sbml>"#;
        let document = Sbml::read_str(document).expect("A well-formed document.");
        let model = document.model().get().expect("The document has a model");
        let group = model
            .groups()
            .get()
            .expect("The document declares a group")
            .get(0);
        assert_eq!(
            group.member_list_id().map(String::from),
            Some("all_species".to_string())
        );
        assert_eq!(
            group.member_list_name(),
            Some("All species".to_string()),
            "The container's name is readable as well."
        );
        // A group without a list of members has no such identifier, and a group whose list carries
        // neither attribute answers with nothing either.
        assert!(groups_example1_group().member_list_id().is_none());
    }

    /// The one group of the specification's group example, whose list of members carries no
    /// identifier.
    fn groups_example1_group() -> Group {
        let document = fixture("groups_example1.xml");
        let model = document.model().get().expect("The example has a model");
        model
            .groups()
            .get()
            .expect("The example declares a group")
            .get(0)
    }

    /// A document without the package has no groups content: the accessor answers `None` and creates
    /// nothing.
    #[test]
    fn a_document_without_the_package_has_no_groups_content() {
        let document = Sbml::read_path("test-inputs/model.sbml").expect("A readable document.");
        if let Some(model) = document.model().get() {
            assert!(model.groups().get().is_none());
        }
    }

    /// Every fixture reads, is edited through the typed accessors and is written back with the edit
    /// and with everything it had before.
    #[test]
    fn every_fixture_survives_an_edit_and_a_write() {
        for name in [
            "groups_example1.xml",
            "groups_rule_example.xml",
            "groups_speciestype_example.xml",
            "groups-nested-example.xml",
        ] {
            let document = fixture(name);
            let model = document.model().get().expect("The fixture has a model");
            let before = model.groups().get().map(|it| it.len()).unwrap_or(0);

            // The edit: one more group, with one member of its own.
            let added = Group::new(model.xml_element().document(), GroupKind::Collection);
            added
                .id()
                .set_some(&crate::core::SId::try_from("added_by_the_test").unwrap());
            added.name().set_some(&"Added by the test".to_string());
            let member = Member::new(
                model.xml_element().document(),
                crate::core::SId::try_from("added_member").unwrap(),
            );
            added.members().get_or_create().push(member);
            model.groups().get_or_create().push(added);

            let written = document
                .to_xml_string()
                .unwrap_or_else(|error| panic!("{name} serializes: {error}"));
            let reread = Sbml::read_str(&written)
                .unwrap_or_else(|error| panic!("{name} reads back: {error}"));
            let reread_model = reread.model().get().expect("The edit keeps the model");
            let groups = reread_model
                .groups()
                .get()
                .unwrap_or_else(|| panic!("{name} still has a list of groups"));
            assert_eq!(
                groups.len(),
                before + 1,
                "{name}: the added group is the only change."
            );
            let added = groups.get(before);
            assert_eq!(
                added.id().get().map(String::from),
                Some("added_by_the_test".to_string())
            );
            assert_eq!(added.kind().get(), GroupKind::Collection);
            let members = added
                .members()
                .get()
                .unwrap_or_else(|| panic!("{name}: the member survives."));
            assert_eq!(members.len(), 1);
            assert_eq!(
                members.get(0).id_ref().get().map(String::from),
                Some("added_member".to_string()),
                "{name}: the identifier of the member survives the write."
            );
        }
    }

    /// The types of the package can be created, and an object created this way is an element the
    /// crate recognizes.
    #[test]
    fn the_package_types_can_be_created() {
        let document = fixture("groups_example1.xml");
        let model = document.model().get().expect("The example has a model");
        let root = model.xml_element().document();

        let group = Group::new(root.clone(), GroupKind::Partonomy);
        assert!(group.is_element());
        assert_eq!(group.kind().get(), GroupKind::Partonomy);
        assert!(group.id().get().is_none(), "The identifier is optional.");

        let member = Member::new(root, crate::core::SId::try_from("S").unwrap());
        assert!(member.is_element());
        assert_eq!(
            member.id_ref().get().map(String::from),
            Some("S".to_string())
        );

        // The child accessor of a created group is empty rather than absent, so an edit can build a
        // list of members on a group that has none.
        assert!(group.members().get().is_none());
        group.members().get_or_create().push(member);
        assert_eq!(group.members().get().expect("created").len(), 1);
    }

    /// A valid document reports no groups rule, and the package is no longer named by the
    /// `unmodelled-package` lint: the test pins both halves, so a rule that reports a valid document
    /// has to change it deliberately.
    #[test]
    fn a_valid_document_is_not_reported_and_the_package_is_typed() {
        let document = fixture("groups_example1.xml");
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
                !issue.rule().starts_with("groups-"),
                "The specification's example must satisfy every groups rule the crate checks: \
                 {issue:?}"
            );
        }
    }

    // -----------------------------------------------------------------------------------------
    // One test per wired rule: a document that breaks it and reports it, and the valid document
    // above as the negative case of the whole set.
    // -----------------------------------------------------------------------------------------

    /// A Level 3 Version 1 document that declares the package, wraps `body` in a model and reports
    /// the rule the document breaks.
    fn document_with_model(body: &str) -> String {
        format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                    xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1"
                    level="3" version="1" groups:required="false">
                 <model>
                   <listOfCompartments>
                     <compartment id="c" constant="true"/>
                   </listOfCompartments>
                   <listOfSpecies>
                     <species id="s1" compartment="c" constant="false"
                              hasOnlySubstanceUnits="false" boundaryCondition="false"/>
                     <species id="s2" compartment="c" constant="false"
                              hasOnlySubstanceUnits="false" boundaryCondition="false"/>
                   </listOfSpecies>
                   <listOfParameters>
                     <parameter id="p" constant="true"/>
                   </listOfParameters>
                   {body}
                 </model>
               </sbml>"#
        )
    }

    /// The `listOfGroups` child of a model, wrapping `members` inside one group of the given kind.
    fn one_group(list_of_members: &str) -> String {
        format!(
            r#"<groups:listOfGroups>
                 <groups:group groups:id="g" groups:kind="collection">
                   {list_of_members}
                 </groups:group>
               </groups:listOfGroups>"#
        )
    }

    /// A valid document reports no groups rule, which is the negative case each rule test starts
    /// from.
    #[test]
    fn the_document_template_is_valid() {
        let rules = reported_rules(&document_with_model(&one_group(
            r#"<groups:listOfMembers>
                 <groups:member groups:idRef="s1"/>
                 <groups:member groups:idRef="s2"/>
               </groups:listOfMembers>"#,
        )));
        let groups_rules = rules
            .iter()
            .filter(|it| it.starts_with("groups-"))
            .cloned()
            .collect::<Vec<_>>();
        assert!(groups_rules.is_empty(), "{groups_rules:?}");
    }

    #[test]
    fn groups_20101_reports_a_document_that_does_not_declare_the_package_as_optional() {
        let document = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                                xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1"
                                level="3" version="1">
                             <model/>
                           </sbml>"#;
        assert!(reported_rules(document).contains("groups-20101"));
    }

    #[test]
    fn groups_20102_and_20103_split_the_value_of_the_declaration() {
        let base = document_with_model("");
        // A value that is not a boolean at all is the data-type rule's business.
        let garbage = base.replace(r#"groups:required="false""#, r#"groups:required="-3.4""#);
        let rules = reported_rules(&garbage);
        assert!(rules.contains("groups-20102"), "{rules:?}");
        assert!(!rules.contains("groups-20103"), "{rules:?}");
        // `true` is a boolean and the wrong one, so the second rule reports it and the first does
        // not: one mistake, one report.
        let wrong = base.replace(r#"groups:required="false""#, r#"groups:required="true""#);
        let rules = reported_rules(&wrong);
        assert!(rules.contains("groups-20103"), "{rules:?}");
        assert!(!rules.contains("groups-20102"), "{rules:?}");
    }

    #[test]
    fn groups_20201_reports_a_second_list_of_groups() {
        let body = format!("{}{}", one_group(""), one_group(""));
        assert!(reported_rules(&document_with_model(&body)).contains("groups-20201"));
    }

    #[test]
    fn groups_20202_reports_an_empty_list_of_groups() {
        assert!(reported_rules(&document_with_model(
            "<groups:listOfGroups></groups:listOfGroups>"
        ))
        .contains("groups-20202"));
    }

    #[test]
    fn groups_20203_reports_a_child_of_the_list_that_is_no_group() {
        let body = r#"<groups:listOfGroups>
                        <groups:member groups:idRef="s1"/>
                      </groups:listOfGroups>"#;
        assert!(reported_rules(&document_with_model(body)).contains("groups-20203"));
    }

    #[test]
    fn groups_20204_reports_a_core_attribute_of_the_list() {
        let body = r#"<groups:listOfGroups foo="bar">
                        <groups:group groups:kind="collection"/>
                      </groups:listOfGroups>"#;
        assert!(reported_rules(&document_with_model(body)).contains("groups-20204"));
        // The core attributes the rule permits are permitted.
        let permitted = r#"<groups:listOfGroups metaid="m" sboTerm="SBO:0000001">
                             <groups:group groups:kind="collection"/>
                           </groups:listOfGroups>"#;
        let rules = reported_rules(&document_with_model(permitted));
        assert!(!rules.contains("groups-20204"), "{rules:?}");
    }

    #[test]
    fn groups_20301_reports_a_core_attribute_the_group_permits_not() {
        let body = one_group("").replace(
            r#"groups:kind="collection""#,
            r#"id="x" groups:kind="collection""#,
        );
        assert!(reported_rules(&document_with_model(&body)).contains("groups-20301"));
    }

    #[test]
    fn groups_20302_reports_a_child_the_group_permits_not() {
        let body = one_group(r#"<species id="s3" compartment="c" constant="false"/>"#);
        assert!(reported_rules(&document_with_model(&body)).contains("groups-20302"));
    }

    #[test]
    fn groups_20303_reports_a_missing_kind_and_an_extra_package_attribute() {
        let missing = one_group("").replace(r#" groups:kind="collection""#, "");
        assert!(reported_rules(&document_with_model(&missing)).contains("groups-20303"));
        let extra = one_group("").replace(r#"groups:id="g""#, r#"groups:id="g" groups:foo="bar""#);
        assert!(reported_rules(&document_with_model(&extra)).contains("groups-20303"));
    }

    #[test]
    fn groups_20304_reports_a_second_list_of_members() {
        let body = r#"<groups:listOfGroups>
                        <groups:group groups:id="g" groups:kind="collection">
                          <groups:listOfMembers>
                            <groups:member groups:idRef="s1"/>
                          </groups:listOfMembers>
                          <groups:listOfMembers>
                            <groups:member groups:idRef="s2"/>
                          </groups:listOfMembers>
                        </groups:group>
                      </groups:listOfGroups>"#;
        let rules = reported_rules(&document_with_model(body));
        assert!(rules.contains("groups-20304"), "{rules:?}");
    }

    #[test]
    fn groups_20305_reports_a_kind_outside_the_type() {
        let body = one_group("").replace(r#"groups:kind="collection""#, r#"groups:kind="0""#);
        assert!(reported_rules(&document_with_model(&body)).contains("groups-20305"));
    }

    #[test]
    fn groups_20307_reports_an_empty_list_of_members() {
        let body = one_group("<groups:listOfMembers/>");
        assert!(reported_rules(&document_with_model(&body)).contains("groups-20307"));
    }

    #[test]
    fn groups_20308_reports_a_child_of_the_list_that_is_no_member() {
        let body = one_group(
            r#"<groups:listOfMembers><groups:group groups:kind="collection"/>
                               </groups:listOfMembers>"#,
        );
        assert!(reported_rules(&document_with_model(&body)).contains("groups-20308"));
    }

    #[test]
    fn groups_20309_reports_a_core_attribute_of_the_member_list() {
        let body = one_group(
            r#"<groups:listOfMembers foo="bar"><groups:member groups:idRef="s1"/>
               </groups:listOfMembers>"#,
        );
        assert!(reported_rules(&document_with_model(&body)).contains("groups-20309"));
    }

    #[test]
    fn groups_20310_reports_a_package_attribute_the_member_list_permits_not() {
        let body = one_group(
            r#"<groups:listOfMembers groups:foo="bar"><groups:member groups:idRef="s1"/>
               </groups:listOfMembers>"#,
        );
        assert!(reported_rules(&document_with_model(&body)).contains("groups-20310"));
    }

    #[test]
    fn groups_20401_reports_a_core_attribute_the_member_permits_not() {
        let body = one_group(
            r#"<groups:listOfMembers><groups:member id="m" groups:idRef="s1"/>
               </groups:listOfMembers>"#,
        );
        assert!(reported_rules(&document_with_model(&body)).contains("groups-20401"));
    }

    #[test]
    fn groups_20402_reports_a_child_the_member_permits_not() {
        let body = one_group(
            r#"<groups:listOfMembers><groups:member groups:idRef="s1">
                 <groups:group groups:kind="collection"/></groups:member>
               </groups:listOfMembers>"#,
        );
        assert!(reported_rules(&document_with_model(&body)).contains("groups-20402"));
    }

    #[test]
    fn groups_20403_reports_a_member_that_names_no_target_or_two() {
        let none = one_group(
            r#"<groups:listOfMembers><groups:member groups:id="m"/></groups:listOfMembers>"#,
        );
        assert!(reported_rules(&document_with_model(&none)).contains("groups-20403"));
        let both = one_group(&format!(
            r#"<groups:listOfMembers><groups:member groups:idRef="s1" groups:metaIdRef="{}"/>
               </groups:listOfMembers>"#,
            "m1"
        ));
        assert!(reported_rules(&document_with_model(&both)).contains("groups-20403"));
    }

    #[test]
    fn groups_20405_and_20406_report_a_reference_that_names_nothing() {
        let body = one_group(
            r#"<groups:listOfMembers><groups:member groups:idRef="nope"/>
               </groups:listOfMembers>"#,
        );
        assert!(reported_rules(&document_with_model(&body)).contains("groups-20405"));
        let body = one_group(
            r#"<groups:listOfMembers><groups:member groups:metaIdRef="nope"/>
               </groups:listOfMembers>"#,
        );
        assert!(reported_rules(&document_with_model(&body)).contains("groups-20406"));
        // A reference to an object that has only a meta identifier resolves through it.
        let body = document_with_model(&one_group(
            r#"<groups:listOfMembers><groups:member groups:metaIdRef="meta"/>
               </groups:listOfMembers>"#,
        ))
        .replace(
            r#"<parameter id="p" constant="true"/>"#,
            r#"<parameter id="p" metaid="meta" constant="true"/>"#,
        );
        let rules = reported_rules(&body);
        assert!(!rules.contains("groups-20406"), "{rules:?}");
    }

    #[test]
    fn groups_20407_and_20408_report_a_reference_whose_value_has_the_wrong_syntax() {
        let body = one_group(
            r#"<groups:listOfMembers><groups:member groups:idRef="1s"/>
               </groups:listOfMembers>"#,
        );
        let rules = reported_rules(&document_with_model(&body));
        assert!(rules.contains("groups-20407"), "{rules:?}");
        let body = one_group(
            r#"<groups:listOfMembers><groups:member groups:metaIdRef="1s"/>
               </groups:listOfMembers>"#,
        );
        let rules = reported_rules(&document_with_model(&body));
        assert!(rules.contains("groups-20408"), "{rules:?}");
    }

    #[test]
    fn groups_10302_reports_an_identifier_that_is_no_sid() {
        let body = one_group("").replace(r#"groups:id="g""#, r#"groups:id="1g""#);
        assert!(reported_rules(&document_with_model(&body)).contains("groups-10302"));
    }

    #[test]
    fn groups_10301_reports_an_identifier_the_model_already_uses() {
        // A group and a parameter with the same identifier, which is the shape of the corpus's own
        // `groups-10301-fail-02-01`.
        let body = one_group("").replace(r#"groups:id="g""#, r#"groups:id="p""#);
        let rules = reported_rules(&document_with_model(&body));
        assert!(rules.contains("groups-10301"), "{rules:?}");
        assert!(
            !rules.contains("10301"),
            "The core rule is about core identifiers: {rules:?}"
        );
        // Two core identifiers that collide are the core rule's report, not this one.
        let body = one_group("").replace(
            r#"<parameter id="p" constant="true"/>"#,
            r#"<parameter id="s1" constant="true"/>"#,
        );
        let rules = reported_rules(&document_with_model(&body));
        assert!(!rules.contains("groups-10301"), "{rules:?}");
    }

    #[test]
    fn groups_20313_reports_a_member_that_reaches_itself_its_list_or_its_group() {
        for (list, member) in [
            ("l", r#"<groups:member groups:id="m" groups:idRef="m"/>"#),
            ("l", r#"<groups:member groups:id="m" groups:idRef="l"/>"#),
            ("l", r#"<groups:member groups:id="m" groups:idRef="g"/>"#),
        ] {
            let body = one_group(&format!(
                r#"<groups:listOfMembers groups:id="{list}">{member}</groups:listOfMembers>"#
            ));
            let rules = reported_rules(&document_with_model(&body));
            assert!(rules.contains("groups-20313"), "{member}: {rules:?}");
        }
        // A member that references its own meta identifier is the same mistake.
        let body = one_group(
            r#"<groups:listOfMembers groups:id="l">
                 <groups:member metaid="mm" groups:idRef="s1" groups:metaIdRef="mm"/>
               </groups:listOfMembers>"#,
        );
        assert!(reported_rules(&document_with_model(&body)).contains("groups-20313"));
    }

    #[test]
    fn groups_20313_reports_a_cycle_across_two_groups() {
        // The shape of the corpus's `groups-20313-fail-01-09`: a member of the first group names a
        // member of the second, which names the first group.
        let body = r#"<groups:listOfGroups>
                        <groups:group groups:id="g1" groups:kind="collection">
                          <groups:listOfMembers groups:id="l1">
                            <groups:member groups:id="m1" groups:idRef="m2"/>
                          </groups:listOfMembers>
                        </groups:group>
                        <groups:group groups:kind="collection">
                          <groups:listOfMembers groups:id="l2">
                            <groups:member groups:id="m2" groups:idRef="g1"/>
                          </groups:listOfMembers>
                        </groups:group>
                      </groups:listOfGroups>"#;
        assert!(reported_rules(&document_with_model(body)).contains("groups-20313"));
    }

    #[test]
    fn groups_20313_accepts_a_member_that_names_another_list_of_members() {
        // The shape of the corpus's `groups-20312-pass-00-05`: nesting by naming a list is legal as
        // long as it does not lead back.
        let body = r#"<groups:listOfGroups>
                        <groups:group groups:id="g1" groups:kind="collection">
                          <groups:listOfMembers groups:id="l1">
                            <groups:member groups:id="m1" groups:idRef="p"/>
                          </groups:listOfMembers>
                        </groups:group>
                        <groups:group groups:id="g2" groups:kind="collection">
                          <groups:listOfMembers groups:id="l2">
                            <groups:member groups:id="m2" groups:idRef="l1"/>
                          </groups:listOfMembers>
                        </groups:group>
                      </groups:listOfGroups>"#;
        let rules = reported_rules(&document_with_model(body));
        assert!(!rules.contains("groups-20313"), "{rules:?}");
    }
}
