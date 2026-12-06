//! The rules of the package that a table cannot state: the ones that compare two elements.
//!
//! The element tables answer every question about one element: which attributes it permits, which
//! children it permits, what its attribute values look like. What is left is the family of rules
//! that read one element and then look at another: an identifier that has to be unique in the
//! model, a `multi:speciesType` reference that has to name a species type of the same document, a
//! component that has to be a component of the species type the enclosing species names.
//!
//! This pass answers those, and only those. It runs after the type check, so the objects it reads
//! have already been reported for their own attributes and children; the messages here are about
//! the relation between two objects, which is why each one names both sides.
use std::collections::{BTreeMap, BTreeSet};

use crate::constants::namespaces::{is_core_namespace, is_package_namespace_of, NS_MULTI};
use crate::core::{
    Compartment, Model, Parameter, Reaction, SBase, SId, SimpleSpeciesReference, Species,
};
use crate::multi::{
    BindingSiteSpeciesType, CompartmentReference, MultiSpeciesType, OutwardBindingSite,
    SpeciesFeature, SpeciesType, SpeciesTypeComponentIndex, SpeciesTypeComponentMapInProduct,
    SpeciesTypeInstance, SubListOfSpeciesFeatures,
};
use crate::xml::{
    OptionalXmlChild, XmlElement, XmlList, XmlProperty, XmlPropertyType, XmlSupertype, XmlWrapper,
};
use crate::{CancellationCheck, SbmlIssue, SbmlResult};

/// Report every rule of the package that needs a second element.
pub(crate) fn validate_multi(
    root: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    check_package_declaration(root, issues);
    if !declares_package(root) {
        return Ok(());
    }
    let Some(model) = model_of(root) else {
        return Ok(());
    };
    let index = ModelIndex::new(model);

    // The pass grows with the model, and faster than linearly where a rule resolves a component:
    // the resolution scans the lists of the container once per reference (the identifier lookups
    // themselves are the index's maps), so every helper accounts for each object it visits.
    element_local_checks(&index, issues, check)?;
    identifier_checks(&index, issues, check)?;
    species_type_checks(&index, issues, check)?;
    species_checks(&index, issues, check)?;
    compartment_checks(&index, issues, check)?;
    reaction_checks(&index, issues, check)?;
    Ok(())
}

// ------------------------------------------------------------------------------------------
// The document root
// ------------------------------------------------------------------------------------------

/// Whether the document declares a published namespace of the package on its `<sbml>` element.
fn declares_package(root: &XmlElement) -> bool {
    root.element()
        .namespace_declarations()
        .into_values()
        .flatten()
        .any(|binding| is_package_namespace_of(binding.uri(), NS_MULTI.0))
}

/// The `<model>` child of the document root, if it has one.
///
/// The element is matched by namespace as well as by tag name. A stray child that spells its tag
/// `model` in a namespace no specification defines is the type check's report (core rule 10102), and
/// matching it here would silently skip the real model, because this function answers one element.
/// The groups and arrays passes read their model the same way, for the same reason.
fn model_of(root: &XmlElement) -> Option<XmlElement> {
    root.child_elements().into_iter().find(|it| {
        it.tag_name().as_str() == "model"
            && it
                .element()
                .namespace()
                .is_some_and(|namespace| is_core_namespace(namespace.uri()))
    })
}

/// ### Rule multi-20101
/// "In all SBML documents using the multi package, the `SBML` object must have the `multi:required`
/// attribute."
///
/// The crate decides whether a document uses the package from the declaration of one of the
/// package's namespaces (the same shape as `groups-20101`), so the check reads the root and asks
/// whether the namespace is declared without the attribute.
fn check_package_declaration(root: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    if !declares_package(root) || multi_attribute(root, "required").is_some() {
        return;
    }
    issues.push(SbmlIssue::new(
        "multi-20101",
        root,
        "The document declares the multi namespace and does not write the required attribute \
         'multi:required' on its <sbml> element.",
    ));
}

// ------------------------------------------------------------------------------------------
// The model, read once
// ------------------------------------------------------------------------------------------

/// The objects of the model this pass compares against each other.
///
/// Every list is read from the document once, here, and the classes that the rules look up by
/// identifier also get a map from the identifier to the position in their vector. The rules look
/// objects up once per reference (a species of every component map, a compartment reference of
/// every species reference), so searching the lists instead made the pass quadratic in the size of
/// the model, which is exactly the size a composed model of this package reaches.
///
/// A map keeps the *first* object with a given identifier, which is what a search in document order
/// finds; a duplicate identifier is reported by the identifier rules, not resolved here. An object
/// whose identifier is missing or malformed is in its vector but not in the map: the type check
/// reports it, and no reference can name it.
struct ModelIndex {
    model: Model,
    species_types: Vec<SpeciesType>,
    compartments: Vec<Compartment>,
    parameters: Vec<Parameter>,
    reactions: Vec<Reaction>,
    species: Vec<Species>,
    /// Every compartment reference of the model, with the compartment that holds it.
    compartment_references: Vec<(Compartment, CompartmentReference)>,
    // The maps are keyed by the text of the identifier, because `SId` itself is not ordered.
    species_type_by_id: BTreeMap<String, usize>,
    compartment_by_id: BTreeMap<String, usize>,
    parameter_by_id: BTreeMap<String, usize>,
    species_by_id: BTreeMap<String, usize>,
    compartment_reference_by_id: BTreeMap<String, usize>,
}

/// The position of the first item of `items` with each identifier, skipping the items that have no
/// readable identifier.
fn positions_by_id<T>(items: &[T], id_of: impl Fn(&T) -> Option<SId>) -> BTreeMap<String, usize> {
    let mut result = BTreeMap::new();
    for (position, item) in items.iter().enumerate() {
        if let Some(id) = id_of(item) {
            result.entry(id.as_str().to_string()).or_insert(position);
        }
    }
    result
}

/// A component of a species type, by the three ways the package lets a rule name one.
#[derive(Clone)]
enum Component {
    /// A species type instance: "the component is this occurrence of a species type".
    Instance(SpeciesTypeInstance),
    /// A component index: "the component is the occurrence this index names".
    Index(SpeciesTypeComponentIndex),
    /// The species type itself: "the component is the whole type".
    Type(SpeciesType),
}

/// The items of a list child, or nothing when the child is absent.
fn as_vec<T: XmlWrapper>(child: Option<XmlList<T>>) -> Vec<T> {
    child.map(|it| it.as_vec()).unwrap_or_default()
}

/// The identifier of a package object, or a placeholder when the document does not write one.
///
/// The package requires the identifier of every class that has one, but a document the reader
/// accepted may omit it: the omission is reported by the required-attribute table and by the value
/// row that states the data type, and the messages of this pass quote what the element writes.
fn package_id(element: &XmlElement) -> String {
    multi_attribute(element, "id").unwrap_or_else(|| "<no id>".to_string())
}

/// The value of a package attribute that a class requires, read without the panic of the typed
/// accessor.
///
/// The pass reads the attribute value rather than the accessor for the same reason
/// [`package_id`] does: a document the reader accepted may omit a required attribute, and the pass
/// runs on it. `None` means "the document does not write it", which the required-attribute table
/// reports; the rule this pass would check is skipped, because a missing value is not a wrong one.
fn required_attribute(element: &XmlElement, name: &str) -> Option<String> {
    multi_attribute(element, name)
}

/// A package attribute that has to be an `SId`, parsed, or `None` when it is absent or invalid.
fn attribute_id(element: &XmlElement, name: &str) -> Option<SId> {
    required_attribute(element, name).and_then(|it| SId::try_from(it).ok())
}

/// A package attribute that has to be an unsigned integer, parsed, or `None`.
fn attribute_uint(element: &XmlElement, name: &str) -> Option<u32> {
    required_attribute(element, name).and_then(|it| it.parse::<u32>().ok())
}

/// A package attribute that has to be a boolean, or `None`.
fn attribute_bool(element: &XmlElement, name: &str) -> Option<bool> {
    required_attribute(element, name).and_then(|it| match it.as_str() {
        "true" | "1" => Some(true),
        "false" | "0" => Some(false),
        _ => None,
    })
}

/// The value of an attribute of the package on `element`, if the element writes one.
fn multi_attribute(element: &XmlElement, name: &str) -> Option<String> {
    element
        .attributes()
        .into_iter()
        .find_map(|(attribute, value)| {
            (attribute.local_name_str() == name
                && attribute
                    .namespace()
                    .is_some_and(|it| is_package_namespace_of(it.uri(), NS_MULTI.0)))
            .then(|| value.as_str().to_string())
        })
}

/// Reads a typed attribute without the panics of `get`.
///
/// This pass runs on every document that declares the package, including a document whose type
/// check failed: a missing required attribute (a compartment without an `id`) or a malformed value
/// is reported by the type check, and the pass has to keep going rather than abort the validation.
/// So every typed attribute here is read through this method, which gives `None` for both, instead
/// of the accessor's `get`, which panics on them. The pass then skips the rule that needed the
/// value, because a missing value is not a wrong one.
trait ReadLeniently<T> {
    fn read(&self) -> Option<T>;
}

impl<T: XmlPropertyType, P: XmlProperty<T>> ReadLeniently<T> for P {
    fn read(&self) -> Option<T> {
        self.get_checked().ok().flatten()
    }
}

/// An identifier read by [`ReadLeniently::read`], as a message quotes it.
fn shown_id(id: Option<SId>) -> String {
    id.map_or_else(|| "<no id>".to_string(), |it| it.to_string())
}

impl ModelIndex {
    fn new(model: XmlElement) -> Self {
        let typed = Model::from(model.clone());
        let species_types = as_vec(typed.species_types().get());
        let compartments = as_vec(typed.compartments().get());
        let parameters = as_vec(typed.parameters().get());
        let reactions = as_vec(typed.reactions().get());
        let species = as_vec(typed.species().get());
        let mut compartment_references = Vec::new();
        for compartment in &compartments {
            for reference in as_vec(compartment.compartment_references().get()) {
                compartment_references.push((compartment.clone(), reference));
            }
        }
        ModelIndex {
            species_type_by_id: positions_by_id(&species_types, |it| it.id().read()),
            compartment_by_id: positions_by_id(&compartments, |it| it.id().read()),
            parameter_by_id: positions_by_id(&parameters, |it| it.id().read()),
            species_by_id: positions_by_id(&species, |it| it.id().read()),
            compartment_reference_by_id: positions_by_id(&compartment_references, |(_, it)| {
                it.id().read()
            }),
            model: typed,
            species_types,
            compartments,
            parameters,
            reactions,
            species,
            compartment_references,
        }
    }

    fn species_type(&self, id: &SId) -> Option<&SpeciesType> {
        self.species_type_by_id
            .get(id.as_str())
            .map(|position| &self.species_types[*position])
    }

    fn compartment(&self, id: &SId) -> Option<&Compartment> {
        self.compartment_by_id
            .get(id.as_str())
            .map(|position| &self.compartments[*position])
    }

    fn parameter(&self, id: &SId) -> Option<&Parameter> {
        self.parameter_by_id
            .get(id.as_str())
            .map(|position| &self.parameters[*position])
    }

    fn species(&self, id: &SId) -> Option<&Species> {
        self.species_by_id
            .get(id.as_str())
            .map(|position| &self.species[*position])
    }

    fn compartment_reference(&self, id: &SId) -> Option<&(Compartment, CompartmentReference)> {
        self.compartment_reference_by_id
            .get(id.as_str())
            .map(|position| &self.compartment_references[*position])
    }

    /// The component a rule names, looked up in the species type that has to contain it.
    ///
    /// The package lets a component be named four ways, and all four occur in the corpus:
    ///
    ///  * the identifier of a species type instance of the container;
    ///  * the identifier of a component index of the container;
    ///  * the identifier of the container itself (a component that occurs once);
    ///  * the identifier of a species type the container has an instance of, which names any
    ///    occurrence of that type. The pass documents of the specification use this spelling for a
    ///    group of states that belongs to a nested component.
    ///
    /// All four are looked up in the *same* species type, which is what "contains" means in the
    /// rules.
    fn component(&self, container: &SpeciesType, name: &str) -> Option<Component> {
        if container.is_instance::<MultiSpeciesType>() {
            if let Some(it) = self
                .instances(container)
                .into_iter()
                .find(|it| package_id(&it.xml_element().clone()) == name)
            {
                return Some(Component::Instance(it));
            }
        }
        if let Some(it) = self
            .indexes(container)
            .into_iter()
            .find(|it| package_id(&it.xml_element().clone()) == name)
        {
            return Some(Component::Index(it));
        }
        if package_id(&container.xml_element().clone()) == name {
            return Some(Component::Type(container.clone()));
        }
        for instance in self.instances(container) {
            let Some(type_id) = attribute_id(&instance.xml_element().clone(), "speciesType") else {
                continue;
            };
            if type_id.as_str() == name {
                if let Some(it) = self.species_type(&type_id) {
                    return Some(Component::Type(it.clone()));
                }
            }
        }
        None
    }

    /// The species type a component stands for, following the component hierarchy.
    ///
    /// A component index can name a component of a *nested* species type: when it writes an
    /// `identifyingParent`, the component it names is looked up in the type of that parent, and the
    /// parent is resolved first. The recursion is bounded by the nesting of the document.
    fn component_type(
        &self,
        container: &SpeciesType,
        component: &Component,
    ) -> Option<SpeciesType> {
        self.component_type_at(container, component, 0)
    }

    fn component_type_at(
        &self,
        container: &SpeciesType,
        component: &Component,
        depth: usize,
    ) -> Option<SpeciesType> {
        if depth > 32 {
            return None;
        }
        match component {
            Component::Instance(it) => attribute_id(&it.xml_element().clone(), "speciesType")
                .and_then(|id| self.species_type(&id).cloned()),
            Component::Index(it) => {
                let element = it.xml_element().clone();
                let host = match attribute_id(&element, "identifyingParent") {
                    Some(parent) => self.resolve_type_at(container, &parent, depth + 1)?,
                    None => container.clone(),
                };
                let inner = attribute_id(&element, "component")?;
                self.resolve_type_at(&host, &inner, depth + 1)
            }
            Component::Type(it) => Some(it.clone()),
        }
    }

    /// What a component name denotes, written as a path through the component hierarchy.
    ///
    /// Two names denote the same component exactly when their paths agree: the identifier of an
    /// instance, or the path of a parent followed by the identifier of an index. Rule `multi-21106`
    /// is stated in terms of this identity ("the same BindingSiteSpeciesType object"), not in terms
    /// of the species type the component finally stands for, because two occurrences of one binding
    /// site type are two sites.
    fn component_identity(&self, container: &SpeciesType, name: &SId) -> Option<String> {
        self.component_identity_at(container, name, 0)
    }

    fn component_identity_at(
        &self,
        container: &SpeciesType,
        name: &SId,
        depth: usize,
    ) -> Option<String> {
        if depth > 32 {
            return None;
        }
        match self.component(container, name.as_str())? {
            Component::Instance(it) => Some(package_id(&it.xml_element().clone())),
            Component::Type(it) => Some(package_id(&it.xml_element().clone())),
            Component::Index(it) => {
                let element = it.xml_element().clone();
                let own = package_id(&element);
                match attribute_id(&element, "identifyingParent") {
                    Some(parent) => {
                        let prefix = self.component_identity_at(container, &parent, depth + 1)?;
                        Some(format!("{prefix}/{own}"))
                    }
                    None => Some(own),
                }
            }
        }
    }

    /// The species type a component name stands for, resolved through [`Self::component`].
    fn resolve_type(&self, container: &SpeciesType, name: &SId) -> Option<SpeciesType> {
        self.resolve_type_at(container, name, 0)
    }

    fn resolve_type_at(
        &self,
        container: &SpeciesType,
        name: &SId,
        depth: usize,
    ) -> Option<SpeciesType> {
        let component = self.component(container, name.as_str())?;
        self.component_type_at(container, &component, depth)
    }

    fn instances(&self, container: &SpeciesType) -> Vec<SpeciesTypeInstance> {
        container
            .species_type_instances()
            .get()
            .map(|it| it.as_vec())
            .unwrap_or_default()
    }

    fn indexes(&self, container: &SpeciesType) -> Vec<SpeciesTypeComponentIndex> {
        container
            .species_type_component_indexes()
            .get()
            .map(|it| it.as_vec())
            .unwrap_or_default()
    }

    /// Whether a species type is a binding site (`bindingSiteSpeciesType`).
    fn is_binding_site(&self, species_type: &SpeciesType) -> bool {
        species_type.is_instance::<BindingSiteSpeciesType>()
    }
}

// ------------------------------------------------------------------------------------------
// The five rules about an element's own content
// ------------------------------------------------------------------------------------------

/// The rules that compare an element with its own children, which a table cannot state because each
/// of them is conditional: a species must have a species type when it has one of its two lists
/// (`multi-21213`, `multi-21214`), a group of states must name a component of its species type
/// (`multi-21212`) and hold two of them (`multi-21216`), and a list of species types must hold at
/// least one item whichever of its two names the items use (`multi-20202`).
fn element_local_checks(
    index: &ModelIndex,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    if let Some(list) = index.model.species_types().get() {
        if list.as_vec().is_empty() {
            issues.push(SbmlIssue::new(
                "multi-20202",
                &list.xml_element().clone(),
                "The <multi:listOfSpeciesTypes> element of a model must not be empty.".to_string(),
            ));
        }
    }
    for species in &index.species {
        check.tick()?;
        let has_type = species.species_type().read().is_some();
        if !has_type && species.outward_binding_sites().get().is_some() {
            issues.push(SbmlIssue::new(
                "multi-21213",
                &species.xml_element().clone(),
                format!(
                    "The species '{}' has a <multi:listOfOutwardBindingSites> and does not write \
                     the required attribute 'multi:speciesType'.",
                    shown_id(species.id().read())
                ),
            ));
        }
        if !has_type && species.species_features().get().is_some() {
            issues.push(SbmlIssue::new(
                "multi-21214",
                &species.xml_element().clone(),
                format!(
                    "The species '{}' has a <multi:listOfSpeciesFeatures> and does not write the \
                     required attribute 'multi:speciesType'.",
                    shown_id(species.id().read())
                ),
            ));
        }
    }
    Ok(())
}

// ------------------------------------------------------------------------------------------
// Identifiers
// ------------------------------------------------------------------------------------------

/// The package's identifier rules.
///
/// The class to rule mapping is the one the appendix states, and it is not the order of the classes
/// in the specification: `10304` is the species type instance, `10305` the component index, `10306`
/// the bond, `10307` the feature type, `10308` the group of states, `10309` the state and `10310`
/// the compartment reference. Each of the seven is pinned by a firing row of its own in
/// `src/multi/tests.rs` (`multi-10304` to `multi-10310`, one document per class).
fn identifier_checks(
    index: &ModelIndex,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    /// What a species-wide namespace holds, for the two rules that share it.
    enum Owned {
        Feature(XmlElement),
        Group(XmlElement),
    }
    //  multi-10301: the multi identifiers of species types and possible species feature values are
    //  in the model's identifier namespace, so they collide with each other and with the core
    //  identifiers of the model.
    let mut core: BTreeMap<String, XmlElement> = BTreeMap::new();
    let mut claim_core = |element: &XmlElement, id: &str| {
        core.insert(id.to_string(), element.clone());
    };
    if let Some(model_id) = index.model.id().read() {
        claim_core(&index.model.xml_element().clone(), model_id.as_str());
    }
    for compartment in &index.compartments {
        check.tick()?;
        if let Some(id) = compartment.id().read() {
            claim_core(&compartment.xml_element().clone(), id.as_str());
        }
    }
    for parameter in &index.parameters {
        check.tick()?;
        if let Some(id) = parameter.id().read() {
            claim_core(&parameter.xml_element().clone(), id.as_str());
        }
    }
    for species in &index.species {
        check.tick()?;
        if let Some(id) = species.id().read() {
            claim_core(&species.xml_element().clone(), id.as_str());
        }
    }
    for reaction in &index.reactions {
        check.tick()?;
        if let Some(id) = reaction.id().read() {
            claim_core(&reaction.xml_element().clone(), id.as_str());
        }
        for reference in reaction
            .reactants()
            .get()
            .map(|it| it.as_vec())
            .unwrap_or_default()
        {
            if let Some(id) = reference.id().read() {
                claim_core(&reference.xml_element().clone(), id.as_str());
            }
        }
        for reference in reaction
            .products()
            .get()
            .map(|it| it.as_vec())
            .unwrap_or_default()
        {
            if let Some(id) = reference.id().read() {
                claim_core(&reference.xml_element().clone(), id.as_str());
            }
        }
    }
    let mut multi_seen: BTreeMap<String, XmlElement> = BTreeMap::new();
    let mut claim_multi = |element: XmlElement, issues: &mut Vec<SbmlIssue>| {
        let id = package_id(&element);
        if let Some(first) = multi_seen
            .get(id.as_str())
            .or_else(|| core.get(id.as_str()))
        {
            issues.push(SbmlIssue::new(
                "multi-10301",
                &element,
                format!(
                    "The multi identifier '{id}' is already used in the model's identifier \
                     namespace. The other one is <{}>.",
                    first.tag_name().as_str()
                ),
            ));
        }
        multi_seen.insert(id, element);
    };
    for species_type in &index.species_types {
        check.tick()?;
        claim_multi(species_type.xml_element().clone(), issues);
        if let Some(list) = species_type.species_feature_types().get() {
            for feature_type in list.as_vec() {
                if let Some(values) = feature_type.possible_species_feature_values().get() {
                    for value in values.as_vec() {
                        claim_multi(value.xml_element().clone(), issues);
                    }
                }
            }
        }
    }

    //  multi-10304 to multi-10307: unique inside the species type that holds the objects.
    for species_type in &index.species_types {
        check.tick()?;
        if species_type.is_instance::<MultiSpeciesType>() {
            unique_in_parent(
                species_type.species_type_instances().get(),
                "multi-10304",
                "species type instance",
                issues,
            );
        }
        unique_in_parent(
            species_type.species_type_component_indexes().get(),
            "multi-10305",
            "species type component index",
            issues,
        );
        unique_in_parent(
            species_type.in_species_type_bonds().get(),
            "multi-10306",
            "in species type bond",
            issues,
        );
        unique_in_parent(
            species_type.species_feature_types().get(),
            "multi-10307",
            "species feature type",
            issues,
        );
    }
    //  multi-10308 and multi-10309: the states and the groups of one species share one namespace,
    //  and the rule that reports a collision is the rule of the class that declares the identifier.
    for species in &index.species {
        check.tick()?;
        let mut owned: Vec<(String, Owned)> = Vec::new();
        if let Some(list) = species.species_features().get() {
            for item in list.as_vec() {
                if let Some(feature) = item.try_downcast::<SpeciesFeature>() {
                    if let Some(id) = feature.id().read() {
                        owned.push((
                            id.to_string(),
                            Owned::Feature(feature.xml_element().clone()),
                        ));
                    }
                } else if let Some(group) = item.try_downcast::<SubListOfSpeciesFeatures>() {
                    if let Some(id) = group.id().read() {
                        owned.push((id.to_string(), Owned::Group(group.xml_element().clone())));
                    }
                    for feature in group.species_features() {
                        if let Some(id) = feature.id().read() {
                            owned.push((
                                id.to_string(),
                                Owned::Feature(feature.xml_element().clone()),
                            ));
                        }
                    }
                }
            }
        }
        let mut seen: BTreeMap<String, XmlElement> = BTreeMap::new();
        for (id, item) in owned {
            let element = match &item {
                Owned::Feature(element) => element,
                Owned::Group(element) => element,
            };
            if let Some(first) = seen.get(id.as_str()) {
                let message = format!(
                    "The multi identifier '{id}' is used by two objects of the species '{}'. The \
                     other one is <{}>.",
                    shown_id(species.id().read()),
                    first.tag_name().as_str()
                );
                //  The rule is the rule of the class that declares the identifier.
                match &item {
                    Owned::Feature(_) => {
                        issues.push(SbmlIssue::new("multi-10309", element, message))
                    }
                    Owned::Group(_) => issues.push(SbmlIssue::new("multi-10308", element, message)),
                }
            } else {
                seen.insert(id, element.clone());
            }
        }
    }
    //  multi-10310: unique inside the compartment that holds the references.
    for compartment in &index.compartments {
        check.tick()?;
        unique_in_parent(
            compartment.compartment_references().get(),
            "multi-10310",
            "compartment reference",
            issues,
        );
    }
    Ok(())
}

/// Report an identifier that occurs twice inside the same parent, under `rule`.
///
/// An identifier the document does not write is skipped: the required-attribute table reports the
/// absence, and these rules are about the values that are written.
fn unique_in_parent<T: XmlWrapper>(
    list: Option<XmlList<T>>,
    rule: &'static str,
    class: &'static str,
    issues: &mut Vec<SbmlIssue>,
) {
    let Some(list) = list else {
        return;
    };
    let mut seen: BTreeMap<String, XmlElement> = BTreeMap::new();
    for item in list.as_vec() {
        let element = item.xml_element().clone();
        let Some(id) = multi_attribute(&element, "id") else {
            continue;
        };
        if let Some(first) = seen.get(id.as_str()) {
            issues.push(SbmlIssue::new(
                rule,
                &element,
                format!(
                    "The multi identifier '{id}' is used by two {class} objects of the same parent. \
                     The other one is <{}>.",
                    first.tag_name().as_str()
                ),
            ));
        } else {
            seen.insert(id, element);
        }
    }
}

// ------------------------------------------------------------------------------------------
// The species types
// ------------------------------------------------------------------------------------------

/// The rules about the references of a species type: the compartment it names, the instances and
/// indexes it declares, the bonds between its binding sites, and the two attributes of a value.
fn species_type_checks(
    index: &ModelIndex,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    for species_type in &index.species_types {
        check.tick()?;
        let element = species_type.xml_element().clone();
        //  multi-20404: the compartment a species type names must exist.
        if let Some(compartment) = species_type.compartment().read() {
            if index.compartment(&compartment).is_none() {
                issues.push(SbmlIssue::new(
                    "multi-20404",
                    &element,
                    format!(
                        "The species type '{}' names the compartment '{compartment}', which the \
                         model does not define.",
                        package_id(&element)
                    ),
                ));
            }
        }
        //  multi-20501: a binding site has no instances of its own.
        if index.is_binding_site(species_type)
            && species_type.species_type_instances().get().is_some()
        {
            issues.push(SbmlIssue::new(
                "multi-20501",
                &element,
                format!(
                    "The species type '{}' is a <multi:bindingSiteSpeciesType> and has a \
                     <multi:listOfSpeciesTypeInstances>, which a binding site is not permitted to \
                     have.",
                    package_id(&element)
                ),
            ));
        }
        //  multi-20704: a possible value may name a parameter as its numeric value.
        if let Some(list) = species_type.species_feature_types().get() {
            for feature_type in list.as_vec() {
                if let Some(values) = feature_type.possible_species_feature_values().get() {
                    for value in values.as_vec() {
                        let Some(name) = attribute_id(&value.xml_element().clone(), "numericValue")
                        else {
                            continue;
                        };
                        if index.parameter(&name).is_none() {
                            issues.push(SbmlIssue::new(
                                "multi-20704",
                                &value.xml_element().clone(),
                                format!(
                                    "The possible species feature value '{}' names \
                                     'multi:numericValue=\"{name}\"', which is not a parameter of \
                                     the model.",
                                    package_id(&value.xml_element().clone())
                                ),
                            ));
                        }
                    }
                }
            }
        }
        //  multi-20805 and multi-20806: the references of a species type instance.
        for instance in index.instances(species_type) {
            let element = instance.xml_element().clone();
            if let Some(name) = attribute_id(&element, "speciesType") {
                if index.species_type(&name).is_none() {
                    issues.push(SbmlIssue::new(
                        "multi-20805",
                        &element,
                        format!(
                            "The species type instance '{}' names the species type '{name}', which \
                             the model does not define.",
                            package_id(&element)
                        ),
                    ));
                }
            }
            if let Some(name) = attribute_id(&element, "compartmentReference") {
                if index.compartment_reference(&name).is_none() {
                    issues.push(SbmlIssue::new(
                        "multi-20806",
                        &element,
                        format!(
                            "The species type instance '{}' names the compartment reference \
                             '{name}', which the model does not define.",
                            package_id(&element)
                        ),
                    ));
                }
            }
        }
        //  multi-20904 and multi-20907: the component of an index, and its identifying parent.
        for index_element in index.indexes(species_type) {
            let element = index_element.xml_element().clone();
            let parent = attribute_id(&element, "identifyingParent");
            //  multi-20907 first: the parent has to be a component of the species type, and the
            //  component of the index cannot be located without it.
            if let Some(parent) = &parent {
                if index.component(species_type, parent.as_str()).is_none() {
                    issues.push(SbmlIssue::new(
                        "multi-20907",
                        &element,
                        format!(
                            "The component index '{}' names the parent component '{parent}', which \
                             is not a component of the species type '{}'.",
                            package_id(&element),
                            package_id(&species_type.xml_element().clone())
                        ),
                    ));
                }
            }
            let host = match &parent {
                Some(parent) => index.resolve_type(species_type, parent),
                None => Some(species_type.clone()),
            };
            if let Some(name) = attribute_id(&element, "component") {
                let contained = host
                    .as_ref()
                    .is_some_and(|host| index.component(host, name.as_str()).is_some());
                if parent.is_some() && host.is_none() {
                    //  The parent does not resolve: rule `multi-20907` reports that, and the
                    //  component cannot be located without it.
                    continue;
                }
                if !contained {
                    let place = host
                        .as_ref()
                        .map(|it| package_id(&it.xml_element().clone()))
                        .unwrap_or_else(|| package_id(&element));
                    issues.push(SbmlIssue::new(
                        "multi-20904",
                        &element,
                        format!(
                            "The component index '{}' names the component '{name}', which is not a \
                             component of the species type '{place}'.",
                            package_id(&element)
                        ),
                    ));
                }
            }
        }
        //  multi-21104 to multi-21106: the two binding sites of a bond.
        if let Some(list) = species_type.in_species_type_bonds().get() {
            for bond in list.as_vec() {
                let element = bond.xml_element().clone();
                if let Some(name) = attribute_id(&element, "bindingSite1") {
                    if !names_a_binding_site(index, species_type, name.as_str()) {
                        issues.push(SbmlIssue::new(
                            "multi-21104",
                            &element,
                            format!(
                                "The bond '{}' names the component '{name}' in 'multi:bindingSite1', which is not a component of the species type '{}' that stands for a binding site.",
                                package_id(&element),
                                package_id(&species_type.xml_element().clone())
                            ),
                        ));
                    }
                }
                if let Some(name) = attribute_id(&element, "bindingSite2") {
                    if !names_a_binding_site(index, species_type, name.as_str()) {
                        issues.push(SbmlIssue::new(
                            "multi-21105",
                            &element,
                            format!(
                                "The bond '{}' names the component '{name}' in 'multi:bindingSite2', which is not a component of the species type '{}' that stands for a binding site.",
                                package_id(&element),
                                package_id(&species_type.xml_element().clone())
                            ),
                        ));
                    }
                }
                let one = attribute_id(&element, "bindingSite1");
                let two = attribute_id(&element, "bindingSite2");
                if let (Some(one), Some(two)) = (&one, &two) {
                    let one_id = index.component_identity(species_type, one);
                    let two_id = index.component_identity(species_type, two);
                    if let (Some(one_id), Some(two_id)) = (&one_id, &two_id) {
                        if one_id == two_id {
                            issues.push(SbmlIssue::new(
                                "multi-21106",
                                &element,
                                format!(
                                    "The bond of the species type '{}' names the same component \
                                     '{one_id}' in both 'multi:bindingSite1' and \
                                     'multi:bindingSite2'.",
                                    package_id(&species_type.xml_element().clone())
                                ),
                            ));
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

/// Whether `name` names a component of `container` that stands for a binding site.
fn names_a_binding_site(index: &ModelIndex, container: &SpeciesType, name: &str) -> bool {
    let Some(component) = index.component(container, name) else {
        return false;
    };
    index
        .component_type(container, &component)
        .is_some_and(|it| index.is_binding_site(&it))
}

// ------------------------------------------------------------------------------------------
// The species
// ------------------------------------------------------------------------------------------

/// The rules about a species: the type it names, its states, and the outward binding sites a bond
/// inside the species type forbids.
fn species_checks(
    index: &ModelIndex,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    for species in &index.species {
        check.tick()?;
        let Some(type_id) = species.species_type().read() else {
            continue;
        };
        let Some(species_type) = index.species_type(&type_id) else {
            issues.push(SbmlIssue::new(
                "multi-21202",
                &species.xml_element().clone(),
                format!(
                    "The species '{}' names the species type '{type_id}', which the model does not \
                     define.",
                    shown_id(species.id().read())
                ),
            ));
            continue;
        };
        if let Some(list) = species.species_features().get() {
            for item in list.as_vec() {
                let group = item.try_downcast::<SubListOfSpeciesFeatures>();
                let features: Vec<SpeciesFeature> = match item.try_downcast::<SpeciesFeature>() {
                    Some(feature) => vec![feature],
                    None => match &group {
                        Some(group) => group.species_features(),
                        None => continue,
                    },
                };
                if let Some(group) = &group {
                    let element = group.xml_element().clone();
                    //  multi-21216: a group of states holds at least two of them.
                    if features.len() < 2 {
                        issues.push(SbmlIssue::new(
                            "multi-21216",
                            &element,
                            format!(
                                "The <multi:subListOfSpeciesFeatures> element holds {} species \
                                 feature(s); the rule requires at least two.",
                                features.len()
                            ),
                        ));
                    }
                    //  multi-21212: the component a group names is one the species type has.
                    if let Some(component) = attribute_id(&element, "component") {
                        if index.component(species_type, component.as_str()).is_none() {
                            issues.push(SbmlIssue::new(
                                "multi-21212",
                                &element,
                                format!(
                                    "The species feature group names the component \
                                     'multi:component=\"{component}\"', which is not a component of \
                                     the species type '{}' of the species '{}'.",
                                    package_id(&species_type.xml_element().clone()),
                                    shown_id(species.id().read())
                                ),
                            ));
                        }
                    }
                }
                for feature in features {
                    check_feature(index, species_type, group.as_ref(), &feature, issues);
                }
            }
        }
        if let Some(list) = species.outward_binding_sites().get() {
            for site in list.as_vec() {
                check_outward_site(index, species_type, &site, issues);
            }
        }
    }
    Ok(())
}

/// The rules about one species feature: the component it belongs to and the states it is in.
fn check_feature(
    index: &ModelIndex,
    species_type: &SpeciesType,
    group: Option<&SubListOfSpeciesFeatures>,
    feature: &SpeciesFeature,
    issues: &mut Vec<SbmlIssue>,
) {
    let element = feature.xml_element().clone();
    let Some(type_id) = attribute_id(&element, "speciesFeatureType") else {
        return;
    };
    let named = attribute_id(&element, "component")
        .or_else(|| group.and_then(|it| attribute_id(&it.xml_element().clone(), "component")));
    //  When the component does not resolve, the feature type is looked for in the species type of
    //  the species: rule `multi-21406` is the rule that reports the component, and the remaining
    //  checks still have a species type to compare against.
    let host = match named {
        Some(component) => index
            .resolve_type(species_type, &component)
            .unwrap_or_else(|| species_type.clone()),
        None => species_type.clone(),
    };
    //  The declaration may sit in a species type the host reaches through its instances or its
    //  component indexes (that is how a state of a nested component is declared), so the search is
    //  transitive over the nesting.
    let mut host_types: Vec<crate::multi::SpeciesFeatureType> = Vec::new();
    let mut queue = vec![host.clone()];
    let mut visited: BTreeSet<String> = BTreeSet::new();
    while let Some(current) = queue.pop() {
        if !visited.insert(package_id(&current.xml_element().clone())) {
            continue;
        }
        host_types.extend(
            current
                .species_feature_types()
                .get()
                .map(|it| it.as_vec())
                .unwrap_or_default(),
        );
        for instance in index.instances(&current) {
            if let Some(id) = attribute_id(&instance.xml_element().clone(), "speciesType") {
                if let Some(it) = index.species_type(&id) {
                    queue.push(it.clone());
                }
            }
        }
    }
    //  multi-21404: the feature type is declared by the species type of the component the feature
    //  belongs to, or by a species type reachable through its instances and component indexes.
    let found = host_types
        .iter()
        .find(|it| it.id().read().as_ref() == Some(&type_id))
        .cloned();
    if found.is_none() {
        issues.push(SbmlIssue::new(
            "multi-21404",
            &element,
            format!(
                "The species feature names the species feature type '{type_id}', which the species \
                 type '{}' of the component it belongs to does not declare.",
                package_id(&host.xml_element().clone())
            ),
        ));
    }
    //  The remaining checks need the declaration; a state of a feature type that does not exist
    //  cannot be resolved, which is what rule `multi-21504` states, so the states are still checked
    //  against an empty set of permitted values.
    let permitted = found
        .as_ref()
        .and_then(|it| it.possible_species_feature_values().get())
        .map(|it| it.as_vec())
        .unwrap_or_default();
    //  multi-21405, the second half: the occurrence may not exceed the declaration.
    let occur = attribute_uint(&element, "occur");
    let declared = found
        .as_ref()
        .and_then(|it| attribute_uint(&it.xml_element().clone(), "occur"));
    if let (Some(occur), Some(declared)) = (occur, declared) {
        if occur > declared {
            issues.push(SbmlIssue::new(
                "multi-21405",
                &element,
                format!(
                    "The species feature states 'multi:occur=\"{occur}\"' for the feature type \
                     '{type_id}', whose own 'multi:occur' is {declared}."
                ),
            ));
        }
    }
    //  multi-21406: the component the feature names is one of the species type.
    if let Some(component) = attribute_id(&element, "component") {
        if index.component(species_type, component.as_str()).is_none() {
            issues.push(SbmlIssue::new(
                "multi-21406",
                &element,
                format!(
                    "The species feature names the component \
                     'multi:component=\"{component}\"', which is not a component of the species \
                     type '{}'.",
                    package_id(&species_type.xml_element().clone())
                ),
            ));
        }
    }
    //  multi-21504: every state is one the feature type permits.
    if let Some(values) = feature.values().get() {
        for value in values.as_vec() {
            let value_element = value.xml_element().clone();
            let Some(name) = attribute_id(&value_element, "value") else {
                continue;
            };
            if !permitted
                .iter()
                .any(|it| it.id().read().as_ref() == Some(&name))
            {
                issues.push(SbmlIssue::new(
                    "multi-21504",
                    &value_element,
                    format!(
                        "The species feature value names 'multi:value=\"{name}\"', which is not a \
                         possible species feature value of the feature type '{type_id}'."
                    ),
                ));
            }
        }
    }
}

/// The rules about one outward binding site: the component it names, and the bonds of the type.
fn check_outward_site(
    index: &ModelIndex,
    species_type: &SpeciesType,
    site: &OutwardBindingSite,
    issues: &mut Vec<SbmlIssue>,
) {
    let element = site.xml_element().clone();
    let Some(component) = attribute_id(&element, "component") else {
        return;
    };
    if !names_a_binding_site(index, species_type, component.as_str()) {
        issues.push(SbmlIssue::new(
            "multi-21305",
            &element,
            format!(
                "The outward binding site names the component 'multi:component=\"{component}\"', \
                 which is not a component of the species type '{}' that stands for a binding site.",
                package_id(&species_type.xml_element().clone())
            ),
        ));
    }
    //  multi-21306: a site bound inside the species type is not an *outward* site.
    if let Some(list) = species_type.in_species_type_bonds().get() {
        for bond in list.as_vec() {
            let bond_element = bond.xml_element().clone();
            let bound = ["bindingSite1", "bindingSite2"]
                .iter()
                .any(|which| attribute_id(&bond_element, which).as_ref() == Some(&component));
            if bound {
                issues.push(SbmlIssue::new(
                    "multi-21306",
                    &element,
                    format!(
                        "The outward binding site names the component '{component}', which a bond of \
                         the species type '{}' binds inside the species type.",
                        package_id(&species_type.xml_element().clone())
                    ),
                ));
                break;
            }
        }
    }
}

// ------------------------------------------------------------------------------------------
// The compartments
// ------------------------------------------------------------------------------------------

/// The rules about the compartment type/instance split: the type a reference names, the attribute a
/// type may not have, and the graph the references form.
fn compartment_checks(
    index: &ModelIndex,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    for compartment in &index.compartments {
        check.tick()?;
        let element = compartment.xml_element().clone();
        if attribute_bool(&element, "isType") == Some(true)
            && compartment.compartment_type().read().is_some()
        {
            issues.push(SbmlIssue::new(
                "multi-20305",
                &element,
                format!(
                    "The compartment '{}' has 'multi:isType=\"true\"' and also names a \
                     'multi:compartmentType', which a compartment type is not permitted to have.",
                    shown_id(compartment.id().read())
                ),
            ));
        }
    }
    let references = &index.compartment_references;
    for (compartment, reference) in references {
        check.tick()?;
        let element = reference.xml_element().clone();
        let Some(target) = attribute_id(&element, "compartment") else {
            continue;
        };
        let Some(target_compartment) = index.compartment(&target) else {
            issues.push(SbmlIssue::new(
                "multi-22004",
                &element,
                format!(
                    "The compartment reference names the compartment \
                     'multi:compartment=\"{target}\"', which the model does not define."
                ),
            ));
            continue;
        };
        let parent_is_type = attribute_bool(&compartment.xml_element().clone(), "isType");
        let target_is_type = attribute_bool(&target_compartment.xml_element().clone(), "isType");
        if let (Some(parent_is_type), Some(target_is_type)) = (parent_is_type, target_is_type) {
            if parent_is_type != target_is_type {
                issues.push(SbmlIssue::new(
                    "multi-20304",
                    &element,
                    format!(
                        "The compartment reference is in the compartment '{}', which has \
                         'multi:isType=\"{parent_is_type}\"', and names the compartment '{target}', \
                         which has 'multi:isType=\"{target_is_type}\"'. The two have to agree.",
                        shown_id(compartment.id().read())
                    ),
                ));
            }
        }
    }
    //  multi-22005: two references to one compartment need identifiers to be told apart.
    let mut by_target: BTreeMap<String, Vec<CompartmentReference>> = BTreeMap::new();
    for (_, reference) in references {
        check.tick()?;
        if let Some(target) = attribute_id(&reference.xml_element().clone(), "compartment") {
            by_target
                .entry(target.to_string())
                .or_default()
                .push(reference.clone());
        }
    }
    for (target, list) in by_target {
        check.tick()?;
        //  One report per compartment, on the first reference that has no identifier: the rule is
        //  about the set of references, and the corpus compares (document, rule) sets, so a report
        //  per reference would count the same mistake twice.
        if let Some(reference) = list
            .iter()
            .find(|it| multi_attribute(&it.xml_element().clone(), "id").is_none())
        {
            if list.len() > 1 {
                issues.push(SbmlIssue::new(
                    "multi-22005",
                    &reference.xml_element().clone(),
                    format!(
                        "The compartment '{target}' is named by {} compartment references and at \
                         least one of them has no 'multi:id'; the references to one compartment must \
                         be told apart by their identifiers.",
                        list.len()
                    ),
                ));
            }
        }
    }
    //  multi-22006: a compartment type cannot occur inside itself.
    let mut edges: BTreeMap<String, Vec<(String, XmlElement)>> = BTreeMap::new();
    for (compartment, reference) in references {
        check.tick()?;
        // A compartment without an identifier cannot be the target of a reference, so it cannot
        // close a cycle either; the type check reports the missing identifier.
        let source = compartment.id().read();
        if let (Some(source), Some(target)) = (
            source,
            attribute_id(&reference.xml_element().clone(), "compartment"),
        ) {
            edges
                .entry(source.to_string())
                .or_default()
                .push((target.to_string(), reference.xml_element().clone()));
        }
    }
    for start in edges.keys().cloned().collect::<Vec<_>>() {
        check.tick()?;
        let mut stack = vec![start.clone()];
        let mut seen: BTreeSet<String> = BTreeSet::new();
        while let Some(node) = stack.pop() {
            if !seen.insert(node.clone()) {
                continue;
            }
            for (next, element) in edges.get(&node).map(|it| it.as_slice()).unwrap_or_default() {
                if *next == start {
                    issues.push(SbmlIssue::new(
                        "multi-22006",
                        element,
                        format!(
                            "The compartment references form a cycle: '{start}' contains a reference \
                             to a compartment that contains '{start}' again."
                        ),
                    ));
                } else {
                    stack.push(next.clone());
                }
            }
        }
    }
    Ok(())
}

// ------------------------------------------------------------------------------------------
// The reactions
// ------------------------------------------------------------------------------------------

/// The rules about the mathematics of a reaction, and about the species references of a reaction.
fn reaction_checks(
    index: &ModelIndex,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    for reaction in &index.reactions {
        check.tick()?;
        let mut identifiers: BTreeSet<String> = BTreeSet::new();
        for reference in reaction
            .reactants()
            .get()
            .map(|it| it.as_vec())
            .unwrap_or_default()
        {
            if let Some(id) = reference.id().read() {
                identifiers.insert(id.to_string());
            }
        }
        for reference in reaction
            .products()
            .get()
            .map(|it| it.as_vec())
            .unwrap_or_default()
        {
            if let Some(id) = reference.id().read() {
                identifiers.insert(id.to_string());
            }
        }
        if let Some(list) = reaction.modifiers().get() {
            for reference in list.as_vec() {
                if let Some(id) = SBase::id(&reference).read() {
                    identifiers.insert(id.to_string());
                }
            }
        }
        if let Some(law) = reaction.kinetic_law().get() {
            if let Some(math) = law.math().get() {
                let mut cis = Vec::new();
                collect_ci(&math.xml_element().clone(), &mut cis);
                for ci in cis {
                    let Some(name) = attribute_id(&ci, "speciesReference") else {
                        continue;
                    };
                    if !identifiers.contains(name.as_str()) {
                        issues.push(SbmlIssue::new(
                            "multi-10202",
                            &ci,
                            format!(
                                "The <ci> element names 'multi:speciesReference=\"{name}\"', which \
                                 is not the identifier of a species reference of the reaction '{}'.",
                                shown_id(reaction.id().read())
                            ),
                        ));
                    }
                }
            }
        }
        let reactants = reaction
            .reactants()
            .get()
            .map(|it| it.as_vec())
            .unwrap_or_default();
        //  multi-21702: every class of species reference may name a compartment reference of the
        //  model, and a reactant is one of the three classes.
        for reactant in &reactants {
            if let Some(reference) = reactant.compartment_reference().read() {
                if index.compartment_reference(&reference).is_none() {
                    issues.push(SbmlIssue::new(
                        "multi-21702",
                        &reactant.xml_element().clone(),
                        format!(
                            "The reactant species reference names the compartment reference \
                             '{reference}', which the model does not define."
                        ),
                    ));
                }
            }
        }
        for product in reaction
            .products()
            .get()
            .map(|it| it.as_vec())
            .unwrap_or_default()
        {
            if let Some(list) = product.species_type_component_maps().get() {
                for map in list.as_vec() {
                    check_component_map(index, &reactants, &product, &map, issues);
                }
            }
            if let Some(reference) = product.compartment_reference().read() {
                if index.compartment_reference(&reference).is_none() {
                    issues.push(SbmlIssue::new(
                        "multi-21702",
                        &product.xml_element().clone(),
                        format!(
                            "The product species reference names the compartment reference \
                             '{reference}', which the model does not define."
                        ),
                    ));
                }
            }
        }
        if let Some(list) = reaction.modifiers().get() {
            for modifier in list.as_vec() {
                if let Some(reference) = modifier.compartment_reference().read() {
                    if index.compartment_reference(&reference).is_none() {
                        issues.push(SbmlIssue::new(
                            "multi-21702",
                            &modifier.xml_element().clone(),
                            format!(
                                "The modifier species reference names the compartment reference \
                                 '{reference}', which the model does not define."
                            ),
                        ));
                    }
                }
            }
        }
    }
    Ok(())
}

/// The rules about one component map of a product.
fn check_component_map(
    index: &ModelIndex,
    reactants: &[crate::core::SpeciesReference],
    product: &crate::core::SpeciesReference,
    map: &SpeciesTypeComponentMapInProduct,
    issues: &mut Vec<SbmlIssue>,
) {
    let element = map.xml_element().clone();
    let Some(reactant) = attribute_id(&element, "reactant") else {
        return;
    };
    let Some(reference) = reactants
        .iter()
        .find(|it| it.id().read().as_ref() == Some(&reactant))
    else {
        issues.push(SbmlIssue::new(
            "multi-21904",
            &element,
            format!(
                "The component map names the reactant 'multi:reactant=\"{reactant}\"', which is not \
                 a reactant species reference of its reaction."
            ),
        ));
        return;
    };
    let species = reference
        .species()
        .read()
        .and_then(|id| index.species(&id).cloned());
    if let Some(species) = &species {
        if let Some(type_id) = species.species_type().read() {
            if let Some(species_type) = index.species_type(&type_id) {
                if let Some(component) = attribute_id(&element, "reactantComponent") {
                    if index.component(species_type, component.as_str()).is_none() {
                        issues.push(SbmlIssue::new(
                            "multi-21905",
                            &element,
                            format!(
                                "The component map names the reactant component \
                                 'multi:reactantComponent=\"{component}\"', which is not a \
                                 component of the species type '{}' of the species '{}'.",
                                package_id(&species_type.xml_element().clone()),
                                shown_id(species.id().read())
                            ),
                        ));
                    }
                }
            }
        }
    }
    let product_type = species
        .as_ref()
        .and_then(|_| product.species().read())
        .and_then(|id| index.species(&id).cloned())
        .and_then(|it| it.species_type().read())
        .and_then(|it| index.species_type(&it).cloned());
    if let Some(product_type) = product_type {
        if let Some(component) = attribute_id(&element, "productComponent") {
            if index.component(&product_type, component.as_str()).is_none() {
                issues.push(SbmlIssue::new(
                    "multi-21906",
                    &element,
                    format!(
                        "The component map names the product component \
                         'multi:productComponent=\"{component}\"', which is not a component of the \
                         product's species type '{}'.",
                        package_id(&product_type.xml_element().clone())
                    ),
                ));
            }
        }
    }
}

/// Collect the `<ci>` elements of a Math element, at every depth.
fn collect_ci(element: &XmlElement, result: &mut Vec<XmlElement>) {
    for child in element.child_elements() {
        let name = child.tag_name().as_str().to_string();
        if name == "ci" {
            result.push(child.clone());
        }
        if name.as_str() == "math"
            || child
                .element()
                .namespace()
                .is_some_and(|it| it.uri() == crate::constants::namespaces::URL_MATHML)
        {
            collect_ci(&child, result);
        }
    }
}
