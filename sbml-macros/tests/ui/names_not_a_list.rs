use biodivine_lib_sbml::xml::XmlElement;
use biodivine_lib_sbml_macros::XmlWrapper;

const NS: (&str, &str) = ("ns", "http://example.org/ns");

#[derive(XmlWrapper)]
#[sbml_object(names = "a", namespace = NS)]
struct NamesNotAList(XmlElement);

fn main() {}
