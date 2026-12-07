use biodivine_lib_sbml::xml::XmlElement;
use biodivine_lib_sbml_macros::XmlWrapper;

const NS: (&str, &str) = ("ns", "http://example.org/ns");

#[derive(XmlWrapper)]
#[sbml_object(name = 42, namespace = NS)]
struct NameNotAString(XmlElement);

fn main() {}
