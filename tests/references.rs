//! Resolving a reference attribute to the object it names.
//!
//! The reference accessors of the crate return an `SId` property; `resolve::<T>()` and
//! `resolve_element()` turn its value into the object it names, in the model that contains the
//! attribute (the `Resolving references` section of the `core` module documentation). These tests
//! read documents through the public API and resolve core and package references, the identifier
//! spaces that are not the model's `SId` namespace, and the per-model scope of Hierarchical Model
//! Composition.

use biodivine_lib_sbml::comp::ModelDefinition;
use biodivine_lib_sbml::core::{
    AssignmentRule, Compartment, LocalParameter, Model, Parameter, SBase, SimpleSpeciesReference,
    Species, UnitDefinition,
};
use biodivine_lib_sbml::layout::{SpeciesGlyph, SpeciesReferenceGlyph};
use biodivine_lib_sbml::xml::{
    OptionalXmlChild, OptionalXmlProperty, RequiredXmlChild, RequiredXmlProperty, SbmlObject,
    XmlSubtype, XmlSupertype, XmlWrapper,
};
use biodivine_lib_sbml::{Sbml, URL_PACKAGE_COMP, URL_PACKAGE_LAYOUT, URL_SBML_CORE};

fn read(model: &str, rest: &str) -> Sbml {
    Sbml::read_str(&format!(
        r#"<sbml xmlns="{URL_SBML_CORE}" level="3" version="2"
                 xmlns:layout="{URL_PACKAGE_LAYOUT}" layout:required="false"
                 xmlns:comp="{URL_PACKAGE_COMP}" comp:required="true">
             <model id="m">{model}</model>{rest}
           </sbml>"#
    ))
    .expect("The test document is well formed.")
}

fn model_of(document: &Sbml) -> Model {
    document.model().get().expect("The document has a model.")
}

const COMPARTMENTS: &str = r#"
    <listOfCompartments>
      <compartment id="cell" constant="true"/>
      <compartment id="u" constant="true"/>
    </listOfCompartments>"#;

const SPECIES: &str = r#"
    <listOfSpecies>
      <species id="a" compartment="cell" hasOnlySubstanceUnits="false"
               boundaryCondition="false" constant="false"/>
    </listOfSpecies>"#;

#[test]
fn a_core_reference_resolves_to_the_object_of_the_requested_type() {
    let document = read(&format!("{COMPARTMENTS}{SPECIES}"), "");
    let species = model_of(&document).species().get().unwrap().get(0);

    let compartment = species.compartment().resolve::<Compartment>().unwrap();
    assert_eq!(compartment.id().get().as_str(), "cell");
    // The reference names a compartment, so it names no species and no parameter.
    assert!(species.compartment().resolve::<Species>().is_none());
    assert!(species.compartment().resolve::<Parameter>().is_none());

    let element = species.compartment().resolve_element().unwrap();
    assert!(Compartment::matches_element(&element));
}

#[test]
fn an_unset_or_dangling_reference_resolves_nothing() {
    let document = read(
        &format!(
            r#"{COMPARTMENTS}
            <listOfParameters><parameter id="p" constant="true"/></listOfParameters>
            <listOfRules><assignmentRule variable="missing"/></listOfRules>"#
        ),
        "",
    );
    let model = model_of(&document);
    let parameter = model.parameters().get().unwrap().get(0);
    assert!(parameter.units().resolve::<UnitDefinition>().is_none());
    assert!(parameter.units().resolve_element().is_none());

    let rule = model.rules().get().unwrap().get(0);
    let rule = rule.try_downcast::<AssignmentRule>().unwrap();
    assert!(rule.variable().resolve_element().is_none());
}

#[test]
fn a_unit_reference_resolves_in_its_own_identifier_space() {
    // `u` is the identifier of a compartment and of a unit definition, which the specification
    // allows: `UnitSId` and `SId` are separate namespaces.
    let document = read(
        &format!(
            r#"<listOfUnitDefinitions>
              <unitDefinition id="u">
                <listOfUnits>
                  <unit kind="second" exponent="1" scale="0" multiplier="1"/>
                </listOfUnits>
              </unitDefinition>
            </listOfUnitDefinitions>
            {COMPARTMENTS}
            <listOfParameters><parameter id="p" units="u" constant="true"/></listOfParameters>"#
        ),
        "",
    );
    let parameter = model_of(&document).parameters().get().unwrap().get(0);
    let unit = parameter.units().resolve::<UnitDefinition>().unwrap();
    assert_eq!(unit.id().get().unwrap().as_str(), "u");
    // The untyped lookup searches the `SId` namespace, where `u` is the compartment, although the
    // unit definition comes first in the document.
    let element = parameter.units().resolve_element().unwrap();
    assert!(Compartment::matches_element(&element));
}

#[test]
fn a_local_parameter_is_not_a_target() {
    let document = read(
        &format!(
            r#"{COMPARTMENTS}{SPECIES}
            <listOfRules><assignmentRule variable="k"/></listOfRules>
            <listOfReactions>
              <reaction id="r" reversible="false">
                <listOfReactants>
                  <speciesReference species="a" stoichiometry="1" constant="true"/>
                </listOfReactants>
                <kineticLaw>
                  <listOfLocalParameters><localParameter id="k" value="1"/></listOfLocalParameters>
                </kineticLaw>
              </reaction>
            </listOfReactions>"#
        ),
        "",
    );
    let model = model_of(&document);
    let rule = model.rules().get().unwrap().get(0);
    let rule = rule.try_downcast::<AssignmentRule>().unwrap();
    assert!(rule.variable().resolve_element().is_none());
    // Not even when asked for by type: a local identifier is scoped to its kinetic law.
    assert!(rule.variable().resolve::<LocalParameter>().is_none());

    let reaction = model.reactions().get().unwrap().get(0);
    let reactant = reaction.reactants().get().unwrap().get(0);
    assert_eq!(
        reactant
            .species()
            .resolve::<Species>()
            .unwrap()
            .id()
            .get()
            .as_str(),
        "a"
    );
}

#[test]
fn a_package_reference_resolves_to_core_and_package_objects() {
    let document = read(
        &format!(
            r#"{COMPARTMENTS}{SPECIES}
            <layout:listOfLayouts>
              <layout:layout layout:id="l">
                <layout:dimensions layout:width="10" layout:height="10"/>
                <layout:listOfSpeciesGlyphs>
                  <layout:speciesGlyph layout:id="sg" layout:species="a"/>
                </layout:listOfSpeciesGlyphs>
                <layout:listOfReactionGlyphs>
                  <layout:reactionGlyph layout:id="rg">
                    <layout:listOfSpeciesReferenceGlyphs>
                      <layout:speciesReferenceGlyph layout:id="srg" layout:speciesGlyph="sg"/>
                    </layout:listOfSpeciesReferenceGlyphs>
                  </layout:reactionGlyph>
                </layout:listOfReactionGlyphs>
              </layout:layout>
            </layout:listOfLayouts>"#
        ),
        "",
    );
    let layout = model_of(&document).layouts().get().unwrap().get(0);
    let glyph = layout.species_glyphs().get().unwrap().get(0);
    let species = glyph.species().resolve::<Species>().unwrap();
    assert_eq!(species.id().get().as_str(), "a");

    // A package object's identifier is the qualified `layout:id`.
    let reaction_glyph = layout.reaction_glyphs().get().unwrap().get(0);
    let reference: SpeciesReferenceGlyph = reaction_glyph.species_reference_glyphs().get().get(0);
    let target = reference.species_glyph().resolve::<SpeciesGlyph>().unwrap();
    assert_eq!(target.id().get().as_str(), "sg");
}

#[test]
fn a_reference_resolves_in_the_model_that_contains_it() {
    // The main model and the model definition both have a compartment `cell`; each species
    // resolves to the compartment of its own model.
    let document = read(
        &format!(
            r#"{COMPARTMENTS}{SPECIES}
            <listOfRules><assignmentRule variable="b"/></listOfRules>"#
        ),
        r#"<comp:listOfModelDefinitions>
             <comp:modelDefinition id="inner">
               <listOfCompartments>
                 <compartment id="cell" name="inner cell" constant="true"/>
               </listOfCompartments>
               <listOfSpecies>
                 <species id="b" compartment="cell" hasOnlySubstanceUnits="false"
                          boundaryCondition="false" constant="false"/>
               </listOfSpecies>
             </comp:modelDefinition>
           </comp:listOfModelDefinitions>"#,
    );
    let outer = model_of(&document).species().get().unwrap().get(0);
    let outer = outer.compartment().resolve::<Compartment>().unwrap();
    assert_eq!(outer.name().get(), None);

    let definition: ModelDefinition = document.model_definitions().get().unwrap().get(0);
    let inner: Model = definition.upcast();
    let inner = inner.species().get().unwrap().get(0);
    assert_eq!(inner.id().get().as_str(), "b");
    let inner = inner.compartment().resolve::<Compartment>().unwrap();
    assert_eq!(inner.name().get().as_deref(), Some("inner cell"));

    // A reference of the main model does not see the definition's species.
    let rule = model_of(&document).rules().get().unwrap().get(0);
    let rule = rule.try_downcast::<AssignmentRule>().unwrap();
    assert!(rule.variable().resolve::<Species>().is_none());
    assert!(rule.variable().resolve_element().is_none());
}

/// A model definition belongs in the `<sbml>` container, but a document may write one inside the
/// main `<model>`. Its objects are still in an identifier space of their own: a reference of the
/// main model does not see them, and a reference inside the definition resolves there.
#[test]
fn a_model_definition_nested_in_a_model_is_its_own_scope() {
    let document = read(
        &format!(
            r#"{COMPARTMENTS}{SPECIES}
            <listOfRules><assignmentRule variable="b"/></listOfRules>
            <comp:listOfModelDefinitions>
              <comp:modelDefinition id="inner">
                <listOfCompartments>
                  <compartment id="inside" constant="true"/>
                </listOfCompartments>
                <listOfSpecies>
                  <species id="b" compartment="inside" hasOnlySubstanceUnits="false"
                           boundaryCondition="false" constant="false"/>
                  <species id="c" compartment="u" hasOnlySubstanceUnits="false"
                           boundaryCondition="false" constant="false"/>
                </listOfSpecies>
              </comp:modelDefinition>
            </comp:listOfModelDefinitions>"#
        ),
        "",
    );
    let model = model_of(&document);
    let rule = model.rules().get().unwrap().get(0);
    let rule = rule.try_downcast::<AssignmentRule>().unwrap();
    assert!(rule.variable().resolve::<Species>().is_none());
    assert!(rule.variable().resolve_element().is_none());

    // The definition's species, reached through the XML layer because the typed view reads model
    // definitions from the `<sbml>` container only.
    let nested: Vec<Species> = model
        .xml_element()
        .child_elements()
        .into_iter()
        .filter(|it| it.tag_name() == "listOfModelDefinitions")
        .flat_map(|it| it.child_elements())
        .flat_map(|it| it.child_elements())
        .filter(|it| it.tag_name() == "listOfSpecies")
        .flat_map(|it| it.child_elements())
        .map(Species::from)
        .collect();
    assert_eq!(nested.len(), 2);
    let inside = nested[0].compartment().resolve::<Compartment>().unwrap();
    assert_eq!(inside.id().get().as_str(), "inside");
    // `u` is a compartment of the main model, not of the definition.
    assert!(nested[1].compartment().resolve::<Compartment>().is_none());
}
