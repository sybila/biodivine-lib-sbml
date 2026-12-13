//! Read a small SBML document, report a missing attribute, repair it and print the updated XML.
//!
//! This is the self-contained example in the README. Run it with `cargo run --example basic_example`.
use biodivine_lib_sbml::xml::{OptionalXmlChild, RequiredXmlProperty};
use biodivine_lib_sbml::{Sbml, SbmlResult};

fn main() -> SbmlResult<()> {
    let source = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
                   level="3" version="2">
  <model id="example">
    <listOfCompartments>
      <compartment id="cell" size="1"/>
    </listOfCompartments>
  </model>
</sbml>"#;

    let document = Sbml::read_str(source)?;
    for issue in document.validate()? {
        println!("{}: {}", issue.rule(), issue.message());
    }

    // The cell has a fixed size, so we can supply the missing attribute.
    let model = document.model().get().expect("a model");
    let compartments = model.compartments().get().expect("a compartment list");
    compartments.get(0).constant().set(&true);

    assert!(document.validate()?.is_empty());
    println!("{}", document.to_xml_string()?);
    Ok(())
}
