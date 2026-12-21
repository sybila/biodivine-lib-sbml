//! The resolver of the composition rules: given a pointing object, the element it names.
//!
//! The comp package lets every object of a model point at an object of another model, through the
//! four attributes of its `SBaseRef` machinery (`comp:portRef`, `comp:idRef`, `comp:unitRef`,
//! `comp:metaIdRef`) and the recursive `sBaseRef` child. Thirteen rules of the package are
//! statements about what those references name: `comp-20701` to `comp-20705` (the reference names
//! what it must name), `comp-20714`, `comp-20804`, `comp-21010` (what may reference an object, and
//! how often), `comp-21201` to `comp-21204` and `comp-10501` (what a replacement must match). This
//! module resolves a reference once, for all of them; [`super::composition`] turns the result into
//! reports.
//!
//! # What a resolution follows
//!
//! The model a reference resolves in is the one its class states:
//!
//!  * a [`<port>`](crate::comp::Port) resolves in the model that contains it (the package's prose:
//!    "The model referenced by a Port object's SBaseRef constructs must be the Model object
//!    containing that Port object");
//!  * a [`<deletion>`](crate::comp::Deletion) resolves in the model its containing submodel
//!    instantiates - a deletion removes an object of the model the submodel copies
//!    (`Comp Package, Section 3.3.4`);
//!  * a [`<replacedElement>`](crate::comp::ReplacedElement) or a [`<replacedBy>`](crate::comp::ReplacedBy)
//!    resolves in the model the submodel its `comp:submodelRef` names instantiates;
//!  * an `sBaseRef` child resolves in the model the parent's target leads into: a submodel through
//!    its `comp:modelRef`, a port through the port's own target. Rule `comp-20705` states the
//!    condition - the parent must point to a submodel, or to a port that itself points to a
//!    submodel - and a reference whose parent fails it is reported under that rule, not resolved.
//!
//! The four attributes name their targets in the resolution model: `portRef` a `Port` of it
//! (`comp-20701`), `idRef` any object of its `SId` namespace (`comp-20702`), `unitRef` a
//! `UnitDefinition` of it (`comp-20703`), `metaIdRef` the `metaid` of an element of it
//! (`comp-20704`). The `SId` namespace holds the core `id` of a core object, the `comp:id` of a
//! comp object (a Version 1 document writes it prefixed; a Version 2 document writes it unprefixed,
//! which is the core spelling) and the `package:id` of an object of another package. The Version 2
//! text of `comp-20702` adds "or `package:id` attributes" to the Version 1 text's "id attributes
//! defined in packages other than" the core and the package; the two texts overlap on every object
//! the crate can read, and the reference implementation resolves a `package:id` target on a Version
//! 1 document without reporting it (the calibration of 2026-10, experiment `e4`), so the resolution
//! set is the same in both versions and no behavioural gate follows the texts' difference.
//!
//! # What a resolution never does
//!
//! It reports nothing, and it never runs forever:
//!
//!  * a reference into an external model definition is unknown - the crate does no file access -
//!    and a dangling `comp:modelRef`, a duplicated model identifier and a duplicated port
//!    identifier are the reports of `comp-20615`, `comp-10302` and `comp-10303`; the rules that
//!    need those targets stay silent (brief 3.5);
//!  * an identifier two elements of the same scope hold names no single object: the resolver
//!    reports nothing for it, and the duplicate is the uniqueness rules' report (brief 3.4);
//!  * submodels may form a cycle (`comp-20616`/`comp-20617` own that report) and ports may chain;
//!    every element and every port the walk passes through is remembered, so a cyclic document
//!    terminates with an unknown result and never with a second report of the cycle.
//!
//! # Errors
//!
//! The resolver itself is fallible-free: it reads a document the collection walk already read and
//! answers [`Resolution`] for every input.

use std::collections::HashMap;

use crate::constants::namespaces::{is_core_namespace, is_package_namespace_of, NS_COMP};
use crate::xml::XmlElement;

use super::{comp_attribute, CompCollection};

/// The attribute a broken reference was written on, and the rule that says what it must name.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum BrokenKind {
    /// `comp:portRef` names no Port of the model (rule `comp-20701`).
    PortRef,
    /// `comp:idRef` names no object of the model's `SId` namespace (rule `comp-20702`).
    IdRef,
    /// `comp:unitRef` names no UnitDefinition of the model (rule `comp-20703`).
    UnitRef,
    /// `comp:metaIdRef` names no metaid of the model (rule `comp-20704`).
    MetaIdRef,
    /// The parent of an `sBaseRef` child points at neither a submodel nor a port that points at
    /// one (rule `comp-20705`).
    NotASubmodel,
}

/// What the resolution of a pointing object establishes.
#[derive(Debug)]
pub(crate) enum Resolution {
    /// The reference resolves to `element`, which the scope `scope` (an index into
    /// [`CompCollection::scopes`]) holds, through the submodels `path` names.
    ///
    /// The path is the instantiation context of the target: the submodel a reference reaches
    /// through (its `comp:submodelRef`, or the submodel a deletion stands in), followed by every
    /// submodel a nested `sBaseRef` step enters. Two references through different submodels name
    /// different objects even when the submodels instantiate the same model definition - four
    /// submodels of one model, each instantiating the same cell model, each replace their own
    /// instance's compartment (the `dyn` fixture of this crate is that shape) - and the group
    /// rules of [`super::composition`] compare references by `(path, target)`. An empty path is a
    /// reference inside the target's own model: a port's reference to the object it exposes.
    Found {
        /// The element the chain names.
        element: XmlElement,
        /// The model-shaped element that contains it.
        scope: usize,
        /// The submodels the chain passed through, in order.
        path: Vec<XmlElement>,
    },
    /// A link of the chain names nothing: the rule of the attribute that failed, and the element
    /// that carries it (the root of a one-link chain, the `sBaseRef` child otherwise).
    Broken {
        /// Which attribute, and with it which rule.
        kind: BrokenKind,
        /// The pointing element whose attribute value names nothing.
        element: XmlElement,
    },
    /// The resolver cannot establish the target: an external model, a target another rule reports
    /// (brief 3.5), an ambiguous identifier (brief 3.4), or a cycle.
    Unknown,
}

/// Resolves the references of one validation call, over the collections its walk built.
///
/// Built once per call, like every shared analysis (brief 3.3): beyond the reference to the
/// collection it holds two indexes of the collection's scopes, built once so that a lookup costs
/// no scan of the scopes, and it is immutable.
pub(crate) struct CompResolver<'a> {
    collection: &'a CompCollection,
    /// The scope index of every model-shaped element, the first scope where one element opens two.
    scope_of_element: HashMap<XmlElement, usize>,
    /// The scope index of every model identifier, `None` where two scopes hold the identifier.
    scope_of_model: HashMap<String, Option<usize>>,
}

impl<'a> CompResolver<'a> {
    /// The resolver of `collection`.
    // `XmlElement` keys are stable: an element hashes and compares by its document handle and node
    // id (identity), which the document's interior mutability never changes.
    #[allow(clippy::mutable_key_type)]
    pub(crate) fn new(collection: &'a CompCollection) -> Self {
        let mut scope_of_element = HashMap::new();
        let mut scope_of_model: HashMap<String, Option<usize>> = HashMap::new();
        for (index, scope) in collection.scopes.iter().enumerate() {
            scope_of_element
                .entry(scope.element.clone())
                .or_insert(index);
            if let Some(identifier) = &scope.identifier {
                scope_of_model
                    .entry(identifier.clone())
                    .and_modify(|found| *found = None)
                    .or_insert(Some(index));
            }
        }
        CompResolver {
            collection,
            scope_of_element,
            scope_of_model,
        }
    }

    /// Resolves the whole reference chain of `pointer`, one of the six classes that point:
    /// `sBaseRef` and its deprecated spelling excluded - a bare `sBaseRef` is only ever the child
    /// of another pointing object, and the chain of its root reaches it.
    ///
    /// A `comp:portRef` reference resolves **through** the port it names, to the object the port
    /// exposes: the pair rules and the group rules ask what object a reference names, and a
    /// replacement of an object reached through a port is a replacement of that object (the suite
    ///'s `comp-21010` documents: a `comp:idRef` reference and a `comp:portRef` reference to the
    /// same port name the same object, and no class rule fires for the port). The calibration of
    /// 2026-10 records the experiments.
    pub(crate) fn resolve_pointer(&self, pointer: &XmlElement) -> Resolution {
        self.resolve(pointer, true)
    }

    /// The target of `pointer` as the ways of rule `comp-20714` count it: a `comp:portRef`
    /// reference names the **port itself**, not the object the port exposes - the port is what the
    /// reference points at, and what the port exposes is the port's own reference (the suite's
    /// `comp-21010` pass document: a replaced element reached through a port of another model
    /// reports nothing, while the same replacement by `comp:idRef` reports `comp-20714`). The
    /// chain still descends the `sBaseRef` children of the pointing element, as
    /// [`Self::resolve_pointer`] does.
    pub(crate) fn resolve_direct(&self, pointer: &XmlElement) -> Resolution {
        self.resolve(pointer, false)
    }

    fn resolve(&self, pointer: &XmlElement, through_port: bool) -> Resolution {
        if !self.collection.package_declared {
            return Resolution::Unknown;
        }
        let Some((start, entry)) = self.start_scope(pointer) else {
            return Resolution::Unknown;
        };
        let mut traversed = Vec::new();
        if let Some(submodel) = entry {
            traversed.push(submodel);
        }
        self.resolve_chain(
            pointer,
            start,
            &mut Vec::new(),
            through_port,
            &mut traversed,
        )
    }

    /// The direct target of `element` within `scope`, without descending its `sBaseRef` child:
    /// what rule `comp-20804` compares ("the same object in that Model") and what a port steps
    /// through. The same answers as [`Self::resolve_pointer`] for an element without a child.
    pub(crate) fn resolve_target(&self, element: &XmlElement, scope: usize) -> Resolution {
        let mut traversed = Vec::new();
        match self.hop(element, scope, true, &mut traversed) {
            Hop::Found(target) => Resolution::Found {
                element: target,
                scope,
                path: traversed,
            },
            Hop::Broken(kind) => Resolution::Broken {
                kind,
                element: element.clone(),
            },
            Hop::Unknown => Resolution::Unknown,
        }
    }

    /// The model-shaped element the chain of `element` resolves in, per its class. `None` when the
    /// class does not state one, or when the fact the rule needs is another rule's report: a
    /// missing or dangling `comp:submodelRef` (`comp-21003`, `comp-21004`, `comp-21103`,
    /// `comp-21104`), a missing or dangling `comp:modelRef` (`comp-20607`, `comp-20615`), and a
    /// model the crate never opens (an external model definition).
    fn start_scope(&self, pointer: &XmlElement) -> Option<(usize, Option<XmlElement>)> {
        match pointer.tag_name().as_str() {
            "port" => Some((self.scope_of(pointer)?, None)),
            "deletion" => {
                // A deletion stands in a submodel's list: the submodel is the first step of the
                // instantiation path, and the deletion removes an object of that submodel's model.
                let submodel = self.ancestor_submodel(pointer)?;
                let scope = self.submodel_model_scope(&submodel)?;
                Some((scope, Some(submodel)))
            }
            "replacedElement" | "replacedBy" => {
                let holder_scope = self.scope_of(pointer)?;
                let submodel_ref = comp_attribute(pointer, "submodelRef")?;
                // An identifier two submodels hold names no single submodel: the duplicate is
                // rule comp-10301's report, and the reference through it stays silent (brief 3.5).
                let submodel = match named(
                    self.collection.scopes[holder_scope]
                        .submodel_elements
                        .get(&submodel_ref),
                ) {
                    Named::One(submodel) => submodel,
                    _ => return None,
                };
                let scope = self.submodel_model_scope(&submodel)?;
                Some((scope, Some(submodel)))
            }
            _ => None,
        }
    }

    /// Walks the chain: the target of one link, then - when the link has an `sBaseRef` child - the
    /// same again inside the model the target leads into, until an element without a child, a
    /// broken link, or the element the walk has already passed through (a cycle: unknown, because
    /// `comp-20616`/`comp-20617` own the report).
    fn resolve_chain(
        &self,
        root: &XmlElement,
        start: usize,
        visited: &mut Vec<XmlElement>,
        through_port: bool,
        traversed: &mut Vec<XmlElement>,
    ) -> Resolution {
        let mut element = root.clone();
        let mut scope = start;
        loop {
            if visited.iter().any(|seen| seen == &element) {
                return Resolution::Unknown;
            }
            visited.push(element.clone());
            let target = match self.hop(&element, scope, through_port, traversed) {
                Hop::Found(target) => target,
                Hop::Broken(kind) => {
                    return Resolution::Broken {
                        kind,
                        element: element.clone(),
                    };
                }
                Hop::Unknown => return Resolution::Unknown,
            };
            let Some(child) = sbase_ref_child(&element) else {
                return Resolution::Found {
                    element: target,
                    scope,
                    path: traversed.clone(),
                };
            };
            // Rule comp-20705: the parent of an sBaseRef child must point to a submodel, or to a
            // port that itself points to one. The report is the parent's.
            let entered = match target.tag_name().as_str() {
                "submodel" => match self.submodel_model_scope(&target) {
                    Some(scope) => {
                        traversed.push(target.clone());
                        scope
                    }
                    None => return Resolution::Unknown,
                },
                "port" => {
                    // The port was found in `scope` - a port's own target resolves in the model
                    // that holds it - and its target may be another port, until one names a
                    // submodel. The walk remembers every port it passes through.
                    match self.port_stepping_stone(&target, scope, visited, traversed) {
                        SteppingStone::Entered(scope) => scope,
                        SteppingStone::Blocked => {
                            return Resolution::Broken {
                                kind: BrokenKind::NotASubmodel,
                                element: element.clone(),
                            };
                        }
                        SteppingStone::Failed(resolution) => return resolution,
                    }
                }
                _ => {
                    return Resolution::Broken {
                        kind: BrokenKind::NotASubmodel,
                        element: element.clone(),
                    };
                }
            };
            element = child;
            scope = entered;
        }
    }

    /// Follows a port whose target must be a submodel (rule `comp-20705`): the port's own target,
    /// then another port's, until one names a submodel.
    fn port_stepping_stone(
        &self,
        port: &XmlElement,
        scope: usize,
        visited: &mut Vec<XmlElement>,
        traversed: &mut Vec<XmlElement>,
    ) -> SteppingStone {
        if visited.iter().any(|seen| seen == port) {
            return SteppingStone::Failed(Resolution::Unknown);
        }
        visited.push(port.clone());
        match self.hop(port, scope, false, traversed) {
            Hop::Found(target) => match target.tag_name().as_str() {
                "submodel" => match self.submodel_model_scope(&target) {
                    Some(scope) => {
                        traversed.push(target.clone());
                        SteppingStone::Entered(scope)
                    }
                    None => SteppingStone::Failed(Resolution::Unknown),
                },
                "port" => self.port_stepping_stone(&target, scope, visited, traversed),
                _ => SteppingStone::Blocked,
            },
            Hop::Broken(kind) => SteppingStone::Failed(Resolution::Broken {
                kind,
                element: port.clone(),
            }),
            Hop::Unknown => SteppingStone::Failed(Resolution::Unknown),
        }
    }

    /// The one link of a reference: the target the four attributes of `element` name in `scope`.
    ///
    /// A replaced element whose `comp:deletion` attribute is set has no reference to resolve here:
    /// the attribute replaces the inherited reference (the package's prose: "instead of using,
    /// e.g., portRef or idRef, the ReplacedElement instance sets deletion"), rule `comp-21005`
    /// checks the deletion it names, and rule `comp-21002` reports an element that sets both.
    fn hop(
        &self,
        element: &XmlElement,
        scope: usize,
        through_port: bool,
        traversed: &mut Vec<XmlElement>,
    ) -> Hop {
        let data = &self.collection.scopes[scope];
        if element.tag_name().as_str() == "replacedElement"
            && comp_attribute(element, "deletion").is_some()
        {
            return Hop::Unknown;
        }
        // An element that sets more than one of the four attributes names no single target: the
        // counting rule of its class (comp-20713, comp-20802, comp-20902, comp-21002, comp-21102)
        // reports the shape, and this resolver stays silent about which attribute it would have
        // followed (brief 3.5). The suite's comp-20901/comp-20902 documents are that shape.
        let set = ["portRef", "idRef", "unitRef", "metaIdRef"]
            .into_iter()
            .filter(|attribute| comp_attribute(element, attribute).is_some())
            .count();
        if set > 1 {
            return Hop::Unknown;
        }
        for (attribute, kind) in [
            ("portRef", BrokenKind::PortRef),
            ("idRef", BrokenKind::IdRef),
            ("unitRef", BrokenKind::UnitRef),
            ("metaIdRef", BrokenKind::MetaIdRef),
        ] {
            let Some(value) = comp_attribute(element, attribute) else {
                continue;
            };
            return match attribute {
                "portRef" => match named(data.port_elements.get(&value)) {
                    Named::None => Hop::Broken(kind),
                    Named::Ambiguous => Hop::Unknown,
                    Named::One(port) if !through_port => Hop::Found(port),
                    Named::One(port) => {
                        // The reference is to the object the port exposes: follow the port's own
                        // chain in the scope that holds it. A broken or unknown link of the
                        // port's chain is the port's own report - the walk resolves every port
                        // as a root - and this reference stays silent (brief 3.5). The port's
                        // chain is followed without resolving through another port: a port
                        // carries no comp:portRef (rule comp-20803 reports one that appears),
                        // and this is what keeps a document that writes one from recursing.
                        match self.resolve_chain(&port, scope, &mut Vec::new(), false, traversed) {
                            Resolution::Found { element, .. } => Hop::Found(element),
                            _ => Hop::Unknown,
                        }
                    }
                },
                "idRef" => match named(data.objects.get(&value)) {
                    Named::One(target) => Hop::Found(target),
                    Named::None => Hop::Broken(kind),
                    Named::Ambiguous => Hop::Unknown,
                },
                "unitRef" => match named(data.objects.get(&value)) {
                    // The rule names the UnitDefinition: an identifier that holds another class
                    // of object breaks it just the same.
                    Named::One(target)
                        if target.tag_name().as_str() == "unitDefinition"
                            && is_core_namespace(&target.namespace_url()) =>
                    {
                        Hop::Found(target)
                    }
                    Named::One(_) | Named::None => Hop::Broken(kind),
                    Named::Ambiguous => Hop::Unknown,
                },
                _ => match named(data.metaids.get(&value)) {
                    Named::One(target) => Hop::Found(target),
                    Named::None => Hop::Broken(kind),
                    Named::Ambiguous => Hop::Unknown,
                },
            };
        }
        // None of the four: the counting rules (comp-20712/20713 and their siblings per class)
        // report the shape, and there is nothing here to resolve.
        Hop::Unknown
    }

    /// The scope index of the model-shaped element `element` stands in, found by walking up its
    /// parents to the scope the collection walk opened for it.
    pub(crate) fn scope_of(&self, element: &XmlElement) -> Option<usize> {
        let mut current = Some(element.clone());
        while let Some(candidate) = current {
            if let Some(index) = self.scope_of_element.get(&candidate) {
                return Some(*index);
            }
            current = candidate.parent();
        }
        None
    }

    /// The submodel `element` stands in: a deletion lives in the `listOfDeletions` of one.
    fn ancestor_submodel(&self, element: &XmlElement) -> Option<XmlElement> {
        let mut current = element.parent();
        while let Some(candidate) = current {
            if candidate.tag_name().as_str() == "submodel"
                && is_package_namespace_of(&candidate.namespace_url(), NS_COMP.0)
            {
                return Some(candidate);
            }
            current = candidate.parent();
        }
        None
    }

    /// The scope the submodel `submodel` instantiates: the model-shaped scope whose identifier its
    /// `comp:modelRef` names. `None` when the model is not one of the document's scopes - an
    /// external model definition, which the crate never opens; a dangling reference, which
    /// `comp-20615` reports; or an identifier two models hold, which `comp-10302` reports.
    fn submodel_model_scope(&self, submodel: &XmlElement) -> Option<usize> {
        let model_ref = comp_attribute(submodel, "modelRef")?;
        self.scope_of_model.get(&model_ref).copied().flatten()
    }
}

/// One link of a reference chain: the target, the rule of a value that names nothing, or nothing
/// the resolver may establish.
enum Hop {
    /// The attribute names exactly one object of the resolution model.
    Found(XmlElement),
    /// The attribute names nothing, or - for `comp:unitRef` - an object that is not a
    /// UnitDefinition.
    Broken(BrokenKind),
    /// No attribute is set, or its value is ambiguous.
    Unknown,
}

/// What following a port through rule `comp-20705` established.
enum SteppingStone {
    /// The port's target is a submodel of the model `usize` names.
    Entered(usize),
    /// The port's target is an object a submodel may not be: rule `comp-20705` is the parent's
    /// report.
    Blocked,
    /// The port's own reference is broken or unknown: that report stands, and this resolution
    /// stops with it.
    Failed(Resolution),
}

/// The element a map value names, when exactly one element holds it. `None` is not one answer
/// but two: no element holds the value (a reference that names nothing), and several elements hold
/// it (an ambiguous identifier - the uniqueness rules report the duplicate, brief 3.5, and the
/// reference names no single object, brief 3.4). The caller tells the two apart.
enum Named {
    /// Exactly one element holds the value.
    One(XmlElement),
    /// No element holds the value.
    None,
    /// Several elements hold the value.
    Ambiguous,
}

fn named(elements: Option<&Vec<XmlElement>>) -> Named {
    match elements.map(Vec::as_slice) {
        Some([element]) => Named::One(element.clone()),
        Some(_) => Named::Ambiguous,
        None => Named::None,
    }
}

/// The `sBaseRef` child of `element`, in either spelling (`comp-20711` deprecates the second, and
/// the crate reads both).
fn sbase_ref_child(element: &XmlElement) -> Option<XmlElement> {
    element.child_elements().into_iter().find(|child| {
        (child.tag_name().as_str() == "sBaseRef" || child.tag_name().as_str() == "sbaseRef")
            && is_package_namespace_of(&child.namespace_url(), NS_COMP.0)
    })
}
