//! Thin `wasm-bindgen` wrappers around [`biodivine_lib_sbml`], the `_sys` layer for the browser.
//!
//! The crate is a library of `#[wasm_bindgen]` types, not a `cdylib`: the SBML Workbench links it
//! into its own `cdylib`, the way `biodivine-sys` links [`biodivine_lib_sbml_py_sys`] on the
//! Python side. All `wasm-bindgen` code therefore stays out of the library itself.
//!
//! The layer follows the same principles as the Python wrappers (see
//! `../biodivine-lib-sbml-py-sys/BINDINGS.md`), and `BINDINGS.md` of this crate states the contract
//! it adds: the flattening rules, the no-panic guarantee and the exceptions.
