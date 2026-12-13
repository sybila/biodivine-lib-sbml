//! Add a core species to a model that already contains qualitative species.
//!
//! Run `cargo run --example add_species` from the repository root to read the p53-mdm2 model.
use biodivine_lib_sbml::core::{SBase, SId, Species};
use biodivine_lib_sbml::xml::{
    OptionalXmlChild, OptionalXmlProperty, RequiredXmlProperty, XmlChildDefault, XmlWrapper,
};
use biodivine_lib_sbml::{Sbml, SbmlResult};

fn main() -> SbmlResult<()> {
    let document = Sbml::read_path("test-inputs/model.sbml")?;
    let model = document.model().get().expect("the example model");

    // Qualitative species and core species live in separate lists.
    let qual_count = model.qual_species().get().map_or(0, |list| list.len());
    let compartments = model.compartments().get().expect("a compartment list");
    println!("Compartments: {}", compartments.len());
    println!("Qualitative species: {qual_count}");

    // Create the species in the same XML document as its compartment.
    let compartment_id = compartments.get(0).id().get();
    let species_id = SId::try_from("sp_1").expect("a valid species identifier");
    let new_species = Species::new(model.xml_element().document(), &species_id, &compartment_id);
    new_species.name().set_some(&"MySpecies".to_string());

    // The example model has no core species yet. Create the list when we need it.
    let species = model.species().get_or_create();
    species.push(new_species);

    // Read the serialized model back to check that the new species is there.
    let saved = Sbml::read_str(&document.to_xml_string()?)?;
    let model = saved.model().get().expect("the saved model");
    let species = model.species().get().expect("the new species list");
    assert_eq!(species.get(0).id().get(), species_id);
    println!("Added {species_id} to compartment {compartment_id}.");
    Ok(())
}
