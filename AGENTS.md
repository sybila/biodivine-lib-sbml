# Working in this repository

## Context

- This repository builds `biodivine-lib-sbml`, a Rust library for reading, editing and validating
  SBML documents, plus `biodivine-lib-sbml-py-sys`, a crate of thin PyO3 wrappers that is never
  published. `README.md` is the user-facing overview.
- Three documents carry the design and the state of the implementation, and all three are included
  into rustdoc, so a change to them cannot leave the API documentation behind:
  `docs/design/specification.md` (what SBML consists of and which module implements which part),
  `docs/design/decisions.md` (why the library is shaped the way it is) and
  `docs/design/package-coverage.md` (every SBML package, the rules checked and not checked, and the
  reason).
- `VALIDATION.md` is not one of them: it describes how the implementation is validated and what the
  numbers mean, for a maintainer or a reviewer of a change rather than for a user of the crate. It is
  not included into rustdoc and it is excluded from the package, so it ships nowhere; no gate reads its
  content either (the packaging gate only checks that it stays out), so the facts it states are checked
  by the commands it prints.
- Maintain Python feature parity when the public Rust API changes. Every new or changed capability
  needs a Python-facing equivalent in the native wrapper and the public package, with tests.
  Rust-specific representations such as traits, borrowed views, and generics can use idiomatic
  Python equivalents. Before releasing a new version for the bindings, review the public API diff
  and update the binding inventory. A different language's bindings do not satisfy this check.
- The book documents this library by example, and it is not part of this checkout: its SBML part is
  `biodivine-book/src/sbml/`, and its maintainer chapter explains the workspace layout, the gates and
  the steps of adding a package, so a change that a maintainer has to know about belongs there as
  well as here.

## Instructions

- `make verify` runs every gate (`scripts/verify.sh`); it needs the SBML specification checkout
  (`SPEC=/path/to/sbml-specifications`, default `../../sbml-specifications`) and the unpacked
  syntactic test suite in `./syntactic`, and reports a gate it cannot run as skipped. A full run
  takes about 12 to 16 minutes, most of it the corpus; while iterating, use
  `cargo test --all-features --release` (about 60 s) rather than the debug run (about 500 s).
- Several artifacts are generated and each has a `--check` gate that fails when it is stale:
  `biodivine-lib-sbml-py-sys/BINDINGS.md` and `biodivine-lib-sbml-py-sys/src/generated/` (from
  `scripts/public_surface.py` and `scripts/gen_wrappers.py` after a `cargo doc` build),
  `biodivine-lib-sbml-wasm-sys/BINDINGS.md` and `biodivine-lib-sbml-wasm-sys/src/generated/` (from
  `scripts/gen_wasm_wrappers.py`, which imports the Python layer's `public_surface.py` so both
  wrappers share one inventory), `docs/design/rule-coverage.md` (`scripts/gen_rule_coverage_doc.py`),
  `spec-coverage/`
  (`scripts/spec_coverage.py --spec ...`, that is `make coverage`) and, in `biodivine-py`,
  `biodivine/src/biodivine/sbml/_generated.py` (`scripts/gen_sbml_module.py`). Never edit a
  generated file by hand; regenerate it and commit the result with the source change.
  `biodivine-lib-sbml-py-sys/BINDINGS.md` keeps the classification rules and the explicit
  exceptions; the per-item table is printed on demand with
  `scripts/public_surface.py --report`, and the gate still fails when a new public item matches no
  rule or moves a rule's item count.
- `biodivine-lib-sbml-wasm-sys` is the `wasm-bindgen` wrapper crate, the sibling of the Python one:
  a library of `#[wasm_bindgen]` types (not a `cdylib`) that the SBML Workbench links into its own
  `cdylib`, so the library keeps no `wasm-bindgen` code. Its wrapper classes and its `BINDINGS.md`
  are generated from the same rustdoc inventory as the Python wrappers — the generator imports
  `biodivine-lib-sbml-py-sys/scripts/public_surface.py` and never modifies it — and `make
  wasm-bindings` (or `scripts/verify.sh`) regenerates or checks them; a public item that matches no
  rule, and a bound member the generator has no shape for and no recorded deferral for, fails the
  run exactly as in py-sys. Its clippy gate (`cargo clippy -p biodivine-lib-sbml-wasm-sys
  --all-targets -- -D warnings`) always runs on the host, and CI runs it too; the root `cargo
  clippy` does not reach the crate. The crate's build gate (`cargo build --target
  wasm32-unknown-unknown`), its `wasm32` clippy run and its Node test suites (`wasm-pack test
  --node`, covering every fixture of `test-inputs/`) are reported skipped by `scripts/verify.sh`
  when the target or `wasm-pack` is missing. Its tests use
  `wasm-bindgen-test`; while iterating, `cargo test -p biodivine-lib-sbml-wasm-sys` compiles them
  for the host, where the JavaScript interop does not run.
- A rule is only checked when its id is in the rule table (`src/validation/rules.rs`), the check
  emits it, and `validated-rules.txt` enables it for the corpus comparison. `check_rule_ids.py` and
  `check_emitted_ids.py` enforce the two directions. `validated-rules.txt` records the comparison
  set in three states: a bare id is compared (the crate emits it and its reports agree with the
  suite's expectations on the whole corpus — the enabling policy `VALIDATION.md` states once for
  every package); a `#` id is an adjudicated *not compared* (the crate cannot check the rule, or a
  check's reports are deliberately not compared, and the module documentation or `VALIDATION.md`
  says why); and an emitted id whose reports disagree with the suite is simply absent, which the
  matrix records as `partial` — it joins the file in the same change set as the check fix that
  makes its reports agree. A rule the crate cannot check may therefore appear as either a `#` line
  or an absence: the two states mean the same thing. The generic rule-list test of
  `crate::validation` (`the_rule_table_and_the_comparison_set_agree_for_every_package`) reconciles
  the rule table with the comparison file for every package, and its exception table records every
  id that is not in the simple compared state, with the reason.
- A test that needs nothing private is an integration target in `tests/`
  (`extension_example.rs`, `extension_object.rs`, `corpus.rs`, `doc_sync.rs`, `constructors.rs`,
  `references.rs`); a test that reaches a private item or a fixture is in-tree
  `#[cfg(test)]` code, in one of three shapes, and the shape is a decision: inline
  (`#[cfg(test)] mod tests { .. }`)
  when the tests fit beside the module, a sibling `tests.rs` with `mod tests;` in the parent when
  they outgrow it or several classes share a fixture, and a `validation/tests/` directory with its
  own `mod.rs` when a package's validation tests are one file per checked class. The three are kept
  rather than unified because each matches its module's test volume, and the reasoning is
  `docs/design/decisions.md` (D10). Spell the module `mod tests` — the single `mod test` in the crate
  is a typo, not a variant. The corpus walk (`tests/corpus.rs`, the `sbml_test_suite` feature) is an
  integration target: it drives the public API over a downloaded corpus and needs the
  `sbml-test-suite` dev-dependency, which is why it is not in `src/`. None of the integration
  targets ships: `[package] exclude` names `/tests`, anchored at the crate root, so the directory
  stays out of the crate while `src/**/validation/tests/` still ships (`docs/design/decisions.md`,
  D11). `scripts/check_package_set.py` fails when that stops holding.
- A number that appears in the documentation is derived from an artifact (`spec-coverage/`,
  `validated-rules.txt`, the rule table) where a test re-derives it: the core count and the
  per-package ratios of `README.md` and the coverage page's table (`src/documentation/tests.rs`).
  `tests/doc_sync.rs` holds the README's program and install block to the example and the manifest.
  The other surfaces are not guarded that way today: the numbers `VALIDATION.md` prints from corpus
  snapshots, which its own commands derive rather than a test, and the figures the design pages
  state about the development process and that no command re-derives (the specification's rule-id
  total, the unpacked crate's test tallies), which the pages state with the measurement or command
  that produced them. When a package or a rule changes, `docs/design/package-coverage.md` and the
  module documentation change in the same commit.
- Test documents for the crate come from `test-inputs/`, never from the specification checkout at
  test time. A new fixture is copied in and its provenance recorded in `test-inputs/README.md`; the
  corpus delta that a new or changed rule produces is audited by rule id and severity before the
  snapshots are re-recorded.
- The `examples/` directory holds two kinds of program: the runnable examples the documentation
  sends a reader to, which the examples gate runs, and the `probe_*` diagnostic tools, which need a
  document or a corpus directory as an argument and are therefore reported as skipped (they are
  listed in `VALIDATION.md`). `test_suite_syntactic` is the corpus harness and the gate runs it in
  release mode with the enabled rule list.
- A new package starts from the worked example of an existing one (`src/comp`, `src/multi` and
  `src/groups` are the most complete) and follows the steps in the book's maintainer chapter: the
  module, the namespace row in `src/constants/packages.rs`, the element tables, the rule rows, the
  `for_each_object_type!` entry, the generated artifacts, the probe documents and the coverage page.
- The guide of the workspace this repository belongs to sets three more rules, and that guide is not
  part of this checkout: a module tree that follows the domain (one concern per module, `lib.rs` as an
  index rather than an implementation), documentation on every public item, and no work committed
  directly on `main`.
