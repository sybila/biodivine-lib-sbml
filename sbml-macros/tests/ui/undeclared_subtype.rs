use biodivine_lib_sbml::xml::XmlElement;
use biodivine_lib_sbml_macros::XmlWrapper;

const NS: (&str, &str) = ("ns", "http://example.org/ns");

// A subtype without a declaration has no identity to accept, so it cannot be named.
#[derive(XmlWrapper)]
struct Undeclared(XmlElement);

#[derive(XmlWrapper)]
#[sbml_object(name = "base", namespace = NS, list_subtypes = [Undeclared])]
struct Base(XmlElement);

fn main() {}
