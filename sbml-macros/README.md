# biodivine-lib-sbml-macros

Derive macros of `biodivine-lib-sbml`: `XmlWrapper` (the declared XML identity of an SBML object
type, its constructor and its conversions) and `SBase` (the empty implementation of the common
base class).

**You need this crate only if you declare an SBML extension type of your own.** A program that reads,
edits or validates documents depends on `biodivine-lib-sbml` alone, because the library's own object
types already carry these derives. The generated code refers to `biodivine-lib-sbml` by its absolute
name, so a package declared in another crate depends on both. While publication is pending, point
both dependencies at the same repository checkout. Adjust the paths relative to your project's
`Cargo.toml`.

```toml
[dependencies]
biodivine-lib-sbml = { path = "../biodivine-lib-sbml" }
biodivine-lib-sbml-macros = { path = "../biodivine-lib-sbml/sbml-macros" }
```

That second line imports the macros as `biodivine_lib_sbml_macros`. The repository renames the
dependency to `sbml-macros` instead - the shorter name belongs to another crate on crates.io - which
is why its own sources write `use sbml_macros::XmlWrapper`.

The crate needs Rust 1.95 or newer, the same floor as `biodivine-lib-sbml`, and it is licensed under
the MIT licence.

An extension type is declared with the `#[sbml_object(..)]` attribute, whose contract is documented on
the macros themselves and in the `xml` module of `biodivine-lib-sbml`. The worked example is
`examples/extension-example.rs` of the main repository: a complete package, with an attribute, an
element type, two rules and the validation hook, declared in a few dozen lines.

For a crates.io release, publish this crate **before** the main crate, at the version the main
crate declares. The repository's release workflow documents that ordering.

## Testing

`cargo test` in this directory runs the compile-fail suite of `tests/ui/`: every case is a
declaration that must fail to compile for exactly the reason the `.stderr` file next to it
records, so a change to a diagnostic — its message or its span — is caught instead of silently
altering what an extension author sees. The recorded output is the rendering of the toolchain
the repository pins (`scripts/verify.sh` runs the suite as one of its gates); after a toolchain
change, re-record it with `TRYBUILD=overwrite cargo test` and review the diff.
