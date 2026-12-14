# Bindings contract

The contract of the `wasm-bindgen` layer (`biodivine-lib-sbml-wasm-sys`): what the layer
exposes, how a value crosses the boundary, and what task A1 deliberately defers. The file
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
4. **Enumerations as strings**, exactly as the document spells them; the manifest (task
   A2) will list the allowed values.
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

## What task A1 defers

A bound member of a wrapper class that this generator does not express yet belongs to one
of these families, each with the task that picks it up. A member that belongs to no
family and has no shape in the generator fails the run: the deferral list is a decision
with a reason, not a silent gap.

| task | members | what arrives |
| --- | --- | --- |
| **A2** | 907 | the manifest and the dispatch table (`XmlElement.typed()`, `refTargets`). An inherent method of a wrapper type that is neither an attribute nor a child view (a count, a decoded value): each shape is bound one at a time as the workbench needs it, starting with the manifest work (task A2). |
| **A3** | 1 | the infix formula bridge (`math::infix`, task B1). The `units` property view of a `cn` element belongs to the formula editing work (task A3); the tree wrapper of task A1 exposes the node, not its unit attribute. |
| **C4** | 287 | the editing work: constructors, create/delete, the document handle. A constructor takes the `Document` handle and validates its identifier arguments; the document-handle plumbing and the create/delete dialogs arrive with the editing work (workbench spec, section 9.1 task C4). Lists, getters and the generic element wrapper cover the read-only viewer without it. |

## Inventory

The inventory is the public surface as rustdoc describes it, classified by the Python
layer's rules: **6739 items**, of which **3349 are bound**.
The generated layer covers the **108** wrapper types with **1688**
member groups and **58** list classes; **1195** bound members of
wrapper classes are deferred with the reasons above. Members of the hand-written special
classes (`Sbml`, `SbmlIssue`, `RuleSet`, `MathNode`, ...) are bound by the Python rules
and are covered by the hand-written classes named above, not by the generator.
