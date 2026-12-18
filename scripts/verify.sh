#!/usr/bin/env bash
#
# Runs every verification gate of this repository and prints each command with its exit code.
#
#     scripts/verify.sh          # from the repository root, or anywhere
#     make verify                # same thing
#
# Scope notes:
#   * The tests, the lint gates and the documentation gate run for the crate itself and for the
#     helper crates in this repository (`biodivine-lib-sbml-macros`, the crate in `sbml-macros/`,
#     and `sbml-test-suite`). The two wrapper crates (`biodivine-lib-sbml-py-sys` and
#     `biodivine-lib-sbml-wasm-sys`) have gates of their own below: their generated artifacts are
#     checked, and the wrapper crate's build and Node test suites run when the tooling for them is
#     installed. The formatter reaches them through the root command (`cargo fmt --all` walks every
#     member), while their tests, their lints and their documentation need a `-p` command of their
#     own, because `cargo test`, `cargo clippy` and `cargo doc --no-deps` in the repository root
#     cover the root package alone (the root clippy run builds the two path dependencies, not the
#     workspace members). The numbers this file reports stay the library's own.
#   * The SBML syntactic test suite needs an unpacked `./syntactic` folder. With the corpus present,
#     `cargo test --all-features` walks it and the separate corpus gates compare its reports
#     (see `VALIDATION.md`). `make coverage` regenerates the specification coverage matrix and
#     needs the specification checkout.
#   * A gate that cannot run in the current environment (the Python development package the wrapper
#     crate's tests link, the specification checkout, or the unpacked test suite) is reported as
#     skipped, not as a failure, so that the result stays honest about what actually ran.
#   * The packaged file set is checked last, and it is the one gate that reads what the published
#     `.crate` would carry instead of what the checkout contains. It needs no registry lookup and no
#     build: `cargo package --list` resolves the set from the manifest alone, so a dirty checkout and
#     a machine with no network are both fine.
#   * CI runs a named subset of these gates, not this file: the `gates` job of
#     `.github/workflows/build.yml` runs the wrapper crate's tests in both profiles (counted), its
#     stable ABI, clippy and rustdoc gates, the two path dependencies' tests and docs, the private-items doc
#     build, the WASM wrapper crate's host clippy gate and `scripts/check_package_set.py`. What
#     stays local-only: the release-profile repeats
#     of the root gates, the examples, and the specification gates, which need the second checkout.
#     A full run takes 12 to 16 minutes, carried by the cargo builds rather than by the Python
#     gates; the specification gates are skipped when the checkout is missing.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
[ -f "$HOME/.cargo/env" ] && source "$HOME/.cargo/env"

PYTHON="${PYTHON:-python3}"
SPEC="${SPEC:-$ROOT/../../sbml-specifications}"

failures=0
skipped=0
run() {
    printf '\n$ %s\n' "$*"
    "$@"
    local status=$?
    printf -- '-> exit %s\n' "$status"
    if [ "$status" -ne 0 ]; then
        failures=$((failures + 1))
        printf '!!! FAILED: %s\n' "$*"
    fi
    return 0
}

skip() {
    printf '\n--- SKIPPED: %s\n' "$*"
    skipped=$((skipped + 1))
}

printf '=== environment\n'
rustc --version
cargo --version
"$PYTHON" -V

# --- Rust: format, lint, test -----------------------------------------------------------------
# The workspace has two kinds of members. The library, `sbml-macros` and `sbml-test-suite` are the
# crates of the repository; `biodivine-lib-sbml-py-sys` is the thin PyO3 wrapper crate, whose tests
# need an embedded Python interpreter (they link libpython, so `libpython3.x-dev` has to be
# installed). The library's own gates below do not include the wrappers: `cargo test` in the
# repository root tests the root package alone, which keeps the numbers this file reports the
# library's own.
run cargo fmt --all -- --check
run cargo clippy --all-targets --all-features -- -D warnings
run cargo clippy --all-targets --all-features --release -- -D warnings
test_features=--all-features
if [ ! -d "$ROOT/syntactic" ]; then
    # The only optional feature runs the corpus integration test.
    test_features=--no-default-features
fi
run cargo test "$test_features"
run cargo test "$test_features" --release
# The two path dependencies are workspace members the root-scoped commands above do not test: they
# are compiled as dependencies, but `cargo test` runs the root package alone. The macro crate's
# compile-fail suite pins every diagnostic its derives can emit, and its README says how to
# re-record the snapshots after a toolchain change; the harness crate's tests build a one-document
# corpus of their own, so they need no unpacked `./syntactic`.
run cargo test -p biodivine-lib-sbml-macros
run cargo test -p sbml-test-suite

# --- Python wrappers --------------------------------------------------------------------------
# The wrapper crate's tests embed an interpreter, so they link `libpython`. A machine without the
# development package of the interpreter (the `libpython3.x.so` the linker needs) cannot run them;
# that is an environment prerequisite, not a defect of the repository, so it is reported as skipped
# with the reason instead of as a failure.
python_lib=$("$PYTHON" - <<'EOF'
import os, sysconfig
directory = sysconfig.get_config_var("LIBDIR")
library = sysconfig.get_config_var("LDLIBRARY")
print(os.path.join(directory, library) if directory and library else "")
EOF
)
# `BINDINGS.md` keeps the classification rules and the explicit exceptions that decide what every
# public item of the crate maps to; it is generated from rustdoc's output, so it cannot lose an
# item silently (an item no rule matches fails the check), and this gate keeps it in step with the
# code. The documentation is rebuilt from the public surface first: the rustdoc gate above
# documents private items too, and both builds share `target/doc`.
run cargo doc --no-deps
run "$PYTHON" biodivine-lib-sbml-py-sys/scripts/public_surface.py --check
# The wrappers are generated from the same inventory: this checks that the committed sources are
# exactly what the generator produces from the current public surface.
run "$PYTHON" biodivine-lib-sbml-py-sys/scripts/gen_wrappers.py --check
# The aggregate extension builds wheels for the Python 3.9 stable ABI. Check the wrapper under
# that API too, without linking an embedded interpreter or enabling the test-only PyO3 features.
run cargo check -p biodivine-lib-sbml-py-sys --lib --features pyo3/abi3-py39
if [ -n "$python_lib" ] && [ -e "$python_lib" ]; then
	run cargo test -p biodivine-lib-sbml-py-sys
	run cargo clippy -p biodivine-lib-sbml-py-sys --all-targets -- -D warnings
	run env RUSTDOCFLAGS="-D warnings" cargo doc -p biodivine-lib-sbml-py-sys --no-deps
else
	skip "the Python shared library ($python_lib) is not installed: install python3-dev (or the \
equivalent) to run the wrapper crate's tests"
fi

# --- WASM wrappers ----------------------------------------------------------------------------
# The `wasm-bindgen` wrappers are a development-only workspace member like the Python ones, and
# their generated artifacts are checked the same way: the generator imports the Python layer's
# `public_surface.py`, so the two layers share one classification of the public surface and an
# item no rule matches fails both gates alike. The build and the Node test suites need tooling a
# machine may not have (the `wasm32-unknown-unknown` target, `wasm-pack`), and a gate that cannot
# run is reported skipped with the reason, as everywhere in this file. `WASM_PACK` points the test
# gate at a `wasm-pack` binary outside the PATH.
run "$PYTHON" biodivine-lib-sbml-wasm-sys/scripts/gen_wasm_wrappers.py --check
# The crate's lints, warnings denied, on the host (no extra tooling) and, with the target, on
# `wasm32`, where the code behind `cfg(target_arch = "wasm32")` compiles too.
run cargo clippy -p biodivine-lib-sbml-wasm-sys --all-targets -- -D warnings
if rustup target list --installed 2>/dev/null | grep -q "wasm32-unknown-unknown"; then
	run cargo build -p biodivine-lib-sbml-wasm-sys --target wasm32-unknown-unknown
	run cargo clippy -p biodivine-lib-sbml-wasm-sys --all-targets --target wasm32-unknown-unknown \
		-- -D warnings
	wasm_pack="${WASM_PACK:-$(command -v wasm-pack || true)}"
	if [ -n "$wasm_pack" ]; then
		run "$wasm_pack" test --node biodivine-lib-sbml-wasm-sys
	else
		skip "wasm-pack is not on the PATH: set WASM_PACK=/path/to/wasm-pack (or install it with \
\`cargo install wasm-pack\`) to run the wrapper crate's Node test suites"
	fi
else
	skip "the wasm32-unknown-unknown target is not installed (\`rustup target add \
wasm32-unknown-unknown\`): the wrapper crate's build and its Node test suites"
fi

# --- examples ---------------------------------------------------------------------------------
# The examples are the code the crate's documentation sends a reader to, so they are *run* here and
# not only built: a module guide that points at an example which panics would otherwise pass every
# gate. Two kinds of example are excluded, and the Makefile's `examples` target applies the same
# rule: the `probe_*` programs are diagnostic tools that need a document or a corpus directory as an
# argument (they are listed in VALIDATION.md), and `test_suite_syntactic` is the corpus harness,
# which the gates below run in release mode with the enabled rule list.
run cargo build --examples
for example in $(ls examples/*.rs | sed 's|examples/||; s|\.rs||'); do
    case "$example" in
        probe_*)
            printf '\n--- SKIPPED (diagnostic tool, needs an input): examples/%s.rs\n' "$example"
            ;;
        test_suite_syntactic)
            printf '\n--- SKIPPED (run below, in release mode): examples/%s.rs\n' "$example"
            ;;
        *)
            run cargo run --quiet --example "$example"
            ;;
    esac
done

# --- documentation ----------------------------------------------------------------------------
# The coverage page of the crate's documentation is generated from the coverage matrix; this check
# fails when it is stale, so the page cannot describe a state the matrix no longer holds.
run "$PYTHON" scripts/gen_rule_coverage_doc.py --check
run env RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --document-private-items
# `--no-deps` documents no dependency, so the two path dependencies are not covered by the gate
# above and get one of their own: a broken intra-doc link in the published macro crate's docs (or
# in the harness's) would otherwise pass every gate of this repository.
run env RUSTDOCFLAGS="-D warnings" cargo doc -p biodivine-lib-sbml-macros --no-deps
run env RUSTDOCFLAGS="-D warnings" cargo doc -p sbml-test-suite --no-deps

# --- rule table -------------------------------------------------------------------------------
# Every specification rule id of the crate's rule table must be a rule of the specification; the
# check skips successfully when `spec-coverage/rules.csv` is absent. The second check is the other
# direction: every rule id the sources can emit must be in the table, or the issue constructor
# would panic on that path at runtime.
run "$PYTHON" scripts/check_rule_ids.py
run "$PYTHON" scripts/check_emitted_ids.py

# --- specification coverage matrix ------------------------------------------------------------
if [ -d "$SPEC" ]; then
    run "$PYTHON" scripts/spec_coverage.py --spec "$SPEC" --check
    # The other direction of the same claim: the matrix must not have lost a rule id the released
    # documents define, because a lost id silently leaves the scope of every ranking in this repo.
    run "$PYTHON" scripts/spec_ids_audit.py --spec "$SPEC" --check
else
    skip "specification checkout not found at $SPEC (set SPEC=...)"
fi

# --- Systems Biology Ontology table ------------------------------------------------------------
# The generated SBO parent table is checked against the ontology file it was generated from, as
# the coverage matrix is checked against the specification checkout. The ontology file is a
# download and not a source of this repository, so it is not committed and the gate skips when it
# is absent (set SBO_OBO=/path/to/SBO_OBO.obo to run the gate).
SBO_OBO="${SBO_OBO:-$ROOT/../reference/sbo/SBO_OBO.obo}"
if [ -f "$SBO_OBO" ]; then
    run "$PYTHON" scripts/gen_sbo_table.py --obo "$SBO_OBO" --check
else
    skip "the Systems Biology Ontology file is not found at $SBO_OBO (set SBO_OBO=...)"
fi

# --- SBML syntactic test suite ----------------------------------------------------------------
if [ -d "$ROOT/syntactic" ]; then
    # Only the *enabled* rule ids are passed (a bare id; `#`-commented ones are documented but not
    # compared). Extracting them explicitly matters: `$(cat validated-rules.txt)` relied on the
    # shell treating a `#id` word as a comment, so any other line in the file silently became a
    # nonsense argument and the gate degraded instead of failing.
    enabled_rules=$(sed -nE '/^[A-Za-z0-9_-]+$/p' validated-rules.txt | tr '\n' ' ')
    run cargo run --release --example test_suite_syntactic -- $enabled_rules
    # The filtered run above only reports the rules listed in `validated-rules.txt`; this second
    # gate runs the same example without a filter and compares the whole-corpus issue dump and the
    # round-trip report against the recorded snapshots, so rules (and documents) the filtered run
    # cannot see are still covered. The mismatch census is a function of the issue dump (the
    # expectation files, the harness's known differences and the rule table), so recording it as
    # well would keep a second copy of the same fact; `corpus.py census` recomputes it on demand.
    run "$PYTHON" scripts/corpus.py check
else
    skip "the SBML syntactic test suite is not unpacked in $ROOT/syntactic"
fi

# --- packaged file set ------------------------------------------------------------------------
# The `.crate` is what a reader downloads, and no other gate of this file reads its file set. The
# `gates` job of `.github/workflows/build.yml` runs this same command in CI.
# `scripts/check_package_set.py` runs `cargo package --list` (--allow-dirty, because a release is
# prepared on a dirty checkout) and holds the set to three lists and one rule: an allow list of the
# eleven top-level entries a released crate may carry, a deny list of the repository's development
# material, a require list derived from the sources, and the rule that no shipped source under
# `src/` may name a `[dev-dependencies]` crate. The require list is the mechanical form of two
# packaging defects: a bare `tests` in `[package] exclude` dropped the three shipped
# `validation/tests/` directories, and two data files the documentation tests include were excluded
# by name, so the packaged crate's own tests did not compile. This is the last gate, so that it
# reports the file set of everything above it. `docs/design/decisions.md` (D11) states the decision.
run "$PYTHON" scripts/test_check_package_set.py
run "$PYTHON" scripts/check_package_set.py

printf '\n=== summary\n'
if [ "$failures" -eq 0 ]; then
    echo "all gates passed ($skipped skipped)"
else
    echo "$failures gate(s) failed ($skipped skipped)"
fi
exit "$failures"
