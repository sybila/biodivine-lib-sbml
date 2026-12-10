//! The tour: read a document, validate it, walk the model, edit it and write it back.
//!
//! This is the program the front page of the crate (`README.md`) shows, and the shortest path
//! through the parts of the API a program meets first:
//!
//!  1. `Sbml::read_path` reads a document - here `test-inputs/model.sbml`, a Level 3 Version 2
//!     model of the p53-mdm2 network that declares the `qual` package.
//!  2. `Sbml::validate` reports what the document breaks, under the specification's own rule ids.
//!  3. the typed object model is walked: the model, its species and compartments, and a package's
//!     `listOfQualitativeSpecies` read as raw XML, because that package is typed elsewhere.
//!  4. a `Species` is created, added to the model, and the document is printed back as XML.
//!
//! Run it from the crate root, because the path it reads is relative to the working directory:
//! `cargo run --example basic_example`.
use biodivine_lib_sbml::core::{SBase, SId, Species};
use biodivine_lib_sbml::xml::{
    OptionalDynamicChild, OptionalXmlChild, OptionalXmlProperty, RequiredXmlProperty,
    XmlChildDefault, XmlElement, XmlList, XmlWrapper,
};
use biodivine_lib_sbml::Sbml;

fn main() {
    // Two other fixtures to try - the second is the crate's largest:
    // let doc = Sbml::read_path("test-inputs/COVID19_immunotherapy_Mathematical_Model.xml").unwrap();
    // let doc = Sbml::read_path("test-inputs/cholesterol_metabolism_and_atherosclerosis.xml").unwrap();
    let path = "./test-inputs/model.sbml";
    let doc = Sbml::read_path(path).expect("The example document is readable.");

    // First, we want to know if the document we
    // just read is valid SBML. Validating can be cancelled (see the
    // `cancel-this` crate), so it returns a `Result`; this example
    // registers no cancellation trigger.
    let issues = doc
        .validate()
        .expect("The validation cannot be cancelled here.");
    if !issues.is_empty() {
        // Note that these could be just warnings/notes.
        // You can check `SbmlIssue::severity` of each item
        // to detect fatal errors.
        eprintln!("This document has issues:");
        for issue in issues {
            eprintln!("{:?}", issue);
        }
    }

    let model = doc
        .model()
        .get()
        // This is strange but allowed by the specification.
        .expect("This document does not contain any model.");

    // Note that individual lists of model components
    // are also optional in the specification. Here,
    // an empty list is created if it does not exist.
    let species = model.species().get_or_create();
    let compartments = model.compartments().get_or_create();
    println!(
        "This model has {} compartments and {} species.",
        compartments.len(),
        species.len(),
    );

    // We can use `DynamicProperty` and `DynamicChild` to access
    // items that are not in the SBML core specification.

    // For example, here, we are reading the list of qualitative species defined
    // in the sbml-qual package as a "generic" list of `XmlElement` objects.
    let qual_species: OptionalDynamicChild<XmlList<XmlElement>> =
        OptionalDynamicChild::new(model.xml_element(), "listOfQualitativeSpecies");
    println!(
        "This model has {} qualitative species.",
        qual_species.get_or_create().len(),
    );

    // We can also modify the model.

    // First, create a new instance of a `Species` object.
    let species_id = SId::try_from("sp_1").unwrap();
    let compartment_id = compartments.get(0).id().get();
    let s = Species::new(model.xml_element().document(), &species_id, &compartment_id);
    let species_name = "MySpecies".to_string();
    s.name().set_some(&species_name);

    // Then, add it to the current list of species.
    species.push(s);
    assert_eq!(species.get(0).name().get(), Some(species_name));

    // Finally, we can print the model back as XML:
    let xml_string = doc.to_xml_string().expect("Encoding error.");

    println!("{} ... ", xml_string.chars().take(200).collect::<String>());
}
