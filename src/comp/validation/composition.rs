//! The composition rules: what a reference names, what may reference an object, and what a
//! replacement must match.
//!
//! Thirteen rules of the comp package are statements about the composed model rather than about
//! one element and its attributes, and this pass is where the crate answers them. It runs after
//! the per-element walk of [`super`], over the collections that walk built and the resolver
//! ([`super::resolver`]) that resolves its references:
//!
//!  * **the broken-reference family** - `comp-20701` to `comp-20705`: the four attributes of an
//!    `SBaseRef` object must name what they say (a Port, an object of the `SId` namespace, a
//!    UnitDefinition, a metaid), and the parent of an `sBaseRef` child must point to a submodel or
//!    to a port that points to one. These are the resolver's broken results, reported on the
//!    element whose attribute fails;
//!  * **the pair rules** - `comp-21201` to `comp-21204`: the replacement element must match the
//!    replaced one in class, in its core `id`, in its `metaid` and in every package identifier
//!    attribute it carries. A pair is the holder of a `replacedElement` with its resolved target,
//!    or the parent of a `replacedBy` with its resolved target - the two directions the package
//!    states (`Comp Package, Section 3.4`: "the 'replaced element' is the parent of the ReplacedBy
//!    element, and the 'replacement element' is the element referenced by the ReplacedBy
//!    element"). A replaced element that names a `Deletion` through its `comp:deletion` attribute
//!    states no such pair: the attribute replaces the inherited reference, the replacement "has no
//!    effect on the composition" (the package's prose), and the reference implementation compares
//!    nothing for it (the calibration of 2026-10, experiment `e6`);
//!  * **`comp-10501`** - the units of the replaced element, multiplied by the units of any
//!    conversion factor, must equal the units of the replacement, compared with the unit algebra
//!    of W7 (`equal_within_tolerance`: the suite's only factor-only document - `comp-10501-fail-01-12`,
//!    which lives in an external model file this crate never opens - is a report of the reference
//!    implementation on a factor-only mismatch, and its expectation file is the calibration);
//!  * **the reference groups** - `comp-20714` (an object may only be referenced in one way),
//!    `comp-20804` (no two ports of a model reference the same object) and `comp-21010` (no two
//!    replaced elements reference the same object, unless it is a Deletion).
//!
//! # What the group rules count, and why
//!
//! The reference implementation (the calibration of 2026-10, experiments `e1`, `e2`, `e6` to
//! `e9`, `e11b`, `e12`) and the suite's documents state the counting as follows, and the check
//! follows it:
//!
//!  * a reference way is occupied by the **final target** of a chain, not by the submodels a chain
//!    passes through (`e12`: a port that references a submodel a deletion chain passes through
//!    reports nothing);
//!  * `comp-20714` reports an object referenced in **two distinct ways** - a Port, a Deletion, a
//!    ReplacedElement, an object named through a replaced element's `comp:deletion` attribute, an
//!    object referenced by a `ReplacedBy`, or the parent of a `ReplacedBy` - and also an object
//!    **two Deletions** reference ("referenced by a single Deletion object", `e7`). Within-kind
//!    multiplicity of the other ways belongs to the rule that owns it: two ports on one object are
//!    `comp-20804` (`e2`: the reference implementation reports 20804 alone), two replaced elements
//!    on one object are `comp-21010` (the suite's documents expect 21010 alone), one or more
//!    `ReplacedBy` targets are permitted ("one or more ReplacedBy objects"), and the second
//!    `ReplacedBy` child is `comp-20105`'s;
//!  * `comp-20804` compares the **direct** target of a port ("the same object in that Model") and
//!    reports once per duplicated target of a model; `comp-21010` groups the replaced elements of
//!    a model by their final target and reports once per duplicated target that is not a Deletion.
//!
//! A report lands on the element that carries the fault: the first port or replaced element of a
//! duplicated target, the object two ways reference, and - for the pair rules - the replacement
//! element, whose class or attributes do not match the replaced one.
//!
//! # Errors
//!
//! Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of the
//! current thread has fired; the walk accounts for one step per element.

use std::collections::{HashMap, HashSet};

use crate::cancellation::CancellationCheck;
use crate::constants::namespaces::{is_core_namespace, is_package_namespace_of, NS_COMP};
use crate::constants::version::{
    document_level_version, document_level_version_or_base, LevelVersion,
};
use crate::core::validation::formula_units::ModelUnits;
use crate::core::validation::units::CanonicalUnit;
use crate::core::Model;
use crate::validation::is_package_element;
use crate::xml::XmlElement;
use crate::{SbmlIssue, SbmlResult};

use super::resolver::{BrokenKind, CompResolver, Resolution};
use super::{comp_attribute, CompCollection};

/// Reports the composition rules of the document.
///
/// One walk collects what the group rules compare - the references of every port, deletion and
/// replacement, and the pairs a replacement links - and the reports follow the walk, so a report
/// never depends on the order the groups are reported in. A document that does not use the package
/// reports nothing and collects nothing.
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of the
/// current thread has fired; the pass is cancellable like every phase of [`crate::Sbml::validate`].
pub(crate) fn check_composition(
    root: &XmlElement,
    collection: &CompCollection,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    if !collection.package_declared {
        return Ok(());
    }
    // A document that uses a package the crate does not read: an identifier the reference names
    // may belong to it, so "names nothing" is not a fact the crate can establish (brief 3.4), and
    // the rules below stay silent. The `unmodelled-package` lint names the declaration.
    if crate::validation::declares_unmodelled_package(root, check)? {
        return Ok(());
    }
    let resolver = CompResolver::new(collection);
    let mut facts = CompositionFacts::default();
    walk(root, &resolver, collection, &mut facts, issues, check)?;
    facts.report(collection, issues, check)
}

/// Visits one element and its descendants in document order, reporting the broken-reference
/// family as it goes and collecting the facts the group rules and the pair rules need.
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of the
/// current thread has fired.
fn walk(
    element: &XmlElement,
    resolver: &CompResolver,
    collection: &CompCollection,
    facts: &mut CompositionFacts,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    if is_package_element(element, NS_COMP.0) {
        match element.tag_name().as_str() {
            "port" => collect_port(element, resolver, facts, issues),
            "deletion" => collect_deletion(element, resolver, facts, issues),
            "replacedElement" => {
                collect_replaced_element(element, resolver, collection, facts, issues)
            }
            "replacedBy" => collect_replaced_by(element, resolver, facts, issues),
            _ => {}
        }
    }
    for child in element.child_elements() {
        // The content of an `annotation` or a `notes` is not model content.
        if child.is_free_form_payload() {
            continue;
        }
        walk(&child, resolver, collection, facts, issues, check)?;
    }
    Ok(())
}

/// The port: its direct target for `comp-20804`, and the final target of its chain as one way of
/// `comp-20714`. A broken reference is the resolver's report, made here.
fn collect_port(
    element: &XmlElement,
    resolver: &CompResolver,
    facts: &mut CompositionFacts,
    issues: &mut Vec<SbmlIssue>,
) {
    let resolution = resolver.resolve_pointer(element);
    if let Resolution::Broken { kind, element: at } = &resolution {
        report_broken_kind(*kind, at, issues);
    }
    let Some(scope) = resolver.scope_of(element) else {
        return;
    };
    // The port's own reference: its direct target, which rule comp-20804 groups and the ways of
    // rule comp-20714 count. A port carries no comp:portRef, so the direct target and the
    // resolved one agree for every class the package states. The way is the port's own model's
    // view of the object: an empty instantiation path.
    if let Resolution::Found {
        element: target, ..
    } = resolver.resolve_target(element, scope)
    {
        facts
            .port_refs
            .push((scope, element.clone(), target.clone()));
        facts.ways.push(WayRecord {
            target: target.clone(),
            path: Vec::new(),
            kind: Kind::Port,
        });
    }
}

/// The deletion: the object it removes is one way of `comp-20714`, and the count of deletions on
/// one object is the rule's own ("referenced by a single Deletion object").
fn collect_deletion(
    element: &XmlElement,
    resolver: &CompResolver,
    facts: &mut CompositionFacts,
    issues: &mut Vec<SbmlIssue>,
) {
    if let Resolution::Broken { kind, element: at } = &resolver.resolve_pointer(element) {
        report_broken_kind(*kind, at, issues);
    }
    // The way comp-20714 counts: a comp:portRef deletion names the port itself, not the object
    // the port exposes (the suite's comp-20701/comp-20702 pass documents: a deletion through a
    // port of a model, where the port's own target is the reaction or rule, reports nothing).
    // The path is the deletion's own instantiation path: the submodel it stands in, then every
    // submodel a nested step enters.
    if let Resolution::Found {
        element: target,
        path,
        ..
    } = resolver.resolve_direct(element)
    {
        facts.ways.push(WayRecord {
            target,
            path,
            kind: Kind::Deletion,
        });
    }
}

/// The replaced element: the pair it links (unless it names a Deletion), its target for
/// `comp-21010`, and one way of `comp-20714`.
fn collect_replaced_element(
    element: &XmlElement,
    resolver: &CompResolver,
    collection: &CompCollection,
    facts: &mut CompositionFacts,
    issues: &mut Vec<SbmlIssue>,
) {
    if let Some(deletion_ref) = comp_attribute(element, "deletion") {
        // The attribute replaces the inherited reference: the pair rules compare nothing for it,
        // and the object it names takes one way of comp-20714 per element that names it, which
        // never conflicts with another such element (experiment e6). A dangling deletion is
        // comp-21005's report (brief 3.5).
        let Some(holder_scope) = resolver.scope_of(element) else {
            return;
        };
        if let Some(deletion) = unique_element(
            collection.scopes[holder_scope]
                .deletion_elements
                .get(&deletion_ref),
        ) {
            // The attribute replaces the inherited reference: the object it names is referenced
            // through the deletion attribute, which the rule permits to be referenced more than
            // once (experiment e6) - a way that never conflicts and never duplicates. The
            // reference is inside the holder's own model: an empty path.
            facts.ways.push(WayRecord {
                target: deletion,
                path: Vec::new(),
                kind: Kind::DeletedByReplacement,
            });
        }
        return;
    }
    let resolution = resolver.resolve_pointer(element);
    if let Resolution::Broken { kind, element: at } = &resolution {
        report_broken_kind(*kind, at, issues);
    }
    let Resolution::Found {
        element: target,
        scope: target_scope,
        path,
    } = resolution
    else {
        return;
    };
    let Some(holder) = holder_of_replaced_element(element) else {
        return;
    };
    let Some(holder_scope) = resolver.scope_of(&holder) else {
        return;
    };
    // The object the replacement names, with the path it was reached through: the comp-21010
    // grouping, the suppression comp-20714 defers to it (experiments e13, e15), and the
    // multiplicity that drops the holder's own replaced elements (experiments k, m) are all
    // statements about an (instantiation, object) pair, not about the object alone: four
    // submodels of one model, each instantiating the same model definition, each replace their
    // own instance's object without conflict.
    facts
        .replaced_element_refs
        .push((holder_scope, element.clone(), target.clone(), path));
    // The way comp-20714 counts: a comp:portRef reference names the port itself, not the object
    // the port exposes (the calibration of 2026-10, experiment g). The way waits for the whole
    // document: an element the composition has already replaced states no way of its own (see
    // CompositionFacts::report).
    if let Resolution::Found {
        element: direct,
        path: direct_path,
        ..
    } = resolver.resolve_direct(element)
    {
        facts.re_ways.push((direct, direct_path, holder.clone()));
    }
    facts.pairs.push(Pair {
        replaced: target,
        replaced_scope: target_scope,
        replacement: holder,
        replacement_scope: holder_scope,
        factor: comp_attribute(element, "conversionFactor"),
    });
}

/// The replacedBy: its parent is the replaced element ("be the parent of a single ReplacedBy
/// child" - a way `comp-20714` counts whether or not the reference resolves), and its resolved
/// target is the replacement the pair rules and `comp-10501` compare.
fn collect_replaced_by(
    element: &XmlElement,
    resolver: &CompResolver,
    facts: &mut CompositionFacts,
    issues: &mut Vec<SbmlIssue>,
) {
    let resolution = resolver.resolve_pointer(element);
    if let Resolution::Broken { kind, element: at } = &resolution {
        report_broken_kind(*kind, at, issues);
    }
    let Some(holder) = element.parent() else {
        return;
    };
    // The parent of a replacedBy child is replaced by what the child names - a way the rule
    // counts whether or not the reference resolves, and a fact about the holder's own structure:
    // an empty instantiation path.
    facts.ways.push(WayRecord {
        target: holder.clone(),
        path: Vec::new(),
        kind: Kind::ReplacedByParent,
    });
    facts.rb_holders.push(holder.clone());
    let Resolution::Found {
        element: target,
        scope: target_scope,
        path: _,
    } = resolution
    else {
        return;
    };
    let Some(holder_scope) = resolver.scope_of(&holder) else {
        return;
    };
    if let Resolution::Found {
        element: direct,
        path: direct_path,
        ..
    } = resolver.resolve_direct(element)
    {
        facts.ways.push(WayRecord {
            target: direct,
            path: direct_path,
            kind: Kind::Replacement,
        });
    }
    facts.pairs.push(Pair {
        replaced: holder,
        replaced_scope: holder_scope,
        replacement: target,
        replacement_scope: target_scope,
        factor: None,
    });
}

/// The element a `replacedElement` holds: its parent is the `listOfReplacedElements` of the object
/// doing the replacing. An element in no such container states no pair (its content model is
/// `comp-20102`'s report).
fn holder_of_replaced_element(element: &XmlElement) -> Option<XmlElement> {
    let list = element.parent()?;
    if list.tag_name().as_str() != "listOfReplacedElements"
        || !is_package_namespace_of(&list.namespace_url(), NS_COMP.0)
    {
        return None;
    }
    list.parent()
}

/// The five broken-reference reports, one literal rule id each (`check_emitted_ids.py` reads the
/// id at the `SbmlIssue::new` call).
fn report_broken_kind(kind: BrokenKind, element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let tag = element.tag_name();
    let message = match kind {
        BrokenKind::PortRef => format!(
            "The 'comp:portRef' attribute of this <{tag}> names an object that is not a Port of \
             the model the reference resolves in. (Rule comp-20701.)"
        ),
        BrokenKind::IdRef => format!(
            "The 'comp:idRef' attribute of this <{tag}> names no object of the SId namespace of \
             the model the reference resolves in. (Rule comp-20702.)"
        ),
        BrokenKind::UnitRef => format!(
            "The 'comp:unitRef' attribute of this <{tag}> names no UnitDefinition of the model \
             the reference resolves in. (Rule comp-20703.)"
        ),
        BrokenKind::MetaIdRef => format!(
            "The 'comp:metaIdRef' attribute of this <{tag}> names no metaid of an element of the \
             model the reference resolves in. (Rule comp-20704.)"
        ),
        BrokenKind::NotASubmodel => format!(
            "This <{tag}> has an sBaseRef child, but it points at neither a Submodel nor a Port \
             that itself points to a Submodel. (Rule comp-20705.)"
        ),
    };
    let rule = match kind {
        BrokenKind::PortRef => "comp-20701",
        BrokenKind::IdRef => "comp-20702",
        BrokenKind::UnitRef => "comp-20703",
        BrokenKind::MetaIdRef => "comp-20704",
        BrokenKind::NotASubmodel => "comp-20705",
    };
    issues.push(SbmlIssue::new(rule, element, message));
}

/// The ways an object may be referenced, as the rule `comp-20714` enumerates them.
#[derive(Copy, Clone, PartialEq, Eq)]
#[repr(u8)]
enum Kind {
    /// Referenced by a Port object.
    Port,
    /// Referenced by a Deletion object.
    Deletion,
    /// Referenced by a ReplacedElement object.
    ReplacedElement,
    /// Named through a ReplacedElement object's `comp:deletion` attribute.
    DeletedByReplacement,
    /// Referenced by a ReplacedBy object (the object doing the replacing).
    Replacement,
    /// The parent of a ReplacedBy child (the object being replaced).
    ReplacedByParent,
}

impl Kind {
    /// The kind as one bit of a set of kinds (see [`WayGroup`]).
    fn bit(self) -> u8 {
        1 << (self as u8)
    }
}

/// What `comp-20714` needs to know about all the ways of one object, computed once per object so
/// that each way is decided in constant time.
#[derive(Default)]
struct WayGroup {
    /// The number of ways that are ports.
    ports: usize,
    /// The number of deletions per instantiation path.
    deletions: HashMap<Vec<XmlElement>, usize>,
    /// The set of kinds of all the ways (one bit per [`Kind`]).
    kinds: u8,
    /// The set of kinds of the ways with an empty path (a reference inside the object's own
    /// model).
    own_model_kinds: u8,
    /// The set of kinds per instantiation path.
    kinds_by_path: HashMap<Vec<XmlElement>, u8>,
}

impl WayGroup {
    /// Whether a way of `kind` through `path` conflicts with another way of the object: one of
    /// another kind through the same path, or with either of the two paths empty.
    fn conflicts(&self, kind: Kind, path: &[XmlElement]) -> bool {
        let others = |set: u8| set & !kind.bit() != 0;
        if path.is_empty() {
            return others(self.kinds);
        }
        others(self.own_model_kinds) || self.kinds_by_path.get(path).is_some_and(|set| others(*set))
    }

    /// Whether a single instantiation of the object is deleted twice.
    fn deleted_twice(&self) -> bool {
        self.deletions.values().any(|count| *count >= 2)
    }
}

/// One way one referent references an object, as rule `comp-20714` counts it: the object, the
/// instantiation path the reference was reached through (empty for a reference inside the
/// object's own model), and the kind of referent.
struct WayRecord {
    /// The referenced object.
    target: XmlElement,
    /// The submodels the reference passed through; empty for a reference inside the object's own
    /// model. Two references of different paths name different objects of the composition: four
    /// submodels of one model may each instantiate the same model definition, and each reference
    /// into one of them names that instance's object.
    path: Vec<XmlElement>,
    /// The kind of referent: what the rule's enumeration names.
    kind: Kind,
}

/// One replacement pair, as the pair rules and `comp-10501` read it.
struct Pair {
    /// The object being replaced.
    replaced: XmlElement,
    /// The scope that holds it.
    replaced_scope: usize,
    /// The object doing the replacing: the holder of a `replacedElement`, the target of a
    /// `replacedBy`.
    replacement: XmlElement,
    /// The scope that holds the replacement.
    replacement_scope: usize,
    /// The `comp:conversionFactor` identifier of a `replacedElement`, a Parameter of the model
    /// that holds the replacement. A `replacedBy` carries no factor (the package's prose: the
    /// modeler writes the scale into the references).
    factor: Option<String>,
}

/// The facts one document's walk collects for the group rules and the pair rules.
#[derive(Default)]
struct CompositionFacts {
    /// `(scope, port, direct target)` of every port whose direct target resolves, for `comp-20804`.
    port_refs: Vec<(usize, XmlElement, XmlElement)>,
    /// `(scope, replacedElement, resolved target, path)` of every replaced element whose target
    /// resolves, for `comp-21010` and for the multiplicities `comp-20714` defers to it.
    replaced_element_refs: Vec<(usize, XmlElement, XmlElement, Vec<XmlElement>)>,
    /// Every way `comp-20714` counts that the walk already knows: the ports, the deletions, the
    /// replacedBy parents and targets. The replaced elements' ways wait for the whole document
    /// (see [`Self::report`]).
    ways: Vec<WayRecord>,
    /// One record per replacement pair, for `comp-21201` to `comp-21204` and `comp-10501`.
    pairs: Vec<Pair>,
    /// The deferred ways of the replaced elements: `(direct target, path, holder)`, decided in
    /// [`Self::report`], where the whole document is known.
    re_ways: Vec<(XmlElement, Vec<XmlElement>, XmlElement)>,
    /// The parents of every `replacedBy` of the document: an element with such a child is
    /// replaced, and its own replaced elements state no way (see [`Self::report`]).
    rb_holders: Vec<XmlElement>,
    /// The unit facts of every scope a pair reads, built once per scope per call (brief 3.3).
    units: HashMap<usize, ModelUnits>,
}

impl CompositionFacts {
    /// The reports that follow the walk: the three group rules, then the pair rules. Every group
    /// is counted once into a map, so the phase is linear in the number of facts; the reports
    /// still follow the order of the facts (the maps are only looked up, never iterated).
    ///
    /// # Errors
    ///
    /// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of
    /// the current thread has fired.
    // `XmlElement` keys are stable: an element hashes and compares by its document handle and node
    // id (identity), which the document's interior mutability never changes.
    #[allow(clippy::mutable_key_type)]
    fn report(
        mut self,
        collection: &CompCollection,
        issues: &mut Vec<SbmlIssue>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        // comp-20804: no two ports of a model reference the same object. One report per duplicated
        // target, on the first port of the group.
        let mut port_counts: HashMap<(usize, &XmlElement), usize> = HashMap::new();
        for (scope, _, target) in &self.port_refs {
            *port_counts.entry((*scope, target)).or_default() += 1;
        }
        let mut seen_ports: HashSet<(usize, &XmlElement)> = HashSet::new();
        for (scope, port, target) in &self.port_refs {
            check.tick()?;
            if !seen_ports.insert((*scope, target)) {
                continue;
            }
            if port_counts[&(*scope, target)] >= 2 {
                let message = "This <port> references an object another <port> of the model \
                               already references: port definitions must be unique. (Rule \
                               comp-20804.)"
                    .to_string();
                issues.push(SbmlIssue::new("comp-20804", port, message));
            }
        }
        // comp-21010: no two replaced elements of a model reference the same object, unless the
        // object is a Deletion. The group is an (instantiation path, object) pair: two replaced
        // elements through different submodels name different objects of the composition even
        // when the submodels instantiate the same model definition, and the suite's documents and
        // the `dyn` fixture of this crate are that shape. One report per duplicated group, on the
        // first replaced element of the group.
        let mut replaced_counts: HashMap<(&Vec<XmlElement>, &XmlElement), usize> = HashMap::new();
        for (_, _, target, path) in &self.replaced_element_refs {
            *replaced_counts.entry((path, target)).or_default() += 1;
        }
        let mut seen_replaced: HashSet<(&Vec<XmlElement>, &XmlElement)> = HashSet::new();
        for (_, replaced_element, target, path) in &self.replaced_element_refs {
            check.tick()?;
            if is_deletion(target) {
                continue;
            }
            if !seen_replaced.insert((path, target)) {
                continue;
            }
            if replaced_counts[&(path, target)] >= 2 {
                let message = "This <replacedElement> references an object another \
                               <replacedElement> of the model already references, and the object \
                               is not a Deletion. (Rule comp-21010.)"
                    .to_string();
                issues.push(SbmlIssue::new("comp-21010", replaced_element, message));
            }
        }
        // The deferred ways of the replaced elements, minus the ones the composition has already
        // replaced. A replaced element states no way of its own when the element holding it does
        // not survive the composition: an element that is the parent of a replacedBy is replaced
        // by what the replacedBy names, and an element that two resolved replacements target
        // through the same instantiation is replaced twice over, which the flattening of the
        // reference implementation cannot resolve (the suite's comp-21010 documents are that
        // shape - an element replaced by two replaced elements, one of which replaces a ported
        // object: nothing reports, while the same shape with a single replacement does report,
        // experiments k, m; and the suite's comp-21101 pass document is the parent-of-a-
        // replacedBy shape). An element replaced by a single replacement survives it, and its
        // replaced elements state their ways (experiment k). A replaced element that names a
        // Deletion is an annotation (comp-21005's target) and takes part in neither side.
        // The objects two resolved replacements of one instantiation share: comp-21010's own
        // groups, and the multiplicity that drops the holder's replaced elements and silences
        // comp-20714 for the object (experiments e13, e15, k, m).
        let doubled: HashSet<XmlElement> = replaced_counts
            .iter()
            .filter(|(_, count)| **count >= 2)
            .map(|((_, target), _)| (*target).clone())
            .collect();
        let mut dropped: HashSet<XmlElement> = self.rb_holders.iter().cloned().collect();
        dropped.extend(doubled.iter().cloned());
        let re_ways = std::mem::take(&mut self.re_ways);
        let mut ways = std::mem::take(&mut self.ways);
        for (direct, path, holder) in &re_ways {
            if dropped.contains(holder) {
                continue;
            }
            ways.push(WayRecord {
                target: direct.clone(),
                path: path.clone(),
                kind: Kind::ReplacedElement,
            });
        }
        // comp-20714: an object may only be referenced in one way, and by a single Deletion. Two
        // ports on one object are comp-20804's and two resolved replacements of one instantiation
        // are comp-21010's; the reference implementation reports those alone (experiments e2,
        // e13, e15, e16), so the rule stays silent for an object either multiplicity duplicates.
        // A way and another way conflict when the two references name the same instantiation -
        // the same path, or one of them the object's own model (an empty path, a port's reference
        // to what it exposes): two references through different submodels of one model name
        // different objects of the composition and do not conflict (the `dyn` fixture, experiment
        // l for the same-path shape).
        let mut groups: HashMap<&XmlElement, WayGroup> = HashMap::new();
        for way in &ways {
            let group = groups.entry(&way.target).or_default();
            if way.kind == Kind::Port {
                group.ports += 1;
            }
            if way.kind == Kind::Deletion {
                *group.deletions.entry(way.path.clone()).or_default() += 1;
            }
            group.kinds |= way.kind.bit();
            if way.path.is_empty() {
                group.own_model_kinds |= way.kind.bit();
            } else {
                *group.kinds_by_path.entry(way.path.clone()).or_default() |= way.kind.bit();
            }
        }
        let mut reported: HashSet<&XmlElement> = HashSet::new();
        for way in &ways {
            check.tick()?;
            let group = &groups[&way.target];
            if group.ports >= 2 || doubled.contains(&way.target) {
                continue;
            }
            if !group.deleted_twice() && !group.conflicts(way.kind, &way.path) {
                continue;
            }
            if !reported.insert(&way.target) {
                continue;
            }
            let message = format!(
                "The <{}>{} is referenced in more than one way: an object may only be referenced \
                 by a single Port, by a single Deletion, by a single ReplacedElement, as the \
                 parent of a single ReplacedBy child, as the replacement one or more ReplacedBy \
                 objects name, or through the comp:deletion attribute of ReplacedElements. \
                 (Rule comp-20714.)",
                way.target.tag_name(),
                object_identifier(&way.target)
                    .map(|id| format!(" with id '{id}'"))
                    .unwrap_or_default()
            );
            issues.push(SbmlIssue::new("comp-20714", &way.target, message));
        }
        // The pair rules, per pair.
        let mut units = self.units;
        for pair in &self.pairs {
            check.tick()?;
            check_pair(pair, collection, &mut units, issues);
        }
        Ok(())
    }
}

/// The identifier of `element`, for a report message: the core `id` first, then any package
/// identifier attribute. An object without one is named by its class alone.
fn object_identifier(element: &XmlElement) -> Option<String> {
    element
        .attributes()
        .into_iter()
        .find(|(name, _)| name.local_name_str() == "id")
        .map(|(_, value)| value.as_str().to_string())
}

/// Whether `element` is a `<deletion>` of the comp package: the one object `comp-21010` lets two
/// replaced elements reference.
fn is_deletion(element: &XmlElement) -> bool {
    element.tag_name().as_str() == "deletion"
        && is_package_namespace_of(&element.namespace_url(), NS_COMP.0)
}

/// The four pair rules and `comp-10501` of one replacement, reported on the replacement element.
fn check_pair(
    pair: &Pair,
    collection: &CompCollection,
    units: &mut HashMap<usize, ModelUnits>,
    issues: &mut Vec<SbmlIssue>,
) {
    let replaced = &pair.replaced;
    let replacement = &pair.replacement;
    let version_2 = document_level_version(replacement) == Some(LevelVersion::L3V2);
    if class_conflict(replaced, replacement, version_2) {
        let message = format!(
            "The <{}> of this replacement does not match the class of the <{}> it replaces: the \
             classes must match, with the exceptions the rule states for a derived class, for a \
             class with mathematical meaning replacing a Parameter, and (Level 3 Version 2) for a \
             Parameter replacing a LocalParameter. (Rule comp-21201.)",
            replacement.tag_name(),
            replaced.tag_name()
        );
        issues.push(SbmlIssue::new("comp-21201", replacement, message));
    }
    if has_unprefixed(replaced, "id") && !has_unprefixed(replacement, "id") {
        let message = "The element this replacement replaces carries the id attribute, and the \
                       replacement does not: an identifier of the replaced element must survive \
                       into the replacement. (Rule comp-21202.)"
            .to_string();
        issues.push(SbmlIssue::new("comp-21202", replacement, message));
    }
    if has_unprefixed(replaced, "metaid") && !has_unprefixed(replacement, "metaid") {
        let message = "The element this replacement replaces carries the metaid attribute, and \
                       the replacement does not: the meta identifier of the replaced element must \
                       survive into the replacement. (Rule comp-21203.)"
            .to_string();
        issues.push(SbmlIssue::new("comp-21203", replacement, message));
    }
    if let Some(package_id) = package_identifier_of(replaced) {
        if !has_attribute_in(replacement, &package_id) {
            let message = format!(
                "The element this replacement replaces carries the identifier attribute '{}', \
                 and the replacement does not: a package identifier of the replaced element must \
                 survive into the replacement. (Rule comp-21204.)",
                package_id.0
            );
            issues.push(SbmlIssue::new("comp-21204", replacement, message));
        }
    }
    check_pair_units(pair, collection, units, issues);
}

/// Rule `comp-21201`: the classes conflict, when no exception the rule states applies.
///
/// The exceptions are the derived class (a base class other than `SBase` may be replaced by one of
/// its derived classes - no published package states such a pair, and the core has none, so no
/// report turns on it), a class with mathematical meaning replacing a Parameter, and - in Level 3
/// Version 2 - a Parameter replacing a LocalParameter. The set of core classes with mathematical
/// meaning is the one the package's prose names: Compartment, Reaction, Species and
/// SpeciesReference. A package class may carry mathematical meaning too, and the base-class
/// relations of package classes are not modelled: where the rule turns on either, the check stays
/// silent (brief 3.4). One exception is decidable without them: no exception can make a core class
/// replace a package class legally - core classes are not derived, and the mathematical exception
/// needs a replaced Parameter, which no package class is - so a package class replaced by a core
/// one is always a conflict.
fn class_conflict(replaced: &XmlElement, replacement: &XmlElement, version_2: bool) -> bool {
    let replaced_tag = replaced.tag_name();
    let replacement_tag = replacement.tag_name();
    let replaced_core = is_core_namespace(&replaced.namespace_url());
    let replacement_core = is_core_namespace(&replacement.namespace_url());
    if replaced_tag == replacement_tag && replaced_core == replacement_core {
        return false;
    }
    const MATHEMATICAL: [&str; 4] = ["compartment", "reaction", "species", "speciesReference"];
    match (replaced_core, replacement_core) {
        (true, true) => {
            if replaced_tag == "parameter" {
                // A core class with mathematical meaning may replace a Parameter; a
                // LocalParameter is not one of the prose's list.
                !MATHEMATICAL.contains(&replacement_tag.as_str())
            } else if version_2 && replaced_tag == "localParameter" {
                !(MATHEMATICAL.contains(&replacement_tag.as_str())
                    || replacement_tag == "parameter")
            } else {
                true
            }
        }
        // A package class may carry mathematical meaning, or stand in a base-class relation the
        // crate does not model: unknown means silent.
        (true, false) => false,
        // No exception can make a core class replace a package class.
        (false, true) => true,
        (false, false) => false,
    }
}

/// Rule `comp-10501`: the units of the replaced element, times the units of the conversion
/// factor, must equal the units of the replacement. Unknown on either side is silence (brief 3.4):
/// a unit the document never declares, a dangling factor, a factor that names no Parameter - which
/// `comp-21006` reports - and every class the rule does not give a unit (a species reference, a
/// local parameter, a rule) compare nothing.
fn check_pair_units(
    pair: &Pair,
    collection: &CompCollection,
    units: &mut HashMap<usize, ModelUnits>,
    issues: &mut Vec<SbmlIssue>,
) {
    let Some(replaced_unit) = element_unit(collection, units, pair.replaced_scope, &pair.replaced)
    else {
        return;
    };
    let Some(replacement_unit) =
        element_unit(collection, units, pair.replacement_scope, &pair.replacement)
    else {
        return;
    };
    let product = match &pair.factor {
        None => replaced_unit,
        Some(factor) => {
            // The factor is a Parameter of the model that holds the replacement; a value that
            // names nothing or another class is comp-21006's report (brief 3.5).
            let parameter = unique_element(
                collection.scopes[pair.replacement_scope]
                    .objects
                    .get(factor),
            )
            .filter(|element| {
                element.tag_name().as_str() == "parameter"
                    && is_core_namespace(&element.namespace_url())
            });
            let Some(parameter) = parameter else {
                return;
            };
            let Some(factor_unit) =
                element_unit(collection, units, pair.replacement_scope, &parameter)
            else {
                return;
            };
            match replaced_unit.multiply(&factor_unit) {
                Some(product) => product,
                None => return,
            }
        }
    };
    if product.equal_within_tolerance(&replacement_unit) {
        return;
    }
    let message = format!(
        "The units of the <{}> this <{}> replaces, multiplied by the units of any conversion \
         factor, do not equal the units of the replacement: one unit of the replaced element \
         should equal one unit of the replacement. (Rule comp-10501.)",
        pair.replaced.tag_name(),
        pair.replacement.tag_name()
    );
    issues.push(SbmlIssue::new("comp-10501", &pair.replacement, message));
}

/// The element a map value names, when exactly one element holds it: an identifier two elements
/// hold names no single object (brief 3.4).
fn unique_element(elements: Option<&Vec<XmlElement>>) -> Option<XmlElement> {
    match elements.map(Vec::as_slice) {
        Some([element]) => Some(element.clone()),
        _ => None,
    }
}

/// The unit `element` carries as an object of the scope `scope`, from the unit facts of the model
/// that scope is, built once per scope per validation call.
fn element_unit(
    collection: &CompCollection,
    units: &mut HashMap<usize, ModelUnits>,
    scope: usize,
    element: &XmlElement,
) -> Option<CanonicalUnit> {
    let scope_element = &collection.scopes[scope].element;
    let model = Model::for_child_element(scope_element)?;
    let level_version = document_level_version_or_base(scope_element);
    let facts = units
        .entry(scope)
        .or_insert_with(|| ModelUnits::collect(&model, level_version));
    facts.element_unit(element).known().cloned()
}

/// Whether `element` carries the attribute `local` in no namespace (the core spelling of `id` and
/// `metaid`).
fn has_unprefixed(element: &XmlElement, local: &str) -> bool {
    element
        .attributes()
        .keys()
        .any(|name| name.local_name_str() == local && name.namespace().is_none())
}

/// The `id` attribute of `element` that a package namespace holds, as a `(namespace URI, local
/// name)` pair: the identifier attributes rule `comp-21204` conserves. The first one wins; an
/// element that carries several package identifiers is one report per element, as every per-element
/// rule of the crate is.
///
/// The comp package's own identifier is not one of them. The rule says "an identifier attribute
/// from some other SBML package set", and the pair the rule guards is a replacement of an object
/// by another: a comp object as the replaced element is a degenerate pair (rule `comp-21201`
/// already compares the classes), the suite's one document of the shape expects no `comp-21204`
/// report for the replaced object's `comp:id`, and the reference implementation agrees (the
/// calibration of 2026-10). The text admits the reading, and the reports-less tie-break decides.
fn package_identifier_of(element: &XmlElement) -> Option<(String, &'static str)> {
    element.attributes().into_iter().find_map(|(name, _)| {
        let packaged = name.local_name_str() == "id"
            && name
                .namespace()
                .is_some_and(|namespace| !is_package_namespace_of(namespace.uri(), NS_COMP.0));
        packaged.then(|| (name.namespace().expect("checked").uri().to_string(), "id"))
    })
}

/// Whether `element` carries the attribute `name` in the namespace `uri`.
fn has_attribute_in(element: &XmlElement, (uri, local): &(String, &str)) -> bool {
    element.attributes().keys().any(|name| {
        name.local_name_str() == *local
            && name
                .namespace()
                .is_some_and(|namespace| namespace.uri() == uri.as_str())
    })
}
