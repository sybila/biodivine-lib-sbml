//! The interrupt test: a Python signal handler really interrupts a long wrapped operation.
//!
//! **Why this is a `harness = false` target of its own.** `run_interruptible` only takes its
//! worker-thread path on the interpreter's main thread, because that is the only thread on which
//! Python runs signal handlers. libtest runs every `#[test]` on a worker thread, so a test inside
//! `src/tests.rs` could never reach that path; a `harness = false` target's `main` runs on the
//! process main thread, which is the interpreter's.
//!
//! **What it proves.** For a document well above the 100 000-unit threshold, a `SIGALRM` armed a
//! few milliseconds into the call makes the wrapped `Sbml.read_str` raise the signal handler's own
//! exception (`KeyboardInterrupt`, exactly what Ctrl+C raises) instead of returning a parsed
//! document. The call is repeated [`ITERATIONS`] times and the tally is printed; any iteration that
//! does not interrupt fails the target.
//!
//! **Why the delay is safe.** The document is sized at run time: it grows until one parse takes at
//! least [`MINIMUM_PARSE`], which is several times the 20 ms interval at which the calling thread
//! checks for signals. A one-shot 5 ms timer therefore always fires while the parse is still
//! running, and the next check runs the handler. A one-shot timer (rather than a repeating one)
//! leaves no second signal pending after the call returns.

use std::time::{Duration, Instant};

/// How many times the interrupt is exercised.
const ITERATIONS: usize = 20;

/// The shortest parse the timed loop accepts, measured on this machine before it starts.
const MINIMUM_PARSE: Duration = Duration::from_millis(100);

/// The delay of the one-shot timer, well inside [`MINIMUM_PARSE`].
const TIMER: f64 = 0.005;

/// A document with `compartments` compartments: big enough that the parse is a long operation.
fn document(compartments: usize) -> String {
    let mut source = String::from(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"><model><listOfCompartments>"#,
    );
    for index in 0..compartments {
        source.push_str(&format!(r#"<compartment id="c{index}" constant="true"/>"#));
    }
    source.push_str("</listOfCompartments></model></sbml>");
    source
}

#[cfg(unix)]
fn main() {
    use pyo3::prelude::*;

    let failures = Python::attach(|py| {
        let module = pyo3::types::PyModule::new(py, "biodivine_sys.sbml")
            .expect("the module can be created");
        biodivine_lib_sbml_sys::register(&module).expect("register fills the module");
        let sbml = module
            .getattr("Sbml")
            .expect("the Sbml class is registered");
        let signal = py.import("signal").expect("the signal module is available");

        // The handler Ctrl+C installs, spelled out: it raises `KeyboardInterrupt`.
        py.run(
            c"
import signal
def handler(signum, frame):
    raise KeyboardInterrupt('interrupted by a signal')
signal.signal(signal.SIGALRM, handler)
",
            None,
            None,
        )
        .expect("the handler is installed on the main thread");
        let itimer = signal.getattr("ITIMER_REAL").unwrap();

        // Size the document on this machine and in this profile: one parse must outlast the
        // signal-check interval by a wide margin, or the timer could fire after the parse returns.
        let mut compartments = 20_000;
        let source = loop {
            let source = document(compartments);
            let started = Instant::now();
            sbml.call_method1("read_str", (source.as_str(),))
                .expect("the generated document parses");
            let elapsed = started.elapsed();
            if elapsed >= MINIMUM_PARSE {
                println!(
                    "document: {compartments} compartments, {} bytes, one parse {elapsed:?}",
                    source.len()
                );
                break source;
            }
            compartments *= 2;
        };

        let mut failures = 0;
        for iteration in 0..ITERATIONS {
            signal
                .call_method1("setitimer", (&itimer, TIMER))
                .expect("the timer is armed");
            let outcome = sbml.call_method1("read_str", (source.as_str(),));
            // Disarm first: the handler must not run again outside the call.
            signal
                .call_method1("setitimer", (&itimer, 0.0))
                .expect("the timer is disarmed");
            match outcome {
                Err(error) if error.is_instance_of::<pyo3::exceptions::PyKeyboardInterrupt>(py) => {
                    print!(".")
                }
                other => {
                    failures += 1;
                    println!("\niteration {iteration}: not interrupted: {other:?}")
                }
            }
        }
        println!(
            "\ninterrupt tally: {} passed, {failures} failed",
            ITERATIONS - failures
        );
        failures
    });
    std::process::exit(if failures == 0 { 0 } else { 1 });
}

#[cfg(not(unix))]
fn main() {
    // `SIGALRM` and `setitimer` are POSIX; the wrapped operations still release the GIL elsewhere.
    println!("the interrupt test needs a Unix host (SIGALRM); skipped");
}
