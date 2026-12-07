use biodivine_lib_sbml::xml::XmlElement;
use biodivine_lib_sbml_macros::XmlWrapper;

#[derive(XmlWrapper)]
#[sbml_object(name = "a", namespace = 1 +)]
struct BadNamespaceExpr(XmlElement);

fn main() {}
