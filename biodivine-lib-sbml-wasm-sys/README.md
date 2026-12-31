# biodivine-lib-sbml-wasm-sys

Thin `wasm-bindgen` wrappers around [`biodivine-lib-sbml`](..), the `_sys` layer for the browser.

**Status: tasks A1, A2 and A3 of the SBML Workbench specification** (crate skeleton, generator, the
special classes, the gates; the dispatch table, the manifest and the identifier validation; then
the infix formula bridge `MathNode.toInfix` / `MathNode.parseInfix`). See `BINDINGS.md` for the
contract this crate states today — including the infix bridge's object shape, the UTF-16 span
conversion and the structural-equality criterion the round-trip tests compare against.

## What the layer is

A library of `#[wasm_bindgen]` types (not a `cdylib`): the workbench links it into its own
`cdylib`, the way `biodivine-sys` links `biodivine-lib-sbml-py-sys` on the Python side. All
`wasm-bindgen` code stays out of the library itself.

## How a consumer links it

The workbench's `wasm/` crate depends on this crate through a path dependency on the library
checkout:

```toml
biodivine-lib-sbml-wasm-sys = { path = "../../biodivine-lib-sbml/biodivine-lib-sbml-wasm-sys" }
```

Once the bindings are merged upstream, switch to a `git` dependency pinned to a tag. Note that the
library workspace's `[patch.crates-io]` for `biodivine-lib-xml-dom` does **not** apply to a
downstream workspace; the workbench resolves `biodivine-lib-xml-dom` 0.2.1 from crates.io, which is
the same release.

## The flattening rules

The rules of the workbench specification (section 5.1), stated as implemented:

1. **Thin mirror.** One JS class per public library type, generated from the same inventory the
   Python wrappers are generated from (`scripts/gen_wasm_wrappers.py` imports
   `biodivine-lib-sbml-py-sys/scripts/public_surface.py`; the Python gates are untouched).
   Names are `camelCase` through `js_name`.
2. **Flattened views.** A property becomes a getter/setter pair of methods (`getFoo()` /
   `setFoo(value)` / `clearFoo()`); an absent property reads as `undefined`, and setting
   `undefined` or `null` clears it (a *required* property refuses to be cleared). A child becomes
   `getFoo()` (the child class or `null`), `createFoo()` (get-or-create, where the Rust view has
   it) and `clearFoo()`. A list becomes a generated `FooList` class with `length()`, `get(i)`,
   `insert(i, v)`, `remove(i)`, `push(v)`, `pop()` and `items()`.
   JS accessors are not expressible through `wasm-bindgen`, so "getter and setter" are method
   pairs, not property syntax.
3. **No panics cross the boundary.** The `_checked` semantics are exposed under the plain names. A
   malformed value makes the getter throw a `SbmlValueError` (a real `Error` subclass, so
   `instanceof` works as well as the `name` marker) whose `attribute` and `raw` fields carry the
   attribute name and the unparsed text (§5.1 rule 3).
   The generic `XmlElement.attribute(name)` returns the unparsed string, so the UI can show and
   repair broken values.
4. **Enumerations as strings**, exactly as the document spells them; the manifest lists the
   allowed values of every enumeration, read from the library's own `Display` implementations and
   `strum` attributes (task A2).
5. **Value types.** `SId`, `MetaId` and `SboTerm` cross as strings and are validated on the way
   in; an invalid value throws, with a message that explains the syntax. Numbers cross as JS
   `number` (a numeric string is accepted too), booleans as `boolean`.
6. **Memory.** Rely on `wasm-bindgen`'s weak-ref finalisation (`--weak-refs`); every class has
   the `free()` that `wasm-bindgen` generates, which releases the object. A use after `free()`
   does not trap: `wasm-bindgen` throws an `Error` ("Attempt to use a moved value"). The Rust
   side keeps an inherent `free()` that empties the handle, after which every method fails with
   an `SbmlFreedError`; it is not exported, because a second `free` would shadow the releasing one.

## The manifest and the dispatch table (task A2)

`sbmlManifest()` (generated `src/generated/manifest.rs`) returns the section 5.5 schema for every
generated class: the package of origin, the element identity (name, every recognized name, the
namespaces of every level and version the library reads, the `xsi:type` when there is one), the
attributes with their JavaScript name, type, required flag and **the package each member comes
from** — the origin is what lets the workbench show package attributes only when the document
declares that package. `refTargets` is deliberately absent: the reference table is task A4, and
until then every SId-valued attribute is typed `SId` (the convention `BINDINGS.md` states for A4
and for the manifest consumers).

`XmlElement.typed()` (generated `src/generated/dispatch.rs`) answers the typed class of an
element: the library's own identity check (`SbmlObject::matches_element`) applied most-specific
first — a subtype always precedes its supertypes, and the `xsi:type` discrimination of the layout
package falls out of the same order. A package *view* of a core element (`FbcSpecies`,
`FbcReaction`: a class of another package that claims only its supertype's tag) is never the
answer, so a `<species>` stays a `Species` with the core accessors; the view is one
`castFromSuper()` away. An element no class claims (a render-package element, a
`<listOf*>` container, a fabricated tag) stays with the generic `XmlElement` wrapper. Every
generated class also carries its identity surface (`elementName()`, `elementNamespace()`,
`xsiType()`, `elementNames()`, `matchesElement()`, `isElement()`, `tryFromElement()`) and the
subtype casts (`expectedTagName()`, `tryCastFromSuper()`, `castFromSuper()`, `upcast()`).

The facts both are generated from are *read*, not hand-written: the identity from the
`#[sbml_object(..)]` declarations, the member package from the `NS_*` constant the accessor body
writes, the enumeration values from the `Display` implementations. A fact the generator cannot
read fails the run, and a tag two unrelated classes claim fails it rather than guessing an order.

## Generated artifacts

`src/generated/` is generated by `scripts/gen_wasm_wrappers.py` from the crate's public surface
(rustdoc HTML, the same inventory `BINDINGS.md` of the Python wrappers is generated from). Never
edit a generated file by hand. The members a class inherits from a library trait (the `SBase`
surface, the identity members) are written once, as the arms of the `sbml_wasm_inherited!` macro
in `src/generated/inherited.rs`, and each class lists the arms it takes, since `wasm-bindgen` has
no inheritance. Regenerate with

```sh
python3 biodivine-lib-sbml-wasm-sys/scripts/gen_wasm_wrappers.py          # write
python3 biodivine-lib-sbml-wasm-sys/scripts/gen_wasm_wrappers.py --check  # gate
python3 biodivine-lib-sbml-wasm-sys/scripts/gen_wasm_wrappers.py --report # what it cannot express
```

`--check` fails when the committed output is stale, and the run fails when a public item matches no
classification rule (as in py-sys) or when a bound member has no shape in A1 and no entry in the
deferral table of the generator.

## Tests

The test suites in `tests/` run under Node:

```sh
wasm-pack test --node biodivine-lib-sbml-wasm-sys
```

They read, validate and write every fixture of `../test-inputs/` (the list is generated from the
directory by `build.rs`, never hand-written), throw `SbmlValueError` on malformed attributes
instead of trapping, exercise list insert and remove, and walk a `MathNode` tree. The task A3
suite round-trips every `<math>` of every fixture through the infix bridge against the
library's pinned census (235 formulas: 226 lossless, 9 flagged), pins the error spans at their
exact UTF-16 offsets (including non-ASCII inputs), and exercises the lossless verdict and the
raw-XML fallback of a `semantics` formula, a distribution `csymbol` and a `multi` `ci` with
attributes. The task A2
suites walk the generated dispatch fixture table (every class of the manifest is exercised, and
the untyped-element fallback is asserted), validate the manifest against the section 5.5 schema
(including the absence of `refTargets`), and pin the identifier validation: an invalid `SId`,
`MetaId` or `SboTerm` is rejected with a message that explains the syntax, and a valid value
round-trips through the document.
