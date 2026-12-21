# Design decisions

Why the library is built the way it is, and what each decision buys and costs. Every claim that has a
number in it names where the number was measured; the measurement is reproducible from the command in
the source named with it.

The decisions are numbered `D1` to `D23`, and the other ten sections, numbered `M1` to `M10`, are
the mechanisms and policies those decisions rest on. Each series runs in reading order, so a section
can be cited by its number in a review or in a commit message.

## D1 - Documents are cheap handles, not locked objects

`biodivine_lib_xml_dom`'s `Document`, `Node` and `Element` are already `Send + Sync`, internally
locked handles. The SBML objects are therefore plain `{ document, element }` pairs: there is no
`Arc<RwLock<Document>>` anywhere, no custom lock wrapper, and cloning an object is cloning two
handles. The consequence for the rest of the library is large - every accessor can take `&self`, a
document can be read while an object of it exists, and the Python bindings (a later unit's work) need
no lock type of their own - and the cost is that a caller cannot hold a "write lock" over a document
to make a change atomic. No API of this crate needs one.

## D2 - One validation abstraction, and it is injectable

Validation is one function per rule, associated with the specification's rule id, and the metadata of
a rule - its kind, its severity, a one-line summary - is *data* (`RuleSet`/`RuleDescriptor`, one row
per rule id; `python3 scripts/check_rule_ids.py` counts them against the 1655 ids the specifications state).
Three things follow:

* an issue cannot acquire a severity its rule does not have, because `SbmlIssue` reads it from the
  descriptor;
* the split between a **specification rule** and a **library lint** is data ([`RuleKind`](crate::RuleKind)), which is
  what lets the test-suite comparison filter the lints out instead of treating them as violations;
* a rule set is a value, so an SBML package written outside this crate can contribute its own rules
  and its own checks to a document's validation (`ExtensionValidation`, `Sbml::validate_with`).

The alternative - a global rule registry consulted by `validate()` - was rejected: the report of a
validation would then depend on process state, and two documents in one process (or the test-suite
harness) would disagree about what "the rules" are. Passing the extensions explicitly keeps the report
a function of the document and of the caller's question.

## M1 - The phases of a validation call

`Sbml::validate` is four phases in a fixed order, and the report of a call is the concatenation of
what they find:

1. **The type check** of the whole document, which reports one issue per element whose declared
   attributes and children do not have the shape its class declares (a required attribute that is
   missing or does not parse, a child the class does not permit). The specification rules it reports
   under are the element's own; an element the tables have no rule for is reported as `SANITY_CHECK`,
   which is why that id's count is treated as a regression signal (`VALIDATION.md`).
2. **The document-level lints**: `unused-namespace` (a declared SBML namespace that nothing uses),
   `unmodelled-level` (a published level and version this crate does not model, so its content was
   read but not interpreted), `unmodelled-package` (a package this crate does not type, so its
   content was not validated) and `partially-checked-level` (a Level 2 version, which the crate
   models and checks against the rules of its appendices; the note names what a report without
   errors still leaves open). A lint is a [`RuleKind::LibraryLint`](crate::RuleKind::LibraryLint), so it is never compared with
   the expectation files of the test suite.
3. **The walk of the object model**, which visits every object whose own element is type-consistent.
   The guard described below decides per object what happens to the others.
4. **The checks of the packages the caller passed** to `Sbml::validate_with`, in order, after the
   walk: a package's rules are written against what the phases above have already established.

Every phase shares one cancellation countdown (D8), so a caller that asks a call to stop stops it
wherever it is, and a cancelled call returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled)
rather than a partial report. The lints are appended after the type check on purpose: a document
whose typed view is unusable still has a dead namespace declaration to report, and a fatal problem
stays the first issue of the report. Between the walk and the package checks three whole-model
passes run: the `sboTerm` of the container element itself (`10719`); the dependency graphs of every
model - the recursive function rule (`20303`), the circular-dependency rules (`20906` and, in Level
3 Version 2, `20912`) and the overdetermined-model rule (`10601`), statements about a whole model
that are built once per model per call and never cached on the document
(`src/core/validation/dependency_graph.rs`); and the declared-unit rules of every model (`20217` to
`20221`, `20233`, `20507` to `20509` and `20608`) - what the unit attributes of a model, its
compartments and its species may name, read against one unit resolver per model
(`src/core/validation/declared_units.rs`).

## D3 - Levels are modules, versions are deltas

Level 3 Version 2 is the base: the tables and the object model describe it. Everything else is a
*delta* on it:

* **Level 2** (Versions 1-5) is enabled as a delta of the element tables, the required children and the
  attribute defaults (`src/constants/deltas.rs`, one self-checking row per difference). The
  classification of each difference - optional-with-default, required, absent from that version - is
  cited, row by row, to the line of the schema that decides it (in the specification repository, which
  is not shipped with this crate). `cargo test` checks the rows against each other
  (`every_delta_row_is_consistent_with_the_base_row_it_names` and the attribute-type twin in
  `src/constants/deltas.rs`); the schema itself is read by whoever adds a row.
* **Level 3 Version 1** is a delta of the same tables plus the rules whose text differs (`10301`'s class
  list, the MathML subset without the five operators Version 2 added, the three `rateOf` rules). One
  helper decides the version, and a delta row is written once for both.
* **Level 1** ships no machine-readable rule list and is not modelled; a Level 1 document is read and
  named by the `unmodelled-level` lint rather than silently reported as clean.

The alternative - one module per level/version - would duplicate the whole object model five times for
differences that are usually one attribute's default. The cost of the delta approach is that a delta
row has to be *findable*: the tables are the single place a version difference is written down, and
the rows are collected by a scan that fails if a row is not covered by the consistency rules
(`src/constants/deltas.rs`, `all_rows`).

## D4 - MathML is a typed wrapper, not a string

A formula is a tree, and the crate exposes it as one: `math::MathNode` is a typed view of a MathML
element (`apply`, `ci`, `cn`, the operators, `csymbol`, the constants), with a closed operator and
constant set covering the subset SBML uses. The alternative - exposing the formula as an XML string, or
as raw elements - would push the interpretation of every rule that reads a formula onto the caller;
with the typed layer, the rules that check expressions (`10215` on identifiers, the arity rules, the
`definitionURL` values) are written against a tree.

The layer deliberately stops at the subset: MathML's presentation markup, its typesetting attributes and
the operators SBML forbids are readable as raw elements, not modelled. A package that defines its own
MathML extension works on the raw tree.

## D5 - A package's view of an object is a cast, and its rules are injected

An SBML package adds data to objects the core library already models. The library cannot know the
package, so the package declares a *view* of a core object (`ExtensionOf`: the package namespace, the
conversion in both directions, and the accessors of the package's own children and attributes) and
reaches it through a checked cast (`ExtensionCast`). Two design points matter:

* the cast checks the **declaration** of the package on the `<sbml>` element, not the presence of
  package data, because an editor has to be able to start from an empty model;
* the editor-side cast (`cast_or_activate`) introduces the declaration itself, through the same public
  `Sbml::activate_package` the library's own package support uses.

An object *of* a package (a `qual:qualitativeSpecies`, a `comp:port`) is an `SBase` like any other, and
its `id` and `name` are the ones its package declares, usually prefixed (`qual:id`). `SBase::id` and
`SBase::name` read and write that attribute on a package element and the core one on a core element,
so code written against `SBase` sees every object's identifier. This follows libSBML, which keeps one
identifier per object and treats the prefix as a matter of reading and writing, not of the object
model. The core rules that `validate_sbase` applies to an `id` (`10301`, `10310`) still read the core
attribute, because a package's identifiers are checked by the package's own rules and by the
identifier union.

`SBase::id` is optional, because most classes do not require an identifier. A class whose
specification requires one carries its own `id` accessor that returns a required property and
shadows the trait's (`Compartment`, `UnitDefinition`, `FunctionDefinition`, `SpeciesType`), and so
do the package views of such a class (`FbcSpecies`, `FbcReaction`) and its subclasses
(`MultiSpeciesType`, `BindingSiteSpeciesType`): the accessor's type is how the generated Python and
JavaScript wrappers learn that an attribute is required, and the editor's manifest reports it from
there. Any other attribute the specification requires is typed the same way, unless a document the
crate accepts omits it (`OutwardBindingSite::binding_status` says which corpus documents do).

The spelling follows libSBML too. Level 3 Version 2 core moved `id` and `name` onto `SBase`, and
libSBML writes a package object's `id` and `name` in a Version 2 document unprefixed
(`<qual:qualitativeSpecies id="s">`), every other package attribute keeping its prefix. So in a
Version 2 document the unprefixed `id` and `name` of a package object whose class declares them are
those attributes: the whitelist accepts them, the package checks and the identifier union read them,
and a new value is written that way. A Version 1 document, another attribute, or both spellings on
one element are still reported under the package's core-attribute rule (`qual-20301` and its
siblings). `crate::constants::package_identity` is the one place that decides it.

A package's *rules* are injected the same way as its data: `ExtensionValidation` carries a `RuleSet`
and the checks, and `Sbml::validate_with` runs them after the library's own phases. See
[`extension`](crate::extension) and `examples/extension_example.rs`, which is the reference for
writing a package; `tests/extension_example.rs` runs it and pins the guarantee the test-suite harness
needs (a package's specification rule is visible to the comparison, its lint is not, and the unfiltered
dump keeps both).

## D6 - Objects are declared, not hand-written

Every SBML object is a thin wrapper around one element, and the declarations that make it one are
generated: `#[derive(XmlWrapper)]` with an `#[sbml_object(..)]` attribute writes the identity (the
element names, the namespace, the `xsi:type` of a discriminated type), the `matches_element` test, the
checked conversion, and the `new_empty(document)` constructor - so the element a value is constructed
from and the element its type recognizes cannot disagree. 108 wrapper types are declared this way; the
scan in `src/xml/xml_object/tests.rs` pins the identity of every one of them and the element names
the tables use.

The property and child accessors are *not* generated: a typed accessor is three lines
(`self.optional_sbml_property("timeUnits")`), and the XML name it passes is what the doc-sentence scan
re-derives from it (see below).

## D7 - Namespaces are not rewritten, and validation polices them

Following `biodivine_lib_xml_dom`, editing an element never rewrites the namespace declarations of the
document. The library introduces a declaration where it is *idiomatic* - when it writes an element or
an attribute of a package namespace, it declares that namespace on the `<sbml>` element once - and it
never renames or removes the declarations a document already has. The policing is validation's job:

* an element or attribute in a namespace that is neither a namespace of the standard nor a foreign one
  is reported (rule `10102` for an element; the element's own attribute rule for an attribute, e.g.
  `20517` for a compartment);
* a *declared but unused* SBML namespace is reported by the `unused-namespace` library lint, which is
  the one namespace diagnostic no specification rule covers - it is therefore a lint (severity `Info`)
  and never a rule id;
* a namespace the crate *does* know a rule about but does not model - a package it has no types for,
  or a level and version it has no tables for - is reported by the `unmodelled-package` and
  `unmodelled-level` lints. They are the answer to "was this part of the document checked at all",
  which the report of the checks that did run cannot give, and they are lints for the same reason: no
  rule of the standard asks a library to describe its own scope. A document that uses several untyped
  packages gets one issue naming all of them, so that the recorded corpus snapshot moves once per
  document when a package is typed;
* a package declaration missing its `<prefix>:required` attribute is not a declaration at all, which is
  what `Sbml::declared_package_prefix` and the extension cast both check.

The prefix a document binds a namespace to is irrelevant to every lookup (they compare namespace
URLs); the prefix matters only when the library *writes* a new name, and then it is the conventional
one.

## D8 - Long operations are cancellable

Parsing, reading, writing and whole-document validation consult the `cancel-this` trigger stack of the
current thread, exactly as `biodivine_lib_xml_dom` does: a walk checks the triggers once every 1024
steps rather than on every step, and the very first step always checks, so an operation started under
an already-fired trigger aborts immediately. There is one countdown per operation, handed down
explicitly rather than read from a thread-local, and a package's check receives the same countdown, so
a request to stop reaches a package's own walk too.

## M2 - Which documents resolve an object model

The tables of the validation layer describe one level and version of SBML, and an object model
resolves only for a document whose declared level and version this crate models. Three rules decide
it, and `VALIDATION.md` states them with the tests that pin each of them:

1. the root element's **own namespace** has to be a published SBML root namespace
   ([`SBML_ROOT_NAMESPACES`](crate::SBML_ROOT_NAMESPACES)); otherwise no model resolves and rule
   `20101` reports it;
2. the declared `level` and `version` **attributes** select the tables (the namespace is the fallback
   when one of them is missing), because the specification makes the namespace a redundant encoding
   of the same fact;
3. the pair has to be one the crate models; a published pair it does not model resolves no model and
   is named by the `unmodelled-level` lint, so a caller is never told "no issues" about a document
   that nothing checked.

```rust
use biodivine_lib_sbml::Sbml;
use biodivine_lib_sbml::xml::OptionalXmlChild;

// A Level 3 Version 1 document resolves its model, and is checked against the Version 1 tables:
// `fast` is a legal reaction attribute there, so nothing is reported.
let source = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1">
    <model>
      <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
      <listOfSpecies><species id="s" compartment="c" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/></listOfSpecies>
      <listOfReactions><reaction id="r" reversible="true" fast="false"><listOfReactants><speciesReference species="s" stoichiometry="1" constant="true"/></listOfReactants></reaction></listOfReactions>
    </model>
</sbml>"#;
let document = Sbml::read_str(source)?;
assert!(document.model().get().is_some());
assert!(document.validate()?.is_empty());

// A document of a published level this crate does not model resolves no model, and the
// `unmodelled-level` lint says so instead of reporting an empty result.
let source = r#"<sbml xmlns="http://www.sbml.org/sbml/level1" level="1" version="2"><model/></sbml>"#;
let document = Sbml::read_str(source)?;
assert!(document.model().get().is_none());
let rules: Vec<String> = document.validate()?.into_iter().map(|it| it.rule().to_string()).collect();
assert_eq!(rules, vec!["unmodelled-level".to_string()]);

// A root whose namespace no specification defines is reported by rule 20101, and nothing else is
// checked, because nothing in such a document can be interpreted.
let source = r#"<sbml xmlns="http://example.org/not-sbml" level="3" version="2"><model/></sbml>"#;
let document = Sbml::read_str(source)?;
assert!(document.model().get().is_none());
let rules: Vec<String> = document.validate()?.into_iter().map(|it| it.rule().to_string()).collect();
assert_eq!(rules, vec!["20101".to_string()]);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## M3 - The walk guard: what a type-check problem does to validation

Validation walks the object model, and a typed read of an element whose *type check* failed can panic
(a required attribute that does not parse, a required child that is missing). The library therefore
guards the walk **per object**: an object whose *typed view is unusable* is not walked, and instead of
silently skipping it the report gets one `not-validated` issue - a library lint of `Info` severity -
naming the element and the first rule that reported a finding on it. The rest of the document is still
validated.

What makes a typed view unusable is decided where the finding is produced, not by asking whether the
type check found *anything*: an attribute value that does not convert, a missing required attribute, a
missing required child, and a curve segment whose variant requires geometry it does not have. A
*content-model* finding does not qualify. An unknown child, an unknown attribute and a repeated child
all leave every typed read working (the lists filter by name and the properties are keyed by name), so
the element is walked and its remaining rules are reported. Asking the coarser question cost the
corpus eight reports (`10313` and `10215` on documents whose other defect is a repeated container),
and it hid a false one as well: a `curveSegment` was validated twice, once as a line segment and once
as its `CubicBezier` subtype, so its one `metaid` was reported as a duplicate (`10307`) - a report the
guard's skip kept out of sight on the document that carries it.

Three consequences are worth knowing:

* a report without a `not-validated` issue means every object of the document was walked;
* a jump in the number of those notes is a signal that a new check made elements unreadable, not
  that the documents got worse; at the recorded baseline the whole corpus carries them over the
  documents that carry them (measure with `awk -F'|' '$2=="not-validated"{s+=$1} END{print s}' scripts/full-corpus-baseline/test_suite_issues.txt.sorted`);
* the typed accessors stay *unsafe* on an element with a type-check problem: the guard decides what is
  walked, not what is readable. A caller that reads a document through the typed API has to see no
  type-check issue at all.

The alternative - an early return from `validate` on the first type-check problem - is what the library
did before this design, and it suppressed whole-document validation: 73 documents of the corpus made
validation *panic* with the walk enabled and were reported as "no issues" without it. That count is a
measurement of the design work rather than something the crate can re-derive now (it needs the guard
removed); what *is* reproducible is the harness's `--report-panics` mode: a whole-corpus run in
that mode reports no document, and a document that made the walk panic again would be a failing
test rather than a silent "no issues".

## M4 - A document nested deeper than the walks can go

Every pass of a validation walks the document recursively: the object walk descends object by object,
each package's document pass has its own recursive walk, and the type check descends through the typed
view. That is one stack frame per nesting level, and Rust turns a stack overflow into a **`SIGABRT` of
the process**: a document a caller did not write could kill it, with no report and no error to handle.
Measured on the release build before the guard existed, the deepest pass overflows at a nesting depth of
about 13,400 on the 8 MB stack of a Linux main thread, about 1,700 on a 1 MB thread one and about 400 on a
256 kB one - between 617 B and 655 B of stack per level, with the Distributions uncertainty chain (the shape with
the most work per level) the first to go at every size.

`Sbml::validate` therefore measures the depth of the document **iteratively**, before the first pass
runs, and refuses a document deeper than [`MAX_DOCUMENT_DEPTH`](crate::MAX_DOCUMENT_DEPTH) (256
elements) with [`SbmlError::NestingTooDeep`](crate::SbmlError::NestingTooDeep). The measurement cannot
overflow the stack itself, and at the limit every document shape measured - the Distributions chain
included - validates on a thread stack of about 170 kB, which is about one twelfth of the 2 MB a
spawned thread gets by default; the depth headroom is about 1.5 times, since the same walks survive to
a depth of about 400 on a 256 kB stack. The figures are one machine's release build and the constant's own
documentation carries the table. The deepest document of the SBML syntactic corpus is 12 elements deep,
so the guard costs no real document anything.

The alternatives were considered and rejected for this release:

* **Rewriting the walks iteratively.** The seven document-wide calls of `Sbml::validate_with`, plus one
  per injected extension, could each take an explicit work stack, but the *per-object* walk
  (`SbmlValidable::validate_object`) and the type check are trait
  methods that recurse through the typed model, and there is one implementation per class in the crate.
  Making those iterative is a redesign of the validation layer, not a fix; a partial rewrite would leave
  the deepest shape (a nested package document) exactly as unsafe as before.
* **Growing the stack on demand** (a `stacker`-style crate at the recursion sites). It works, and it is
  probably where this crate should end up, but it is a new dependency on the hot path of every
  validation, and the decision to take it belongs with the rest of the dependency policy.
* **Letting the process abort** and documenting the depth as a limitation. A library that aborts on
  hostile input has a denial of service, not a documented limit.

When the walks become iterative or stack-growing, the guard goes away and `NestingTooDeep` joins
[`SbmlError::UnsupportedLevel`](crate::SbmlError::UnsupportedLevel) as a variant that is no longer
returned; because `SbmlError` is `#[non_exhaustive]`, a caller already matches it with a wildcard arm, so
withdrawing the variant later does not break one.

## M5 - The level/version delta mechanism

A version difference is written down once, in `src/constants/deltas.rs`, as a row of one of the delta
tables (allowed attributes, required attributes, allowed children, required children, unique children,
attribute defaults, the MathML subset). Each row names the versions it applies to and is checked by a
consistency scan; the accessors resolve a table through `Cow`, so the base table is borrowed and only a
document of a version with a delta pays for it. The mechanism has three uses today (the MathML subset,
`10301`'s class list and the three `rateOf` rules) plus the whole Level 2 and Level 3 Version 1 table
deltas.

The reason the delta is data rather than code: the alternative is a module per level and version, and
five copies of the object model for differences that are usually one attribute's default. The reason
the rows are collected by a scan: a delta that is written but not reachable, or a table row that no
version reaches, is invisible in a test that only exercises one version.

## D9 - A package with two drafts is typed against both, and says which accessor is which

The Distributions package exists in the specification checkout in two incompatible shapes: the
released specification (Version 1 Release 1, 2 April 2020) defines `Uncertainty`, `UncertParameter` and
`UncertSpan` under a `listOfUncertainties` list, which is what its validation appendix and every example
document of the package use; the RelaxNG schema beside it ("Distrib Spec Version 0.14 XX March 2015",
an older draft) defines `drawFromDistribution`, `listOfDistribInputs`, `distribInput` and an `SBase`-level
`uncertainty` holding an UncertML payload. The draft was never withdrawn from the repository, and its
own test-data documents still use it, so a document of either shape is a document somebody may have
written.

The crate types both, and the rule it follows is that an accessor belongs to the generation whose
document it reads: `SBase::uncertainty` is the schema generation's single child,
`SBase::uncertainties` is the release's list, and the module [`distrib`](crate::distrib)
documents which of the two each shape is. The alternative - typing the schema only, or the release
only - would have left either the examples of the release unreadable as objects or two of the draft's
four elements unexpressible, and typing the draft alone would have made the appendix's rules
unreportable for the element set they describe.

The cost is stated where a reader meets it: the module documentation names the release and the draft
each shape comes from, marks the rules the appendix states for an element the schema does not define,
and `docs/design/rule-coverage.md` carries the same caveat in the package's row. A later draft that
supersedes the schema makes one shape the answer, and the other's types go with it.

## D10 - A test lives beside the code it tests, or in `tests/` when it needs nothing private

Most of the crate's tests are ordinary `#[cfg(test)]` code in the source tree, beside what they
test, because the test that matters is often the one that can reach a private helper or read a
fixture through the module's own constructors. The rest are integration targets in `tests/`, one
file per subject, where the crate is exercised the way a consumer uses it: `extension_example.rs`
compiles and runs the extension example that the book reproduces verbatim, and `extension_object.rs`
declares an extension *outside* the crate through the public API alone. A test that needs nothing
private belongs in the second group, and a test that does belongs in the first. A fourth target of
that group, `doc_sync.rs`, takes the documentation as its subject: it holds the README's program and
install block to the example and the manifest; it needs nothing private, so the rule above puts it
here as well. So do `constructors.rs`, which builds every object whose public constructor fills a
required child, attaches it to a document and reads the written document back, and `references.rs`,
which reads documents and resolves their reference attributes to the objects they name.

Inside the source tree the crate does *not* put all of its tests in one place: a module picks one of
three shapes.

* **inline**: `#[cfg(test)] mod tests { .. }` at the bottom of the file, for a module whose tests are
  short enough to sit beside the code they exercise. The assertion and the line it is about are then
  one screen apart, which is the common case for the small class modules and for the tables.
* **a sibling `tests.rs`**: the parent declares `mod tests;` and the tests get a file of their own.
  Chosen when the tests are longer than the module, or when several classes of the module share one
  document or one fixture, so that the code file stays readable and the fixture has one home.
* **a `validation/tests/` directory**: one file per checked class plus a `mod.rs` that declares them
  and holds the shared document builders. A package's validation tests are one per rule family and
  each is long; a single `tests.rs` would be one long list of unrelated tests.

The three are kept rather than unified into one. Unifying them would rewrite every test file in the
crate without changing a single assertion, and each rewritten file would then need a review that has
nothing to review; that is what makes this a rejected
option rather than an unfinished one. What the convention buys is that a new module picks its shape
from the size of its tests instead of by imitation, and that a reader who knows the convention knows
where to look.

The spelling is `mod tests`, always. The single `mod test` in the crate is a typo that carries no
meaning and is not a fourth shape; a module that follows the convention and a module that predates it
are spelled the same way.

The corpus walk - the syntactic SBML test suite - was the one integration-shaped test still in the
source tree: it walks a downloaded corpus, validates every document through the public API, and needs
nothing private, so it was an integration test wearing a unit test's clothes. It is now
`tests/corpus.rs`, beside the two targets the crate already keeps there, one of which
(`extension_example.rs`) already drives the same harness over a one-document corpus.

The move is not cosmetic, and it is not what keeps the walk out of the published package:
`[package] exclude` keeps a top level `tests/` directory out of the `.crate` either way (D11). What
it buys is that the library's `src/` tree stops containing a `#[cfg(test)]` module that needs a
dev-dependency the published manifest cannot carry. `sbml-test-suite` is `publish = false`, and a
versionless path dependency is dropped from the published manifest, so a `src/` module that imports
it makes the packaged crate's own tests fail to compile - which is exactly what moving the harness to
`tests/` removes.

## D11 - The manifest is a list of exclusions, and it decides what ships

Two lists of files decide what a reader of the library receives, and they answer different questions:
`.gitignore` decides what the *repository* tracks, and `[package] exclude` decides what the *package*
carries. Neither is derived from the other, so both are written by hand - and a working file that is
in neither is the case that shows why both are needed: a local record of the review passes, never
committed and never published, is named in both lists by its own path, because a directory or a
`*.md` pattern would take a file the crate needs with it.

**Why the package list excludes rather than includes.** An `include` list of the files the crate
needs is shorter than the exclusion list, and it was rejected (audit reject R7) for the shape of its
failure: an `include` that forgets a `src/` directory or a design page drops it from the `.crate`
silently, and the release then carries a module tree that is not the repository's, or a rustdoc page
whose `include_str!` target is missing. The exclusion list fails in the other direction - a
development file ships that no reader needs - and that failure is *visible*, because `cargo package
--list` prints the file set the crate would carry. A stale exclusion is a nuisance somebody fixes
after reading one command's output; a stale inclusion is a broken release. The packaging gate reads
that command for that reason, rather than comparing the list against a second hand-written one.

**The trap the entries inherit is gitignore semantics.** An `exclude` entry is matched the way
`.gitignore` matches, so a bare `tests` is not the top-level directory: it is any file or directory of
that name at any depth. That is the first reason the list cannot be audited by reading it: the entry
that drops a file need not be about that file at all. A bare `tests` kept the integration targets out
of the package - and it also dropped `src/constraint/validation/tests/`,
`src/layout/validation/tests/` and `src/qual/validation/tests/`, the three directories the validation
modules of those packages declare with `mod tests;` and which no entry names. The packaged crate's
own tests therefore did not compile, and the two files `src/documentation/tests.rs` includes by
name were excluded as well, so the failure survived a fix of the pattern alone.

The remedy is measured rather than clever, and it is three separate things:

* the entry that keeps the integration targets out is now **anchored**: `/tests` matches the
  directory at the crate root and nothing under `src/`, so the three `validation/tests/`
  directories ship. The other sixteen entries are left bare, because a scan of `src/` finds no
  directory or file named by any of them, so anchoring one would change no byte of the package:
  `biodivine-lib-sbml-py-sys`, `examples`, `syntactic`, `scripts`, `sbml-test-suite`, `test-inputs`,
  `venv`, `test_suite_*.txt`, `.github`, `.gitignore`, `.pr_agent.toml`, `.releasenotes.yml`,
  `AGENTS.md`, `Makefile`, `VALIDATION.md` and `review-notes.md`. `spec-coverage` is not among them
  any more: it ships (see below). A later `src/` directory that collides with one of those names
  would be dropped silently, which is what the packaging gate exists to notice;
* the data files the documentation checks read **ship**: `spec-coverage/rules.csv` and
  `validated-rules.txt`, which `src/documentation/tests.rs` includes, and the
  `spec-coverage/coverage.md` the coverage script writes. Together they cost 280 669 bytes on disk
  and 12 760 bytes compressed (`cat spec-coverage/rules.csv spec-coverage/coverage.md
  validated-rules.txt | gzip -9 -n -c | wc -c`), and the alternative was rejected on cost rather
  than on taste: the only way to drop them again is to read them at run time and skip the checks
  that use them, which removes those checks from the released crate's own test run, or to make
  `modelled_package_prefixes` and `written_url_of` public so that the checks can live in an
  integration target - a permanent widening of the public API done for a test's benefit;
* the corpus walk **left `src/`** for `tests/corpus.rs` (D10). It imports `sbml-test-suite`,
  which is `publish = false`, and a versionless path dependency is dropped from the published
  manifest, so a `#[cfg(test)]` module in `src/` that imports it cannot compile in the package no
  matter how the `tests` entry is spelled.

When this packaging change was introduced, `cargo test` in the unpacked `.crate` compiled and ran.
Of the 680 tests at that point, 553 passed and 127 failed because they needed `test-inputs/`.
`test-inputs/README.md` accounts for every fixture in that directory. It records the source and
SHA-256 of the fixtures that have a recorded source, notes which ones predate the provenance
record, and gives the top-level fixtures a section of their own. The fixture records include no
licence grant for redistribution.
The packaging gate checks that every file referenced by the shipped sources is in the package.

**What ships, and why those files ship.** `src/`, the design pages under `docs/design/`, the class
diagrams under `docs-images/`, the coverage matrix under `spec-coverage/`, `validated-rules.txt`,
`README.md` and `LICENSE`. The pages and the figures are not documentation *beside* the crate, they
are inside its rustdoc: the pages are `include_str!`-ed by [`documentation`](crate::documentation)
and the diagrams are embedded by `embed_doc_image`, so a package that dropped one would publish a
crate whose own documentation does not build. `spec-coverage/rules.csv` and `validated-rules.txt` are
there for the mirror-image reason: `src/documentation/tests.rs` includes them, and a package that
dropped one would publish a crate whose own **tests** do not build. Everything else in the repository
is development tooling - the Python wrapper crate, the test-suite harness and its corpus, the
fixtures, the scripts, `VALIDATION.md`, the examples and the integration targets - because it needs a
corpus, a checkout or a dev-dependency that cannot be published (`sbml-test-suite`), and is
therefore part of the repository rather than of the crate.

**The dependencies the crate keeps, and what each costs.** Two are kept deliberately, and the reason
is written down where a reader meets the dependency:

* `embed-doc-image` is an unmaintained 2021 proc-macro and is kept for the shipped figures: the nine
  `#[embed_doc_image]` attributes of the module documentation embed the nine class diagrams of
  `docs-images/`, one per figure, and no maintained crate does that for a rustdoc page. Its cost is
  stated rather than hidden: it is the crate's one edge to an older `syn`, so it is a dependency a
  consumer inherits without using a figure. Replacing it is a documentation change with a review of
  its own, recorded for the re-review; if it is replaced, this entry records the replacement
  instead.
* `regex` is kept for the three patterns the validation engine matches identifiers, XML IDs and SBO
  terms with. Dropping it was considered and rejected (audit reject R5): the alternative is a
  hand-written matcher for one production of the XML specification, which is a parser this crate was
  not asked to write, against four transitive dependencies. The module that owns the XML identifier
  pattern documents the measurement that decided how the pattern is compiled; what matters here is
  that the pattern exists and that it is one regular expression rather than a second XML parser.

## D12 - One list type, and the blanket `SBase` impl

`XmlList` is the crate's list type, and it is one type for two different kinds of list. The first is
the *typed* list: the children of a container, each read as the wrapper of its class
(`XmlList<Species>`, `XmlList<Reaction>`), which is what nearly every list accessor of the crate
returns. The second is the *untyped payload* list: a list of elements the crate does not type, read
as `XmlList<XmlElement>`, which is how a document of a package this crate has no classes for is read
and edited without modelling it. The example in `examples/add_species.rs` uses typed lists for both
core and qualitative species. The extension tests in `src/extension/tests.rs` build an untyped
list for a custom package.

The blanket `impl<T: XmlWrapper> SBase for XmlList<T>` is what lets one type serve both. `XmlElement`
is the crate's `XmlWrapper` for "an element, whatever it is", so a payload list is a list of
`XmlWrapper`s exactly like a typed one, and is an SBML object on the same terms. The impl is also
what the validation engine is written against: a list is validated as an object of its own - its
attributes, its permitted children, the identifiers of its items - and that pass is generic over the
item type, so it needs `XmlList<T>: SBase` for every `T` it can be handed rather than only for the
item types that are SBML objects themselves. Narrowing the impl to the SBML classes does not compile,
which is the honest statement of why it is blanket.

The surface a list inherits from `SBase` is the container's own object surface, and that is what
the core's list classes want: every `ListOf` derives from `SBase`, rule `20232` gives a
`listOfEvents` its `id`, `name`, `metaid` and `sboTerm`, and the element tables hand every list the
`notes` and `annotation` of any other object, which is why the validator walks a list at all. What a
list does not offer is the surface of its *items*: `list.id()` reads the container. Drawing the two
apart would mean a second list type - a `SbmlList` that carries the object surface, and an untyped
list without it - and then every accessor that returns a list has to say which of the two it
returns. That is a change of the whole crate's signature surface for a distinction the item type
already carries; the alternative that a trait would offer, one list type with the object surface
implemented per item type, is the same trade with more machinery. The type therefore stays one and
the impl stays blanket, and the reasoning is written down here rather than carried as a TODO in the
code (register #7).

Because a list is an object, not every child of it is an item. Beside its items a `listOf…` may
carry the children every object carries (`notes`, `annotation`, and the ones the `SBase`-extending
packages add), and an invalid document may put an element of another class there. A list therefore
reads, counts, indexes and removes only the children its item type accepts
(`XmlWrapper::is_list_item`): a type with a declared identity accepts the elements of that identity
in any published version of its namespace, plus the subclasses its declaration names with
`list_subtypes` (a Multi `intraSpeciesReaction` in a `listOfReactions`), and a type without one -
`XmlElement`, the item type of an untyped payload list - accepts every child but the object
children. A child that is not an item stays in the document, where validation reports it if it does
not belong, and a list refuses to insert an element that would not read back as its item.

## D13 - The crate root is an index, and the container is a module of its own

A library's crate root is the map of the crate: the crate documentation, one `mod` declaration per
module beside the sentence that says what the module is for, the re-exports that give the names a
caller meets first their public path, and the values that belong to no module. Nothing is implemented
there, so that a maintainer looking for the module map does not have to scroll through an
implementation, and a maintainer changing an implementation does not edit the map.

`Sbml` was the exception. The container, its error type and their implementations were written in the
crate root, which made the root the one file to open to change the readers, the writers, the type
check or a validation entry point. The type now lives in a module of its own and the root re-exports
it, so `biodivine_lib_sbml::Sbml`, `SbmlError` and `SbmlResult` are still the paths a caller writes
and the module is private. Keeping those paths is what made the split safe to take at all: no caller,
no example and no binding changes, and the review that produced the split could check that as a
property of the rendered surface rather than as a promise. What the split buys is that the container's
implementation is one subject in one file and the crate root another; what it costs is one private
module and one re-export line, and a maintainer who wants the container has to go one level down -
which is where a crate of this size puts it anyway, because every other subject of the library
(one per package, the object model, the XML layer) is already a module.

Two constants stay in the crate root rather than following the container. `VERSION` and
`MAX_DOCUMENT_DEPTH` are values a caller reads without naming a type, their documentation is about the
crate rather than about the document, and moving them would have meant a second re-export for no gain.

What the file still is not is *only* an index, and saying otherwise would be the kind of tidy claim a
reader discovers to be false on opening the file. Its largest block is the root `#[cfg(test)] mod
tests`, which holds most of the file's lines (`wc -l src/lib.rs` less the line number
`awk '/^mod tests \{/{print NR}' src/lib.rs` prints, plus one for the opening line). It is the
crate's end-to-end test suite. Its tests read, edit, validate and re-read whole documents, which is
why they belong to the container and the crate. Moving that module into a file of
its own, or into `tests/`, is audit reject R1 and stays rejected: it would
rewrite the test file set without changing an assertion, and the shape of the source tree's tests is
already a decision (D10). What does not belong there is a test of something else, and the module was
trimmed of exactly that: the tests of the dynamic property, child and list accessors belong beside the
accessor machinery they exercise, and the identifier helper the rest of the crate reached for belongs
to the module whose concept it is rather than to a module about the container. A reader who
opens the crate root therefore sees an index followed by the container's own tests, and a reader who
wants a test of a package's accessor finds it in that package's layer.

**The extension traits are not sealed.** `ExtensionOf`, `ExtensionCast` and `ExtensionValidation` are
the crate's extension surface: they exist so that an SBML package this crate does not model can
declare its own view of a core object, its own cast and its own rules, in another crate. The usual
remedy against a trait a library wants to grow is to seal it (C-SEALED), and sealing these would make
the one thing they are for impossible, because a sealed trait can only be implemented where it is
declared. The trade is therefore taken in the direction the library's purpose requires, and its cost
is stated: a new *required* method on one of them is a breaking change, so those traits carry the
operations a package needs rather than the operations it might one day want, and a capability added
later arrives as a provided method with a default implementation. Sealing is the right answer where a
trait exists to describe the library's own types; here it would buy the freedom to grow a trait at the
price of the one thing the trait is for. What the crate's own evolution needs is the tool for the other
question - `SbmlError` is `#[non_exhaustive]`, so a new failure mode is a new variant without a
breaking change, and a caller who matches it must write a catch-all arm instead of enumerating the
variants of the day. The two answer different questions, who may implement a trait and who may add a
variant to an enum, and each is answered without weakening the item's purpose.

## D14 - Package membership is one predicate

A package's validation asks two questions about every document. The first is whether the document
declares the package at all, asked of the namespace declarations of the `<sbml>` root; the second is
whether a given element belongs to the package, asked of that element's own namespace. Both are
answered against the same oracle - the table of published namespaces of the package, which knows
every version of every package - and both take the package as an argument, so no module owns a copy
of the question.

The alternative, which the crate had, is that each package's validation module carried its own
private function for each question with its own package baked in. That reads well at the call site and
is wrong in one specific way: the *set of elements* a package's checks are applied to then lives in
the package's validation module, while the set of namespaces a document may declare lives in the
constants table, and the two can drift. A package that adds a draft gets its versions added to the
table - that is where a version is declared (D9) - and a copy that named one URL, or that resolved
the prefix itself, would keep checking the old version without anything failing. Package membership is
a fact about the package, not about the pass that happens to ask, so it is one predicate, asked in one
place, with the package as its argument.

What the merge costs is the call sites: where a pass used to write `is_arrays_element(it)` it now
writes `is_package_element(it, NS_ARRAYS.0)`, and the package's prefix is repeated at each of them
instead of being baked into a name. That is the trade the crate's own idiom already made for the
oracle itself (`is_package_namespace_of`, which every package pass calls with its prefix), and it is
what lets one test cover the whole question rather than one test per copy. A pass that needs a
narrower question than "is this the package's element" keeps its own named predicate and delegates
the namespace half: the Required Elements package defines exactly two element types, so its pass asks
"one of the two" and must not read an element somebody wrote in the package's namespace under another
name.

What the merge also settles is where the two functions live. They are crate-private helpers of the
validation module rather than of the constants table, because the question is asked by validation
and nowhere else, and because the constants module is data - the namespaces, the element tables, the
rule tables - while "which elements does the package's pass apply to" is a decision about a pass.

**Why a *declaration* is not the same question as `Sbml::declares_package`.** The public method
answers "does this document declare the package, with the `required` attribute the package's own rules
demand"; a document that declares the namespace and omits the attribute answers no. A package's pass
must not use that answer: the document does declare the package - its content is read as the
package's - and it is exactly the rule about the missing attribute that has to fire. So the helper asks
the namespace question alone, and its documentation says why the two are different questions rather
than leaving the next reader to discover it.

## M6 - Keeping the lint gate closed

`cargo clippy --all-targets --all-features -- -D warnings` and
`RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --document-private-items` are both at zero, and staying
there is a policy rather than an accident:

* a lint is fixed, not silenced: the crate contains no `#[allow]` for a rustdoc lint and no
  file-level clippy allow;
* an intra-doc link gets an explicit target only where the bare label does not resolve - an explicit
  target on a label that resolves is itself a rustdoc error (`redundant_explicit_links`), so the crate
  cannot drift into belt-and-braces linking. The one exception is the `documentation` module, which
  allows the lint: its page table keeps the explicit `crate::documentation::<page>` targets a test
  pins to the module tree, and the crate root's re-export of four pages makes those labels resolve
  on their own (the comment at the top of `src/documentation.rs` says why);
* `#![deny(missing_docs)]` and `#![deny(rustdoc::broken_intra_doc_links)]` make an undocumented
  public item and a broken intra-doc link build failures in every build of this crate, whatever
  lint flags it passes (an attribute in the source outranks `-A`/`-W` on the command line; only the
  `--cap-lints` Cargo applies to a dependency lowers them, so a caller's build never fails on them) -
  the guarantee is a property of the crate rather than of the gate - and the doc sentences of
  the typed accessors are re-derived from the code by a test, so a sentence that names the wrong
  attribute or the wrong element fails `cargo test` rather than misleading a reader.

The scans that keep the declarations honest - the identity scan, the element-name scan and the
doc-sentence scan - each fail when they find nothing to compare, so none passes vacuously.

## M7 - What the tests are for

* `cargo test` runs the unit tests and the doctests: the accessors, the declarations, the scans, the
  extension surface and one test per rule family of the validation layer.
* `./scripts/corpus.py check` runs the SBML syntactic test suite (7,825 documents in 936 rule
  directories) and compares the issue dump and the round-trip report against recorded snapshots;
  the mismatch census is a function of the issue dump, and `corpus.py census` recomputes it on
  demand. It is the only gate that sees a rule that fires on no document of the filtered set, a
  library lint, or a change to how reading and writing treat text.
* The `census`, `diff` and `duplicates` subcommands of `scripts/corpus.py` and the other tools in
  `scripts/` turn those reports into the numbers `VALIDATION.md` quotes; each names the command
  that reproduces it.

## M8 - What a package's document pass reads, and what it does not

A package whose rules compare one part of the document with another is checked by a pass that reads
the model **once** and answers every question from that snapshot, rather than by accessors that walk
the tree again per rule. The Arrays package is the example: its pass reads five things, the identifier
of each object; the axes of each object with their numbers, their identifiers and the value of the
parameter each `arrays:size` names; the value of the `SIdRef` attributes its appendix lists; and the
`constant` and `value` attributes of every parameter. Nothing else about the document is read.

The `SIdRef` attributes are the ones the appendix itself names (rule `arrays-20114`): `Model`'s
`conversionFactor`, `Species`'s `compartment` and `conversionFactor`, `Reaction`'s `compartment`,
`InitialAssignment`'s `symbol`, `Rule`'s `variable`, `SpeciesReference`'s `species` and
`EventAssignment`'s `variable`. The rule says that "any SBML object in a package with a defined
attribute of type `SIdRef`" may also carry a list of indices, and the pass does **not** follow a
package attribute of that type: the attribute tables do not name them, so rules `arrays-20114` and
`arrays-20115` speak about those seven core attributes and nothing else, and a package class that
carries an index list through an attribute of its own is reported by neither. Reading the model once
instead of once per rule is what makes that boundary cheap to state and to keep.

## M9 - Why a package's content model is checked by a document pass, not by the type check

The three child checks (`ALLOWED_CHILDREN`, `UNIQUE_CHILDREN` and `REQUIRED_CHILDREN`) are
called by the type check, and of this package's elements the type check reaches only a
`modelDefinition`: that one is a model, so the type-check walk and the object walk both run over it
as they do over `<model>`, with an `SId` namespace of its own. The walk holds no view of any other
comp element. `comp::validation::check_content_model` therefore makes the three checks for those,
from the pass that visits every element once, and the rows of the tables are live data rather than
documentation. The elements of FBC,
Layout and Qual are not checked there: the typed walk reaches them, and a second call would
report one mistake twice.

### The `SBase` children, and why no element row lists them

The package extends `SBase`, so *every* SBML object may carry a `<listOfReplacedElements>` and a
`<replacedBy>` child ([`SBase::replaced_elements`](crate::core::SBase::replaced_elements) and
[`SBase::replaced_by`](crate::core::SBase::replaced_by)). The
`ALLOWED_CHILDREN` and `UNIQUE_CHILDREN` tables therefore ought to list the two names on every
row, and they do not: the only consumer of those tables skips a comp-namespaced child, because
comp is not a package whose content model the tables describe
(`crate::core::validation::type_check::is_package_of_the_modelled_version`), so the rows would be
inert data. The unit that makes the tables describe the package's content model adds them, and
the crate's own element-name scan (`src/xml/xml_object/tests.rs`) is what will fail if it forgets.

## M10 - The typed MathML layer follows the validation constants, not the schema

`math::MathNode` is a typed view of the element set rule 10202 permits inside a `math` element, and the
list it follows is the crate's own validation data (`MATHML_ALLOWED_CHILDREN` and its siblings in
`src/constants/element.rs`), not a second list kept beside it. The constants are what the checks of
`src/core/validation/math.rs` read, and a test pins the typed layer against them in both directions
(`src/math/tests.rs`), so a name the checks permit cannot be missing from the layer and a name they
refuse cannot be in it.

That set is the Level 3 Version 2 one. The Level 3 Version 1 subset is a *delta* on it: one row of
`MATHML_CHILD_DELTAS` in `src/constants/deltas.rs` removes the five operators Version 2 added
(`implies`, `max`, `min`, `quotient` and `rem`), and the validation layer selects the row per document.
The typed layer therefore describes the union, because which of the names a document may use is a
question about the document's version and is answered by the rules rather than by the types. The two
MathML modules of the specification agree with that reading: `sbml-mathml-v2.rng` includes
`mml-l3v2functions.rng`, which is where the five names are defined, and `sbml-mathml.rng` does not.

## D15 - The list iterator is opaque, and the list still iterates by reference

`XmlList::iter` returns `impl Iterator<Item = Type> + '_` rather than a named iterator type. The
concrete type stays a `pub` declaration in a private module, so it has no public path, and a caller
can only write it down through the projection `<&XmlList<Type> as IntoIterator>::IntoIter`, which is
what its documentation tells them to do. The reason is that a return type is a promise: every method of a named type
enters the public surface, has to be classified for the Python bindings, and cannot be removed without a
breaking change - while the only thing `iter` promises is an iterator over the list's items, which is
exactly what the signature now says.

What the opaque type does not take away is the two things a caller needs from a list. Iteration by
reference is unchanged: `for item in &list` goes through `IntoIterator`, whose `IntoIter` is still the
concrete type, so the exact length of an *iterator* stays reachable as `(&list).into_iter().len()`
(that type implements `ExactSizeIterator`), even though `list.iter().len()` no longer is. And nothing
in the crate read the length of an iterator - only the length of a list, which is `XmlList::len` - so
the cost falls on a caller outside the crate who named the iterator type in a signature of their own;
such a caller returns `impl Iterator` in turn, which is what the crate now does.

The alternative - name the type and re-export it - was rejected because it buys nothing. The iterator
holds a snapshot of the child elements, and its whole behaviour is `Iterator`, `size_hint` and `len`;
a named type that carries no capability of its own costs a manifest row, a reason, and a compatibility
promise that the crate would have to keep.

## D16 - The one convenience the supertype trait does not need

`XmlSupertype` offered four provided methods: `try_downcast` and `is_instance` answer "is this value
really a `Sub`?", `downcast` answers the same question by panicking on `None`, and `cast_from_sub`
answered "this `Sub` as `Self`" - by calling `value.upcast()`. The last one is not a question about
the supertype at all: it is the one direction that is always valid, and it is answered by
`XmlSubtype::upcast`, which is where a reader who has a subtype and wants its supertype looks first.
`cast_from_sub` was a second name for that call, reachable only through the supertype's trait, and
nothing in the crate used it (`grep -rn cast_from_sub src/` was one hit: the definition).

What removing it buys is that the two traits now say what they are. A subtype answers `upcast`, and
a supertype answers the two questions that need a runtime check, so a reader who has a supertype and
wants a subtype is not offered a third spelling of the direction that cannot fail. The capability is
unchanged and stays bound in Python: every subtype class carries `upcast()`, which is what
`cast_from_sub` computed, and the manifest loses the twelve `not bound` rows that asked why a cast
with a Rust type parameter is not a Python call.

The cost is a breaking change for a caller who wrote `Model::cast_from_sub(&species)`, which is now
`species.upcast()`: no such caller exists in this crate, and the crate was unreleased when this was
decided, so the change was free then and would have been expensive after 0.1.0 shipped. That is
the whole reason it was taken then rather than noted as a tidy-up for later.

## D17 - A manifest row is a promise the wrappers must keep

`BINDINGS.md` and `src/generated/` are two renderings of one inventory: the rules and the explicit
exceptions say, for every public item of the library, whether the bindings expose it and under which
Python name (the row of each item is printed by `--report`), and the wrappers are generated from the
same inventory. Nothing in that pair is checked by reading it, so the two directions need a
mechanism each. The table's direction is `public_surface.py --check` (the file is
byte-for-byte what the inventory renders), and the wrappers' direction used to be only the crate's own
test: a member the generator could not express was *printed* - `unsupported members: 2` - and the run
still exited 0. A `bound` row could therefore name a Python member that no wrapper defines, and the
only thing that noticed was `bindings_manifest::every_bound_name_resolves`, which was red on the tree
this review found - a test that is easy to read past when the gate beside it prints `checked 16 files`
and exits 0.

The mechanism is now part of the generator: a member it cannot express stops the run before it
writes anything, and the run says which member it is and what the two ways out are. The first is a
shape in the generator - which is what the two `associations` accessors of `<and>` and `<or>` needed,
a bare `XmlList<T>` return the script had no branch for while the parameter side of the same script
already converted `XmlList<T>` and 511 generated child accessors already handed out the same
`SbmlList`. The second is an explicit exception in `public_surface.py` with a reason, which turns the
row into `not bound` and removes it from the generator's obligations; `--report` lists the members
without failing, so the list can be inspected while the decision is made.

What this buys is that the manifest is true in both directions on every commit rather than on the
commits where somebody ran the test: a rule the table calls *bound* has a wrapper, and a member
without a wrapper has a row that says why. The cost is that a new member the generator does not
understand is now a failing gate instead of a line of output, which is the point - the line of output
is what a release reads past.

## D18 - A wrapper compares by identity, a value compares by value, and only the value classes are frozen

The Python layer has two kinds of class, and their equality says which is which. A *document
handle* - `Sbml`, `Math`, and every generated object class - stands for an element of an editable
tree: it defines no `__eq__`, so Python compares and hashes it by object identity. Two reads of the
same element are therefore two unequal wrappers, while `a.element == b.element` compares the XML
elements themselves and is `True`. `MathNode` is the one handle that compares by its element, and
it is deliberately not hashable: it is a mutable view, and a set of nodes would be a set of element
handles rather than a set of formulas. The *value classes* (`MathOperator`, `MathArity`,
`MathConstant`, `MathSymbol`, `MathNodeKind`, `RuleKind`, `SbmlIssueSeverity`) compare by the Rust
value they wrap and are hashable, so they work as dictionary keys and set members.

The `frozen` flag follows the same split, measured: of the 134 registered classes 23 are frozen,
the 12 generated enum classes and 11 hand-written classes (`grep -rn frozen
biodivine-lib-sbml-py-sys/src/`). Seven of the eleven are the hashable value classes above
(`MathNodeKind`, `MathOperator`, `MathConstant`, `MathSymbol`, `MathArity`, `RuleKind`,
`SbmlIssueSeverity`); the other four (`SbmlList`, `SbmlIssue`, `RuleDescriptor`, `RuleSet`) are
frozen because they are immutable views or report values, not because they are hashable. `Sbml`,
`Math`, `MathNode` and the 107 generated document-object wrappers are not frozen. A frozen class
refuses attribute assignment on its instances, which is what a value wants. It does not protect
the class object itself: `setattr(CnType, "AMPERE", 1)` succeeds on a frozen class, so `frozen` is
an instance-level promise, not immutability of the type.

What the split buys is a predictable answer to "is this the same thing?" for a user: handles are
the same when they are the same object (or when their `.element` is), and values are the same when
they denote the same thing. It costs one exception to learn - `MathNode` compares by element but
cannot be hashed - which its class docstring states. `SbmlList.__contains__` checks whether the
element of a wrapper has the list element as its immediate parent. That works even when the caller
holds a different wrapper for the same element.

## D19 - The four-crate version ladder is one number, and the macros crate is published first

The repository is four crates: the root `biodivine-lib-sbml`, `sbml-macros` (published as
`biodivine-lib-sbml-macros`, because the short name is taken), and the two that are development
tooling and never published - `biodivine-lib-sbml-py-sys` and `sbml-test-suite`. The root crate
depends on the macros crate by path *and* version (`sbml-macros = { package = ..., path =
"sbml-macros", version = "..." }` in `[dependencies]`). The path is dropped from the published
manifest and the requirement stays, so a consumer of the release resolves the macros crate from
crates.io: the version in the root manifest and the version in `sbml-macros/Cargo.toml` are one
number written twice, and a release is the only moment they are separated. If they drift, the
published root crate was tested against the macros of this checkout and resolves another one - a
proc-macro is compile-time code, so the failure is a build error in a downstream crate, not a
wrong answer here.

The order follows from the same edge: `sbml-macros` must be published **before** the root crate, at
exactly the version the root crate requires, because the registry rejects a publish whose
dependency version does not exist. `.github/workflows/release.yml` states this where a releaser
reads it, and the shared release workflow publishes only the root package, so the macros crate is
published by hand from its directory. A release that changes only the root crate reuses the
published macros version and keeps the requirement as it is.

`scripts/check_package_set.py` verifies that the root dependency names the package declared in
`sbml-macros/Cargo.toml` and that its path resolves to that directory. It compares the version
requirement with the version in the macros manifest and checks `publish = false` in the wrapper
and harness manifests. The packaging check runs in CI's `gates` job. A version bump changes both
manifests, and the gate reports which versions differ.

## D20 - libSBML's Level 3 Version 2 package URLs are read as aliases of the published ones

Every package this crate types publishes its namespace against Level 3 Version 1
(`http://www.sbml.org/sbml/level3/version1/layout/version1`), and the packages say that they are used
unchanged in a Level 3 Version 2 document, under that URL. libSBML, however, builds a package URL
from the document's level and version, so a Level 3 Version 2 document written by a libSBML-based
tool binds `http://www.sbml.org/sbml/level3/version2/layout/version1`, a URL no specification
defines. Such documents are common outside the test suite (two of the fixtures carry one, one of them
a BioModels export), and the test suite has none.

Before this decision the crate accepted only the published URLs, and a document that bound the other
spelling got the worst of both answers: its package content was neither read nor validated, and the
`unmodelled-package` lint stayed silent because it decided by the package *name*, which the crate
does type. A clean report then said "checked" about content nobody had looked at.

Two answers were possible. The strict one keeps accepting only published URLs and makes the lint
decide by URL, so the content is at least reported as unread. The lenient one, taken here, accepts
the Level 3 Version 2 spelling of every Level 3 Version 1 URL as an **alias** of the version it spells,
and makes the lint decide by URL as well, so the strict answer still holds for every URL that is
neither published nor an alias (an unpublished package version, an unknown core level). The lenient
answer is the one a user of these documents needs, it costs nothing for a document that binds the
published URL, and it could be withdrawn later only as a breaking change, which is why the alias is
limited to the one spelling libSBML is known to write rather than to any level and version.

The aliases are rows of the namespace table (`sbml_package_versions!`), each carrying the published
URL it stands for (`PackageVersion::canonical`), so the questions the crate asks about a *version*
- whether its tables describe it, whether its appendix withdraws a rule, which FBC version a document
binds - are asked about the published URL. Element matching and child lookup compare the published
URL too, because a document may mix the two spellings (`test-inputs/model.sbml` binds the alias on its
root and the published URL on its lists). The public `*_NAMESPACE_URLS` sets and `package_urls_of`
keep listing the published versions only: they are indexed by version in the documentation and
re-exported by the Python bindings, and an alias is not a version. The crate never introduces an alias
into a document, and it does not rebind one either: a name it adds to a document that binds the alias
of the version it writes is written in the alias, and when the document binds it under a prefix other
than the conventional one, the conventional prefix is bound to the same alias URL, so the edit leaves
one `required` attribute and one URL for the package version behind.

## D21 - The formula text is a documented strict subset, and the loss is reported, not hidden

`math::infix` prints a formula tree as text in the libSBML Level 3 formula syntax and parses that
text back, so a consumer (the SBML Workbench's formula editor, workbench spec task B1) can edit a
formula without writing MathML. Four decisions shape it, and the module page states each of them
where a caller meets it.

**The syntax is a strict subset, and the claim is a design property.** The subset is what the
crate's typed `math` layer can model: every string the printer emits is spelled the way libSBML's
*documented* L3 formula syntax spells the construct — `==` and `!=`, `&&` and `||` (one level,
left-associative), `!x` or `not(x)`, the call forms `xor`, `implies`, `factorial`, `sqrt`,
`log10`, `log(base, x)` and `root(degree, x)`, and `piecewise(value, condition, …, default)` with
the default as the odd last argument. A first version spelled several constructs the way other
formula syntaxes do (`=`, `<>`, infix `and`/`or`/`xor`/`implies`, postfix `n!`, `otherwise(…)`,
condition-first pieces, `log(x)` documented as the natural logarithm); a review against libSBML's
documentation moved every one of them, and the parser now refuses the old operator spellings with
a hint instead of reading them. libSBML is not available in the development environment, so
"libSBML parses every emitted string identically" is **not machine-checked here**; the page says
what a reference run would need (feed every printed string to libSBML's parser and compare trees,
up to the associativity of the flat operators and the implicit `degree`/`logbase` defaults), and
names the one spelling — `rational(a, b)` — that libSBML's documentation does not fix. The
alternative — refusing to print anything whose libSBML reading is uncertain — would have left the
editor without the constructs the workbench needs, and the uncertainty is recorded instead.

**Parentheses wherever two readers could group differently.** Where libSBML's precedence table and
other tools' conventions disagree, the printer does not rely on either: a power inside a power, a
unary minus next to a power, and a comparison inside a comparison always carry parentheses, and
the parser refuses `a ^ b ^ c` and `a < b < c` instead of picking a grouping. A minus before a
number literal is the number's sign (`-2` is the `cn` `-2`, as libSBML reads it) except before a
`^`, so a minus applied to a literal prints as `-(2)`.

**Flat chains, and parentheses that keep them flat.** `+`, `*`, `&&` and `||` read back as flat
n-ary chains (the parser extends the chain node it built; a nested or parenthesised operand wraps
instead). The printer parenthesises a same-level operand of a chain (`(a + b) + c` keeps its
parentheses, `a + (b + c)` keeps its own, and `(a && b) || c` says how the one level groups) so
the flat reading cannot swallow a nested tree. A chain of fewer than two operands has no infix
spelling: `and(a)` and `or(a)` print in call form, and a one-operand `plus` or `times` is flagged.
A chain and its nested spelling denote the same formula; the text keeps the tree's shape, because
the round trip is against the tree, not against the meaning.

**The verdict is conservative, and the marker makes the loss visible.** `print` answers a
`PrintedFormula`: the text, and whether parsing it back rebuilds an equal tree under the
documented normalisation (whitespace, the `type` attribute of a one-token number, the name text
and `encoding` of the four SBML `csymbol`s). Content the text cannot carry — an element outside
the subset, a `semantics` wrapper, a malformed payload, a reserved identifier, units the grammar
would re-scan differently — prints as `«unsupported»` at its place (or verbatim when a readable
rendering exists) and drops the verdict, so the consumer offers the raw XML view instead of
pretending the text is editable. The property test pins the two categories over every `<math>` of
`test-inputs/` (235 formulas: 226 lossless, 9 flagged at this commit), so a formula that moves
category fails the suite instead of being skipped silently, and a second walk classifies every
formula of the syntactic test suite when it is unpacked (5576 formulas of 7825 documents: 5217
lossless, 359 flagged, none misclassified, measured with the suite this repository's gates use;
the walk is an ignored test, run with `--ignored`, because it reads the whole corpus).

## D22 - The reference table cites its basis, and the rename collects before it writes

The `references` module states the crate's reference surface in one place: a static table of the
reference attributes of the typed object model, a scan that finds every site naming an identifier,
and a rename that moves a declaration and its references in one call. Four decisions shape it, and
the module page states each of them where a caller meets it.

**The table cites its basis per row; the agreement test holds the two sources together.** The
crate's validator resolves references in six places, each with its own shape, and none of them
publishes its pairs as data. Generating the table from the validator would mean refactoring six
call sites into one shared data structure - a change to the validation layer that the workbench
task does not own - so the table is data of its own, and every row cites its basis: the rule ids
the crate resolves the reference under (`Checked`), a specification rule the crate does not resolve
(`SpecRule`), or the requirement in words (`SpecRequirement`, the core pairs, whose rule ids are
among the missing ones and cannot be confirmed without a specification checkout). The agreement
test states the validator's reference checks as data too - each row citing the source that
resolves it - and asserts the two agree in both directions, pair for pair and target for target;
per package family, a broken and a kept document prove the cited rules fire and do not. A table row
whose validator counterpart moved or disappeared, or a validator check the table does not state,
fails that test.

**Identifier spaces and scopes, and the rename stays inside one.** An `SId`, a `metaid` and a
unit identifier live in three uniqueness spaces (rules 10301, 10307 and 10302/10311), and
`rename_sid`/`rename_metaid` rename within one: a unit declaration's rename rewrites the unit
references and refuses a predefined unit name; an `SId` rename does not count unit identifiers as
taken, and when an `SId` object and a unit definition share the value it renames the `SId` object
only; a `metaid` rename reads every `metaid` of the *document*, the `<sbml>` root and every model
definition included. The `SId` space is the model's: a `<comp:modelDefinition>` has a namespace of
its own (a rename of its objects is a call on the definition), a local parameter is scoped to its
kinetic law and a `lambda`'s bound variable to the lambda, so their declarations are not renamed,
the `ci` elements they shadow are not sites, and a rename whose new name one of them would capture
is refused. The scope is the one `resolve` uses for a single reference, and the two share their
predicates. The alternative - one space for everything - would refuse renames the specification
permits (a species named like a unit definition) and rewrite identifiers it does not name (a first
version renamed bound variables and the objects of model definitions, which a review found).

**The `comp` chain references are listed, not rewritten.** The values of `comp:portRef`,
`comp:idRef`, `comp:unitRef` and `comp:metaIdRef` on the five pointing classes resolve in the
namespace of the referenced *submodel*, not in the enclosing model. Rewriting a model-level
identifier there would be a guess, so the table marks those rows `rewritten: false`: the scan
lists them when they spell the renamed value, and the rename returns them with the flag, leaving
the document alone. The references whose target lives in the enclosing model (`comp:submodelRef`,
`comp:modelRef`, `comp:deletion`, the conversion factors) are rewritten like any other. This is
the version 1 scope; a version 2 would resolve the chain through `Sbml::model_definitions`.

**The rename collects and checks before it writes, and the `ci` text of a flagged formula is
rewritten.** Every refusal (an invalid new value, a taken or captured value, an unknown old value) happens
before any write, so a failed call leaves the document byte-identical; the writes themselves
cannot fail (the attribute names are attributes the document carries, the values passed the
identifier type's syntax check). The infix text layer flags formulas whose *text form* cannot
carry everything the document holds; that flag is about the text, not about the identity of what a
formula names, so `rename_sid` rewrites the text of every `ci` element - flagged or not, whitespace
around it preserved - and the `multi:speciesReference` attribute of a flagged `ci` is a table row
like any other. The alternative - refusing the rename when any site sits in a flagged formula -
would make a model with one distribution `csymbol` unrenamable for a reason that has nothing to do
with the identifier being moved.

## D23 - The rule table states the package of every rule, and a lint states none

Workbench task B3 (workbench spec section 6.3) asked whether the rule table should carry the
package a rule belongs to, or whether a consumer should derive it from the rule id's spelling. The
WASM binding layer had been deriving it - a numeric id is core, `fbc-20608` is FBC, and anything
else takes the text before the first dash - and the audit that decided this entry ran the
derivation over the whole table: of the 733 rules, 728 map cleanly (the 138 core rules and the 590
rules of the ten packages, every one of them `prefix-digits`), and the five library lints do not:
four of them report a string that is no package at all (`not`, `unmodelled`, `unused`), and the
fifth (`SANITY_CHECK`, no dash) reports `core`, a package the lint does not belong to. The
workbench renders the derivation as-is - its coverage box and its issues panel group by the
derived string - so the unsound buckets were user-visible on every document.

**The table states the fact; the derivation is gone from the consumers.** `RuleDescriptor` gains
`package: Option<&'static str>`: `Some("core")` for the core rules, the conventional prefix for
the rules of a package, and `None` for a library lint, which belongs to no package - it is a
diagnostic of this crate, not a rule of the standard, and `kind` already says so. A field, not a
lookup function: the table is the single place where a rule id acquires its facts (the module
page of `rules` says why), and a package is one of those facts; a derivation would keep a
spelling heuristic alive in every consumer that wants the answer. The agreement test
(`the_packages_of_the_table_agree_with_the_rule_id_convention`) holds the field against the id
convention for every rule, so the two cannot drift: a row added with a package its id does not
spell fails the test rather than a consumer's report.

**`None`, not a made-up package, for a lint.** The alternative values all lie: `Some("core")`
would count the five lints as core rules (the coverage of the standard would read 143 instead of
138), and a package-like word of its own (`"library"`, `"lint"`) would put a category in a
package field. `None` states the truth - a lint belongs to no package - and a consumer that needs
a bucket for grouping chooses its own word: the WASM layer reports `None` as `"lint"`, the same
word its `kind` uses.

**The constructor keeps its four parts, and its descriptor states no package.**
`RuleDescriptor::new` is the extension author's constructor (the py-sys layer calls it), and an
extension's rule belongs to no published package, so `None` is the honest value it builds; a
constructor that guessed a package from the id would be the spelling heuristic this field exists
to replace. A constructor that takes the package arrives with the first consumer that needs one;
the struct stays `#[non_exhaustive]`, so the crate's own table is the only place a package is
stated, and one place states it.

## D24 - Rules state their category, and a profile filters the report and the work

The rule-coverage programme adds the standard's `consistency` and `modeling` rules next to the
`validation` rules the crate already checks, and a report that carried all three kinds at once
would bury the findings a caller acts on: the undeclared-unit rules alone would add 1,432 expected
events on the Level 3 test suite. The selection therefore had to become part of the API before the
rules landed, not after.

**The category is data on the descriptor.** `RuleDescriptor` gains `category: RuleCategory`
(`Validation`, `Consistency`, `Modeling`, `Diagnostic`; `#[non_exhaustive]` like the descriptor
itself), and an issue carries the category of the descriptor it was built from, readable as
`SbmlIssue::category()`. The value is the statement the coverage matrix makes: the `kind` column
of `spec-coverage/rules.csv` for the newest level and version that defines the rule, and a test
(`the_categories_of_the_table_agree_with_the_kind_column_of_the_coverage_matrix`) compares the
table against that column, so a category cannot drift from the specification's statement. A rule
the matrix does not resolve a kind for starts as a validity rule, exactly as
`RuleDescriptor::new` assigns it from the rule's kind (a specification rule, `Validation`; a
lint, `Diagnostic`) - the constructor keeps its signature, and `with_category` states another.

**A profile is a value, and the three named ones are the whole vocabulary.**
`ValidationProfile::complete()`, `recommended()` (the `Default`, and what `Sbml::validate` and
`Sbml::validate_with` run with) and `validity()`, read by name through `named()`, are narrowed and
widened by `with_category`/`without_category`/`with_rule`/`without_rule`. `recommended()` leaves
out exactly the seven undeclared-unit ids of one commented constant (`RECOMMENDED_EXCLUDED_RULES`);
a unit *mismatch* stays in, because it signals a likely error. Two settings govern the result: a
rule setting beats a category setting whatever the order of the calls, and within one level the
last call wins; an id the crate does not know is kept and has no effect, because an extension may
define it. The two lints that say part of the document was *not* checked (`SANITY_CHECK`,
`not-validated`) are `Diagnostic` like every lint, but removing the category does not remove them -
only `without_rule` with their id does - because a report without them would claim that everything
was checked.

**The filter is applied where the report is assembled, and the work is skipped at the analysis
door.** Each phase of a run produces its issues as it always did; `Sbml::validate_profile` removes
the excluded rules from the assembled report, so a filtered report is the complete report minus
the excluded rules *in the same order* - filtering inside an analysis could not promise that. The
profile also decides which analyses run at all: `run_analysis` asks, per phase, whether the profile
leaves any of the phase's rules in, and an all-excluded analysis is not invoked (the work-skipping
test observes the skip through a test-only record, because a report alone cannot tell a skipped
analysis from one that ran and found nothing). The alternative - threading the profile into every
check - was rejected: the checks would carry the filter to every call site, and a phase that
assumes a finding another phase reports could read a report the filter had already cut.

**`validate()` changes meaning, and the change is the point.** The default report is now the
recommended one: every rule the crate checks, with the seven undeclared-unit ids of
`RECOMMENDED_EXCLUDED_RULES` left out. The crate does not emit those seven yet (the programme
recorded them with their reasons), so the exclusion changes no document's report today; the day
the family lands, `validate()` will leave it out on purpose, and a caller that wants every rule
the crate can report passes `ValidationProfile::complete()` to
`Sbml::validate_profile` - what the corpus tools do, because a comparison against the suite's
expectation files needs every rule the crate can report. The alternative - keeping `validate()`
complete and adding a narrowed method - would have made the noisy report the default for exactly
the callers the profiles exist for.
