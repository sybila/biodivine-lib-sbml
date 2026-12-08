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
//! `dyn-20508` means by "an SBML parameter".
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

use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

use crate::constants::namespaces::is_core_namespace;
use crate::core::BaseUnit;
use crate::xml::XmlElement;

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
        let mut result = ModelIndex {
            core_ids: BTreeSet::new(),
            sids: BTreeSet::new(),
            meta_ids: BTreeSet::new(),
            unit_definitions: BTreeSet::new(),
            parameters: BTreeMap::new(),
        };
        // `core_child` skips a stray `model` of another namespace, which would hide the real one.
        let Some(model) = root.core_child("model") else {
            return result;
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
                    let constant = element.attributes().into_iter().find_map(|(key, value)| {
                        (key.local_name_str() == "constant" && key.namespace().is_none())
                            .then(|| value.as_str().to_string())
                    });
                    let constant = constant.map(|it| matches!(it.as_str(), "true" | "1"));
                    result.parameters.insert(id, constant);
                }
            }
            if let Some(id) = core_id {
                result.core_ids.insert(id);
            }
        }
        result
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
}

#[cfg(test)]
mod tests {
    use super::ModelIndex;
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
}
