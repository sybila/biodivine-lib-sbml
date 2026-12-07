use biodivine_lib_sbml_macros::XmlWrapper;

#[derive(XmlWrapper)]
union BadUnion {
    a: u8,
}

fn main() {}
