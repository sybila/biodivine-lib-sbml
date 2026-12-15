# Bindings contract

The contract of the `wasm-bindgen` layer (`biodivine-lib-sbml-wasm-sys`): what the layer
exposes, how a value crosses the boundary, and what is deliberately deferred. The file
is generated from rustdoc's own output by `scripts/gen_wasm_wrappers.py`, which imports
the Python layer's `public_surface.py`: the classification of every public item is the
Python layer's, and an item no rule matches fails the run there and here alike.

The per-item table is printed on demand with

    python3 biodivine-lib-sbml-py-sys/scripts/public_surface.py --report

and the members this generator cannot express yet are listed by

    python3 biodivine-lib-sbml-wasm-sys/scripts/gen_wasm_wrappers.py --report

## The rules

1. **Thin mirror.** One JS class per `#[sbml_object]` wrapper type of the library, from
   the same inventory the Python wrappers are generated from. Names are `camelCase`
   through `js_name`.
2. **Flattened views.** A property becomes `getFoo()` / `setFoo(value)` / `clearFoo()`;
   an absent property reads as `undefined`, and setting `undefined` or `null` clears it
   (a required property refuses to be cleared). A child becomes `getFoo()` (the child
   class or `null`), `createFoo()` (get-or-create, where the Rust view has it) and
   `clearFoo()`. A list becomes a `FooList` class with `length()`, `get(i)`, `insert(i,
   v)`, `remove(i)`, `push(v)`, `pop()` and `items()`. JS property syntax is not
   expressible through `wasm-bindgen`, so getter and setter are method pairs.
3. **No panics cross the boundary.** The `_checked` semantics are exposed under the plain
   names. A malformed value makes the getter throw an `Error` whose `name` is
   `SbmlValueError`, carrying `attribute` (the attribute name) and `raw` (the unparsed
   text). `XmlElement.attribute(name)` returns the unparsed string, so the UI can show
   and repair broken values.
4. **Enumerations as strings**, exactly as the document spells them; the manifest lists
   the allowed values of every enumeration, read from the library's own `Display`
   implementations and `strum` attributes (task A2).
5. **Value types.** `SId`, `MetaId` and `SboTerm` cross as strings and are validated on
   the way in; an invalid value throws, with a message that explains the syntax. Numbers
   cross as JS `number` (a numeric string is accepted too), booleans as `boolean`.
6. **Memory.** Rely on `wasm-bindgen`'s weak-ref finalisation (`--weak-refs`), and give
   every class an explicit `free()`. A freed object does not trap: every method of a
   freed object throws an `SbmlFreedError`.

## The hand-written special classes

The classes of workbench spec section 5.3 and 5.4 are hand-written, not generated:
`SbmlDocument` (`src/document.rs`), `SbmlIssue` / `RuleInfo` / `rules()`
(`src/validation.rs`), the generic `XmlElement` (`src/element.rs`) and the `MathNode`
tree (`src/math.rs`). The list classes are generated from one macro (`src/list.rs`).

## The manifest and the dispatch table (task A2)

`sbmlManifest()` (generated `src/generated/manifest.rs`) returns one object per
generated class, in the schema of workbench spec section 5.5:

```jsonc
{
  "class": "Species",          // the JavaScript class name
  "package": "core",          // the package of origin (see below)
  "element": {
    "name": "species",         // the primary local name
    "names": ["species"],      // every local name the class recognizes
    "namespaces": ["…"],       // every level/version namespace the library reads
    "xsiType": null            // the `xsi:type` the class is told apart by, when there is one
  },
  "attributes": [
    { "name": "compartment", "js": "compartment", "type": "SId", "required": true,
      "package": "core" },
    { "name": "speciesType", "js": "speciesType", "type": "SId", "required": false,
      "package": "multi" }    // the origin: this attribute comes from the multi package
    // an enumeration: { "type": { "type": "enum", "name": "Sign", "values": ["…"] } }
  ],
  "children": [ { "name": "kineticLaw", "class": "KineticLaw", "package": "core",
                   "required": false } ],
  "lists":    [ { "name": "listOfReactants", "js": "reactants",
                  "itemClass": "SpeciesReference", "package": "core", "required": false } ]
}
```

The conventions the workbench manifest consumers must honour:

* **Per-member `package` is the origin**, read from the `NS_*` constant the accessor body
  writes; a member no package extends carries the package of its declaring context (a
  core-trait member is `core`, an inherent member of a package class is that package). The
  MathML namespace is not an origin of its own: a `math` child a package introduces (the
  required one of a qual `functionTerm`) carries that package. The
  py-sys manifest merges every package's attributes into one class; this one keeps the
  origin, which is what lets the UI show package attributes only when the document
  declares that package. The package names are the SBML package identifiers (`core`,
  `qual`, `fbc`, `comp`, `groups`, `layout`, `multi`, `req`, `distrib`, `arrays`, `dyn`)
  plus `mathml` for the MathML element layer — `mathml` is not an SBML package, so a
  consumer gates only the SBML names on package declarations and shows `mathml` members
  unconditionally.
* **`SIdRef` is deferred to task A4.** Section 5.5 distinguishes an `SId` attribute that
  is a reference (`SIdRef`, with `refTargets`) from one that is not; the reference table
  is the library's `references` module (spec section 6.2, task B2/A4). Until it lands,
  **every SId-valued attribute is typed `SId` and no entry carries `refTargets`** — the
  field is absent, not null. A4 upgrades reference attributes to `SIdRef` and adds
  `refTargets`; consumers must treat a plain `SId` as "possibly a reference" until then.
* **`element.namespaces`** is resolved from the library's own tables: the core identity
  spans every published SBML root namespace (`SBML_ROOT_NAMESPACES`), a package identity
  spans every published version URL of that package (`package_urls_of`), MathML is the
  one MathML URL.
* **Math fields are not manifest members.** The `math`/`math_node` accessors return the
  `MathNode` tree, which the workbench fetches through its `math(handle, field)` protocol
  request; the manifest describes the attributes, children and lists only.
* **List `js` names** drop the `listOf` prefix (`listOfReactants` is `reactants`); the
  binding methods of a list member are `get{Camel(name)}List()` and friends, with the
  full accessor name.

The dispatch table (generated `src/generated/dispatch.rs`) answers the typed class of a
generic element: `XmlElement.typed()` returns the instance, or `undefined` when the
element is not a typed object (a render-package element, a `<listOf*>` container, a
fabricated tag) — those stay with the generic `XmlElement` wrapper. The order is the
library's own `SbmlObject::matches_element` applied most-specific-first (a subtype always
precedes its supertypes; `xsi:type` discrimination falls out of the same order), derived
from the crate's `impl XmlSubtype<Super> for Sub` and `#[sbml_object(..)]` declarations.
Every generated class also carries its identity surface as static and instance methods:
`elementName()`, `elementNamespace()`, `xsiType()`, `elementNames()`,
`matchesElement(element)`, `isElement()`, `tryFromElement(element)`, and the subtype
casts `expectedTagName()`, `tryCastFromSuper(super)`, `castFromSuper(super)`,
`upcast()`.

## What is deferred

A bound member of a wrapper class that this generator does not express yet belongs to one
of these families, each with the task that picks it up. A member that belongs to no
family and has no shape in the generator fails the run: the deferral list is a decision
with a reason, not a silent gap.

| task | members | what arrives |
| --- | --- | --- |
| **A3** | 1 | the infix formula bridge (`math::infix`, task B1). The `units` property view of a `cn` element belongs to the formula editing work (task A3); the tree wrapper of task A1 exposes the node, not its unit attribute. |
| **C4** | 287 | the editing work: constructors, create/delete, the document handle. A constructor takes the `Document` handle and validates its identifier arguments; the document-handle plumbing and the create/delete dialogs arrive with the editing work (workbench spec, section 9.1 task C4). Lists, getters and the generic element wrapper cover the read-only viewer without it. |
| **none** | 2 | no task planned; the member is recorded here so the gap is visible. The cast returns the `RuleTypes` Rust enum (a sum of the three rule wrappers and an `Other` arm), which has no JavaScript value of its own yet. The workbench reaches the same answer through the dispatch: `typed()` on a `<rateRule>` element answers the `RateRule` class. Binding `RuleTypes` as a tagged value is only worth it when a consumer asks for it. |

## Inventory

The inventory is the public surface as rustdoc describes it, classified by the Python
layer's rules: **6787 items**, of which **3349 are bound**.
The generated layer covers the **108** wrapper types with **2593**
member groups and **58** list classes; **290** bound members of
wrapper classes are deferred with the reasons above. Members of the hand-written special
classes (`Sbml`, `SbmlIssue`, `RuleSet`, `MathNode`, ...) are bound by the Python rules
and are covered by the hand-written classes named above, not by the generator.
