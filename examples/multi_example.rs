//! A composed species, walked as objects.
//!
//! The `multi` package makes a species a *structure*: a species type declares the components, the
//! components declare the states they can be in, and the species states which state it is in. This
//! example reads the document the crate's tests use, `test-inputs/multi/composed-species.sbml`, and
//! walks it the way a modelling tool would: it finds the species, follows its `multi:speciesType`
//! to the declaration, lists the components of that declaration, reads the states of the species,
//! and then *writes* a state into one of them and prints the document back.
//!
//! The point it makes is the one an accessor list does not: **the state of a species is not in the
//! species element**. The species says "I am a receptor, and my site 2 is phosphorylated"; *what*
//! `P` means, and which states the site could have been in, is in the species type and its feature
//! types. A reader that only walks `species_features()` sees identifiers; a reader that resolves
//! them sees the model.
//!
//! Run it with `cargo run --example multi_example`.
//!
//! ```text
//! species receptor_U_P is a receptor
//! component site1 is a site_type
//! component site2 is a site_type
//! site_type is a binding site: its instances cannot be composed
//! state phospho of site1 is U, one of [U, P]
//! state phospho of site2 is P, one of [U, P]
//! outward binding site site1 is unbound
//! wrote the document back: 2 state(s) are now P
//! ```
use biodivine_lib_sbml::core::Species;
use biodivine_lib_sbml::multi::{BindingSiteSpeciesType, SpeciesFeature, SpeciesType};
use biodivine_lib_sbml::xml::{
    OptionalXmlChild, OptionalXmlProperty, RequiredXmlProperty, XmlSubtype, XmlSupertype,
};
use biodivine_lib_sbml::Sbml;
use std::collections::BTreeSet;

fn main() {
    let path = "test-inputs/multi/composed-species.sbml";
    let document = Sbml::read_path(path).expect("The example document is readable.");
    let model = document
        .model()
        .get()
        .expect("The example document has a model.");

    // The species types of the model, keyed by identifier, so that a reference can be resolved.
    let species_types = model
        .species_types()
        .get()
        .expect("The document declares species types")
        .as_vec();
    let declared_types = species_types
        .iter()
        .map(|it| it.id().get().as_str().to_string())
        .collect::<BTreeSet<_>>();

    // The species, and the type it declares.
    let species: Species = model
        .species()
        .get()
        .expect("The document has species")
        .as_vec()
        .into_iter()
        .find(|it| it.id().get().as_str() == "receptor_U_P")
        .expect("The document declares the receptor");
    let type_id = species
        .species_type()
        .get()
        .expect("The species declares its type");
    let receptor_type = species_types
        .iter()
        .find(|it| it.id().get() == type_id)
        .expect("The species names a type of the document");
    println!(
        "species {} is a {}",
        species.id().get().as_str(),
        type_id.as_str()
    );

    // The components of the type, and the type each of them instantiates.
    let components = receptor_type
        .species_type_instances()
        .get()
        .expect("The receptor type is composed")
        .as_vec();
    for component in components.iter() {
        let component_type = component.species_type().get();
        assert!(
            declared_types.contains(component_type.as_str()),
            "Every component instantiates a species type of the model."
        );
        println!(
            "component {} is a {}",
            component.id().get().as_str(),
            component_type.as_str()
        );
    }

    // A binding site is an atomic component: this is the one rule that separates the two classes of
    // the hierarchy, and it is a property of the element name, not of an attribute.
    for species_type in species_types.iter() {
        if let Some(binding_site) = species_type.try_downcast::<BindingSiteSpeciesType>() {
            assert!(
                binding_site
                    .upcast()
                    .species_type_instances()
                    .get()
                    .is_none(),
                "A binding site declares no components."
            );
            println!(
                "{} is a binding site: its instances cannot be composed",
                binding_site.upcast().id().get().as_str()
            );
        }
    }

    // The states of the species, and the permitted values of each of them.
    let features = species
        .species_features()
        .get()
        .expect("The species states its states")
        .as_vec()
        .into_iter()
        .filter_map(|it| it.try_downcast::<SpeciesFeature>())
        .collect::<Vec<_>>();
    for feature in features.iter() {
        let feature_type = feature.species_feature_type().get();
        let component = feature
            .component()
            .get()
            .expect("The example names the component");
        // The permitted values of the state are declared by the species type of the component.
        let permitted = permitted_values(
            &species_types,
            receptor_type,
            component.as_str(),
            feature_type.as_str(),
        )
        .expect("The state is declared by the type the component instantiates");
        let stated = feature
            .values()
            .get()
            .expect("The feature states a value")
            .as_vec()
            .into_iter()
            .map(|it| it.value().get().as_str().to_string())
            .collect::<Vec<_>>();
        println!(
            "state {} of {} is {}, one of [{}]",
            feature_type.as_str(),
            component.as_str(),
            stated.join(", "),
            permitted.join(", ")
        );
    }

    // The outward binding sites of the species: the sites a partner may bind to.
    for site in species
        .outward_binding_sites()
        .get()
        .expect("The example declares one outward binding site")
        .as_vec()
    {
        println!(
            "outward binding site {} is {}",
            site.component().get().as_str(),
            site.binding_status()
                .get()
                .map(|it| it.to_string())
                .unwrap_or_else(|| "not stated".to_string())
        );
    }

    // The edit: site 1 becomes phosphorylated. The value is set on the feature, which is a view of
    // the document, so the document is the thing that changes.
    let edited = features
        .iter()
        .find(|it| {
            it.component()
                .get()
                .is_some_and(|component| component.as_str() == "site1")
        })
        .expect("The species has a state for site 1");
    let value = edited
        .values()
        .get()
        .expect("The feature states a value")
        .get(0);
    value
        .value()
        .set(&biodivine_lib_sbml::core::SId::try_from("P".to_string()).expect("P is an SId"));

    // The write. The serialized text is what proves the edit reached the document, so the example
    // counts the states it wrote rather than asking the object it just set.
    let before_text = Sbml::read_path(path)
        .expect("The example document is readable.")
        .to_xml_string()
        .expect("The document encodes");
    let after_text = document.to_xml_string().expect("The document encodes");
    assert_ne!(before_text, after_text, "The edit changed the document.");
    let written = occurrences(&after_text, r#"multi:value="P""#);
    println!("wrote the document back: {written} state(s) are now P");
    assert_eq!(
        (occurrences(&before_text, r#"multi:value="P""#), written),
        (1, 2),
        "Site 2 was P and site 1 is P now: {after_text}"
    );
    assert_eq!(
        occurrences(&after_text, r#"multi:value="U""#),
        0,
        "No state is U any more: {after_text}"
    );
    let reread = Sbml::read_str(&after_text).expect("The edited document is readable.");
    let reread_species = reread
        .model()
        .get()
        .expect("The edited document has a model")
        .species()
        .get()
        .expect("The edited document has species");
    assert!(
        reread_species.as_vec().iter().any(|it| {
            it.species_features()
                .get()
                .map(|list| {
                    list.as_vec().into_iter().any(|feature| {
                        feature
                            .try_downcast::<SpeciesFeature>()
                            .and_then(|it| it.values().get())
                            .map(|values| {
                                values
                                    .as_vec()
                                    .into_iter()
                                    .any(|it| it.value().get().as_str() == "P")
                            })
                            .unwrap_or(false)
                    })
                })
                .unwrap_or(false)
        }),
        "The edit of the state survives the write."
    );
}

/// The identifiers of the values the feature type `feature_type` of `component` permits.
///
/// The declaration is two steps away from the state: the component names a species type, and that
/// type declares the feature types of its components. This function walks the two steps, which is
/// the resolution the accessors do not do for the caller: a `SpeciesType` does not know the model,
/// so the model's list of species types is handed to it.
fn permitted_values(
    species_types: &[SpeciesType],
    composing_type: &SpeciesType,
    component: &str,
    feature_type: &str,
) -> Option<Vec<String>> {
    let instance = composing_type
        .species_type_instances()
        .get()?
        .as_vec()
        .into_iter()
        .find(|it| it.id().get().as_str() == component)?;
    let component_type = instance.species_type().get();
    let component_type = species_types
        .iter()
        .find(|it| it.id().get() == component_type)?;
    let feature_type = component_type
        .species_feature_types()
        .get()?
        .as_vec()
        .into_iter()
        .find(|it| it.id().get().as_str() == feature_type)?;
    Some(
        feature_type
            .possible_species_feature_values()
            .get()
            .expect("The example declares the permitted values")
            .as_vec()
            .into_iter()
            .map(|value| value.id().get().as_str().to_string())
            .collect(),
    )
}

/// The number of occurrences of `needle` in `text`.
fn occurrences(text: &str, needle: &str) -> usize {
    text.match_indices(needle).count()
}
