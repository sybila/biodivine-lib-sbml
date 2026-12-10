use biodivine_lib_sbml::xml::XmlElement;
use biodivine_lib_sbml_macros::XmlWrapper;

#[derive(XmlWrapper)]
#[sbml_object(name = "a")]
struct MissingNamespace(XmlElement);

fn main() {}
