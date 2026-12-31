# Biodivine SBML (validation)

This page is for a maintainer or a reviewer of a change to this crate, not for a user of it: it says
how the implementation is checked, what each number means, and how to reproduce it. A user reads the
crate's own documentation instead. The correctness of the library rests on two mechanisms — the unit
tests and the SBML syntactic test suite — while the **gates** are a separate layer that keeps a
*change* consistent with the tree it lands in. A green gate run says the tree agrees with itself; it
does not say the library is right.

## The gates

`make verify` (`scripts/verify.sh`) runs every gate and prints each command with its exit code. A
gate it cannot run (a missing environment) is reported as *skipped*, never as a pass, so a run with
skipped gates has not proven what a full run has.

| gate | command | what it proves | needs |
| --- | --- | --- | --- |
| formatting | `cargo fmt --all -- --check` | the tree is rustfmt-clean | — |
| lint | `cargo clippy --all-targets --all-features -- -D warnings` (and `--release`) | no clippy warning in any target or profile | — |
| tests | `cargo test --all-features` (and `--release`), plus `cargo test -p biodivine-lib-sbml-macros` and `-p sbml-test-suite` | the crate's tests pass; with the corpus present the `tests/corpus.rs` walk runs too | `./syntactic` for the walk, else `--no-default-features` |
| Python wrappers | `cargo test -p biodivine-lib-sbml-py-sys`, its clippy and its rustdoc gate | the wrappers link libpython and pass | `python3-dev` (the shared library) |
| bindings artifacts | `public_surface.py --check`, `gen_wrappers.py --check` | `BINDINGS.md` and the generated wrappers are current with the public surface | — |
| WASM wrappers | `gen_wasm_wrappers.py --check`; `cargo clippy -p biodivine-lib-sbml-wasm-sys --all-targets -- -D warnings` on the host and on `wasm32-unknown-unknown`; `cargo build` for `wasm32-unknown-unknown`; `wasm-pack test --node biodivine-lib-sbml-wasm-sys` | the wrapper crate's generated sources are current, it is clippy-clean, it builds for the browser target and its Node suites pass | the `wasm32-unknown-unknown` target and `wasm-pack` for all but the artifact check and the host clippy run |
| examples | `cargo build --examples`, then `cargo run --example <name>` for each runnable example | every example a reader is sent to actually runs | — |
| documentation | `gen_rule_coverage_doc.py --check`, `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --document-private-items` (and for the two path dependencies) | the coverage page is current; rustdoc is warning-free | — |
| rule table | `check_rule_ids.py`, `check_emitted_ids.py` | every specification rule id in the table is a real rule; every id the sources emit is registered | — |
| specification coverage | `spec_coverage.py --spec "$SPEC" --check`, `spec_ids_audit.py --spec "$SPEC" --check` | the coverage matrix matches the specification checkout, in both directions | `SPEC` |
| corpus, filtered | `cargo run --release --example test_suite_syntactic -- <enabled rules>` | the enabled rules agree with the suite's expectations, 0 mismatches | `./syntactic` |
| corpus, whole | `python3 scripts/corpus.py check` | the whole-corpus issue dump and round-trip report match the recorded baseline | `./syntactic` |
| packaged file set | `test_check_package_set.py`, `check_package_set.py` | the published `.crate` carries the right file set | — |

The two `--- SKIPPED` notes a baseline run prints for `examples/probe_issues.rs` (a diagnostic that
needs an input) and `examples/test_suite_syntactic.rs` (run above in release mode) are informational,
not skipped gates.

## The corpus comparison

### The comparison set

`validated-rules.txt` is the list of rules the corpus gate compares. It is machine-read: every
non-empty line is either a bare rule id or `#` followed by one, and nothing else (a prose line fails
`scripts/spec_coverage.py` rather than being ignored). The enabled list is the bare ids:

    cargo run --release --example test_suite_syntactic -- $(sed -nE '/^[A-Za-z0-9_-]+$/p' validated-rules.txt)

A rule is in one of three states. A **bare id** is *compared*: a check of this crate emits it and
its reports agree with the suite's expectations on the whole corpus, which is the enabling policy
stated once for every package. A **`#` id** is an adjudicated *not compared*: the crate cannot check
the rule, or a check's reports are deliberately not compared, and the module documentation or the
rule-list exception table of `crate::validation` says why. An emitted id whose reports *disagree*
with the suite is simply **absent**, which the matrix records as `partial`; it joins the file in the
same change set as the fix that makes its reports agree, or a `KnownDifference` entry covers the
specific documents. The generic rule-list test
`the_rule_table_and_the_comparison_set_agree_for_every_package` reconciles the rule table with the
file for every package, and its exception table records every id that is not in the simple compared
state.

Every corpus tool runs the **complete** validation profile
(`ValidationProfile::complete()`): the suite harness callback (`sbml_test_suite::test_document`),
the extension callback of `tests/extension_example.rs`, the `probe_issues` probe and the `rules_of`
helpers of `test_support`. The user-facing `Sbml::validate` and `Sbml::validate_with` run the
**recommended** profile, which leaves out the seven undeclared-unit ids of
`RECOMMENDED_EXCLUDED_RULES` in `src/validation/profile.rs`. All seven are checked
(`src/core/validation/undeclared_units.rs`) and reported by the **complete** profile that every
corpus tool runs, but they are adjudicated `#` lines in the comparison file (20511, 20512, 20513,
20518, 20616, 20702, 21174), so the corpus gate never compares them: the specification states
them unconditionally and the check follows the text, but the reference implementation suppresses
them on core errors and duplicates them per submodel instantiation, so their reports cannot
agree with the suite's expectations; the reason is recorded in the module documentation of
`crate::validation` ("Emitted, but not compared: the undeclared-unit family", decided in
[issue #115](https://github.com/sybila/biodivine-lib-sbml/issues/115)), and the family is tested
with unit tests on clean documents instead.

Two more ids are adjudicated `#` lines because no check can be written for them: `10803` (a Notes
object must not contain an XML DOCTYPE declaration) and `21005` (the same for a Constraint's
message). The reader drops a DOCTYPE declaration without recording it and the DOM has no node kind
for one, so a document that parses never shows a DOCTYPE in its tree; the investigation is the test
`a_doctype_inside_notes_leaves_no_trace_in_the_tree` of `crate::core::validation::sbase`, whose
documentation carries the record. Neither rule has a suite document at any level.

Seven ids were adjudicated `#` lines by the Level 2 stages (W9.2, W9.3 and W9.4), for the reasons the
module documentation of `crate::validation` ("Recorded rules that are not emitted: the schema
catch-all, the advisory exponent, the two Level 2 duplicates, and three more Level 2
adjudications") carries in full: `10103`
(conformance to the XML Schema - a catch-all the crate answers with the element-specific rule each
violation actually breaks, by the design the type check's module documentation states; the suite's
documents of it are known differences where the crate reports an element-specific rule and
unasked-for expectations elsewhere), `10502` ("the use of non-integer exponents may result in
incorrect units" - an advisory sentence with no prose around it, no suite document at any level,
and a reference implementation that reports it on none tried), the two Level 2 duplicates
`20905` and `21112` (the Version 3+ texts removed them "because it was effectively a duplicate of
10304/20611"; the library reports both shapes under 10304/20611 - its checks run at Level 2 and
match the suite's Level 2 documents there - so a parallel emission would report one fault under
two ids and add unexpected reports to those documents), `20615` (no text in the released Level 2
sources - the coverage matrix holds the row with kind `unknown`, the appendices state no rule of
the number, and the suite holds pass documents alone), and `21125`/`21126` (the `substanceUnits`
and `timeUnits` fields removed from a kinetic law as of Version 2: the fields exist at Level 2
Version 1 alone, where they are legal, and at Version 2 and up the type check owns the shape -
the reference implementation answers it with its schema catch-all, not with the two ids - and the
suite holds no fail document of either).

`10222` (the value of a `ci` element may not be the identifier of a Compartment with a
`spatialDimensions` value of 0 - a Level 2 Version 5 rule with one suite document) joined the
comparison set as a bare id in W9.2, which landed the check: the formula walk reports every `ci`
of every formula the object walk validates, the formula of a function definition excluded (its
`ci`s are the lambda rules' document), and the report agrees with the suite's document.

The ids that are emitted but not compared (the `partial` state) are the `layout` ids
`layout-20403`, `-20407`, `-20803`, `-20911`, `-21003`, `-21011`, `-21503`, `-21603` and
the `qual` ids `qual-20310`, `-20508`, `-20607`: each is emitted by a check whose reports disagree
with the suite's expectations, and the per-id reason is in the exception table and the package's
module page. `fbc-20509` is the one *incomplete* id: the crate implements it but not completely over
the corpus, so the file keeps it as a `#` line. Rule *applicability* also follows the document: a
package's value rules are stated once and the document's own version decides whether they apply
(`crate::constants::packages::is_withdrawn`), so `fbc-20302` is reported for the Version 3 sentence
`fbc-20304` checks and is not compared for the versions that retired it.

### Running it, and the tools

`scripts/corpus.py` runs the harness over the whole corpus (no rule filter) and compares the result
against the snapshots in `scripts/full-corpus-baseline/`:

    python3 scripts/corpus.py check          # compare a fresh run with the recorded baseline
    python3 scripts/corpus.py record         # (re)record the baseline from the current corpus
    python3 scripts/corpus.py census [--from-baseline] [--by-rule] [--by-provenance]
    python3 scripts/corpus.py diff OLD NEW   # attribute a moved snapshot line to a rule and a shape
    python3 scripts/corpus.py duplicates     # the duplicated-report diagnostic (not a gate)

`make full-corpus` is the same as `check` (`RECORD=1` to re-record); `make tools` smoke-runs
`census --from-baseline` and a self-`diff`. The baseline holds three files — the issue dump
(`test_suite_issues.txt.sorted`, every `document|rule|severity` line the library reports, unfiltered
so it also covers the lints), the round-trip report (`test_suite_roundtrip.txt.sorted`) and the
corpus `fingerprint.txt`. The three mismatch reports are *not* recorded: the mismatch census is a
pure function of the issue dump, the expectation files, the harness's known differences and the rule
table, and `census --from-baseline` recomputes it byte-identically from exactly those inputs.

### Re-recording, and auditing a delta

The snapshots are tied to a corpus release through `fingerprint.txt` (counts of rule directories,
`*.xml` files and XML bytes); upgrading the suite makes the baseline stale and `check` fails with an
explicit message rather than a misleading diff. Re-record with `corpus.py record` **only after
auditing the delta**: a corpus delta that a new or changed rule produces is audited by rule id and
severity before the snapshots are re-recorded (the rule in `AGENTS.md`). `corpus.py diff OLD NEW`
attributes each moved snapshot line to a rule and to a shape (an issue-dump line, or a round-trip
line), so the reviewer can see exactly which rule changed without re-running the suite; a failure
caused by a code change is printed line by line.

### Known differences

A check that is correct but stricter than the suite's reference implementation makes the filtered run
red without anything being wrong: the document does violate the rule, the suite's expectation file
simply does not list it. Such a case is recorded as a `KnownDifference` — the rule stays implemented
and enabled, the unfiltered issue dump still contains the reported issue, and an issue an entry
covers is not counted in the mismatch reports. The entries are grouped by rule, direction and reason
in `examples/test_suite_syntactic/known_differences.rs`, so each reason is written once:

| number | value | command |
| --- | --- | --- |
| `KnownDifference` entries | **431** (319 `Reported`, 112 `Missed`), recorded as **130** groups of (rule, direction, reason) | `python3 -c "import sys; sys.path.insert(0, 'scripts'); import corpus; print(len(corpus.known_differences()))"` (the split: the same command with `collections.Counter(d for _, _, d in corpus.known_differences())`; the groups: `grep -c 'KnownDifferenceGroup {' examples/test_suite_syntactic/known_differences.rs`) |

Adding or removing a known difference requires bumping `KNOWN_DIFFERENCE_DOCUMENTS` in
`scripts/corpus.py` in the same commit, so a shape change fails loudly instead of dropping a
disagreement.

## Reading the numbers

The comparison is per `(document, rule)` **set**: a rule reported twice for one document moves no
census number, which is why `corpus.py duplicates` is a diagnostic rather than a gate (a new
duplicate still changes the count-prefixed issue dump and fails `check` on its own). The figures
below are commands, not values — run them against the recorded baseline or a fresh run to read the
current state:

| what it measures | command |
| --- | --- |
| enabled rules in the comparison set | `grep -vE '^#' validated-rules.txt \| grep -cE '^[A-Za-z0-9_-]+$'` |
| documented-disabled (adjudicated) rule ids | `grep -E '^#\s*[A-Za-z0-9_-]+$' validated-rules.txt` |
| the mismatch census (documents and events, by severity and direction) | `python3 scripts/corpus.py census --from-baseline` |
| duplicated `(document, rule)` reports and the library-lint pairs | `python3 scripts/corpus.py duplicates --dir scripts/full-corpus-baseline` |
| `not-validated` notes (the walk's skipped subtrees) | `awk -F'\|' '$2=="not-validated"{s+=$1} END{print s}' scripts/full-corpus-baseline/test_suite_issues.txt.sorted` |
| `SANITY_CHECK` reports | `awk -F'\|' '$2=="SANITY_CHECK"{s+=$1} END{print s+0}' scripts/full-corpus-baseline/test_suite_issues.txt.sorted` |
| `xsi:type` values in the compared halves | `grep -rho 'xsi:type="[^"]*"' syntactic --include="*-l3v1.xml" --include="*-l3v2.xml" \| wc -l` |

As regression signals:

  * a **mismatch** is a line of a mismatch report — the library's report for a `(document, rule)`
    pair disagrees with the expectation file. The filtered gate must stay at 0 mismatches over the
    enabled rules; the unfiltered census is what `check` gates through the issue dump.
  * a **reported issue** is a line of the issue dump — everything the library reports, including the
    reports the comparison cannot express (a report beyond an expectation file, and the lints). A
    change to it is a change a reviewer sees line by line.
  * **`SANITY_CHECK`** is the type check's fallback for a problem no specification rule states, so a
    count above zero means the crate has started reporting something it cannot attribute;
    `corpus.py diff` over two recordings names the document that gained it.
  * **`not-validated`** is one `Info` lint per subtree the walk skipped because the element's typed
    view is unusable (an attribute that does not convert, a missing required attribute or child, a
    curve segment without its geometry); a jump in it means a new check made elements unreadable, not
    that the documents got worse. A *content-model* finding does not qualify — an unknown child,
    attribute or repeated child leaves every typed read working, so such an element is still walked.

The enabled list also carries a few **core** ids the crate never emits: the suite's own level and
type rules and the data-type rules of the core attributes, which no expectation file of the compared
halves lists. The harness names the requested ids it does not find in its warning ("rules were
requested but not found in the test suite"), and `corpus.py census --from-baseline --by-rule` shows
which enabled ids move no event. A cell that counts rules counts **ids** in the two
`validated-rules.txt` rows and **rows** in the coverage matrix, and the two are not interchangeable:
a rule id that exists at several levels and versions is several matrix rows.

The `xsi:type` count is documentation only: all the `xsi:type` values of the compared corpus are
written unprefixed, so no declaration is used *only* by a qualified name in an attribute value, and
that case is pinned by tests instead (`src/validation/unused_namespace.rs`).

## Diagnostic tools

  * `examples/probe_issues.rs` — prints every issue of one document or of a corpus directory, one
    `path|rule|severity|element|message` line per issue (`cargo run --release --example probe_issues
    -- <file.xml>`); the gate reports it as skipped because it needs an input.
  * `examples/probe_object_metadata.rs` — prints the public type registry and the enumeration
    spellings as data, one `type|...` / `enum|...` record per line, for the binding generators
    (`cargo run --quiet --example probe_object_metadata`); the examples gate skips it by the
    `probe_*` name, as with the other probes.
  * `python3 scripts/corpus.py census` — the mismatch census: documents and events by severity and
    direction, `--by-rule` for the per-rule detail, `--by-provenance` for the scope partition.
  * `python3 scripts/corpus.py diff OLD NEW` — attributes a moved snapshot line to a rule and a shape.
  * `python3 scripts/corpus.py duplicates` — the duplicated-report diagnostic and the library-lint
    count; a diagnostic, not a gate.
  * `python3 scripts/spec_ids_audit.py` — re-derives the rule ids of the released specification by a
    second route and diffs them against `spec-coverage/rules.csv`.
  * `scripts/corpus_lib.py` — the shared parsing and rule taxonomy the tools above use.

The examples a reader starts from, which `make examples` and the examples gate run:

| example | what it is |
| --- | --- |
| `basic_example.rs` | the README example repairs a missing compartment attribute and validates the result |
| `add_species.rs` | read a file, count qualitative species, add a core species and read the serialized model back |
| `composition.rs` | a composed model walked as objects: definitions beside the model, a submodel resolved to its definition, the ports of a definition, the objects a replacement names |
| `extension_example.rs` | a complete SBML package (see the extension chapter of the Biodivine Book) |
| `multi_example.rs` | the `multi` package's worked example: a species declared as a structure and read back as one |
| `test_suite_syntactic.rs` | the corpus harness: it compares the library's report against the expectations of the SBML test suite for the rules of `validated-rules.txt` |

## What the object model resolves

The object model is keyed on the **core namespace of the document's own level and version**, and the
tables it is checked against are the tables of that level and version. Three rules decide which
document resolves what, and each is pinned by the test named with it:

  1. **The root namespace decides whether the document is an SBML document.** A root whose own
     namespace URL is not in [`SBML_ROOT_NAMESPACES`](crate::SBML_ROOT_NAMESPACES) resolves **no**
     model and is reported by rule **`20101`**.
     `tests::a_root_outside_the_published_namespaces_is_reported_as_20101`.
  2. **The declared `level`/`version` attributes decide the tables.** When both are present and
     parseable they select the tables; when one is missing, the namespace is the fallback.
     `tests::the_declared_level_and_version_decide_the_tables`.
  3. **The pair has to be one this crate models.** Every other version is a *delta* on the Level 3
     Version 2 core and package tables (`src/constants/deltas.rs`); a document whose declared pair
     has no tables resolves no model, and the **`unmodelled-level`** lint names the pair, so a caller
     is never told "no issues" about a document nothing checked. A Level 2 document does resolve
     its model and is checked against the rules of its appendices, but the recorded and excluded
     rule ids and the XML schema stay open, so it carries the
     **`partially-checked-level`** note in every report for the same reason.
     `tests::every_published_root_is_read_and_the_unmodelled_ones_are_named`.

### A required property whose attribute the version makes optional

The typed accessors are level-agnostic: `Species::constant()` is a `RequiredSbmlProperty<'_, bool>`,
and on a Level 3 document it panics when the attribute is absent, which the required-attribute guard
prevents. Level 2 does not require it — it is *optional with a default* — so a valid Level 2 document
would make such a read panic. `RequiredSbmlProperty::get` therefore answers with the **specification's
default** when the document's version makes the attribute optional, and keeps the documented panic
when the version requires it. The defaults are data (`src/constants/deltas.rs`, `ATTRIBUTE_DEFAULTS`),
each cited to the schema line that declares it:

```rust
use biodivine_lib_sbml::core::Species;
use biodivine_lib_sbml::xml::{OptionalXmlChild, RequiredXmlProperty};
use biodivine_lib_sbml::Sbml;

// A Level 2 document that leaves `constant` out is valid, and the read answers `false`
// (Level 2 Version 4, `sbml-level-2/version-4/schema/sbml.xsd`: `<xsd:attribute name="constant"
// type="xsd:boolean" use="optional" default="false"/>`).
let document = Sbml::read_str(
    r#"
    <sbml xmlns="http://www.sbml.org/sbml/level2/version4" level="2" version="4">
      <model>
        <listOfCompartments><compartment id="c" size="1"/></listOfCompartments>
        <listOfSpecies><species id="s" compartment="c" initialAmount="1"/></listOfSpecies>
      </model>
    </sbml>
"#,
)
.unwrap();
let model = document.model().get().unwrap();
let species: Species = model.species().get().unwrap().get(0);
assert!(!species.constant().get());
```

The same applies to `compartment@constant` and `parameter@constant` (default `true`),
`reaction@reversible` (`true`) and `unit@exponent`/`@scale`/`@multiplier` (`1`/`0`/`1`);
`ATTRIBUTE_DEFAULTS` holds those six and five more (`species@hasOnlySubstanceUnits`,
`species@boundaryCondition`, `species@constant`, `speciesReference@stoichiometry` and
`event@useValuesFromTriggerTime`). A caller that follows the documented read therefore cannot panic
on a valid document of any level this crate models, and a `--report-panics` run of the harness over
the whole corpus reports no panic. The unit test `a_required_property_reads_the_level_2_default`
checks the read.