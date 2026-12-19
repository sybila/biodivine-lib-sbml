//! The Groups rules that need a view of the whole document.
//!
//! Most rules of the package are answered by one element and the tables of the crate: the type check
//! reads the attributes and children of a `group`, a `listOfMembers` and a `member` from
//! `constants::element`, and the value-rule table (`constants::package_value_rules`) reads the
//! attributes the package types. Everything that reaches a groups element from `Model::groups`
//! therefore reports through the same mechanism as a core rule, and [`crate::groups`] says which id
//! each row reports.
//!
//! Six rules are different, because they are statements about the *document* rather than about one
//! element:
//!
//!  * `groups-20101`: the `<sbml>` container of a document that uses the package must carry
//!    `groups:required`. The element the rule is about is the root, which is not an element of the
//!    package (the same shape as `comp-20201`);
//!  * `groups-10301`: the `groups:id` of a group, a `listOfMembers` and a member take part in the
//!    identifier uniqueness of the enclosing model, together with the core classes the rule names;
//!  * `groups-20312`: the `sboTerm` of the lists of members that reference one object should be
//!    consistent, which is a statement about every reference of the model and about the ontology
//!    the terms stand in;
//!  * `groups-20313`: membership may not be circular, and the rule spans every member of every
//!    group of the model;
//!  * `groups-20405` and `groups-20406`: the identifier a member names must exist in the enclosing
//!    model, which is a statement about a set of objects the element cannot see.
//!
//! This module is that pass. It is called once per document from
//! [`crate::validation::validate_package_rules`], next to `comp::validation::validate_comp`, and it
//! walks the document itself rather than taking part in the object walk: the object walk visits the
//! objects a *typed accessor* reaches, and the four cross-object rules need the document's whole
//! content, including the identifiers of the objects of a package this crate does not model (see
//! "What a member may name" below).
//!
//! ## Why the two passes stay separate
//!
//! The comp pass and this one have the same shape - one walk, a collected index, per-element rules -
//! but they collect different things and neither is a special case of the other: comp collects the
//! identifiers a `comp:modelRef` may name, and this pass collects two sets (what a member may refer
//! to, and what the identifier rules must keep apart) plus the reference graph of `groups-20313`. A
//! shared helper would be a function of the union of the two indices with a flag per caller, which is
//! the shape the crate's own table mechanism exists to avoid. The two stay separate, and each states
//! what it collects.
//!
//! ## What the pass does not report
//!
//! It reports only for a document that declares a published namespace of the package on its root, the
//! declaration `Sbml::declared_package_prefix` resolves the package through: a document that binds
//! the namespace anywhere else has no groups content the crate reads as a group either, because
//! every accessor of the package resolves the namespace at the element it reads from and a groups
//! element without a declaration in scope is not a groups element at all.
//!
//! ## What a member may name
//!
//! The two resolution rules accept a reference generously, because the rule states that a member
//! names "an existing `SBase` object defined in the enclosing `Model`" and says nothing about the
//! package the object belongs to. The pass therefore collects the identifier of an element of the
//! model if it is
//!
//!  * an unqualified `id` or `metaid`, which every core object and every package object may carry, or
//!  * a `<prefix>:id` in a namespace [`is_well_formed_sbml_namespace`](crate::constants::namespaces::is_well_formed_sbml_namespace)
//!    accepts, which covers the packages this crate models and the packages it does not (`fbc`,
//!    `qual` and `comp` on one side, `spatial` on the other).
//!
//! The alternative - reading only the namespaces this crate models - would report `groups-20405` for
//! a member that names an object of a package whose content the crate leaves to the reader, which is
//! a false positive on a document the rule permits. The cost of the generous reading is the other
//! direction: a member that names an object in a namespace *shaped* like a package's, which no
//! specification defines, is accepted rather than reported, because the shape is all the pass asks
//! of the namespace (a namespace that is not even shaped like one, `http://anything`, is refused,
//! and a member that names an identifier defined only there is reported). Both directions are
//! deliberate, and the identifier rule below is not affected by either: it keeps apart the
//! identifiers of the classes its rule names, and the `package:id` of other packages joins that set
//! through each package's own `10301` rule rather than through this pass.
//!
//! A reference that names an object of a package this crate does not model is therefore resolved;
//! `tests::a_member_may_name_an_object_of_an_unmodelled_package` pins it.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::cancellation::CancellationCheck;
use crate::constants::namespaces::{is_core_namespace, is_package_namespace_of, NS_GROUPS};
use crate::validation::declares_package_namespace;
use crate::xml::XmlElement;
use crate::SbmlIssue;
use crate::SbmlResult;
use biodivine_lib_xml_dom::Element;

mod group;
mod member;

/// The identifiers of a model that the group rules of this module are stated over.
///
/// One walk of the `<model>` element builds it, and the rules read it afterwards: the two resolution
/// rules need to know what a member may name, and the identifier rule needs to know where a `groups:id`
/// collides. Building it once is what keeps the pass linear in the size of the document however many
/// members the document has.
struct ModelIndex {
    /// The `id` of every element of the model, counted: the objects `groups-20405` lets a member
    /// name. An unqualified `id` is a core one, and a namespaced `id` counts when its namespace is
    /// one [`is_well_formed_sbml_namespace`](crate::constants::namespaces::is_well_formed_sbml_namespace)
    /// accepts, which includes the packages this crate does not model.
    ///
    /// The count is what the circularity rule needs: a reference that two objects share names no
    /// one object, so the rule that reports the missing resolution (`groups-20405`) and the rule
    /// that reports the duplication (`groups-10301`) own that document, not the circularity rule.
    ids: BTreeMap<String, usize>,
    /// The `metaid` of every element of the model, counted, for the same two rules.
    meta_ids: BTreeMap<String, usize>,
    /// The `id` of every element of the model, keyed by its value, first element of a value winning:
    /// what the consistency rule resolves a member's `groups:idRef` to. A value two elements share
    /// is left out of this map's service - the count above says so, and `groups-10301` owns that
    /// document - so the consistency rule stays silent on a reference it cannot place on one object.
    id_elements: BTreeMap<String, biodivine_lib_xml_dom::Element>,
    /// The `metaid` of every element of the model, keyed by its value, for the same rule.
    metaid_elements: BTreeMap<String, biodivine_lib_xml_dom::Element>,
    /// The `id` of every element of a core class that the identifier rule names, counted. A class the
    /// rule does not name is absent, so a duplicate of an unnamed class cannot be reported.
    core_ids: BTreeMap<String, usize>,
    /// Every groups object of the model, in document order.
    objects: Vec<GroupObject>,
}

/// One element of the Groups package, as the cross-object rules see it.
struct GroupObject {
    /// The element itself.
    element: XmlElement,
    /// Which of the package's classes it is.
    class: GroupClass,
    /// Its `groups:id`, if it has one.
    id: Option<String>,
    /// Its `metaid`, if it has one.
    meta_id: Option<String>,
    /// The index in [`ModelIndex::objects`] of the `listOfMembers` this element belongs to, for a
    /// member.
    parent_list: Option<usize>,
    /// The index in [`ModelIndex::objects`] of the `group` this element belongs to, for a
    /// `listOfMembers` and for a member.
    parent_group: Option<usize>,
    /// The `groups:idRef` of a member.
    id_ref: Option<String>,
    /// The `groups:metaIdRef` of a member.
    meta_id_ref: Option<String>,
    /// The core `sboTerm` of a `listOfMembers`, if it carries one: the value rule `groups-20312`
    /// compares, and `None` for the other three classes, which the rule does not ask about.
    sbo_term: Option<String>,
}

/// The four classes of the package, as the index distinguishes them.
#[derive(Clone, Copy, Eq, PartialEq)]
enum GroupClass {
    /// `<groups:listOfGroups>`, the container of a model.
    ListOfGroups,
    /// `<groups:group>`.
    Group,
    /// `<groups:listOfMembers>`, the container of a group.
    ListOfMembers,
    /// `<groups:member>`.
    Member,
}

/// Reports the rules of the Groups package that this module owns.
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of the
/// current thread has fired; the pass accounts for one step per element it visits.
pub(crate) fn validate_groups(
    root: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check_package_declaration(root, issues);
    if !declares_package_namespace(root, NS_GROUPS.0) {
        return Ok(());
    }
    let Some(model) = root.core_child("model") else {
        return Ok(());
    };
    let index = collect_model(&model, check)?;
    report_identifier_conflicts(&index, issues);
    report_unresolved_references(&index, issues);
    report_circular_membership(&index, issues);
    report_inconsistent_sbo_terms(&index, issues);
    Ok(())
}

/// ### Rule groups-20101
/// "In all SBML documents using the Groups package, the `SBML` object must have the `groups:required`
/// attribute."
///
/// The check cannot live in the walk over groups elements, because the element it is about is the
/// core `<sbml>` root. It is therefore the one rule of this module that reads the root, and it reads
/// the attribute in the namespace the *document* binds, so a document that spells the package with a
/// prefix of its own is checked just the same.
fn check_package_declaration(root: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    if !declares_package_namespace(root, NS_GROUPS.0)
        || groups_attribute(root, "required").is_some()
    {
        return;
    }
    let message =
        "The document uses the Groups package but the <sbml> object has no value for the \
                   attribute 'groups:required'. (Rule groups-20101.)"
            .to_string();
    issues.push(SbmlIssue::new("groups-20101", root, message));
}

/// Builds the index of one model: its identifiers, and every groups object with the links the rules
/// need.
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of the
/// current thread has fired.
fn collect_model(model: &XmlElement, check: &mut CancellationCheck) -> SbmlResult<ModelIndex> {
    let mut index = ModelIndex {
        ids: BTreeMap::new(),
        meta_ids: BTreeMap::new(),
        id_elements: BTreeMap::new(),
        metaid_elements: BTreeMap::new(),
        core_ids: BTreeMap::new(),
        objects: Vec::new(),
    };
    collect_element(model, None, None, &mut index, check)?;
    Ok(index)
}

/// Whether the document's own version of rule 10301 is the Level 3 Version 1 one, whose class list is
/// shorter than the Version 2 list.
///
/// A groups document is a Level 3 Version 1 document in practice; the version is resolved the way the
/// core rule resolves it, so the two rules cannot disagree about the classes they name.
fn identifier_classes(element: &XmlElement) -> &'static [&'static str] {
    if crate::core::validation::is_level_3_version_1(element) {
        crate::core::validation::RULES_10301_CLASSES_L3V1
    } else {
        crate::core::validation::RULES_10301_CLASSES
    }
}

/// Collects one element and its descendants into the index.
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](`crate::SbmlError::Cancelled`) if a cancellation trigger of the
/// current thread has fired.
fn collect_element(
    element: &XmlElement,
    parent_group: Option<usize>,
    parent_list: Option<usize>,
    index: &mut ModelIndex,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;

    // Every identifier of the model: the objects a member may name. An unqualified `id` is a core
    // identifier, and a namespaced one belongs to a package; the rule names no package, so a
    // well-formed package namespace counts whether or not this crate models the package (see the
    // module documentation for the two directions this trade-off has).
    for (attribute, value) in element.attributes() {
        if attribute.local_name_str() != "id" {
            continue;
        }
        let nameable = attribute.namespace().is_none_or(|namespace| {
            crate::constants::namespaces::is_well_formed_sbml_namespace(namespace.uri())
        });
        if nameable {
            let value = value.as_str().to_string();
            *index.ids.entry(value.clone()).or_insert(0) += 1;
            index
                .id_elements
                .entry(value)
                .or_insert_with(|| element.element().clone());
        }
    }
    let meta_id = element
        .get_attribute("metaid")
        .map(|value| value.to_string());
    if let Some(meta_id) = meta_id.as_ref() {
        *index.meta_ids.entry(meta_id.clone()).or_insert(0) += 1;
        index
            .metaid_elements
            .entry(meta_id.clone())
            .or_insert_with(|| element.element().clone());
    }
    // The class list names core elements, so the test is on the *expanded* name: a
    // `<foo:compartment id="x"/>` of another namespace is not a `Compartment`, and counting its
    // `id` as one made a `groups:id` of the same value a false `groups-10301`.
    let is_a_core_class = identifier_classes(element).contains(&element.tag_name().as_str())
        && element
            .element()
            .namespace()
            .is_some_and(|it| is_core_namespace(it.uri()));
    if is_a_core_class {
        if let Some(id) = element.get_attribute("id") {
            *index.core_ids.entry(id).or_insert(0) += 1;
        }
    }

    // The links a member needs: which list and which group it belongs to. A group and a list are
    // objects of the index as well, so their position is what the links name.
    let mut child_parent_group = parent_group;
    let mut child_parent_list = parent_list;
    if let Some(class) = group_class(element) {
        let object = GroupObject {
            element: element.clone(),
            class,
            id: groups_attribute(element, "id"),
            meta_id,
            parent_list,
            parent_group,
            id_ref: groups_attribute(element, "idRef"),
            meta_id_ref: groups_attribute(element, "metaIdRef"),
            sbo_term: (class == GroupClass::ListOfMembers)
                .then(|| unqualified_sbo_term(element))
                .flatten(),
        };
        let position = index.objects.len();
        index.objects.push(object);
        match class {
            GroupClass::Group => child_parent_group = Some(position),
            GroupClass::ListOfMembers => child_parent_list = Some(position),
            GroupClass::ListOfGroups | GroupClass::Member => {}
        }
    }

    for child in element.child_elements() {
        // The content of an `annotation` or a `notes` is not model content, so a `groups:` element
        // written there is not a group object of the document (and its `groups:id` is not part of
        // the identifier namespace of the model).
        if child.is_free_form_payload() {
            continue;
        }
        collect_element(&child, child_parent_group, child_parent_list, index, check)?;
    }

    Ok(())
}

/// The class of a groups element, if `element` is one.
fn group_class(element: &XmlElement) -> Option<GroupClass> {
    if !element
        .element()
        .namespace()
        .is_some_and(|it| is_package_namespace_of(it.uri(), NS_GROUPS.0))
    {
        return None;
    }
    match element.tag_name().as_str() {
        "listOfGroups" => Some(GroupClass::ListOfGroups),
        "group" => Some(GroupClass::Group),
        "listOfMembers" => Some(GroupClass::ListOfMembers),
        "member" => Some(GroupClass::Member),
        _ => None,
    }
}

/// The value of the groups-namespaced attribute `name` of `element`, if it has one.
fn groups_attribute(element: &XmlElement, name: &str) -> Option<String> {
    crate::constants::package_identity::package_attribute(element, NS_GROUPS.0, name)
}

/// ### Rule groups-10301
/// "Within a `Model` object, the values of the attributes `id` and `groups:id` on every instance of
/// the following classes of objects must be unique across the set of all `id` and `groups:id`
/// attribute values of all such objects in a model: the `Model` itself, plus all contained
/// `FunctionDefinition`, `Compartment`, `Species`, `Reaction`, `SpeciesReference`,
/// `ModifierSpeciesReference`, `Event`, and `Parameter` objects, plus the `Group`, `ListOfMembers`,
/// and `Member` objects defined by the Groups package, plus any objects defined by any other
/// package with `package:id` attributes defined as falling in the `SId` namespace."
///
/// The core rule 10301 collects the first half of that set as the walk visits the objects; this half
/// is the package's, and it is reported only where a `groups:id` takes part, because a collision of
/// two core identifiers is the core rule's report and reporting it twice would name the wrong rule
/// for the object that carries no `groups:id`. The last clause is the specifications' own to answer:
/// each package's `10301` rule (`fbc-10301`, `qual-10301`, `multi-10301`) extends the uniqueness to
/// the identifiers its appendix puts in the `SId` namespace, which is why this pass collects no
/// identifiers of other packages.
///
/// One report per conflicting value: the document `groups-10301-fail-02-01` of the corpus has two
/// (`c` collides with a compartment and `p` with a parameter) and its expectation file lists the rule
/// twice.
fn report_identifier_conflicts(index: &ModelIndex, issues: &mut Vec<SbmlIssue>) {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for (id, count) in index.core_ids.iter() {
        *counts.entry(id.as_str()).or_insert(0) += count;
    }
    for object in index.objects.iter() {
        if let Some(id) = object.id.as_deref() {
            *counts.entry(id).or_insert(0) += 1;
        }
    }
    let mut reported: BTreeSet<String> = BTreeSet::new();
    for object in index.objects.iter() {
        let Some(id) = object.id.as_deref() else {
            continue;
        };
        if counts.get(id).copied().unwrap_or(0) < 2 || !reported.insert(id.to_string()) {
            continue;
        }
        let tag = object.element.tag_name();
        let message = format!(
            "The 'groups:id' value '{id}' of this <{tag}> is already the identifier of an object of \
             the model. Rule groups-10301 extends the core rule 10301 to the identifiers of the \
             Groups package."
        );
        issues.push(SbmlIssue::new("groups-10301", &object.element, message));
    }
}

/// ### Rules groups-20405 and groups-20406
/// "The value of the attribute `groups:idRef` of a `Member` object must be the identifier of an
/// existing `SBase` object defined in the enclosing `Model` object", and the same for
/// `groups:metaIdRef` and a `metaid`.
///
/// A member whose reference names nothing is not an error the typed walk can see: an `SId` read of a
/// value that names no object succeeds, because the read is about the syntax of the identifier and
/// not about the model.
fn report_unresolved_references(index: &ModelIndex, issues: &mut Vec<SbmlIssue>) {
    for object in index.objects.iter() {
        if object.class != GroupClass::Member {
            continue;
        }
        if let Some(id_ref) = object.id_ref.as_deref() {
            if !index.ids.contains_key(id_ref) && object.id.as_deref() != Some(id_ref) {
                let message = format!(
                    "The 'groups:idRef' value '{id_ref}' of this <member> is the identifier of no \
                     object of the model. (Rule groups-20405.)"
                );
                issues.push(SbmlIssue::new("groups-20405", &object.element, message));
            }
        }
        if let Some(meta_id_ref) = object.meta_id_ref.as_deref() {
            if !index.meta_ids.contains_key(meta_id_ref)
                && object.meta_id.as_deref() != Some(meta_id_ref)
            {
                let message = format!(
                    "The 'groups:metaIdRef' value '{meta_id_ref}' of this <member> is the meta \
                     identifier of no object of the model. (Rule groups-20406.)"
                );
                issues.push(SbmlIssue::new("groups-20406", &object.element, message));
            }
        }
    }
}

/// ### Rule groups-20313
/// "Member references may not be circular: no `Member`'s `idRef` or `metaIdRef` may reference
/// itself, its parent `ListOfMembers`, nor its parent `Group`. If a `Member` references a `Group` or
/// a `ListOfMembers`, the same restrictions apply to that subgroup's children: they may not
/// reference the `Member`, its parent `ListOfMembers`, nor its parent `Group`, and if any of those
/// children reference a `Group`, the same restrictions apply to them, etc."
///
/// The check is a reachability search per member: starting from what the member names, follow the
/// references of the objects it reaches (a referenced group or list contributes its members, a
/// referenced member contributes its own reference) and report if the search reaches the member, its
/// list or its group. A reference that names an object outside the package (a species, a rule) ends
/// the search, because such an object has no members that could lead back.
///
/// One report per document: a cycle that closes through two members is one circular reference in the
/// terms the rule states, and the corpus's own report of these documents is one issue.
fn report_circular_membership(index: &ModelIndex, issues: &mut Vec<SbmlIssue>) {
    let by_id = group_objects_by(index, |object| object.id.as_deref());
    let by_meta_id = group_objects_by(index, |object| object.meta_id.as_deref());
    // The members of a group and of a list, so that following a reference to one of them is a
    // lookup rather than a scan of the whole model: without it the search below would be quadratic
    // in the number of objects for a document whose members are all in one group.
    let mut members_of: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (position, object) in index.objects.iter().enumerate() {
        if object.class != GroupClass::Member {
            continue;
        }
        for parent in [object.parent_group, object.parent_list]
            .into_iter()
            .flatten()
        {
            members_of.entry(parent).or_default().push(position);
        }
    }
    for (position, member) in index.objects.iter().enumerate() {
        if member.class != GroupClass::Member {
            continue;
        }
        let mut forbidden = vec![position];
        forbidden.extend(member.parent_list);
        forbidden.extend(member.parent_group);
        let mut visited: BTreeSet<usize> = BTreeSet::new();
        let mut pending: Vec<usize> = Vec::new();
        if let Some(target) = referenced_object(member, &by_id, &by_meta_id) {
            pending.push(target);
        }
        while let Some(current) = pending.pop() {
            if !visited.insert(current) {
                continue;
            }
            if forbidden.contains(&current) {
                let message =
                    "The membership of this <member> is circular: the reference it holds \
                               leads back to the member itself, to its <listOfMembers> or to its \
                               <group>. (Rule groups-20313.)"
                        .to_string();
                issues.push(SbmlIssue::new("groups-20313", &member.element, message));
                return;
            }
            let reached = &index.objects[current];
            match reached.class {
                GroupClass::Member => {
                    if let Some(target) = referenced_object(reached, &by_id, &by_meta_id) {
                        pending.push(target);
                    }
                }
                GroupClass::Group | GroupClass::ListOfMembers => {
                    pending.extend(members_of.get(&current).into_iter().flatten().copied());
                }
                GroupClass::ListOfGroups => {}
            }
        }
    }
}

/// The groups objects of the index keyed by one of their identifiers, where exactly one object of
/// the model carries it.
///
/// An identifier that two objects share is left out: the circularity rule is about what a reference
/// *means*, and a reference that could name either of two objects means neither. The duplication is
/// rule `groups-10301`'s report, and resolving it arbitrarily would add a second, unrelated report
/// to the same document.
fn group_objects_by<F>(index: &ModelIndex, identifier: F) -> BTreeMap<String, usize>
where
    F: for<'a> Fn(&'a GroupObject) -> Option<&'a str>,
{
    let mut result: BTreeMap<String, usize> = BTreeMap::new();
    let mut ambiguous: BTreeSet<String> = BTreeSet::new();
    for (position, object) in index.objects.iter().enumerate() {
        let Some(identifier) = identifier(object) else {
            continue;
        };
        if result.insert(identifier.to_string(), position).is_some() {
            ambiguous.insert(identifier.to_string());
        }
    }
    // An identifier a core object carries as well is ambiguous too, whichever group carries it.
    for identifier in result.keys() {
        if index.ids.get(identifier).copied().unwrap_or(0) > 1
            || index.meta_ids.get(identifier).copied().unwrap_or(0) > 1
        {
            ambiguous.insert(identifier.clone());
        }
    }
    result.retain(|identifier, _position| !ambiguous.contains(identifier));
    result
}

/// The groups object that a member names, if it names one.
fn referenced_object(
    member: &GroupObject,
    by_id: &BTreeMap<String, usize>,
    by_meta_id: &BTreeMap<String, usize>,
) -> Option<usize> {
    if let Some(id_ref) = member.id_ref.as_deref() {
        if let Some(position) = by_id.get(id_ref) {
            return Some(*position);
        }
    }
    member
        .meta_id_ref
        .as_deref()
        .and_then(|meta_id_ref| by_meta_id.get(meta_id_ref).copied())
}

/// The value of the core `sboTerm` attribute of `element`, if it carries one in no namespace.
///
/// The attribute of an SBML element is written without a prefix (an attribute never takes a default
/// namespace), so a `groups:sboTerm` or any other namespaced spelling is not the core attribute the
/// rule `groups-20312` compares, and this read refuses it.
fn unqualified_sbo_term(element: &XmlElement) -> Option<String> {
    element
        .attributes()
        .into_iter()
        .find(|(name, _)| name.local_name_str() == "sboTerm" && name.namespace().is_none())
        .map(|(_name, value)| value.as_str().to_string())
}

/// ### Rule groups-20312
/// "If `ListOfMembers` objects from different `Group` objects contain `Member` elements that
/// reference the same `SBase` object, the `sboterm` and any child `Notes` or `Annotation` elements
/// set for those `ListOfMembers` should be consistent, as they all should apply to the same
/// referenced object."
///
/// The check compares the `sboTerm` values of the lists of members that reference one object, and
/// it does so the way the corpus's own documents state the comparison:
///
///  * a reference is resolved to the object it names - `groups:idRef` through the identifiers of
///    the model and `groups:metaIdRef` through its meta identifiers, so a list that names the
///    object by `id` and another that names it by `metaid` reference it all the same; a reference
///    that names nothing (`groups-20405`/`groups-20406` report it) or that two objects share
///    (`groups-10301` owns that document) is left out, and a member that names its target twice is
///    `groups-20403`'s;
///  * two `sboTerm` values are **consistent** when they are equal, or when one is an `is_a`
///    ancestor of the other, or when the two share a parent - which is to say when the ancestry of
///    one term, itself included, meets the ancestry of the other in a term other than the root of
///    the ontology (`SBO:0000000`, which every term descends from and which therefore keeps no
///    information). A value the ontology does not hold is not compared: the rule cannot establish
///    what it would mean for a term it cannot place, and reports nothing (a term whose syntax is
///    wrong is the syntax rule's report, not this one's);
///  * a list of members that is itself referenced by a member takes part in the comparison through
///    the `sboTerm` it carries: the lists that reference it must be consistent with it, and a list
///    without a term is not consistent with one that has a term, while a list that names an object
///    with no term of its own carries no requirement to be consistent with.
///
/// One report per referenced object, on the list of members that first breaks the comparison in
/// document order: a document whose three lists spell the terms `3`, `2` and `3` has one
/// inconsistency to read, not two, and the list that introduced it is the one the report names.
/// The lists must belong to different `Group` objects for their terms to be compared, as the rule
/// states; a list whose group cannot be established is not compared (the type check owns a
/// `listOfMembers` that hangs from no group).
///
/// The `Notes` and `Annotation` half of the rule is not compared. The rule asks that the child
/// notes and annotations of the two lists "be consistent, as they all should apply to the same
/// referenced object", but the specification states no notion of when two pieces of free-form
/// content are consistent, the corpus's documents for this rule exercise no document where they
/// differ, and libSBML - which this comparison follows where the corpus is silent - does not
/// compare them either. Reading "consistent" as "written the same way" would report every pair of
/// lists that annotates a shared object in two wordings, which is a report the rule's
/// recommendation does not support; the crate reports what it can establish and says so here.
fn report_inconsistent_sbo_terms(index: &ModelIndex, issues: &mut Vec<SbmlIssue>) {
    // The lists of members by element identity, so a reference that names one can be asked for the
    // term it carries. The key is the element's identity and nothing else: an `Element` hashes and
    // compares by its node within the document, which no check of this pass mutates, and the lint
    // that refuses a mutable key type is about a key whose *value* changes under it - which is
    // exactly the identity this map keys by.
    #[allow(clippy::mutable_key_type)]
    let lists_by_element: HashMap<Element, usize> = index
        .objects
        .iter()
        .enumerate()
        .filter(|(_position, object)| object.class == GroupClass::ListOfMembers)
        .map(|(position, object)| (object.element.element().clone(), position))
        .collect();
    // The lists that reference each object, in the document order of their first member, keyed by
    // the same identity (see the allow above).
    #[allow(clippy::mutable_key_type)]
    let mut referring: HashMap<Element, Vec<(usize, Option<String>)>> = HashMap::new();
    for object in index.objects.iter() {
        if object.class != GroupClass::Member {
            continue;
        }
        // A member that names its target twice is the package's "exactly one of the two" rule's
        // report, and a reference that names no object or two objects is the resolution rule's;
        // neither is a statement about the terms of the lists.
        if object.id_ref.is_some() && object.meta_id_ref.is_some() {
            continue;
        }
        let Some(target) = referenced_element(object, index) else {
            continue;
        };
        let Some(list) = object.parent_list else {
            continue;
        };
        let entries = referring.entry(target).or_default();
        if !entries.iter().any(|(position, _)| *position == list) {
            entries.push((list, index.objects[list].sbo_term.clone()));
        }
    }
    let mut ancestry = SboAncestry::default();
    for (target, entries) in referring {
        let own_term = lists_by_element
            .get(&target)
            .and_then(|position| index.objects[*position].sbo_term.as_deref());
        let own_group = lists_by_element
            .get(&target)
            .and_then(|position| index.objects[*position].parent_group);
        for (position, (list, term)) in entries.iter().enumerate() {
            let group = index.objects[*list].parent_group;
            // The first comparison: the term the referenced list carries itself, which the lists
            // that reference it must be consistent with. A list without a group is not compared
            // (3.4: the fact the rule needs is not established), and neither is a pair in one
            // group, which the rule does not ask about.
            let conflicts_with_own = match (own_term, own_group, group) {
                (Some(own), Some(own_group), Some(group)) if own_group != group => {
                    !sbo_terms_consistent(Some(own), term.as_deref(), &mut ancestry)
                }
                _ => false,
            };
            let conflicts_with_earlier =
                entries[..position].iter().any(|(earlier, other)| {
                    match (index.objects[*earlier].parent_group, group) {
                        (Some(earlier_group), Some(group)) if earlier_group != group => {
                            !sbo_terms_consistent(other.as_deref(), term.as_deref(), &mut ancestry)
                        }
                        _ => false,
                    }
                });
            if conflicts_with_own || conflicts_with_earlier {
                let message = "This <listOfMembers> carries an sboTerm that is not consistent \
                     with the sboTerm of a list of members that references the same object: the \
                     two terms stand in different branches of the Systems Biology Ontology, and \
                     both lists apply to one object. (Rule groups-20312.)"
                    .to_string();
                issues.push(SbmlIssue::new(
                    "groups-20312",
                    &index.objects[*list].element,
                    message,
                ));
                break;
            }
        }
    }
}

/// The element a member names, if it names exactly one element of the model.
///
/// A reference that names nothing is the report of `groups-20405`/`groups-20406`, and one that
/// names two objects is `groups-10301`'s document; the consistency rule stays silent on both
/// rather than resolving a reference that could name either of two objects to one of them.
fn referenced_element(member: &GroupObject, index: &ModelIndex) -> Option<Element> {
    if let Some(id_ref) = member.id_ref.as_deref() {
        return (index.ids.get(id_ref).copied() == Some(1))
            .then(|| index.id_elements.get(id_ref).cloned())
            .flatten();
    }
    if let Some(meta_id_ref) = member.meta_id_ref.as_deref() {
        return (index.meta_ids.get(meta_id_ref).copied() == Some(1))
            .then(|| index.metaid_elements.get(meta_id_ref).cloned())
            .flatten();
    }
    None
}

/// The term of the ontology the root of every ancestry is, which keeps no information.
const SBO_ROOT: &str = "SBO:0000000";

/// Whether the two `sboTerm` values are consistent (rule `groups-20312`).
///
/// Two lists, one of them carrying no term at all, are consistent only when both carry none: a
/// term and no term cannot agree, and that is the inconsistency the corpus's documents state.
/// Two terms are consistent when they are equal, or when the ancestry of one, itself included, meets the ancestry of the
/// other outside the root of the ontology. A term the ontology does not hold is not compared and
/// counts as consistent: the rule cannot establish what it would mean for a term it cannot place,
/// and reports nothing (a term whose syntax is wrong is the syntax rule's report, not this one's).
fn sbo_terms_consistent(
    first: Option<&str>,
    second: Option<&str>,
    ancestry: &mut SboAncestry,
) -> bool {
    match (first, second) {
        (None, None) => true,
        (Some(_), None) | (None, Some(_)) => false,
        // An unknown term is not compared: `meet` answers `None` for it, and the rule reports
        // nothing about a fact it cannot establish.
        // Two equal terms agree before any ancestry is read: the ancestry of the root of the
        // ontology is empty once the root is removed, so the meet alone would report two lists
        // that both carry the root.
        (Some(first), Some(second)) => {
            first == second || ancestry.meet(first, second).unwrap_or(true)
        }
    }
}

/// The ancestry of the ontology terms a pass compares, computed once per pass.
#[derive(Default)]
struct SboAncestry(BTreeMap<String, BTreeSet<String>>);

impl SboAncestry {
    /// Whether the ancestry of `first` and of `second` - each itself included, the root of the
    /// ontology removed - meets in a term, `None` when the ontology does not hold one of the two.
    fn meet(&mut self, first: &str, second: &str) -> Option<bool> {
        let first = self.closure(first)?;
        let second = self.closure(second)?;
        Some(!first.is_disjoint(&second))
    }

    /// The set the term `term` stands in: itself and its ancestors, the root of the ontology
    /// removed, `None` when the ontology does not hold the term.
    fn closure(&mut self, term: &str) -> Option<BTreeSet<String>> {
        if !self.0.contains_key(term) {
            let row = crate::constants::sbo::sbo_term(term)?;
            let mut closure = BTreeSet::new();
            if term != SBO_ROOT {
                closure.insert(term.to_string());
            }
            let mut pending: Vec<String> = row
                .parents
                .iter()
                .map(|parent| (*parent).to_string())
                .collect();
            while let Some(next) = pending.pop() {
                if next == SBO_ROOT || !closure.insert(next.clone()) {
                    continue;
                }
                if let Some(row) = crate::constants::sbo::sbo_term(&next) {
                    pending.extend(row.parents.iter().map(|parent| (*parent).to_string()));
                }
            }
            self.0.insert(term.to_string(), closure);
        }
        self.0.get(term).cloned()
    }
}

#[cfg(test)]
mod tests;
