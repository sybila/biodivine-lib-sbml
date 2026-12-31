//! Thin `wasm-bindgen` wrappers around [`biodivine_lib_sbml`], the `_sys` layer for the browser.
//!
//! The crate is a library of `#[wasm_bindgen]` types, not a `cdylib`: the SBML Workbench links it
//! into its own `cdylib`, the way `biodivine-sys` links `biodivine-lib-sbml-py-sys` on the Python
//! side. All `wasm-bindgen` code therefore stays out of the library itself.
//!
//! The layer follows the same principles as the Python wrappers (see
//! `../biodivine-lib-sbml-py-sys/BINDINGS.md`), and `BINDINGS.md` of this crate states the contract
//! it adds: the flattening rules, the no-panic guarantee and the exceptions.
//!
//! # The module tree
//!
//! The index states where each piece of the layer lives, and nothing else:
//!
//!   * [`document`] — `SbmlDocument`: read, write, validate, the model child, the level and the
//!     version, the declared packages;
//!   * [`element`] — `XmlElement`: the generic, untyped element wrapper (attributes, position,
//!     structural path, serialisation);
//!   * [`list`] — the list classes of the generated layer (`sbml_wasm_list!`);
//!   * [`math`] — `MathNode`: the typed formula tree and the infix bridge (`toInfix`,
//!     `parseInfix`, task A3);
//!   * [`validation`] — `SbmlIssue`, `RuleInfo`, `rules()`;
//!   * [`references`] — the references bridge: `SbmlDocument.referencesTo` / `renameSid` and the
//!     metaid pair, over the library's `references` module (task A4);
//!   * [`annotations`] — the `identifiersOrgUrl` helper for qualifier resources, over the
//!     library's `annotations` module; the qualifier statements themselves are `SBase` methods
//!     on every wrapper class (`qualifierStatements` / `addQualifierStatement` /
//!     `removeQualifierStatement` / `removeQualifier`), generated like the content setters;
//!   * [`values`] — how an attribute value crosses the boundary (`WasmValue`);
//!   * [`error`] — the error translation (`SbmlValueError`, the use-after-free throw);
//!   * [`class_macro`] — the shared members of every generated wrapper class;
//!   * `generated` — the generated wrapper classes, one file per library module, plus the
//!     dispatch table (`dispatch.rs`, the typed class of a generic element) and the manifest
//!     (`manifest.rs`, `sbmlManifest()`), from `scripts/gen_wasm_wrappers.py`. Never edit them
//!     by hand.
//!
//! # The failure model
//!
//! No panic crosses the boundary: the `_checked` semantics are exposed under the plain names, a
//! malformed attribute value throws a `SbmlValueError` (a real `Error` subclass, so `instanceof`
//! works as well as the `name` marker) carrying the attribute name and the raw text, and a method
//! called on a freed object throws a `SbmlFreedError` instead of trapping. [`init`] installs
//! `console_error_panic_hook` when the crate is built with the `panic-hook` feature, so the
//! panics that remain (a library bug the no-panic rule did not anticipate) print before the
//! worker dies (workbench spec, section 4.5).

#![deny(missing_docs)]
// Every fallible member returns `Result<_, ValueFailure>`, and `wasm-bindgen` turns the error into
// a thrown JavaScript `Error` at the boundary. `ValueFailure` is large (its optional fields carry
// the syntax-error list and the rename refusal) because it is the structured error the JavaScript
// side reads; it is returned once per failed call and never threaded through a hot path, so the
// size costs a copy on failure only, and boxing it would hide public fields behind an indirection
// for no gain.
#![allow(clippy::result_large_err)]

pub mod annotations;
pub mod class_macro;
pub mod document;
pub mod element;
pub mod error;
pub mod generated;
pub mod list;
pub mod math;
pub mod references;
pub mod validation;
pub mod values;

/// The items a consumer names most often, at the crate root.
pub use crate::document::SbmlDocument;
pub use crate::element::XmlElement;
pub use crate::error::ValueFailure;
pub use crate::generated::manifest::sbml_manifest;
pub use crate::validation::{RuleInfo, SbmlIssue};

/// Installs the panic hook of the workbench's failure model.
///
/// With the `panic-hook` feature this installs [`console_error_panic_hook`], so a panic that
/// escapes to the boundary prints its Rust message and backtrace to the console before the wasm
/// trap kills the worker; without the feature it does nothing, and the workbench installs the hook
/// itself. Calling it more than once is harmless: the hook is installed at most once either way.
pub fn init() {
    #[cfg(feature = "panic-hook")]
    console_error_panic_hook::set_once();
}
