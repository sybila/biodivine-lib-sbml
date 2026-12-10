use biodivine_lib_sbml::xml::XmlElement;
use biodivine_lib_sbml_macros::XmlWrapper;

#[derive(XmlWrapper)]
struct NamedField {
    inner: XmlElement,
}

fn main() {}
