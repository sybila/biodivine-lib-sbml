use biodivine_lib_sbml::xml::XmlElement;
use biodivine_lib_sbml_macros::XmlWrapper;

#[derive(XmlWrapper)]
#[sbml_object]
struct BareAttribute(XmlElement);

fn main() {}
