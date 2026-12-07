//! A composed model, walked as objects.
//!
//! The Hierarchical Model Composition package (`comp`) lets a document hold several models: some are
//! *definitions* that exist for later use, and a model *instantiates* them as **submodels**. This
//! example reads the specification's own `eg-ports` document, `test-inputs/comp/eg-ports.xml`, and
//! walks it the way a user of the library would: it lists the definitions beside the model, resolves
//! each submodel's `modelRef` to the definition it names, reads the ports of a model, and follows a
//! replacement from the object that is replaced to the submodel component that replaces it.
//!
//! The point it makes is the one a reader of `Model::submodels()` alone would miss: **the content of
//! a composed model is not all inside `<model>`**. Every `<comp:modelDefinition>` is a whole model,
//! with its own compartments, species and reactions, and it is a child of `<sbml>`, beside the
//! document's model. A walk of `model.species()` therefore reports nothing for the species that live
//! in a definition; to reach those, take the definition's `Model` view ([`ModelDefinition::upcast`])
//! and read it like any other model.
//!
//! Run it with `cargo run --example composition`.
//!
//! ```text
//! definitions: 1 external (ExtMod1) and 1 in this file (simple)
//! definition simple: 1 compartment(s), 2 species, 4 port(s), 0 submodel(s)
//! port S_port points through idRef Some("S")
//! ...
//! replacement: species S of model complexified is replaced by port Some("S_port") of submodel B
//! model complexified: submodel A -> ExtMod1 (external definition)
//! model complexified: submodel B -> simple (definition of this document)
//! validation: 0 issue(s)
//! ```
use biodivine_lib_sbml::comp::{ModelDefinition, SBaseRef};
use biodivine_lib_sbml::core::{Model, SBase};
use biodivine_lib_sbml::xml::{
    OptionalXmlChild, OptionalXmlProperty, RequiredXmlProperty, XmlSubtype,
};
use biodivine_lib_sbml::Sbml;

fn main() {
    let path = "test-inputs/comp/eg-ports.xml";
    let document = Sbml::read_path(path).expect("The example document is readable.");
    let model = document
        .model()
        .get()
        .expect("The example document has a model.");

    // The definitions live beside the model, as children of `<sbml>`, and there are two kinds: one
    // in this file, and one in another file (`comp:source`).
    let definitions = document
        .model_definitions()
        .get()
        .map(|it| it.as_vec())
        .unwrap_or_default();
    let external = document
        .external_model_definitions()
        .get()
        .map(|it| it.as_vec())
        .unwrap_or_default();
    println!(
        "definitions: {} external ({}) and {} in this file ({})",
        external.len(),
        external
            .iter()
            .map(|it| it.id().get().to_string())
            .collect::<Vec<_>>()
            .join(", "),
        definitions.len(),
        definitions
            .iter()
            .map(|it| it.upcast().id().get().map(String::from).unwrap_or_default())
            .collect::<Vec<_>>()
            .join(", ")
    );

    // A definition *is* a model, under another element name: `upcast` gives the core view, so the
    // whole core API is available on it - including the model's own submodels and ports.
    for definition in definitions.iter() {
        let as_model: Model = definition.upcast();
        let id = as_model.id().get().map(String::from).unwrap_or_default();
        println!(
            "definition {id}: {} compartment(s), {} species, {} port(s), {} submodel(s)",
            as_model
                .compartments()
                .get()
                .map(|it| it.len())
                .unwrap_or(0),
            as_model.species().get().map(|it| it.len()).unwrap_or(0),
            as_model.ports().get().map(|it| it.len()).unwrap_or(0),
            as_model.submodels().get().map(|it| it.len()).unwrap_or(0),
        );

        // A port is the definition's declared interface, and it is an `SBaseRef` with an identifier
        // of its own, so the reference it carries is read through the upcast to the supertype.
        for port in as_model
            .ports()
            .get()
            .map(|it| it.as_vec())
            .unwrap_or_default()
        {
            let reference: SBaseRef = port.upcast();
            println!(
                "port {} points through idRef {:?}",
                port.id().get(),
                reference.id_ref().get().map(String::from)
            );
        }

        // Any object of the document may state that a component of a submodel replaces it, and the
        // statement is read from the object that is replaced.
        for species in as_model
            .species()
            .get()
            .map(|it| it.as_vec())
            .unwrap_or_default()
        {
            if let Some(replaced_by) = species.replaced_by().get() {
                let reference: SBaseRef = replaced_by.upcast();
                println!(
                    "replacement: species {} of the model is replaced by port {:?} of submodel {}",
                    species.id().get(),
                    reference.port_ref().get().map(String::from),
                    replaced_by.submodel_ref().get()
                );
            }
        }
    }

    let model_id = model.id().get().map(String::from).unwrap_or_default();
    // The document's own model carries replacements too: its species are replaced by components of
    // the submodels it instantiates, which is what makes a composed model more than the sum of its
    // parts.
    for species in model
        .species()
        .get()
        .map(|it| it.as_vec())
        .unwrap_or_default()
    {
        if let Some(replaced_by) = species.replaced_by().get() {
            let reference: SBaseRef = replaced_by.upcast();
            println!(
                "replacement: species {} of model {model_id} is replaced by port {:?} of submodel {}",
                species.id().get(),
                reference.port_ref().get().map(String::from),
                replaced_by.submodel_ref().get()
            );
        }
    }

    // A submodel names its definition by identifier. The library reads the identifier and does not
    // resolve it, so the caller does: here, against the two lists above.
    for submodel in model
        .submodels()
        .get()
        .map(|it| it.as_vec())
        .unwrap_or_default()
    {
        let target = submodel.model_ref().get().to_string();
        let external_target = external
            .iter()
            .any(|it| it.id().get().to_string() == target);
        let local_target = target == model_id
            || definitions.iter().any(|it: &ModelDefinition| {
                it.upcast().id().get().map(String::from) == Some(target.clone())
            });
        println!(
            "model {model_id}: submodel {} -> {target} ({})",
            submodel.id().get(),
            match (external_target, local_target) {
                (true, _) => "external definition",
                (false, true) => "definition of this document",
                (false, false) => "MISSING",
            }
        );
        assert!(
            external_target || local_target,
            "every submodel names a definition"
        );
    }

    // Finally, what validation says: the package is typed, so nothing reports its content as
    // unchecked, and the rules this crate checks accept the document.
    let issues = document
        .validate()
        .expect("Validation is not cancelled here.");
    println!("validation: {} issue(s)", issues.len());
    for issue in issues.iter() {
        println!(
            "  {} [{:?}] {}",
            issue.rule(),
            issue.severity(),
            issue.message()
        );
    }
}
