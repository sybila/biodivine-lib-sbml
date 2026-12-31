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
   names. A malformed value makes the getter throw a `SbmlValueError` — a real `Error`
   subclass defined by a static `inline_js` snippet and re-exported from the package, so
   `instanceof SbmlValueError` works as well as the `name` marker — carrying `attribute`
   (the attribute name) and `raw` (the unparsed text). `XmlElement.attribute(name)`
   returns the unparsed string, so the UI can show and repair broken values; a use after
   `free()` throws the sibling subclass `SbmlFreedError`.
4. **Enumerations as strings**, exactly as the document spells them; the manifest lists
   the allowed values of every enumeration, read from the library's own `Display`
   implementations and `strum` attributes (task A2).
5. **Value types.** `SId`, `MetaId` and `SboTerm` cross as strings and are validated on
   the way in; an invalid value throws, with a message that explains the syntax. Numbers
   cross as JS `number` (a numeric string is accepted too), booleans as `boolean`.
6. **Memory.** Rely on `wasm-bindgen`'s weak-ref finalisation (`--weak-refs`); every class has
   the `free()` that `wasm-bindgen` generates, which releases the object. A use after `free()`
   does not trap: `wasm-bindgen` throws an `Error` ("Attempt to use a moved value"). The Rust
   side keeps an inherent `free()` that empties the handle, after which every method fails with
   an `SbmlFreedError` (the `Error` subclass of rule 3, carrying `class`); it is not exported,
   because a second `free` would shadow the releasing one.

## The hand-written special classes

The classes of workbench spec section 5.3 and 5.4 are hand-written, not generated:
`SbmlDocument` (`src/document.rs`), `SbmlIssue` / `RuleInfo` / `rules()`
(`src/validation.rs`), the generic `XmlElement` (`src/element.rs`), the `MathNode`
tree (`src/math.rs`) and the references bridge of `SbmlDocument`
(`src/references.rs`, task A4). The list classes are generated from one macro
(`src/list.rs`).

`SbmlDocument.level()` / `version()` throw when the attribute is missing or malformed;
`levelChecked()` / `versionChecked()` are their nullable forms (the Rust `get_checked()`
reading: `null` when missing, a throw when present but not a number), and
`activatePackage(name)` declares one of the typed packages by its identifier (`qual`,
`fbc`, ...) through the library's `activate_package`. `XmlElement.attributeByLocalName`
reads an attribute by local name alone (the Rust `get_attribute`), so `qual:id` and
`rdf:about` need no namespace URI.

## The infix bridge (task A3)

`MathNode.toInfix()` and `MathNode.parseInfix(document, text)` are the text half of the
formula contract (workbench spec sections 5.3 and 6.1). They call the library's
`math::infix` printer and parser directly — the faithful path for the `sep` position of a
two-token number and the `sbml:units` value — and add no behaviour of their own.

`toInfix()` answers the plain object:

```jsonc
{
  "text": "k1 * S1 + 2",   // the formula text; an offending subtree appears as `marker`
  "losslesslyEditable": true, // the printer's verdict: parsing `text` back rebuilds an equal tree
  "marker": "«unsupported»", // the constant the text uses at offending subtrees (repeated here
                            //   so a consumer detects it without a second source)
  "offenders": [           // the subtrees the loss lives in; empty exactly when the verdict holds
    { "xml": "<semantics>…</semantics>", "opaque": true }
    // `xml` is the subtree's raw XML — the UI needs no further parsing to offer the
    // raw-XML view; `opaque` says whether the printer replaced it with the marker
    // (`false` for a construct that prints verbatim but re-scans differently, such as
    // a `ci` carrying attributes the text form drops).
  ]
}
```

The attribution follows the printer: a subtree whose own print is exactly the marker lost
at its own shape and is reported with `opaque: true`; a loss below (a flagged `ci`, a
distribution `csymbol` inside an otherwise printable call) is reported at the losing
children, skipping the structural children (an `apply`'s operator element and friends),
which have no text form of their own.

`parseInfix(document, text)` answers the new `MathNode` (detached, like every node the
construction helpers build; attaching it is the caller's step). A syntax error fails the
call with the layer's structured error: an `Error` whose `name` is `SbmlValueError`, whose
`raw` is the refused text, and whose `errors` field is the array of
`{ start, end, message }` objects the formula editor underlines with (start inclusive,
`end` exclusive). Unknown identifiers are **not** errors: the parser builds a `ci` for
every identifier the grammar permits, and the validation layer reports the ones the model
does not declare.

**The spans are UTF-16 code-unit offsets into `text`** — the offsets a JavaScript editor
(CodeMirror) underlines with. The library's parser reports UTF-8 byte spans; the bridge
converts at the boundary, once, so no consumer ever sees a byte offset: a span is widened
to whole characters (which the parser always produces) and each boundary is counted in
UTF-16 code units. On ASCII input the two units coincide; on any non-ASCII input they
diverge, and the exposed ones are the JavaScript ones (`tests/infix.rs` proves it by
slicing a JS string with the exposed offsets).

**Structural equality** — what the round-trip tests (`tests/infix.rs`, over every
`<math>` of every `test-inputs/` fixture, against the library's pinned census of 235
formulas: 226 lossless, 9 flagged) compare `parse(print(m))` against `m` is the JS-side
reading of the library's documented normalisation, through the `MathNode` accessors:
two trees are equal when, recursively, their element names agree; a `ci` when its
identifier text (whitespace normalised) and attribute set do; a `cn` when its payload
text (normalised), its `<sep>` count, its `type` (for a two-token number only — a
one-token number's type normalises away), its `sbml:units` and its child-element count
do; a `csymbol` when its `definitionURL` does (the name text and `encoding` normalise
away); and every other kind when it has the same number of typed children and they
pairwise agree. The lossless category contains no untyped child — the printer flags
those — so typed children are the whole story. The 9 flagged formulas are asserted
through the verdict and the offender data, never through equality.

The `sbml:units` value of a `cn` reads at the node through `MathNode.cnUnits()` (matched
by local name, as the validation rules read it; `null` for any other node), and the
generated `Cn` class carries the read/write `units` member (`getUnits` / `setUnits` /
`clearUnits`; the write produces the prefixed `sbml:units` spelling, which is what the
specification requires).

## Setting formulas, notes and annotations

Every formula site writes its formula back: `setMath(node)` replaces the `math` child
with a new formula holding the `MathNode`, and `setMathInfix(text)` replaces it with
the formula the infix text denotes (the same structured failure as `parseInfix` on a
syntax error, and the previous formula stays when the text does not parse).
`Math.fromInfix(document, text)` builds the detached `<math>` element itself. Every
`SBase` class writes its free-form children from source text:
`setNotesFromXhtml(source)` (the content of a `<notes>` element; unprefixed element
names are read in the XHTML namespace) and `setAnnotationFromXml(source)` (a complete
`<annotation>` document). The namespace handling lives in the Rust crate, so the
written document round-trips: a notes fragment's `<p>` is written with the XHTML
declaration on the `<p>`, never as a default declaration on `<notes>`, and an
annotation subtree's namespaces are declared where they are first used. A malformed
source throws an `SbmlValueError` and leaves the document unchanged.

## The references bridge (task A4)

`SbmlDocument.referencesTo(sid)`, `referencesToMetaid(metaid)`, `renameSid(old, new)`
and `renameMetaid(old, new)` are the workbench's window on the library's `references`
module (spec section 6.2). They call `references_to` / `references_to_metaid` /
`rename_sid` / `rename_metaid` directly and answer plain JavaScript objects — the layer
ships no wasm objects to the UI (spec section 4.4), and an exported class does not
implement `JsCast`, so a class instance could not ride inside a plain object anyway.

The identifier checks of the library's `references::identifiers` module sit beside
them: the module-level syntax predicates `isSid`, `isUnitSid`, `isXmlId`, `isSboTerm`
and `isKnownSboTerm` (plain functions over strings, no document needed), and the
`SbmlDocument` free checks `isSidFree`, `isUnitSidFree` and `isMetaidFree` with the
suggestions `suggestFreeSid` and `suggestFreeUnitSid`. The `SId` and unit checks and
suggestions each have an `*In` scoped variant for a model definition; `isMetaidFree`
has none, because a `metaid` is document-wide (as with `renameMetaid`). The free
checks keep the `SId`, unit and `metaid` spaces apart the way the rename does (a unit
definition, a local parameter or a
`comp` port does not make an `SId` taken; a predefined unit name is taken as a unit
identifier without a declaration), and a syntactically invalid value is never free.

The `SId` pair works in the document's `<model>`. A `<comp:modelDefinition>` is a model
of its own, with its own `SId` namespace, so `referencesToIn(scope, sid)`,
`renameSidIn(scope, old, new)`, `isSidFreeIn(scope, sid)` and
`suggestFreeSidIn(scope, base)` take the model or model-definition element to work
in; the `comp` chain references are listed wherever they sit, and a `metaid` is
document-wide. A `ci` that a local parameter or a `lambda`'s bound variable shadows is
not a site, and a rename one of them would capture is refused (`alreadyTaken`).

A **reference site** (`referencesTo`, `referencesToMetaid`):

```jsonc
{
  "kind": "attribute",        // or "mathIdentifier": the text of a MathML <ci> element
  "class": "speciesReference",  // the local tag name of the carrying element
  "classNamespace": "…",        // the namespace URL of the carrying element
  "attribute": "species",      // the attribute's local name, or null for a <ci> text site
  "attributeNamespace": null,   // the attribute's namespace URL, or null
  "refKind": "SId",           // "SId" | "UnitSId" | "MetaId"; null for a <ci> text site
  "path": "sbml/model[0]/…",  // the structural path (spec section 4.4)
  "nodeId": "…",             // the live node id (the handle's fast half)
  "value": "species_7"        // the value as the document writes it
}
```

A **rename site** (`renameSid`, `renameMetaid`) carries what the rename did instead:

```jsonc
{
  "kind": "declaration",      // or "attribute" | "mathIdentifier"
  "class": "parameter", "classNamespace": "…", "attribute": "id",
  "attributeNamespace": null,  // the attribute's namespace URL, or null
  "path": "…", "nodeId": "…",
  "old": "p80", "new": "zzP80",
  "rewritten": true            // false: the comp chain reference the v1 rename lists
                                   // but does not write (its value resolves in a
                                   // submodel's namespace)
}
```

The rename sites carry no `refKind` (the library's `RenameSite` reports the
attribute's local name and namespace, but not the identifier space of the
reference), and the reference sites no `old`/`new`/`rewritten`. A site
with `rewritten: false` keeps `new` equal to `old`: it reports the value the site holds
after the rename, which for a listed-but-not-rewritten site is the old one.

A **refused rename** throws the layer's structured error: an `Error` whose `name` is
`SbmlValueError` and whose `rename` field is `{ kind, value, message }`, `kind` one of
"invalidNewId", "alreadyTaken" or "unknown" — the rename dialog distinguishes the
three refusal states from the marker alone, without parsing the message (`message` is
the identifier type's syntax message, present for "invalidNewId" only). A refusal
writes nothing: the library checks before it writes.

A document without a `<model>` element has no references: the scans answer an empty
array and a rename refuses. Cost: both families walk the model's subtree (and the
`comp` model-definitions subtree) once per call — under a millisecond on the 320 KB
cholesterol fixture; the workbench calls them on user action, never per keystroke.

## The manifest and the dispatch table (task A2)

`sbmlManifest()` (generated `src/generated/manifest.rs`) returns an array with one
object per generated class, in the schema of workbench spec section 5.5, carrying the
closed MathML sets as named properties `mathOperators` and `mathConstants` (the same
lists the standalone `mathOperatorNames()` / `mathConstantNames()` exports return):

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
    { "name": "compartment", "js": "compartment", "type": "SIdRef", "required": true,
      "package": "core", "namespace": null, "refKind": "SId",
      "refTargets": ["Compartment"], "refTargetPackage": "" }  // a reference attribute
                                    // (task A4): the table row's targets, resolved to
                                    // manifest class names; written unprefixed
    { "name": "speciesType", "js": "speciesType", "type": "SIdRef", "required": false,
      "package": "multi", "namespace": "multi", "refKind": "SId",
      "refTargets": ["SpeciesType"], "refTargetPackage": "multi" }  // the origin: this
                                    // attribute comes from the multi package, and is
                                    // written `multi:speciesType`
    { "name": "initialAmount", "js": "initialAmount", "type": "double", "required": false,
      "package": "core", "namespace": null }  // a plain value: no refKind, no refTargets
    // an enumeration: { "type": { "type": "enum", "name": "Sign", "values": ["…"] } }
  ],
  "children": [ { "name": "kineticLaw", "class": "KineticLaw", "package": "core",
                   "required": false } ],
  "lists":    [ { "name": "listOfReactants", "js": "reactants",
                  "itemClass": "SpeciesReference", "package": "core", "required": false } ]
}
```

The conventions the workbench manifest consumers must honour:

* **An attribute's `name` is unique within its class**: it is the local name, except
  for a package attribute whose local name a core attribute of the same class also
  has, which is written `prefix:local` (the qual `Transition` lists `id` and `name`
  from core and `qual:id` and `qual:name` from qual). The generator fails a run that
  would emit two attributes of one name.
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
* **An attribute's `namespace` is the prefix it is written with**, read from the same
  `NS_*` constant as its `package` — but stated, not derived from it. It is the package
  prefix for a package attribute (`"multi"` for `speciesType`, written
  `multi:speciesType` even when `name` is the bare local name), and `null` for an
  attribute written unprefixed, in no namespace: every core attribute (including a core
  attribute of a package view, whose `package` is the view's module) and every MathML
  attribute. The one attribute whose namespace is neither its package nor `null` is the
  MathML `cn`'s `units`: package `mathml`, namespace `"sbml"`, written `sbml:units` in
  the SBML core namespace. `xsi:type` states `"xsi"` (its name already carries the
  prefix). To write an attribute, take the local name (the part of `name` after the `:`
  when `name` is prefixed) and prefix it with `namespace` when that is not `null`.
* **Reference attributes are marked from the library's reference table** (task A4). An
  attribute whose (element tag, attribute name) pair is a row of the library's
  `references` table (spec section 6.2) carries a `refKind` — `"SId"`, `"UnitSId"` or
  `"MetaId"`, the identifier space the value lives in — and the `SId`-typed rows whose
  kind is not `MetaId` are typed `"SIdRef"` (spec section 5.5's distinction between a
  reference `SId` and a value one). The two schema decisions the table forces:
  **a `UnitSId` row whose accessor is `SId`-typed IS `SIdRef`-typed** — the table says
  the value is a reference, and `refKind` keeps the identifier space, so a consumer
  knows the candidates come from the unit definitions and the predefined units rather
  than from the objects; and **a row whose `targets` are `None` (the value may name any
  object) adds no `refTargets`** — the wildcard is the absence of the field, consistent
  with the absent-not-null convention of this file; `refKind` alone marks such a
  reference. A `MetaId` row keeps its `MetaId` type and a `String`-typed row (the
  `distrib` units, the MathML `sbml:units`) keeps its `String`: the type describes the
  accessor, and `refKind` marks the reference either way.
* **`refTargets` are manifest class names**, resolved at run time from the table's target
  tags: among the classes whose identity recognizes the tag in the row's `targetPackage
  ` (reported as `refTargetPackage`, `""` for the core namespace), the resolution prefers
  the class whose name is the tag capitalised — which tells `Species` from `FbcSpecies`
  when the target is the core class — and answers the tag itself when no class matches.
  The lookup is `biodivine_lib_sbml::references::find_entry` **at run time**: the table
  is the single source, so a table change moves the manifest without a regeneration.
* **`element.namespaces`** is resolved from the library's own tables: the core identity
  spans every published SBML root namespace (`SBML_ROOT_NAMESPACES`), a package identity
  spans every published version URL of that package (`package_urls_of`), MathML is the
  one MathML URL.
* **Math fields are not manifest members.** The `math`/`math_node` accessors return the
  `MathNode` tree, which the workbench fetches through its `math(handle, field)` protocol
  request; the manifest describes the attributes, children and lists only.
* **List `js` names** are the accessor stem, not a name derived from the XML: they drop
  the `listOf` prefix (`listOfReactants` is `reactants`), and the binding methods of a
  list member are `get{Camel(name)}List()` and friends from that stem —
  `listOfQualitativeSpecies` has the stem `qualSpecies`, so the method is
  `getQualSpeciesList()`, not `getQualitativeSpeciesList()`.
* **The MathML sets ride on the array**: `mathOperators` and `mathConstants` are named
  properties of the returned array (its `length` and iteration still see only the class
  objects), read from the library's `MathOperator::ALL` / `MathConstant::ALL` at run
  time, so a table change moves them without a regeneration.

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
| **C4** | 289 | the editing work: constructors, create/delete, the document handle. A constructor takes the `Document` handle and validates its identifier arguments; the document-handle plumbing and the create/delete dialogs arrive with the editing work (workbench spec, section 9.1 task C4). Lists, getters and the generic element wrapper cover the read-only viewer without it. The `XmlDefault::default(document)` constructor is the constructor family above: it needs the same document-handle plumbing. The container accessor: the document handle is `SbmlDocument`, and a per-class accessor adds nothing until the editing work (C4) needs it on every class. The lookups (`find_by_sid` and friends) take or return handles the editing work wires; the viewer reaches every object through the lists and the children. |
| **none** | 2 | no task planned; the member is recorded here so the gap is visible. The cast returns the `RuleTypes` Rust enum (a sum of the three rule wrappers and an `Other` arm), which has no JavaScript value of its own yet. The workbench reaches the same answer through the dispatch: `typed()` on a `<rateRule>` element answers the `RateRule` class. Binding `RuleTypes` as a tagged value is only worth it when a consumer asks for it. The convenience getter panics on a malformed `type` attribute (its own documentation says so), and the no-panic rule of section 5.1 forbids exposing it. The safe form is the `type` property, which the generator already expresses with the checked semantics; a caller that wants the missing-means-real default applies it (`?? "real"`). |

## Inventory

The inventory is the public surface as rustdoc describes it, classified by the Python
layer's rules: **7823 items**, of which **3676 are bound**.
The generated layer covers the **108** wrapper types with **2812**
member groups and **58** list classes; **291** bound members of
wrapper classes are deferred with the reasons above. Members of the hand-written special
classes (`Sbml`, `SbmlIssue`, `RuleSet`, `MathNode`, ...) are bound by the Python rules
and are covered by the hand-written classes named above, not by the generator.
