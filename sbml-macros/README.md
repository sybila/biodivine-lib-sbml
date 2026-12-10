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

## Testing

`cargo test` in this directory runs the compile-fail suite of `tests/ui/`: every case is a
declaration that must fail to compile for exactly the reason the `.stderr` file next to it
records, so a change to a diagnostic — its message or its span — is caught instead of silently
altering what an extension author sees. The recorded output is the rendering of the toolchain
the repository pins (`scripts/verify.sh` runs the suite as one of its gates); after a toolchain
change, re-record it with `TRYBUILD=overwrite cargo test` and review the diff.
