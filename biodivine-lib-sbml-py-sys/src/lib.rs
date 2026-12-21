//! The `_sys` layer: a thin PyO3 mirror of `biodivine-lib-sbml`.
//!
//! # Where this layer sits
//!
//! An SBML document reaches Python through four layers, and this crate is the second one:
//!
//! ```text
//! biodivine-lib-sbml          the Rust library (no PyO3 anywhere, by design)
//! biodivine-lib-sbml-py-sys   this crate: one Python class/function per Rust item, delegating
//!                             without adding behaviour
//! biodivine-sys               the native extension of the Biodivine Python bindings: links every
//!                             `_sys` crate into one module and calls [`register`] to fill its
//!                             `biodivine_sys.sbml` submodule
//! biodivine                   the pure-Python package; `biodivine.sbml` adds the Pythonic API
//! ```
//!
//! The last two layers live in the `biodivine-py` repository. This crate is not a Python extension
//! on its own: it is a library of `#[pyclass]` types that the aggregate extension links in. Because
//! every `_sys` crate ends up in the same native module, the SBML wrappers use the XML DOM wrappers
//! directly: an SBML object's `element` is xml-dom's `Element`, and a document is parsed with
//! xml-dom's `Document` underneath. Python therefore sees one `Element` class rather than one per
//! library, and passing an element from one library's API to the other's works.
//!
//! The crate's [`README.md`](https://github.com/sybila/biodivine-lib-sbml/blob/main/biodivine-lib-sbml-py-sys/README.md)
//! is the short page for a consumer: what the crate is, how to read a flattened accessor and a
//! borrowed view, and where `BINDINGS.md` and `__sbml_manifest__` live.
//!
//! # The rules this layer follows
//!
//! * **[`BINDINGS.md`](https://github.com/sybila/biodivine-lib-sbml/blob/main/biodivine-lib-sbml-py-sys/BINDINGS.md)
//!   is the contract.** Every public item of the library is classified by one of its rules (or by
//!   one of its explicit exceptions), marked bound (with the Python name) or not bound (with a
//!   reason), and the file is generated from rustdoc's output. The committed file keeps the rules
//!   and the exceptions; the per-item table is printed on demand with
//!   `scripts/public_surface.py --report`. The `bindings_manifest` test checks that every name the
//!   contract binds exists in this crate's module, so the table cannot claim a capability the
//!   wrapper does not have.
//! * **No policy.** A binding does what the Rust method does, with the same name (in `snake_case`)
//!   and the same arguments. Two shapes differ, and `BINDINGS.md` names both: a typed *accessor*
//!   (which returns a borrowed view object in Rust) becomes a getter/setter pair on the owning
//!   class, and a generic function (which takes a Rust type parameter) becomes a method of the
//!   concrete class that supplies it.
//! * **No panics cross the boundary.** Rust has an ergonomic variant that panics and a `_checked`
//!   variant that returns a `Result`. Python has no panics, so this layer exposes the `_checked`
//!   semantics under the plain name: a value that does not parse raises `ValueError` instead of
//!   aborting the interpreter. The workspace sets no `panic = "abort"`, so even a bug would surface
//!   as `PanicException` rather than killing the process.
//! * **Long operations release the GIL and can be interrupted.** Reading, writing and validating a
//!   document run through the `interrupt` module, which is the XML DOM layer's
//!   implementation: a Python signal handler runs on the calling thread while the work runs on a
//!   worker thread under a `cancel-this` trigger.
//!
//! # GIL policy
//!
//! | operation | GIL | why |
//! | --- | --- | --- |
//! | `Sbml.read_str`, `read_path`, `write_path`, `to_xml_string` | released | parses or serializes a whole document |
//! | `Sbml.validate` | released | walks the whole document |
//! | everything else | held | one lock acquisition and a bounded read or write |
//!
//! Releasing the GIL and being *interruptible* are two different things: the worker thread and the
//! signal check are only set up for an operation of at least 100 000 units of work (input bytes, or
//! nodes of the document), because a shorter one finishes before a signal could usefully interrupt
//! it. Below that threshold the operation still runs with the GIL released, but a pending signal is
//! handled when it returns. The threshold and its reasoning are in `interrupt::INTERRUPTIBLE_SIZE`.
#![deny(rustdoc::broken_intra_doc_links, rustdoc::private_intra_doc_links)]

mod document;
mod editing;
mod element;
mod error;
mod extra;
// The `sbml_class!` macro that emits the wrapper members every class shares. `#[macro_use]` and the
// position ahead of `generated` make it visible to the generated modules below; the macro body is
// the single copy of those members, and `scripts/gen_wrappers.py` reads it back to check equality.
#[macro_use]
mod class_macro;
mod generated;
mod interrupt;
mod list;
mod math;
mod validation;

#[cfg(test)]
mod bindings_manifest;
#[cfg(test)]
mod tests;

use pyo3::prelude::*;
use pyo3::types::PyList;

pub use crate::document::PySbml;
pub use crate::element::PyElement;
pub use crate::list::{PySbmlClass, PySbmlList};
pub use crate::math::{
    PyMath, PyMathArity, PyMathConstant, PyMathNode, PyMathNodeKind, PyMathOperator, PyMathSymbol,
    PySbmlUnits,
};
pub use crate::validation::{
    PyIssueSeverity, PyRuleCategory, PyRuleDescriptor, PyRuleKind, PyRuleSet, PySbmlIssue,
    PyValidationProfile,
};

/// Adds every class, exception and constant of the SBML bindings to `module`.
///
/// The aggregate extension (`biodivine-sys`) creates the `biodivine_sys.sbml` submodule and calls
/// this function on it; the module path is also the one every class of this crate declares, so the
/// classes and the module agree on where they live.
///
/// # Errors
///
/// Fails with the Python exception raised by the interpreter when an attribute cannot be added to
/// `module`.
pub fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add("__doc__", MODULE_DOC)?;
    // The version of the library this crate wraps, read from the library's own manifest.
    module.add("__version__", biodivine_lib_sbml::VERSION)?;
    // The depth the validation accepts, so a caller can check a document before validating it
    // instead of parsing the message of the error that refuses one.
    module.add("MAX_DOCUMENT_DEPTH", biodivine_lib_sbml::MAX_DOCUMENT_DEPTH)?;

    module.add_class::<PySbml>()?;
    module.add_class::<PySbmlIssue>()?;
    module.add_class::<PyRuleKind>()?;
    module.add_class::<PyIssueSeverity>()?;
    module.add_class::<PyRuleDescriptor>()?;
    module.add_class::<PyRuleSet>()?;
    module.add_class::<PyRuleCategory>()?;
    module.add_class::<PyValidationProfile>()?;
    module.add_class::<PySbmlList>()?;

    error::register(module)?;
    generated::register(module)?;
    math::register(module)?;
    // The names of the MathML enumerations belong to the classes the line above adds.
    generated::math_names::register(module)?;
    extra::register(module)?;
    editing::register(module)?;

    // `__all__` is derived from the module itself, after every registration, so a name added to
    // the module cannot be forgotten here. The dunders are private by convention, and
    // `__version__` is the one dunder a `from ... import *` user wants.
    let mut names: Vec<String> = module
        .dict()
        .iter()
        .filter_map(|(name, _)| name.extract::<String>().ok())
        .filter(|name| !is_dunder(name) || name == "__version__")
        .collect();
    names.sort();
    module.add("__all__", PyList::new(module.py(), names)?)?;
    Ok(())
}

/// Whether `name` has the `__name__` shape Python reserves for its own attributes.
fn is_dunder(name: &str) -> bool {
    name.len() > 4 && name.starts_with("__") && name.ends_with("__")
}

/// What a Python user reads as the module documentation.
///
/// The `//!` comments of this crate are rustdoc-only; this string is the part that reaches
/// Python, so it carries the conventions that are not obvious from one class's docstring.
const MODULE_DOC: &str = "\
Native bindings of biodivine-lib-sbml (the `_sys` layer).

Every class here wraps one value of the Rust library and adds no behaviour of its own: a \
method does what the Rust method of the same name does, and a getter reads the same property.

Equality and hashing follow three rules. A document handle (`Sbml`, `Math`, and the generated \
object classes) compares and hashes by handle identity: two wrappers of the same element are \
different objects, and `a.element == b.element` is the comparison that asks whether they \
describe the same XML element. `MathNode` compares by its element but is not hashable, because \
it is a live view of an element that can be edited. The small value classes (`MathOperator`, \
`MathArity`, `RuleKind`, `SbmlIssueSeverity`, ...) compare and hash by value, so they work as \
dictionary keys and set members.

The value classes are `frozen`, so an attribute cannot be assigned on an instance; the \
document handles are not, because they stand for an editable document. `frozen` protects the \
instances only: it does not make the class object immutable.

Building a node (`MathNode.ci`, `MathOperator.PLUS.node`, ...) creates a detached element: it \
belongs to the document but is not in the tree until it is pushed into a parent. Reading a node \
gives a live view of the element it stands for.

Long operations release the GIL and are interruptible above 100 000 units of work; the Rust \
documentation of the `interrupt` module states the exact rule.
";

/// The Python hash of a Rust value that implements `Hash`.
///
/// A class that defines `__eq__` must define `__hash__` as well, and the two must agree: every
/// caller passes the same value its equality compares.
pub(crate) fn py_hash<T: std::hash::Hash>(value: &T) -> isize {
    use std::hash::Hasher;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish() as isize
}
