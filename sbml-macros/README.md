# biodivine-lib-sbml-macros

Derive macros of `biodivine-lib-sbml`: `XmlWrapper` (the declared XML identity of an SBML object
type, its constructor and its conversions) and `SBase` (the empty implementation of the common
base class).

An SBML package written *outside* the library uses these macros exactly as the library's own
object types do, which is why this crate is published on its own: the generated code refers to
`biodivine-lib-sbml` by its absolute name, so a package declared in another crate compiles
against it. The worked example is `examples/extension-example.rs` of the main repository, and
the contract of the declaration attribute (`#[sbml_object(..)]`) is documented on the macros
themselves and in the `xml` module of the library.
