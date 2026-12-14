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
    /// See [the module documentation](crate::core#resolving-references) for the scope of the
    /// search and the identifier spaces it skips.
    pub fn resolve_element(&self) -> Option<XmlElement> {
        resolve_untyped(self.element(), self.get_raw())
    }
}

fn resolve_typed<T: SbmlObject>(element: &XmlElement, raw: Option<String>) -> Option<T> {
    let raw = raw?;
    objects_of_model(element)
        .into_iter()
        .find(|it| T::matches_element(it) && has_sid(it, raw.trim()))
        .map(T::from)
}

fn resolve_untyped(element: &XmlElement, raw: Option<String>) -> Option<XmlElement> {
    let raw = raw?;
    objects_of_model(element)
        .into_iter()
        .find(|it| !has_own_identifier_space(it) && has_sid(it, raw.trim()))
}

/// The SBML objects of the model that contains `element`, in document order, or nothing when
/// `element` is outside every model.
fn objects_of_model(element: &XmlElement) -> Vec<XmlElement> {
    let mut current = Some(element.clone());
    while let Some(candidate) = current {
        if is_model(&candidate) {
            return candidate.recursive_child_elements_outside_payload();
        }
        current = candidate.parent();
    }
    Vec::new()
}

/// A core `<model>` or a `<comp:modelDefinition>`: an element that opens an `SId` namespace.
fn is_model(element: &XmlElement) -> bool {
    let namespace = element.namespace_url();
    match element.tag_name().as_str() {
        "model" => is_core_namespace(&namespace),
        "modelDefinition" => is_package_namespace_of(&namespace, "comp"),
        _ => false,
    }
}

/// The objects whose identifier is not in the `SId` namespace of the model.
fn has_own_identifier_space(element: &XmlElement) -> bool {
    let namespace = element.namespace_url();
    match element.tag_name().as_str() {
        "unitDefinition" | "localParameter" => is_core_namespace(&namespace),
        "port" => is_package_namespace_of(&namespace, "comp"),
        _ => false,
    }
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
