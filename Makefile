# Convenience entry points for building and checking this repository. Everything here is also
# runnable by hand; `make verify` runs every gate and prints each command with its exit code.
.PHONY: help build test lint docs docs-check bindings wasm-bindings examples rules tools coverage full-corpus verify

help:
	@echo "make build       build the crate (and the workspace member crates)"
	@echo "make rules       check the rule table of src/validation/rules.rs: every specification"
	@echo "                 rule id is a real rule of the specification, and every rule id the"
	@echo "                 sources emit is registered"
	@echo "make test        run the Rust test suite"
	@echo "make lint        cargo fmt --check and cargo clippy (warnings denied)"
	@echo "make docs        check the generated coverage page and build rustdoc with warnings denied"
	@echo "make docs-check  check every generated artifact of the documentation against its source"
	@echo "make bindings    regenerate (RUSTDOC=1) or check the bindings manifest of the Python"
	@echo "                 wrappers in biodivine-lib-sbml-py-sys/BINDINGS.md"
	@echo "make wasm-bindings  regenerate (WRITE=1) or check the generated wrapper classes and the"
	@echo "                 bindings contract of biodivine-lib-sbml-wasm-sys"
	@echo "make examples    run every example"
	@echo "make tools       smoke-run the corpus measurement tools of scripts/ against the recorded"
	@echo "                 snapshots, so a tool that crashes is caught instead of sitting broken"
	@echo "make coverage    regenerate the specification coverage matrix"
	@echo "make full-corpus check the whole-corpus issue dump and round-trip report against"
	@echo "                 their recorded baselines (scripts/corpus.py)"
	@echo "make verify      run every gate and report each exit code"
	@echo ""
	@echo "The SBML syntactic test suite needs an unpacked ./syntactic folder; see VALIDATION.md."

build:
	cargo build --all-features

test:
	cargo test --all-features

lint:
	cargo fmt --check
	cargo clippy --all-targets --all-features -- -D warnings
	cargo clippy -p biodivine-lib-sbml-wasm-sys --all-targets -- -D warnings

docs:
	python3 scripts/gen_rule_coverage_doc.py --check
	RUSTDOCFLAGS="-D warnings" cargo doc --no-deps

# The bindings manifest and the generated wrappers: two artifacts generated from the crate's public
# surface, and one command that keeps both in step with it. The documentation is rebuilt first,
# because the manifest describes the *public* surface and the rustdoc gate of this repository
# documents private items too: the two builds share `target/doc`, so the build has to be part of this
# target. `make bindings WRITE=1` regenerates both files; without it, the target only checks that the
# committed copies are current (which is what `scripts/verify.sh` runs).
bindings:
	python3 biodivine-lib-sbml-py-sys/scripts/test_public_surface.py
	cargo doc --no-deps
	python3 biodivine-lib-sbml-py-sys/scripts/public_surface.py $(if $(WRITE),,--check)
	python3 biodivine-lib-sbml-py-sys/scripts/gen_wrappers.py $(if $(WRITE),,--check)

# The `wasm-bindgen` wrappers: generated from the *same* inventory (the generator imports the
# Python layer's `public_surface.py`), so the two layers cannot disagree about the public surface.
# `make wasm-bindings WRITE=1` regenerates `src/generated/` and `BINDINGS.md`; without it, the
# target only checks that the committed copies are current (which is what `scripts/verify.sh` runs).
wasm-bindings:
	cargo doc --no-deps
	python3 biodivine-lib-sbml-wasm-sys/scripts/gen_wasm_wrappers.py $(if $(WRITE),,--check)

# The three artifacts of this repository that are generated and must equal their committed copy: the
# coverage matrix (from the specification sources), the documentation page rendered from it, and the
# doc sentences of the typed accessors, which a test re-derives from the code. One command, so there
# is one place where the convention is visible.
docs-check:
	python3 scripts/spec_coverage.py --spec "$${SPEC:-../../sbml-specifications}" --check
	python3 scripts/gen_rule_coverage_doc.py --check
	cargo test --lib a_doc_sentence_names_the_xml_name_the_code_actually_uses

# Run every example of the crate, the way a reader would. Two of them are not a "hello world":
#
#   * `test_suite_syntactic` is the corpus harness: it reads the SBML test suite (a `syntactic`
#     directory in the repository root), prints the mismatches and exits non-zero when an
#     *enabled* rule disagrees with the expectations of the suite. A run with no rule filter also
#     walks the rules the crate does not implement, which is what makes it slow and what makes it
#     exit non-zero by design; the gate therefore runs it in release mode with the filtered rule
#     list, exactly as `scripts/verify.sh` does.
#   * the other examples are short programs that exit 0 when the behaviour they show is right.
#   * the `probe_*` examples are diagnostic tools of the development process: each one takes a
#     document or a corpus directory and prints a report. They are documented in their own headers
#     and listed in `VALIDATION.md`, and they are skipped here because they need an input.
examples:
	@for example in $$(ls examples/*.rs | sed 's|examples/||; s|\.rs||'); do \
		case "$$example" in probe_*) \
			echo "== $$example (a diagnostic tool: it needs a document or a corpus directory)"; \
			continue; \
			;; \
		esac; \
		if [ "$$example" = "test_suite_syntactic" ]; then \
			echo "== $$example (release, enabled rules)"; \
			cargo run --quiet --release --example $$example -- \
				$$(sed -nE '/^[A-Za-z0-9_-]+$$/p' validated-rules.txt | tr '\n' ' ') \
				>/dev/null || exit 1; \
		else \
			echo "== $$example"; \
			cargo run --quiet --example $$example >/dev/null || exit 1; \
		fi; \
	done

# Check the crate's rule table against the specification rule list of the coverage matrix: every
# descriptor whose kind is `RuleKind::SpecRule` must name a rule the specification defines. The
# check skips successfully when the coverage matrix is absent.
rules:
	python3 scripts/check_rule_ids.py
	python3 scripts/check_emitted_ids.py
	python3 scripts/spec_ids_audit.py --spec "$${SPEC:-../../sbml-specifications}" --check
	python3 scripts/gen_rule_coverage_doc.py --check

# Smoke-run the corpus measurement tools against the recorded baseline: the census and the
# snapshot differ derive every number `VALIDATION.md` quotes, and neither of them is a gate of
# `scripts/verify.sh` (their output is a measurement, not a pass condition). A tool that crashes
# here is a defect of the tool, not a change of the measurement, so only the exit status is
# checked; the tools print their reports to standard output, which this target discards.
# `corpus.py diff` self-diffs the recorded baseline, which its own contract says must be empty.
tools:
	python3 scripts/corpus.py census --from-baseline > /dev/null
	python3 scripts/corpus.py diff scripts/full-corpus-baseline scripts/full-corpus-baseline \
		--check > /dev/null

# Regenerate the coverage matrix from the SBML specification sources. Pass the checkout with
# SPEC=/path/to/sbml-specifications.
coverage:
	python3 scripts/spec_coverage.py --spec "$${SPEC:-../../sbml-specifications}"

# Compare the whole-corpus syntactic-test-suite issue dump and round-trip report against the
# recorded baseline in scripts/full-corpus-baseline/ (scripts/corpus.py). Re-record with
# `make full-corpus RECORD=1`.
full-corpus:
	@if [ "$${RECORD:-0}" = "1" ]; then \
		python3 scripts/corpus.py record; \
	else \
		python3 scripts/corpus.py check; \
	fi

verify:
	scripts/verify.sh
