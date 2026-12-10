use biodivine_lib_sbml::xml::XmlElement;
use biodivine_lib_sbml_macros::XmlWrapper;

const NS: (&str, &str) = ("ns", "http://example.org/ns");

#[derive(XmlWrapper)]
#[sbml_object(name = "a", namespace = NS, constructor = 3)]
struct ConstructorNotBool(XmlElement);

fn main() {}
