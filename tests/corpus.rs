//! The corpus walk: the SBML syntactic test suite, as one integration target.
//!
//! This is the one test of the crate that drives a downloaded corpus rather than a fixture, and it
//! is an integration target for two reasons. It needs nothing private — it reads every document
//! through the public API — and it needs the `sbml-test-suite` harness, which is a development
//! dependency that cannot be published (`sbml-test-suite` is `publish = false`). A test in that
//! shape belongs in `tests/` (the convention is `docs/design/decisions.md`, D10), and being there
//! also keeps it out of the `.crate`: `[package] exclude` keeps the top level `tests/` directory
//! out of the published package, so the package's own `cargo test` never has to resolve a
//! dependency the published manifest does not carry.
//!
//! The walk itself is run by the `sbml_test_suite` feature (see the feature's comment in
//! `Cargo.toml`); without it the corpus test is ignored and the cancellation guard test still runs.
//! The harness compares every document's report against
//! its expectation file and prints the differences, and the walk discards the outcome. The run that
//! fails on a mismatch is the `test-suite-syntactic` example, together with
//! `scripts/full_corpus_parity.sh`; `VALIDATION.md` states the difference.

use biodivine_lib_sbml::{RuleSet, SbmlError};
use sbml_test_suite::{test_document, test_helper, NO_CANCELLATION_TRIGGER};

/// Walks every document of the SBML syntactic test suite as part of `cargo test --all-features`
/// (the run of `scripts/verify.sh` and the usual local loop).
///
/// The walk needs the corpus unpacked in `./syntactic`; without the `sbml_test_suite` feature the
/// test is ignored, and CI runs the corpus through the `test-suite-syntactic` example instead. It
/// is a silent walk: every document is read and validated, so a panic anywhere in the read or in
/// the validation fails the test, while the report of every document is compared against its
/// expectation file and the verdict is discarded — a disagreement cannot fail it. It is not a
/// coverage instrument either: CI runs this crate with `--no-default-features`, so the walk does
/// not run there and is not part of the run whose coverage is measured. The example is the run
/// that can fail.
///
/// It is recommended to run this with the `--release` flag, because the walk is several times
/// slower in a debug build.
#[test]
#[cfg_attr(not(feature = "sbml_test_suite"), ignore)]
fn the_syntactic_corpus_is_walked_silently() {
    test_helper(
        "./syntactic",
        None,
        true,
        |id| RuleSet::CORE.is_spec_rule(id),
        // The silent run asserts nothing about the comparison (it only detects a hard failure),
        // so it needs no documented differences: the mismatches it prints are not a verdict.
        &[],
        test_document,
    );
}

/// A one-rule-directory corpus that is removed when it goes out of scope.
///
/// [`test_helper`] takes the path of a directory of rule directories, and every document in it is
/// read, validated and compared against its `.txt` expectation file, so the smallest corpus the
/// harness accepts is one directory that holds one Level 3 Version 2 document and its (here empty)
/// expectation file.
struct TempCorpus {
    root: std::path::PathBuf,
}

impl TempCorpus {
    fn new() -> TempCorpus {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("The test runs after the Unix epoch.")
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "biodivine-lib-sbml-harness-guard-{}-{timestamp}",
            std::process::id()
        ));
        std::fs::create_dir(&root).expect("The temporary corpus directory is created.");
        let corpus = TempCorpus { root };
        let rule = corpus.root.join("99999");
        std::fs::create_dir(&rule).expect("The temporary rule directory is created.");
        std::fs::write(
            rule.join("99999-pass-00-01-l3v2.xml"),
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model/>
</sbml>"#,
        )
        .expect("The temporary document is written.");
        // The harness reads the expectation file before it reads the document, so it has to
        // exist; an empty file says that the suite expects no issues at all.
        std::fs::write(rule.join("99999-pass-00-01-l3v2.txt"), "")
            .expect("The temporary expectation file is written.");
        corpus
    }

    fn path(&self) -> &str {
        self.root
            .to_str()
            .expect("The temporary path is valid UTF-8.")
    }
}

impl Drop for TempCorpus {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// The message of a panic payload, for the assertions below.
fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else if let Some(message) = payload.downcast_ref::<&str>() {
        (*message).to_string()
    } else {
        "<the panic payload is not a string>".to_string()
    }
}

/// A cancellation trigger that reaches the harness is a hard failure, never an empty or a
/// falsified report.
///
/// Without the guard, a stray trigger would make the harness report the "document cannot be
/// read" rule `10101` for every document (or nothing at all), and the gate would compare
/// something that is not a validation result. The test registers an already-fired trigger,
/// runs the real `test_helper` over a minimal corpus and asserts that the run aborts with the
/// guard's message.
///
/// The panic is caught *inside* the registered trigger, so that the trigger is popped from the
/// thread-local stack normally: a fired trigger left behind by a panic would cancel every
/// later test of this binary, which runs on the same thread.
#[test]
fn a_cancelled_document_fails_the_harness_loudly() {
    let corpus = TempCorpus::new();

    let trigger = cancel_this::CancelAtomic::new();
    trigger.cancel();

    let result = cancel_this::on_atomic(trigger, || {
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            test_helper(
                corpus.path(),
                None,
                true,
                |id| RuleSet::CORE.is_spec_rule(id),
                &[],
                test_document,
            )
        }));
        let payload = match outcome {
            Ok(_) => panic!("The harness must not survive a cancelled document."),
            Err(payload) => payload,
        };
        let message = panic_message(payload.as_ref());
        assert!(
            message.contains(NO_CANCELLATION_TRIGGER),
            "The harness failed for an unexpected reason: {message}"
        );
        Ok::<(), SbmlError>(())
    });

    assert!(result.is_ok(), "The guard's panic must not escape the run.");
}
