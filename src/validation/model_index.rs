//! The lookup tables a package pass needs about the model it is inside.
//!
//! Two package passes ask questions about the enclosing `<model>` and used to answer them from a
//! private index each (the distributions pass and the dynamic structures pass). The questions are
//! the same kind of question - does this name identify an object of the model, a `metaid`, a unit, a
//! parameter - and the walk that answers them is the same walk, so it lives here once.
//!
//! # The two identifier sets, and why there are two
//!
//! The index keeps the model's identifiers twice on purpose:
//!
//!  * [`ModelIndex::contains_core_id`] answers for an `id` written *without* a namespace, which is
//!    the question the distributions pass asks: a core attribute lives in no namespace and
//!    `distrib:id` is an identifier of its own, and the
//!    attribute reader matches a local name in any namespace, so a check that read the plain `id`
//!    name would count the package's own identifiers as core ones and report every one of them as
//!    a collision with itself (`distrib/validation/mod.rs`, rule `distrib-10301`);
//!  * [`ModelIndex::contains_sid`] answers for an `id` written in any namespace, the core one (which
//!    is no namespace at all) included, which is the
//!    question the dynamic structures pass asks: `groups-10301` says what the `SId` namespace of a
//!    model contains ("the values of the attributes `id` and `groups:id` ... plus any objects
//!    defined by any other package with `package:id` attributes defined as falling in the 'SId'
//!    namespace"), and the specification's own `dyn` example names a `groups:id`
//!    (`dyn/validation/mod.rs`, rule `dyn-20306`).
//!
//! A reader who is tempted to keep one set should read those two sentences first: merging them
//! changes one package's report or the other's, and neither is a mistake.
//!
//! # What is not in the index
//!
//! The walk starts below the `<model>` element, so the model's own `id` is in neither set (it names
//! the model, not an object of it). A `<localParameter>` is a parameter of a kinetic law, not of the
//! model, so it is not in the parameter map, and neither is an element named `parameter` in a
//! package namespace: the map holds the model's core-namespace parameters only, which is what rule
//! `dyn-20508` means by "an SBML parameter". The object map is a different question and carries it:
//! a local parameter is an object of the model's reactions' kinetic laws, and rules 10215 and
//! 10216 ask about it under its own class.
//!
//! The walk also leaves out the content of an `annotation` and of a `notes`
//! ([`XmlElement::is_free_form_payload`]). Those two subobjects hold XML of some other vocabulary,
//! so an element written there that *spells* itself like a parameter, a unit definition or an object
//! with an `id` is payload: reading it as a model object let it satisfy a reference of the model
//! (a false negative) or hide the object the reference really names (a false positive). The
//! element-identity questions - "is this the model", "is this a unit definition", "is this a core
//! parameter" - are all namespace-scoped for the same reason; the two *attribute-value* sets keep
//! their documented namespace-agnostic reading, because an identifier's namespace is the attribute's
//! and not the element's.
//!
//! The module is private: `pub(crate)` in a private `mod`, no re-export at the crate root, so it
//! adds no public path and the workspace rule about a single canonical location per item is not
//! disturbed by the move.
//!
//! # The object map, and the index of a validation call
//!
//! The math checks of rules 10214, 10215 and 10216 ask the same questions about the model their
//! formula is inside - which class is this identifier, what element carries it, is it constant -
//! and used to answer them by collecting every identifier list of the model for *every formula*
//! and searching those lists linearly, which made validation quadratic in the size of the model.
//! The index now answers those questions too, from one map built once per model:
//! [`ModelIndex::object`] gives the element, [`ModelIndex::classes_of`] and
//! [`ModelIndex::has_class`] the classes - an identifier can carry objects of more than one class,
//! and the checks ask whether *any* object of a class carries it, which is the reach the identifier
//! lists had - and the object's `constant` attribute as the document writes it (the default where
//! the specification gives one is the reading a check takes, not the index's business; the index
//! states what is written). The map is built from the typed lists of the model, so its reach is
//! exactly the reach of the identifier lists it replaces: an object whose `id` is missing or
//! malformed is left out of it, as the type check reports and no formula can name.
//!
//! The index of a model is built once per validation call, by the walk of that model
//! ([`register_for_walk`], called from `Model::validate_object`), and the math checks find it
//! through [`with_model_index_of`] rather than through a parameter: the object walk hands every
//! object the same four parameters and its trait signature is uniform across every implementation
//! of `SbmlValidable::validate_object`, while the three checks sit at the bottom of it. The
//! registration lives exactly as long as the walk of one model runs, so nothing is cached on a
//! document and a document edited between two calls is indexed again by the next one (task brief
//! 3.3). A check asked outside the walk - a unit test, or a caller of the future - gets an index
//! built for that call alone.
//!
//! The `rateOf` rules 10224 and 10225 ask two further questions of the model for every formula
//! that names a `rateOf` target: is the identifier a variable of an `assignmentRule`, or a `ci`
//! of an `algebraicRule`, and - for the constant question 10224 puts on the target and the
//! species-and-compartment question 10225 puts on it - what the first object of the relevant
//! class says. They used to rebuild both rule lists, and re-scan the compartments, parameters,
//! species and reactions, for every formula, which made Level 3 Version 2 validation (where
//! `rateOf` exists) quadratic in the number of rules. The index answers all of them from the
//! sets and maps built once in [`ModelIndex::of_model`], preserving the reach of the lists they
//! replace: an `assignmentRule` whose `variable` does not read as an `SId` is in neither, a `ci`
//! under a `rateOf` apply is not an algebraic-rule variable, and a missing or malformed
//! `constant` reads as constant for 10224, exactly as the per-formula scans read it.

#[cfg(test)]
use std::cell::Cell;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

use crate::constants::namespaces::is_core_namespace;
use crate::core::{AlgebraicRule, AssignmentRule, BaseUnit, Model, Rule, SBase, SId};
use crate::xml::{
    OptionalXmlChild, RequiredSbmlProperty, XmlElement, XmlProperty, XmlSupertype, XmlWrapper,
};

/// The class of an object of the model, as the object model names it.
///
/// The class is what the checks that ask the index about an identifier act on: rule 10215 admits
/// one set of classes, rule 10214 another, and the rules of the later stages ask the same
/// questions. A class the index does not name is not in the enum, and an identifier the index does
/// not hold answers [`ModelIndex::classes_of`] with `None`: a check that cannot establish the
/// fact it needs reports nothing (task brief 3.4).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum ObjectClass {
    /// A core `<species>` of the model.
    Species,
    /// A core `<compartment>` of the model.
    Compartment,
    /// A core `<parameter>` of the model.
    Parameter,
    /// A core `<reaction>` of the model.
    Reaction,
    /// A `<speciesReference>` of the reactants or the products of a reaction: the class rule
    /// 10215 admits. A `<modifierSpeciesReference>` is a class of its own and is *not* in the set
    /// rule 10215 admits, which is the reach the rule's checks have always had.
    SpeciesReference,
    /// A `<modifierSpeciesReference>` of a reaction.
    ModifierSpeciesReference,
    /// A `<localParameter>` of the kinetic law of a reaction.
    LocalParameter,
    /// A core `<functionDefinition>` of the model.
    FunctionDefinition,
    /// A core `<unitDefinition>` of the model.
    UnitDefinition,
}

/// An object of the model, found by its identifier.
#[derive(Debug, Clone)]
pub(crate) struct ModelObject {
    /// The element of the **first** object registered under the identifier.
    // Read by `ModelIndex::object`, which the reference rules of the later stages ask; the math
    // checks read the classes and the constant only.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) element: XmlElement,
    /// Every class the objects registered under the identifier have.
    ///
    /// An identifier can carry objects of more than one class - a `<speciesReference>` and a
    /// `<localParameter>` may share it, and rule 10301 reports the duplicate identifier of the
    /// same class - and the checks that ask by class ask whether **any** object of the class
    /// carries the identifier, which is the reach the identifier lists had: a set held the
    /// identifier once per list, not once per identifier. The set therefore holds one entry per
    /// class, and a check that acts on the class of *the* object of an identifier has to say
    /// which object it means; the first is the one [`ModelObject::element`] and
    /// [`ModelObject::constant`] name.
    pub(crate) classes: BTreeSet<ObjectClass>,
    /// The `constant` attribute of the **first** object, as the document writes it: `Some(true)`
    /// and `Some(false)` are the two spellings of the attribute (`"true"`/`"1"` and anything
    /// else), and `None` is an object whose element does not carry the attribute at all.
    ///
    /// The index states what is written and not what the specification concludes from it: the
    /// default of an absent attribute is class- and version-dependent (a compartment is constant
    /// by default, a species and a parameter are not), and a check that asks for the constant of
    /// an object applies the default of the rule it checks, or stays silent (task brief 3.4).
    /// A value that is not a boolean at all reads as not constant, as the parameter map of the
    /// package passes reads it: the object's own type check owns that value.
    pub(crate) constant: Option<bool>,
}

/// The two attributes of a species that rule 10225 reads, as checked reads of the first
/// `<species>` carrying the identifier: `Some(false)` for `hasOnlySubstanceUnits` and
/// `Some(id)` for `compartment` are the only readings the rule acts on, and a missing or
/// malformed attribute reads as `None`, which is the reading the per-formula scan of
/// `find_species` gave (the type check reports the attribute, and the rule stays silent).
#[derive(Debug, Clone)]
pub(crate) struct SpeciesInfo {
    /// The checked `hasOnlySubstanceUnits` attribute of the first species of the identifier.
    pub(crate) has_only_substance_units: Option<bool>,
    /// The checked `compartment` attribute of the first species of the identifier.
    pub(crate) compartment: Option<String>,
}

/// The identifiers, `metaid` values, unit definitions and parameters of the document's model.
///
/// Built once per package pass by [`ModelIndex::of`]; every question a package rule asks about the
/// model is answered from it.
pub(crate) struct ModelIndex {
    /// The value of every `id` attribute written *without* a namespace, and nothing else.
    ///
    /// An unprefixed attribute is in no namespace: the core attributes are not in the core
    /// namespace (`type_check.rs`, the allowed-attributes check), so the test is
    /// `key.namespace().is_none()` and not `is_core_namespace(..)`, which would collect nothing.
    core_ids: BTreeSet<String>,
    /// The value of every attribute whose local name is `id`, whatever namespace it is in.
    sids: BTreeSet<String>,
    /// The value of every attribute whose local name is `metaid`, whatever namespace it is in.
    meta_ids: BTreeSet<String>,
    /// The value of the unprefixed `id` of every `<unitDefinition>` element.
    unit_definitions: BTreeSet<String>,
    /// The `constant` attribute of every core-namespace `<parameter>` of the model, by the
    /// parameter's identifier: the unprefixed `id` when the element carries one, and the package
    /// identifier otherwise (a parameter an extension package extends, in any namespace).
    ///
    /// `None` is a parameter without the attribute, which the core's own required-attribute rule
    /// reports; the package's rule `dyn-20508` is about a parameter "which cannot be constant", and a
    /// parameter that does not say that it is constant is not reported under it.
    parameters: BTreeMap<String, Option<bool>>,
    /// The model's objects by their identifier: the element that carries it, its class, and its
    /// `constant` attribute as written.
    ///
    /// Built from the typed lists of the model, so an object whose `id` is missing or malformed is
    /// not in it (the type check reports the object, and no formula can name it); an identifier
    /// written twice - rule 10301's report - keeps the first element seen, which is the element a
    /// reader of the report is told about.
    objects: BTreeMap<String, ModelObject>,
    /// The identifiers of the model's compartments whose written `spatialDimensions` is 0, the
    /// set rules 10222 and 20806 read for every formula and initial assignment of the model
    /// ([`zero_dimensional_compartment_ids`](crate::core::validation::zero_dimensional_compartment_ids)).
    zero_dimensional_compartments: BTreeSet<String>,
    /// The `variable` of every `<assignmentRule>` of the model whose value reads as an `SId`,
    /// the set rules 10224, 10225 and 10306 ask about for every formula (and every event
    /// assignment list) that names one. Built once, from the typed rule list, so a check
    /// answers with a set lookup instead of rebuilding the list per formula.
    assignment_rule_variables: BTreeSet<String>,
    /// The `ci` values of every `<algebraicRule>` formula of the model that read as an `SId`,
    /// excluding a `ci` that is the argument of a `rateOf` call: such a `ci` names the rate of
    /// the symbol, not its value, so it does not determine the value of the symbol. The set
    /// rules 10224 and 10225 ask about.
    algebraic_rule_ci_variables: BTreeSet<String>,
    /// Whether a `rateOf` target is a constant quantity, by identifier, for rule 10224: the
    /// `constant` attribute of the first object of the precedence the per-formula scan used -
    /// compartments, then parameters, then species, then the reactants and products of the
    /// reactions in order - with a missing or malformed attribute reading as constant, and an
    /// identifier no object carries absent (which rule 10224 also reads as constant).
    rateof_target_constants: BTreeMap<String, bool>,
    /// The first `<species>` of each identifier, with the attributes rule 10225 reads.
    species_by_id: BTreeMap<String, SpeciesInfo>,
    /// The checked `constant` attribute of the first `<compartment>` of each identifier, for
    /// rule 10225: `Some(false)` is the only reading the rule acts on, and a missing or
    /// malformed attribute reads as `None`.
    compartment_constants: BTreeMap<String, Option<bool>>,
}

impl ModelIndex {
    /// Read the identifiers, the `metaid` values, the unit definitions and the parameters of the
    /// model the document root holds, if it holds one.
    ///
    /// The walk covers the whole subtree below the model, so a name that appears deep under a nested
    /// list is found; a document without a `<model>` yields an empty index rather than an error,
    /// because the rules that ask about it are about the model's content and a document without one
    /// is reported by the core.
    pub(crate) fn of(root: &XmlElement) -> ModelIndex {
        // `core_child` skips a stray `model` of another namespace, which would hide the real one.
        match root.core_child("model") {
            Some(model) => ModelIndex::of_model(&model),
            None => ModelIndex::empty(),
        }
    }

    /// Read everything the index holds about one model: the identifier sets and the maps of the
    /// package passes, and the object map of the math checks.
    ///
    /// `model` is the element of the model itself - a core `<model>` or a `<comp:modelDefinition>`,
    /// which is a model with identifiers of its own - and the walk starts below it, so the model's
    /// own `id` is in neither identifier set (it names the model, not an object of it).
    pub(crate) fn of_model(model: &XmlElement) -> ModelIndex {
        let mut result = ModelIndex {
            core_ids: BTreeSet::new(),
            sids: BTreeSet::new(),
            meta_ids: BTreeSet::new(),
            unit_definitions: BTreeSet::new(),
            parameters: BTreeMap::new(),
            objects: BTreeMap::new(),
            zero_dimensional_compartments:
                crate::core::validation::zero_dimensional_compartment_ids(&Model::from(
                    model.clone(),
                )),
            assignment_rule_variables: BTreeSet::new(),
            algebraic_rule_ci_variables: BTreeSet::new(),
            rateof_target_constants: BTreeMap::new(),
            species_by_id: BTreeMap::new(),
            compartment_constants: BTreeMap::new(),
        };
        // The walk leaves out the content of an `annotation` or a `notes`: a `parameter` written
        // there is payload, not a parameter of the model, and registering it would let it satisfy
        // (or shadow) a reference in the model proper.
        for element in model.recursive_child_elements_outside_payload() {
            let mut core_id = None;
            let mut package_id = None;
            for (key, value) in element.attributes() {
                match key.local_name_str() {
                    "id" => {
                        // Every attribute of that local name is an identifier of the object,
                        // whatever namespace it is in, so an element that carries both a core
                        // `id` and a package's identifier registers both in the SId set.
                        let id = value.as_str().to_string();
                        result.sids.insert(id.clone());
                        if key.namespace().is_none() {
                            core_id = Some(id);
                        } else {
                            package_id = Some(id);
                        }
                    }
                    "metaid" => {
                        result.meta_ids.insert(value.as_str().to_string());
                    }
                    _ => {}
                }
            }
            // A unit definition is a core-namespace element; a `unitDefinition` of some other
            // namespace is not one, and registering its id would let an unrelated element satisfy
            // a `distrib:units` reference (rule `distrib-20308`).
            if element.tag_name() == "unitDefinition" && is_core_namespace(&element.namespace_url())
            {
                if let Some(id) = core_id.clone() {
                    result.unit_definitions.insert(id);
                }
            }
            // A `localParameter` is a parameter of a kinetic law, not of the model, and a parameter
            // an extension package defines is not a core parameter either: rule `dyn-20508` asks for
            // an SBML parameter, so only a core-namespace `<parameter>` is recorded here. Its
            // identifier is the unprefixed `id` when the element carries one, and the package's
            // identifier otherwise (a parameter the Groups package extends, for example).
            if element.tag_name() == "parameter" && is_core_namespace(&element.namespace_url()) {
                if let Some(id) = core_id.clone().or(package_id.clone()) {
                    let constant = constant_attribute(&element);
                    result.parameters.insert(id, constant);
                }
            }
            if let Some(id) = core_id {
                result.core_ids.insert(id);
            }
        }
        // The object map is read through the typed lists of the model, so its reach is exactly the
        // reach of the identifier lists of the math checks: the lists filter by tag and namespace,
        // and an object whose `id` does not read is left out.
        let model = Model::from(model.clone());
        collect_objects(&model, &mut result.objects);
        collect_rule_variables(&model, &mut result);
        collect_rateof_lookups(&model, &mut result);
        result
    }

    /// The index of a document that holds no model: every set is empty.
    fn empty() -> ModelIndex {
        ModelIndex {
            core_ids: BTreeSet::new(),
            sids: BTreeSet::new(),
            meta_ids: BTreeSet::new(),
            unit_definitions: BTreeSet::new(),
            parameters: BTreeMap::new(),
            objects: BTreeMap::new(),
            zero_dimensional_compartments: BTreeSet::new(),
            assignment_rule_variables: BTreeSet::new(),
            algebraic_rule_ci_variables: BTreeSet::new(),
            rateof_target_constants: BTreeMap::new(),
            species_by_id: BTreeMap::new(),
            compartment_constants: BTreeMap::new(),
        }
    }

    /// The identifiers of the model's compartments whose written `spatialDimensions` is 0.
    pub(crate) fn zero_dimensional_compartments(&self) -> &BTreeSet<String> {
        &self.zero_dimensional_compartments
    }

    /// Whether `name` is the `id` of an object of the model, written without a namespace.
    ///
    /// The distributions pass asks this: a `distrib:id` is an identifier of its own, so a name the
    /// package defines must not count as a core identifier. The set is the *unprefixed* `id`, which
    /// is what a core attribute is - a core attribute lives in no namespace, not in the core
    /// namespace - and that is why the builder tests `namespace().is_none()`.
    pub(crate) fn contains_core_id(&self, name: &str) -> bool {
        self.core_ids.contains(name)
    }

    /// Whether `name` is the `id` of an object of the model, in any namespace.
    ///
    /// The dynamic structures pass asks this: the `SId` namespace of a model includes the
    /// identifiers extensions define, and the specification's own `dyn` example names a `groups:id`.
    pub(crate) fn contains_sid(&self, name: &str) -> bool {
        self.sids.contains(name)
    }

    /// Whether `name` is the identifier of one of the model's `<unitDefinition>` elements (base
    /// units excluded: the caller decides which base units its level admits).
    pub(crate) fn contains_unit_definition(&self, name: &str) -> bool {
        self.unit_definitions.contains(name)
    }

    /// Whether `name` is the `metaid` of an object of the model.
    pub(crate) fn contains_meta_id(&self, name: &str) -> bool {
        self.meta_ids.contains(name)
    }

    /// Whether `name` is a unit the model defines: a unit definition's identifier or a base unit.
    pub(crate) fn contains_unit(&self, name: &str) -> bool {
        self.unit_definitions.contains(name) || BaseUnit::from_str(name).is_ok()
    }

    /// The `constant` attribute of the model's parameter `name`, or `None` when the model has no
    /// parameter of that name.
    ///
    /// The inner `Option` is the absent attribute, which is a different answer from "not constant".
    /// A value that is not a boolean at all ("weird", say) reads as *not constant* here, because the
    /// reader matches the two spellings of `true` and nothing else: the parameter's own type check
    /// owns that value (core rule `20704` reports it, and the walk of a document that carries one
    /// reports the parameter as `not-validated`), so a rule that asks this index about the constant
    /// of such a parameter gets an answer that is one of its two legal meanings and never a
    /// half-parsed one.
    pub(crate) fn parameter_constant(&self, name: &str) -> Option<&Option<bool>> {
        self.parameters.get(name)
    }

    /// The object of the model that `name` identifies, or `None` when the model holds no object of
    /// that identifier.
    ///
    /// The map is built from the typed lists of the model, so an object whose `id` is missing or
    /// malformed is not in it: the type check reports the object, and no formula can name it. An
    /// identifier written by objects of more than one class keeps the first object's element and
    /// constant, and every class in its class set; rule 10301 reports the duplicate identifier of
    /// one class.
    // The math checks ask the classes and the constant; the element itself is what the reference
    // rules of the later stages ask, so the method stays here, unused until they land.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn object(&self, name: &str) -> Option<&ModelObject> {
        self.objects.get(name)
    }

    /// The classes of the objects of the model that `name` identifies, or `None` when the model
    /// holds no object of that identifier.
    pub(crate) fn classes_of(&self, name: &str) -> Option<&BTreeSet<ObjectClass>> {
        self.objects.get(name).map(|object| &object.classes)
    }

    /// Whether the model holds an object of the class `class` under the identifier `name`.
    ///
    /// This is the question the math checks ask, and the reason it is asked per class and not per
    /// identifier: an identifier can carry objects of more than one class, and the reach of the
    /// checks is "an object of this class carries the identifier", which is what the identifier
    /// lists they read before answered.
    pub(crate) fn has_class(&self, name: &str, class: ObjectClass) -> bool {
        self.classes_of(name)
            .is_some_and(|classes| classes.contains(&class))
    }

    /// The `constant` attribute of the first object of the model that `name` identifies, as the
    /// document writes it: the outer `None` is an object the model does not hold, the inner `None`
    /// an object whose element carries no `constant` attribute.
    ///
    /// The default of an absent attribute is class- and version-dependent; a check that asks for
    /// the constant of an object applies the default of the rule it checks, or stays silent (task
    /// brief 3.4). Under an identifier carried by objects of more than one class the first
    /// object's attribute is the one stated; a check that needs the constant of a class asks
    /// [`ModelIndex::has_class`] for the object it means, or stays silent.
    // The constant-target rules of the later stages ask this; the math checks do not yet.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn object_constant(&self, name: &str) -> Option<Option<bool>> {
        self.objects.get(name).map(|object| object.constant)
    }

    /// Whether `name` is the `variable` of an `<assignmentRule>` of the model.
    pub(crate) fn contains_assignment_rule_variable(&self, name: &str) -> bool {
        self.assignment_rule_variables.contains(name)
    }

    /// Whether `name` is a `ci` of an `<algebraicRule>` formula of the model, other than the
    /// argument of a `rateOf` call.
    pub(crate) fn contains_algebraic_rule_ci_variable(&self, name: &str) -> bool {
        self.algebraic_rule_ci_variables.contains(name)
    }

    /// Whether the `rateOf` target `name` is a constant quantity: the `constant` reading of
    /// the first object of the precedence rule 10224 used, or `true` when no object of the
    /// model carries the identifier - the reading the per-formula scan gave for a target it
    /// did not find.
    pub(crate) fn is_rateof_target_constant(&self, name: &str) -> bool {
        self.rateof_target_constants
            .get(name)
            .copied()
            .unwrap_or(true)
    }

    /// The first `<species>` of the identifier `name`, with the attributes rule 10225 reads,
    /// or `None` when the model holds no species of that identifier.
    pub(crate) fn species_by_id(&self, name: &str) -> Option<&SpeciesInfo> {
        self.species_by_id.get(name)
    }

    /// The checked `constant` attribute of the first `<compartment>` of the identifier `name`:
    /// the outer `None` is a compartment the model does not hold, the inner `None` a
    /// compartment whose attribute is missing or malformed.
    pub(crate) fn compartment_constant(&self, name: &str) -> Option<Option<bool>> {
        self.compartment_constants.get(name).copied()
    }
}

/// The `constant` attribute of `element` as written: `Some(true)` and `Some(false)` are the two
/// readings of the attribute (`"true"`/`"1"` and anything else), `None` an element that carries no
/// unprefixed `constant` attribute.
///
/// A value that is not a boolean at all reads as *not constant*: the element's own type check owns
/// that value, and a rule that asks this question gets an answer that is one of the attribute's two
/// legal meanings and never a half-parsed one.
fn constant_attribute(element: &XmlElement) -> Option<bool> {
    element
        .attributes()
        .into_iter()
        .find_map(|(key, value)| {
            (key.local_name_str() == "constant" && key.namespace().is_none())
                .then(|| value.as_str().to_string())
        })
        .map(|it| matches!(it.as_str(), "true" | "1"))
}

/// Register one object of the model in the object map, by the identifier its element carries.
///
/// An object whose `id` is missing or malformed is left out, exactly as the identifier lists of the
/// math checks left it out: the type check reports the object, and no formula can name it. An
/// identifier written by objects of more than one class keeps the first object's element and
/// constant, and every class in its class set.
fn add_object<T: SBase>(objects: &mut BTreeMap<String, ModelObject>, item: &T, class: ObjectClass) {
    add_object_element(objects, item.xml_element(), class);
}

/// [`add_object`] for a raw element: the Level 2 kinetic law states its local parameters as
/// `<parameter>` children of `<listOfParameters>`, an element shape no typed wrapper of the
/// crate carries, and the object map has to know it by its identifier like every other object.
fn add_object_element(
    objects: &mut BTreeMap<String, ModelObject>,
    element: &XmlElement,
    class: ObjectClass,
) {
    let Some(id) = element
        .get_attribute("id")
        .and_then(|value| crate::core::SId::try_from(value.as_str()).ok())
    else {
        return;
    };
    let key = id.as_str().to_string();
    if let Some(existing) = objects.get_mut(&key) {
        existing.classes.insert(class);
        return;
    }
    let element = element.clone();
    let constant = constant_attribute(&element);
    let mut classes = BTreeSet::new();
    classes.insert(class);
    objects.insert(
        key,
        ModelObject {
            element,
            classes,
            constant,
        },
    );
}

/// Collect the model's objects into the object map, through the typed lists of the model.
///
/// The lists are the ones the identifier lists of the math checks read, so the reach of the map is
/// their reach: the reactants and the products of a reaction, and not its modifiers, are the
/// `SpeciesReference`s of rule 10215, and a `<modifierSpeciesReference>` is the class of its own.
fn collect_objects(model: &Model, objects: &mut BTreeMap<String, ModelObject>) {
    if let Some(list) = model.species().get() {
        for species in list.iter() {
            add_object(objects, &species, ObjectClass::Species);
        }
    }
    if let Some(list) = model.compartments().get() {
        for compartment in list.iter() {
            add_object(objects, &compartment, ObjectClass::Compartment);
        }
    }
    if let Some(list) = model.parameters().get() {
        for parameter in list.iter() {
            add_object(objects, &parameter, ObjectClass::Parameter);
        }
    }
    if let Some(list) = model.function_definitions().get() {
        for definition in list.iter() {
            add_object(objects, &definition, ObjectClass::FunctionDefinition);
        }
    }
    if let Some(list) = model.unit_definitions().get() {
        for unit in list.iter() {
            add_object(objects, &unit, ObjectClass::UnitDefinition);
        }
    }
    if let Some(list) = model.reactions().get() {
        for reaction in list.iter() {
            add_object(objects, &reaction, ObjectClass::Reaction);
            if let Some(list) = reaction.reactants().get() {
                for reference in list.iter() {
                    add_object(objects, &reference, ObjectClass::SpeciesReference);
                }
            }
            if let Some(list) = reaction.products().get() {
                for reference in list.iter() {
                    add_object(objects, &reference, ObjectClass::SpeciesReference);
                }
            }
            if let Some(list) = reaction.modifiers().get() {
                for reference in list.iter() {
                    add_object(objects, &reference, ObjectClass::ModifierSpeciesReference);
                }
            }
            if let Some(law) = reaction.kinetic_law().get() {
                // The elements, not the typed list: Level 2 states the local parameters of a
                // kinetic law as `<parameter>` children of `<listOfParameters>`, which the
                // Level 3-bound typed view hands out as none.
                for parameter in law.local_parameter_elements() {
                    add_object_element(objects, &parameter, ObjectClass::LocalParameter);
                }
            }
        }
    }
}

/// The `definitionURL` of the `rateOf` csymbol, the same URL the math checks recognize a
/// `rateOf` call by: a `ci` under such an `<apply>` is the rate of the symbol, not a value
/// of it, so it is not an algebraic-rule variable.
const RATE_OF_DEFINITION_URL: &str = "http://www.sbml.org/sbml/symbols/rateOf";

/// Collect the rule variables rules 10224, 10225 and 10306 ask about, in one pass over the
/// model's rule list.
///
/// The reach is the reach of the lists the checks rebuilt per formula: an `<assignmentRule>`
/// whose `variable` does not read as an `SId` contributes nothing, and an `<algebraicRule>`
/// contributes every `ci` of its formula that reads as an `SId`, except a `ci` whose parent
/// is a `rateOf` `<apply>`. A rule of another kind, and an algebraic rule without a formula,
/// contribute nothing.
fn collect_rule_variables(model: &Model, index: &mut ModelIndex) {
    let Some(rules) = model.rules().get() else {
        return;
    };
    for rule in rules.iter() {
        if let Some(rule) = rule.try_downcast::<AssignmentRule>() {
            if let Some(variable) = XmlProperty::get_checked(&rule.variable()).ok().flatten() {
                index
                    .assignment_rule_variables
                    .insert(variable.as_str().to_string());
            }
        }
        if let Some(rule) = rule.try_downcast::<AlgebraicRule>() {
            let Some(math) = rule.math().get() else {
                continue;
            };
            for child in math.xml_element().recursive_child_elements() {
                if child.tag_name() != "ci" {
                    continue;
                }
                // A `ci` with no parent, or under a `rateOf` `<apply>`, is not a value
                // determined by the algebraic rule: the first reading is the shape the
                // recursive walk never produces, the second is the exclusion the rule
                // lists always made.
                let Some(parent) = child.parent() else {
                    continue;
                };
                let is_rate_of_argument = parent.tag_name() == "apply"
                    && parent
                        .get_child_at(0)
                        .map(|first| {
                            first
                                .get_attribute("definitionURL")
                                .is_some_and(|url| url == RATE_OF_DEFINITION_URL)
                        })
                        .unwrap_or(false);
                if is_rate_of_argument {
                    continue;
                }
                if let Ok(id) = SId::try_from(child.interpreted_text()) {
                    index
                        .algebraic_rule_ci_variables
                        .insert(id.as_str().to_string());
                }
            }
        }
    }
}

/// Record the `constant` reading of each item of one class for rule 10224, first object
/// of an identifier winning, in the order the classes are collected.
///
/// A missing or malformed `constant` reads as constant, and an item whose `id` does not
/// read is left out: both are the readings the per-formula scan of
/// `is_rateof_target_constant` gave.
fn record_rateof_target_constant<T: SBase>(
    items: impl Iterator<Item = T>,
    constants: &mut BTreeMap<String, bool>,
    constant: impl Fn(&T) -> RequiredSbmlProperty<'_, bool>,
) {
    for item in items {
        let Some(id) = XmlProperty::get_checked(&item.id()).ok().flatten() else {
            continue;
        };
        let key = id.as_str().to_string();
        if constants.contains_key(&key) {
            continue;
        }
        constants.insert(
            key,
            XmlProperty::get_checked(&constant(&item))
                .ok()
                .flatten()
                .unwrap_or(true),
        );
    }
}

/// Collect the lookups rules 10224 and 10225 put on a `rateOf` target: whether the target
/// is constant, the first species of an identifier, and the `constant` of the first
/// compartment of an identifier.
///
/// The constant map keeps the precedence of the per-formula scan - compartments, then
/// parameters, then species, then the reactants and products of the reactions in order -
/// because an identifier can be carried by objects of more than one class and the scan
/// stopped at the first class that carried it.
fn collect_rateof_lookups(model: &Model, index: &mut ModelIndex) {
    if let Some(list) = model.compartments().get() {
        record_rateof_target_constant(list.iter(), &mut index.rateof_target_constants, |item| {
            item.constant()
        });
        for compartment in list.iter() {
            let Some(id) = XmlProperty::get_checked(&compartment.id()).ok().flatten() else {
                continue;
            };
            index
                .compartment_constants
                .entry(id.as_str().to_string())
                .or_insert_with(|| {
                    XmlProperty::get_checked(&compartment.constant())
                        .ok()
                        .flatten()
                });
        }
    }
    if let Some(list) = model.parameters().get() {
        record_rateof_target_constant(list.iter(), &mut index.rateof_target_constants, |item| {
            item.constant()
        });
    }
    if let Some(list) = model.species().get() {
        record_rateof_target_constant(list.iter(), &mut index.rateof_target_constants, |item| {
            item.constant()
        });
        for species in list.iter() {
            let Some(id) = XmlProperty::get_checked(&species.id()).ok().flatten() else {
                continue;
            };
            index
                .species_by_id
                .entry(id.as_str().to_string())
                .or_insert_with(|| SpeciesInfo {
                    has_only_substance_units: XmlProperty::get_checked(
                        &species.has_only_substance_units(),
                    )
                    .ok()
                    .flatten(),
                    compartment: XmlProperty::get_checked(&species.compartment())
                        .ok()
                        .flatten()
                        .map(|id| id.as_str().to_string()),
                });
        }
    }
    if let Some(reactions) = model.reactions().get() {
        for reaction in reactions.iter() {
            if let Some(list) = reaction.reactants().get() {
                record_rateof_target_constant(
                    list.iter(),
                    &mut index.rateof_target_constants,
                    |item| item.constant(),
                );
            }
            if let Some(list) = reaction.products().get() {
                record_rateof_target_constant(
                    list.iter(),
                    &mut index.rateof_target_constants,
                    |item| item.constant(),
                );
            }
        }
    }
}

// The indices the validation walk holds open, one per model it is inside, innermost last.
//
// The index of a model lives exactly as long as the walk of that model runs: `Registration`
// removes it when the walk returns, however it returns, so no index outlives a validation call and
// nothing is cached on a document (task brief 3.3): a document edited between two calls is
// indexed again by the next one.
//
// Each index is held behind an `Rc` so that a lookup can take its own handle and release the
// borrow of the stack before it runs the caller's check: a check that registered another model
// while a lookup still held the borrow would panic.
thread_local! {
    static OPEN: RefCell<Vec<(XmlElement, std::rc::Rc<ModelIndex>)>> =
        const { RefCell::new(Vec::new()) };
    /// The number of indices this thread has built; a test observation of the work-skipping
    /// guarantee, never read by the library itself.
    #[cfg(test)]
    static CONSTRUCTIONS: Cell<usize> = const { Cell::new(0) };
}

/// A registered index of one model: the walk of that model holds it, and dropping the guard
/// removes the registration when the walk returns.
///
/// The guard removes the entry it pushed, found by the identity of its index, not the top of the
/// stack: the walks drop their guards innermost first today, but a guard that outlived another
/// would otherwise remove the wrong index and leave a stale one behind.
#[must_use = "the registration ends when the guard drops; bind it for the duration of the walk"]
pub(crate) struct Registration {
    index: std::rc::Rc<ModelIndex>,
}

impl Drop for Registration {
    fn drop(&mut self) {
        OPEN.with(|open| {
            let mut open = open.borrow_mut();
            if let Some(position) = open
                .iter()
                .rposition(|(_, index)| std::rc::Rc::ptr_eq(index, &self.index))
            {
                open.remove(position);
            }
        });
    }
}

/// Build the index of `model` and register it for the walk that is running.
///
/// `Model::validate_object` calls this for every model and every model definition it enters, so
/// the index of a model is built once per validation call and the math checks of the rules that
/// ask it ([`with_model_index_of`]) find it without the walk carrying it as a parameter.
pub(crate) fn register_for_walk(model: &XmlElement) -> Registration {
    #[cfg(test)]
    CONSTRUCTIONS.with(|count| count.set(count.get() + 1));
    let index = std::rc::Rc::new(ModelIndex::of_model(model));
    OPEN.with(|open| {
        open.borrow_mut()
            .push((model.clone(), std::rc::Rc::clone(&index)))
    });
    Registration { index }
}

/// The number of indices this thread has built so far (test observation only).
#[cfg(test)]
pub(crate) fn index_constructions() -> usize {
    CONSTRUCTIONS.with(|count| count.get())
}

/// Whether the walk holds any registered index (test observation only).
#[cfg(test)]
pub(crate) fn open_registrations() -> usize {
    OPEN.with(|open| open.borrow().len())
}

/// Call `f` with the index of the model that `element` is inside.
///
/// The index is the one the walk registered for that model ([`register_for_walk`]); a check asked
/// outside the walk - a unit test, or a caller of the future - gets an index built for that call
/// alone, which is the same answer at the same cost the checks paid before the index existed.
///
/// The enclosing model is found exactly as the math checks used to find it themselves
/// ([`Model::for_child_element`]), so a formula of a `<comp:modelDefinition>` gets the index of
/// the definition and not of the document's model, which is the scope rule 10215 reads.
pub(crate) fn with_model_index_of<T>(element: &XmlElement, f: impl FnOnce(&ModelIndex) -> T) -> T {
    let model = Model::for_child_element(element).unwrap();
    let model_element = model.xml_element();
    // The borrow of the stack ends before `f` runs, on both paths, so a check inside `f` may
    // register or look up an index of its own.
    let registered = OPEN.with(|open| {
        open.borrow()
            .iter()
            .rev()
            .find(|(registered, _)| registered == model_element)
            .map(|(_, index)| std::rc::Rc::clone(index))
    });
    match registered {
        Some(index) => f(&index),
        None => {
            // A fallback index is a construction too: the counter observes every index built on
            // this thread, registered or not.
            #[cfg(test)]
            CONSTRUCTIONS.with(|count| count.set(count.get() + 1));
            f(&ModelIndex::of_model(model_element))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ModelIndex, ObjectClass};
    use crate::Sbml;

    /// The index of the first model of `document`.
    fn index_of(document: &str) -> ModelIndex {
        let sbml = Sbml::read_str(document).expect("the document is well-formed XML");
        ModelIndex::of(sbml.root())
    }

    /// A Level 3 Version 1 document whose model carries `body`.
    fn document(body: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
               <sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                     xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1"
                     level="3" version="1">
                 <model id="the_model">
                   <listOfCompartments>
                     <compartment id="c" size="1" constant="true"/>
                   </listOfCompartments>
                   <listOfUnitDefinitions>
                     <unitDefinition id="per_second"/>
                   </listOfUnitDefinitions>
                   {body}
                 </model>
               </sbml>"#
        )
    }

    /// The two identifier sets answer different questions, and the difference is visible on a
    /// package identifier: the core set takes the unprefixed `id` only, the `SId` set takes the
    /// local name in any namespace. This is the precedence `distrib-10301` protects.
    #[test]
    fn the_core_and_sid_sets_differ_on_a_package_identifier() {
        let index = index_of(&document(
            r#"<listOfParameters>
                 <parameter id="plain" constant="true"/>
                 <parameter groups:id="by_package" groups:kind="partOf" constant="true"/>
               </listOfParameters>"#,
        ));
        assert!(index.contains_core_id("plain"));
        assert!(index.contains_sid("plain"));
        assert!(
            !index.contains_core_id("by_package"),
            "a `groups:id` is not a core identifier"
        );
        assert!(
            index.contains_sid("by_package"),
            "a `groups:id` is in the SId namespace of the model"
        );
    }

    /// The walk starts below the model, so the model's own `id` names the model and not an object
    /// of it. This is the precedence both passes rely on.
    #[test]
    fn the_model_identifier_is_not_an_identifier_of_the_model() {
        let index = index_of(&document("<listOfParameters/>"));
        assert!(!index.contains_core_id("the_model"));
        assert!(!index.contains_sid("the_model"));
    }

    /// Only the model's core-namespace parameters are in the parameter map: a `localParameter`
    /// belongs to a kinetic law, and an element a package namespace owns is not an SBML parameter.
    /// The second case is written with a package-namespaced element of that name even though no
    /// package defines one, because the index is a name-based walk and the rule under test is the
    /// element's namespace.
    #[test]
    fn only_core_parameters_are_parameters_of_the_model() {
        let index = index_of(&document(
            r#"<listOfReactions>
                 <reaction id="r" reversible="false">
                   <listOfReactants/>
                   <listOfProducts/>
                   <kineticLaw>
                     <math xmlns="http://www.w3.org/1998/Math/MathML">
                       <cn> 1 </cn>
                     </math>
                     <listOfLocalParameters>
                       <localParameter id="local" value="1"/>
                     </listOfLocalParameters>
                   </kineticLaw>
                 </reaction>
               </listOfReactions>
               <groups:parameter groups:id="by_package"/>"#,
        ));
        assert!(
            index.parameter_constant("local").is_none(),
            "a local parameter is not a parameter of the model"
        );
        assert!(
            index.parameter_constant("by_package").is_none(),
            "a package-namespaced parameter is not an SBML parameter"
        );
    }

    /// The parameter map is keyed by the parameter's identifier - the unprefixed `id` when the
    /// element carries one, the package identifier otherwise - and `constant="1"` counts as true
    /// while an absent attribute is `None`. This is the precedence `dyn-20508` protects: "a
    /// parameter which cannot be constant" is not "a parameter that does not say it is constant".
    #[test]
    fn the_parameter_map_records_the_constant_attribute() {
        let index = index_of(&document(
            r#"<listOfParameters>
                 <parameter id="one" constant="1"/>
                 <parameter id="no" constant="false"/>
                 <parameter id="absent"/>
                 <parameter groups:id="by_package" constant="true"/>
               </listOfParameters>"#,
        ));
        assert_eq!(index.parameter_constant("one"), Some(&Some(true)));
        assert_eq!(index.parameter_constant("no"), Some(&Some(false)));
        assert_eq!(index.parameter_constant("absent"), Some(&None));
        assert_eq!(index.parameter_constant("by_package"), Some(&Some(true)));
    }

    /// The units a model defines are its unit definitions plus the base units, which is what the
    /// distributions pass asks when a `distrib:units` names a unit.
    #[test]
    fn the_unit_set_falls_back_to_the_base_units() {
        let index = index_of(&document("<listOfParameters/>"));
        assert!(index.contains_unit("per_second"), "a unit definition");
        assert!(index.contains_unit("second"), "a base unit");
        assert!(!index.contains_unit("no_such_unit"));
    }

    /// The `metaid` set holds every `metaid` of the subtree, which is what the dynamic structures
    /// pass asks when a `dyn:metaIdRef` names one.
    #[test]
    fn the_metaid_set_holds_every_metaid() {
        let index = index_of(&document(
            r#"<listOfParameters>
                 <parameter id="p" constant="true" metaid="m1"/>
               </listOfParameters>"#,
        ));
        assert!(index.contains_meta_id("m1"));
        assert!(!index.contains_meta_id("m2"));
    }

    /// The walk covers the whole subtree, so a name that appears only deep under a nested list is
    /// found; a builder that stopped at the model's children would pass every test above but this
    /// one.
    #[test]
    fn a_name_deep_in_the_subtree_is_found() {
        let index = index_of(&document(
            r#"<listOfReactions>
                 <reaction id="r" reversible="false">
                   <listOfReactants/>
                   <listOfProducts/>
                   <kineticLaw metaid="deep_metaid">
                     <math xmlns="http://www.w3.org/1998/Math/MathML">
                       <cn> 1 </cn>
                     </math>
                     <listOfLocalParameters>
                       <localParameter id="deep_local" value="1"/>
                     </listOfLocalParameters>
                   </kineticLaw>
                 </reaction>
               </listOfReactions>"#,
        ));
        assert!(index.contains_meta_id("deep_metaid"));
        assert!(index.contains_sid("deep_local"));
    }

    /// An element that carries both a core `id` and a package's identifier registers both in the
    /// SId set - the set is "every attribute whose local name is `id`", not "the last one the
    /// attribute walk saw" - while the core set keeps the unprefixed half only. The parameter map
    /// of such an element is keyed by its core identifier, which is the one an SBML parameter
    /// carries.
    #[test]
    fn an_element_with_two_identifiers_registers_both() {
        let index = index_of(&document(
            r#"<listOfParameters>
                 <parameter id="plain" groups:id="by_package" constant="true"/>
               </listOfParameters>"#,
        ));
        assert!(index.contains_sid("plain"));
        assert!(index.contains_sid("by_package"));
        assert!(index.contains_core_id("plain"));
        assert!(
            !index.contains_core_id("by_package"),
            "a `groups:id` is not a core identifier"
        );
        assert_eq!(index.parameter_constant("plain"), Some(&Some(true)));
    }

    /// The index reads the model of the document, not a foreign element that spells its tag the
    /// same way: a stray `<foo:model>` before the real `<model>` is the type check's report (core
    /// rule 10102), and it does not shadow the model whose content the index is about. The
    /// groups, multi and arrays passes read their model through the same `core_child` lookup.
    #[test]
    fn a_foreign_element_spelled_like_a_model_does_not_shadow_the_model() {
        let index = index_of(
            r#"<?xml version="1.0" encoding="UTF-8"?>
               <sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                     xmlns:foo="http://anything"
                     level="3" version="1">
                 <foo:model/>
                 <model id="the_model">
                   <listOfParameters>
                     <parameter id="shadowed" constant="true"/>
                   </listOfParameters>
                 </model>
               </sbml>"#,
        );
        assert!(
            index.contains_sid("shadowed"),
            "the real model's identifiers are the index's business, not the stray element's"
        );
        assert!(
            !index.contains_core_id("the_model"),
            "the model's own id names the model, not an object of it, stray element or not"
        );
    }

    /// The object map answers the three questions the math checks ask - the element, the classes,
    /// and the `constant` attribute as the document writes it - for one object of every class the
    /// checks read, and the classes stay apart: a modifier reference is not a species reference,
    /// which is the reach rule 10215 has always had.
    #[test]
    fn the_object_map_answers_element_class_and_constant() {
        let index = index_of(&document(
            r#"<listOfSpecies>
                 <species id="s" compartment="c" hasOnlySubstanceUnits="false"
                          boundaryCondition="false" constant="false"/>
               </listOfSpecies>
               <listOfParameters>
                 <parameter id="one" constant="1"/>
                 <parameter id="absent"/>
               </listOfParameters>
               <listOfReactions>
                 <reaction id="r" reversible="false">
                   <listOfReactants>
                     <speciesReference id="sr" species="s" constant="true"/>
                   </listOfReactants>
                   <listOfProducts/>
                   <listOfModifiers>
                     <modifierSpeciesReference species="s"/>
                   </listOfModifiers>
                   <kineticLaw>
                     <math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math>
                     <listOfLocalParameters>
                       <localParameter id="lp" value="1"/>
                     </listOfLocalParameters>
                   </kineticLaw>
                 </reaction>
               </listOfReactions>"#,
        ));
        assert!(index.has_class("s", ObjectClass::Species));
        assert!(index.has_class("c", ObjectClass::Compartment));
        assert!(index.has_class("one", ObjectClass::Parameter));
        assert!(index.has_class("r", ObjectClass::Reaction));
        assert!(index.has_class("sr", ObjectClass::SpeciesReference));
        assert!(index.has_class("lp", ObjectClass::LocalParameter));
        assert!(index.has_class("per_second", ObjectClass::UnitDefinition));
        // The `constant` attribute as written: `"1"` counts as true, an absent attribute is `None`,
        // and an object the model does not hold is the outer `None`.
        assert_eq!(index.object_constant("s"), Some(Some(false)));
        assert_eq!(index.object_constant("one"), Some(Some(true)));
        assert_eq!(index.object_constant("absent"), Some(None));
        assert_eq!(index.object_constant("no_such_object"), None);
        // The element is the one that carries the identifier.
        let object = index.object("s").expect("the model holds the species");
        assert_eq!(object.element.tag_name(), "species");
        assert!(object.classes.contains(&ObjectClass::Species));
    }

    /// The classes stay apart: a `<modifierSpeciesReference>` is a class of its own and is not a
    /// `<speciesReference>`, which is the reach rule 10215 has always had - the identifier lists
    /// it read carried the reactants' and the products' references only.
    #[test]
    fn a_modifier_reference_is_not_a_species_reference() {
        let index = index_of(&document(
            r#"<listOfReactions>
                 <reaction id="r" reversible="false">
                   <listOfReactants/>
                   <listOfProducts/>
                   <listOfModifiers>
                     <modifierSpeciesReference id="m" species="s"/>
                   </listOfModifiers>
                   <kineticLaw>
                     <math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math>
                   </kineticLaw>
                 </reaction>
               </listOfReactions>"#,
        ));
        assert!(index.has_class("m", ObjectClass::ModifierSpeciesReference));
        assert!(!index.has_class("m", ObjectClass::SpeciesReference));
    }

    /// An identifier can carry objects of more than one class: a `<speciesReference>` and a
    /// `<localParameter>` may share it (the suite's `10216-pass-00-09` document does), and the
    /// reach of the math checks is that *an* object of a class carries the identifier, which is
    /// what the identifier lists they read before answered. The class set holds both, and the
    /// element and the constant are the first object's.
    #[test]
    fn an_identifier_of_two_classes_answers_for_both() {
        let index = index_of(&document(
            r#"<listOfReactions>
                 <reaction id="r" reversible="false">
                   <listOfReactants>
                     <speciesReference id="S1_stoich" species="s" constant="true"/>
                   </listOfReactants>
                   <listOfProducts/>
                   <kineticLaw>
                     <math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math>
                     <listOfLocalParameters>
                       <localParameter id="S1_stoich" value="0.01"/>
                     </listOfLocalParameters>
                   </kineticLaw>
                 </reaction>
               </listOfReactions>"#,
        ));
        assert!(index.has_class("S1_stoich", ObjectClass::SpeciesReference));
        assert!(index.has_class("S1_stoich", ObjectClass::LocalParameter));
        let classes = index
            .classes_of("S1_stoich")
            .expect("the model holds the identifier");
        assert_eq!(classes.len(), 2);
        // The reactants' reference is registered before the kinetic law's local parameter, so it
        // is the first object, and the constant is its attribute.
        let object = index
            .object("S1_stoich")
            .expect("the model holds the identifier");
        assert_eq!(object.element.tag_name(), "speciesReference");
        assert_eq!(object.constant, Some(true));
    }

    /// The object map is read through the typed lists, so an object whose `id` is missing or
    /// malformed is not in it - the type check reports the object, and no formula can name it -
    /// while the identifier sets keep their documented namespace-agnostic reading.
    #[test]
    fn an_object_with_a_malformed_identifier_is_not_in_the_object_map() {
        let index = index_of(&document(
            r#"<listOfParameters>
                 <parameter id="1 bad" constant="true"/>
                 <parameter id="good" constant="true"/>
               </listOfParameters>"#,
        ));
        assert!(!index.has_class("1 bad", ObjectClass::Parameter));
        assert!(index.has_class("good", ObjectClass::Parameter));
        // The identifier sets are the sets the package passes ask, and they read the attribute
        // value, not the typed identifier: the malformed `id` is in them.
        assert!(index.contains_sid("1 bad"));
        assert!(index.contains_core_id("1 bad"));
    }

    /// The rule variables the `rateOf` rules ask about are collected once, from the typed
    /// rule list: an `assignmentRule` contributes its `variable` when it reads as an `SId`,
    /// an `algebraicRule` contributes every `ci` of its formula except the argument of a
    /// `rateOf` call, and a `rateRule` contributes neither.
    #[test]
    fn the_rule_variables_exclude_rate_of_arguments_and_malformed_identifiers() {
        let index = index_of(&document(
            r#"<listOfParameters>
                 <parameter id="p" constant="false"/>
                 <parameter id="q" constant="false"/>
                 <parameter id="r" constant="false"/>
               </listOfParameters>
               <listOfRules>
                 <assignmentRule variable="p">
                   <math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math>
                 </assignmentRule>
                 <assignmentRule variable="1 bad">
                   <math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math>
                 </assignmentRule>
                 <rateRule variable="q">
                   <math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math>
                 </rateRule>
                 <algebraicRule>
                   <math xmlns="http://www.w3.org/1998/Math/MathML">
                     <apply><plus/><ci>q</ci>
                       <apply>
                         <csymbol definitionURL="http://www.sbml.org/sbml/symbols/rateOf">r</csymbol>
                         <ci>r</ci>
                       </apply>
                     </apply>
                   </math>
                 </algebraicRule>
                 <algebraicRule>
                   <math xmlns="http://www.w3.org/1998/Math/MathML"><ci>1 bad</ci></math>
                 </algebraicRule>
               </listOfRules>"#,
        ));
        assert!(index.contains_assignment_rule_variable("p"));
        assert!(
            !index.contains_assignment_rule_variable("q"),
            "a rateRule variable is not an assignment-rule variable"
        );
        assert!(
            !index.contains_assignment_rule_variable("1 bad"),
            "a variable that does not read as an SId is in neither list"
        );
        assert!(index.contains_algebraic_rule_ci_variable("q"));
        assert!(
            !index.contains_algebraic_rule_ci_variable("r"),
            "the argument of a rateOf call does not determine the value of the symbol"
        );
        assert!(
            !index.contains_algebraic_rule_ci_variable("1 bad"),
            "a ci that does not read as an SId is left out"
        );
    }

    /// The `rateOf` lookups keep the precedence of the per-formula scan: a compartment
    /// carrying an identifier answers before a parameter of the same identifier, a
    /// missing or malformed `constant` reads as constant, and an identifier no object
    /// carries reads as constant too. The species and compartment maps keep the first
    /// object of the identifier.
    #[test]
    fn the_rate_of_lookups_keep_the_scan_precedence() {
        // A document of its own, not the `document` helper: the helper already carries a
        // `listOfCompartments`, and the typed view reads the first list of each kind.
        let index = index_of(
            r#"<?xml version="1.0" encoding="UTF-8"?>
               <sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1">
                 <model id="the_model">
                   <listOfCompartments>
                     <compartment id="x" constant="false"/>
                     <compartment id="comp" constant="false"/>
                   </listOfCompartments>
                   <listOfParameters>
                     <parameter id="x" constant="true"/>
                     <parameter id="y" constant="maybe"/>
                   </listOfParameters>
                   <listOfSpecies>
                     <species id="s" compartment="comp" hasOnlySubstanceUnits="false" constant="false"/>
                   </listOfSpecies>
                   <listOfReactions>
                     <reaction id="rxn" reversible="false">
                       <listOfReactants>
                         <speciesReference id="ref" species="s" constant="false"/>
                       </listOfReactants>
                       <listOfProducts/>
                     </reaction>
                   </listOfReactions>
                 </model>
               </sbml>"#,
        );
        assert!(
            !index.is_rateof_target_constant("x"),
            "the compartment answers before the parameter of the same identifier"
        );
        assert!(
            index.is_rateof_target_constant("y"),
            "a malformed constant reads as constant"
        );
        assert!(!index.is_rateof_target_constant("s"));
        assert!(!index.is_rateof_target_constant("ref"));
        assert!(
            index.is_rateof_target_constant("missing"),
            "a target no object carries reads as constant"
        );
        let species = index.species_by_id("s").expect("the species is indexed");
        assert_eq!(species.has_only_substance_units, Some(false));
        assert_eq!(species.compartment.as_deref(), Some("comp"));
        assert_eq!(index.compartment_constant("comp"), Some(Some(false)));
        assert_eq!(index.compartment_constant("missing"), None);
    }

    /// Registering builds the index of one model and hands it to a lookup without building a
    /// second; the lookup outside the registration builds one for its call alone. The registration
    /// is popped when its guard drops, so nothing is left open after the walk of the model.
    #[test]
    fn the_walk_registry_hands_the_index_to_a_lookup_without_building_a_second() {
        use super::{
            index_constructions, open_registrations, register_for_walk, with_model_index_of,
        };

        let sbml = Sbml::read_str(&document(
            r#"<listOfParameters><parameter id="p" constant="true"/></listOfParameters>"#,
        ))
        .expect("the document is well-formed XML");
        let model = sbml
            .root()
            .core_child("model")
            .expect("the document has a model");
        let parameter = model
            .core_child("listOfParameters")
            .expect("the model has a list of parameters");

        // No registration is open to begin with.
        assert_eq!(open_registrations(), 0);

        // The walk registers the model: one index is built.
        let before = index_constructions();
        let registration = register_for_walk(&model);
        assert_eq!(index_constructions(), before + 1);
        assert_eq!(open_registrations(), 1);

        // A lookup for an element of the model finds the registered index, and builds none.
        let hit = with_model_index_of(&parameter, |index| index.contains_core_id("p"));
        assert!(hit, "the registered index holds the model's identifiers");
        assert_eq!(index_constructions(), before + 1);

        // The guard drops with the walk: the registration is popped, nothing is left open.
        drop(registration);
        assert_eq!(open_registrations(), 0);

        // The same lookup outside the registration builds an index for its call alone, and the
        // answer is the same one.
        let hit = with_model_index_of(&parameter, |index| index.contains_core_id("p"));
        assert!(hit);
        assert_eq!(index_constructions(), before + 2);
        assert_eq!(open_registrations(), 0);
    }

    /// A lookup that finds a registered index releases the registry before it runs the check, so
    /// a check may register (and drop) an index of its own without a `RefCell` borrow panic.
    #[test]
    fn a_check_inside_a_lookup_may_register_another_index() {
        use super::{open_registrations, register_for_walk, with_model_index_of};

        let sbml = Sbml::read_str(&document(
            r#"<listOfParameters><parameter id="p" constant="true"/></listOfParameters>"#,
        ))
        .expect("the document is well-formed XML");
        let model = sbml
            .root()
            .core_child("model")
            .expect("the document has a model");
        let parameter = model
            .core_child("listOfParameters")
            .expect("the model has a list of parameters");

        let registration = register_for_walk(&model);
        let nested = with_model_index_of(&parameter, |index| {
            let inner = register_for_walk(&model);
            let depth = open_registrations();
            drop(inner);
            (index.contains_core_id("p"), depth)
        });
        assert_eq!(nested, (true, 2));
        drop(registration);
        assert_eq!(open_registrations(), 0);
    }

    /// A guard removes its own registration, whatever order the guards drop in: dropping the
    /// outer guard first removes the outer model's index and leaves the inner one registered.
    #[test]
    fn a_guard_removes_its_own_registration_in_any_order() {
        use super::{
            index_constructions, open_registrations, register_for_walk, with_model_index_of,
        };

        let sbml = Sbml::read_str(&document(
            r#"<listOfParameters><parameter id="p" constant="true"/></listOfParameters>"#,
        ))
        .expect("the document is well-formed XML");
        let model = sbml
            .root()
            .core_child("model")
            .expect("the document has a model");
        let parameter = model
            .core_child("listOfParameters")
            .expect("the model has a list of parameters");
        // A second registered element that no lookup of this document resolves to: it stands in
        // for another model's walk.
        let other = model
            .core_child("listOfCompartments")
            .expect("the model has a list of compartments");

        let outer = register_for_walk(&model);
        let inner = register_for_walk(&other);
        drop(outer);
        assert_eq!(open_registrations(), 1);
        // The model's own index is gone, so a lookup in the model builds one for its call; had
        // the outer guard popped the top of the stack, the model's index would still be found.
        let before = index_constructions();
        assert!(with_model_index_of(&parameter, |index| index.contains_core_id("p")));
        assert_eq!(index_constructions(), before + 1);
        drop(inner);
        assert_eq!(open_registrations(), 0);
    }

    /// A validation call builds the index of every model it walks - the document's model and every
    /// model definition - and leaves no registration open, because an index must not outlive the
    /// call that built it (task brief 3.3).
    #[test]
    fn a_validation_call_leaves_no_registration_open() {
        use super::{index_constructions, open_registrations};

        let sbml = Sbml::read_str(&document("<listOfParameters/>"))
            .expect("the document is well-formed XML");
        let before = index_constructions();
        sbml.validate().expect("validation runs");
        // One model, one index; the guard of the walk popped it.
        assert_eq!(index_constructions(), before + 1);
        assert_eq!(open_registrations(), 0);
    }
}
