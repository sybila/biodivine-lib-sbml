//! The `resolve` and `resolve_element` methods of a reference property.
//!
//! What they do, the scope of the search and the references they leave alone are documented once,
//! in the `Resolving references` section of the [`crate::core`] module page, which is where a reader
//! of the API finds them; this file is the implementation.

use crate::constants::namespaces::{is_core_namespace, is_package_namespace_of};
use crate::core::SId;
use crate::xml::{OptionalSbmlProperty, RequiredSbmlProperty, SbmlObject, XmlElement, XmlProperty};

impl OptionalSbmlProperty<'_, SId> {
    /// The object of type `T` that this reference names in the model that contains it, or `None`
    /// if the attribute is unset or names no object of that type.
    ///
    /// See [the module documentation](crate::core#resolving-references) for the scope of the
    /// search.
    ///
    /// ```rust
    /// use biodivine_lib_sbml::core::{Compartment, Species};
    /// use biodivine_lib_sbml::xml::{OptionalXmlChild, RequiredXmlProperty};
    /// use biodivine_lib_sbml::Sbml;
    ///
    /// let document = Sbml::read_str(r#"
    ///     <sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
    ///       <model id="m">
    ///         <listOfCompartments><compartment id="cell" constant="true"/></listOfCompartments>
    ///         <listOfSpecies>
    ///           <species id="a" compartment="cell" hasOnlySubstanceUnits="false"
    ///                    boundaryCondition="false" constant="false"/>
    ///         </listOfSpecies>
    ///       </model>
    ///     </sbml>"#).unwrap();
    /// let species = document.model().get().unwrap().species().get().unwrap().get(0);
    /// let compartment: Compartment = species.compartment().resolve().unwrap();
    /// assert_eq!(compartment.id().get().as_str(), "cell");
    /// // The reference names no species.
    /// assert!(species.compartment().resolve::<Species>().is_none());
    /// ```
    pub fn resolve<T: SbmlObject>(&self) -> Option<T> {
        resolve_typed(self.element(), self.get_raw())
    }

    /// The element this reference names in the `SId` namespace of the model that contains it, or
    /// `None` if the attribute is unset or names no element.
    ///
    /// Only the `SId` namespace is searched, so this is not the lookup for a unit reference (a
    /// `units`, `substanceUnits`, `timeUnits` or similar attribute, typed `UnitSIdRef`): it would
    /// answer with an object that merely shares the identifier, or `None`. Use
    /// `resolve::<UnitDefinition>()` for those.
    ///
    /// See [the module documentation](crate::core#resolving-references) for the scope of the
    /// search and the identifier spaces it skips.
    pub fn resolve_element(&self) -> Option<XmlElement> {
        resolve_untyped(self.element(), self.get_raw())
    }
}

impl RequiredSbmlProperty<'_, SId> {
    /// The object of type `T` that this reference names in the model that contains it, or `None`
    /// if the attribute is unset or names no object of that type.
    ///
    /// See [the module documentation](crate::core#resolving-references) for the scope of the
    /// search, and [`OptionalSbmlProperty::resolve`] for an example.
    pub fn resolve<T: SbmlObject>(&self) -> Option<T> {
        resolve_typed(self.element(), self.get_raw())
    }

    /// The element this reference names in the `SId` namespace of the model that contains it, or
    /// `None` if the attribute is unset or names no element.
    ///
    /// Only the `SId` namespace is searched, so this is not the lookup for a unit reference (a
    /// `units`, `substanceUnits`, `timeUnits` or similar attribute, typed `UnitSIdRef`): it would
    /// answer with an object that merely shares the identifier, or `None`. Use
    /// `resolve::<UnitDefinition>()` for those.
    ///
    /// See [the module documentation](crate::core#resolving-references) for the scope of the
    /// search and the identifier spaces it skips.
    pub fn resolve_element(&self) -> Option<XmlElement> {
        resolve_untyped(self.element(), self.get_raw())
    }
}

fn resolve_typed<T: SbmlObject>(element: &XmlElement, raw: Option<String>) -> Option<T> {
    let raw = raw?;
    find_in_model(element, |it| {
        T::matches_element(it) && !is_local_parameter(it) && has_sid(it, raw.trim())
    })
    .map(T::from)
}

fn resolve_untyped(element: &XmlElement, raw: Option<String>) -> Option<XmlElement> {
    let raw = raw?;
    find_in_model(element, |it| {
        !has_own_identifier_space(it) && has_sid(it, raw.trim())
    })
}

/// The first SBML object, in document order, of the model that contains `element` for which
/// `matches` holds, or `None` when there is none or `element` is outside every model.
///
/// The walk is lazy: it stops at the first match and holds only the pending siblings, so a
/// reference that resolves early costs little and no list of the model's objects is built.
/// It skips free-form payload (notes, annotations) and does not enter a nested model: a
/// `<comp:modelDefinition>` belongs in the `<sbml>` container, but a document that writes one
/// inside a `<model>` must still not let a reference of the outer model see the definition's
/// objects, which have an `SId` namespace of their own.
fn find_in_model(
    element: &XmlElement,
    mut matches: impl FnMut(&XmlElement) -> bool,
) -> Option<XmlElement> {
    let mut current = Some(element.clone());
    let model = loop {
        let candidate = current?;
        if is_model(&candidate) {
            break candidate;
        }
        current = candidate.parent();
    };
    // A work stack, children pushed in reverse so that it pops them in document order.
    let mut pending: Vec<XmlElement> = model.child_elements().into_iter().rev().collect();
    while let Some(next) = pending.pop() {
        if next.is_free_form_payload() || is_model(&next) {
            continue;
        }
        if matches(&next) {
            return Some(next);
        }
        pending.extend(next.child_elements().into_iter().rev());
    }
    None
}

/// A core `<model>` or a `<comp:modelDefinition>`: an element that opens an `SId` namespace.
///
/// Shared with the scan and the rename of [`crate::references`], which keep to the same scope.
pub(crate) fn is_model(element: &XmlElement) -> bool {
    let namespace = element.namespace_url();
    match element.tag_name().as_str() {
        "model" => is_core_namespace(&namespace),
        "modelDefinition" => is_package_namespace_of(&namespace, "comp"),
        _ => false,
    }
}

/// The objects whose identifier is not in the `SId` namespace of the model.
///
/// Shared with the rename of [`crate::references`], which keeps to the same identifier spaces.
pub(crate) fn has_own_identifier_space(element: &XmlElement) -> bool {
    let namespace = element.namespace_url();
    match element.tag_name().as_str() {
        "unitDefinition" | "localParameter" => is_core_namespace(&namespace),
        "port" => is_package_namespace_of(&namespace, "comp"),
        _ => false,
    }
}

/// A local parameter: its identifier is scoped to one kinetic law, and two kinetic laws of a model
/// may use the same one, so a model-wide search has no single answer and neither lookup returns
/// one. (Unit definitions and ports, the other objects with an identifier space of their own, are
/// unique in the model, so `resolve::<UnitDefinition>()` and `resolve::<Port>()` find them.)
fn is_local_parameter(element: &XmlElement) -> bool {
    element.tag_name() == "localParameter" && is_core_namespace(&element.namespace_url())
}

/// `true` if the `id` attribute of `element` is `value`: the unprefixed attribute, or a
/// package-qualified one (a package element may write its identifier as `layout:id`).
fn has_sid(element: &XmlElement, value: &str) -> bool {
    element
        .element()
        .attributes_with_local_name("id")
        .iter()
        .any(|(name, attribute)| {
            attribute.as_str().trim() == value
                && name.namespace().is_none_or(|namespace| {
                    crate::constants::namespaces::is_well_formed_sbml_namespace(namespace.uri())
                })
        })
}
