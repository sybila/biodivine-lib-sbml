//! The Python exception hierarchy of the SBML bindings.
//!
//! Rust reports a failed read, write or validation as a typed [`SbmlError`]; Python reports a
//! failure as an exception. The mapping lives in this module alone: every variant the library
//! names has a class of its own, and a variant added later falls back to the base `SbmlError`
//! rather than to a generic `Exception` (the enum is `#[non_exhaustive]`):
//!
//! | Rust | Python |
//! | --- | --- |
//! | [`RustSbmlError::Xml`] | `SbmlXmlError` (the message is the XML layer's own) |
//! | [`RustSbmlError::Cancelled`] | `SbmlCancelledError` |
//! | [`RustSbmlError::NotSbmlDocument`] | `SbmlDocumentError` (defensive, see below) |
//! | [`RustSbmlError::UnsupportedLevel`] | `SbmlUnsupportedLevelError` (reserved, see below) |
//! | [`RustSbmlError::NestingTooDeep`] | `SbmlNestingDepthError` |
//! | [`RustSbmlError::Io`] | `SbmlIoError` |
//!
//! An SBML document that *violates a rule* is not an error: it is reported through the issues of
//! [`Sbml::validate`](biodivine_lib_sbml::Sbml::validate), and there is no exception for a
//! validation report.
//!
//! Two rows of the table are mappings rather than failures a caller can meet today.
//! `SbmlDocumentError` is defensive: the XML parser already rejects a document without a root
//! element, as `SbmlXmlError`. `SbmlUnsupportedLevelError` is reserved: a document of an SBML
//! level and version this library does not model is read like any other and reported by the
//! `unmodelled-level` lint. Both classes stay exported so that `except SbmlError` code keeps
//! working if a future operation returns one of them.
//!
//! Every class derives from `SbmlError`, which derives from `Exception`, matching the wrapping of
//! the XML DOM library: an SBML failure is distinguished by its class, not by the base class, and a
//! caller that wants them all catches `SbmlError`.
//!
//! An exception carries the message of the Rust error it was mapped from, and nothing else:
//! `to_py_err` does not chain the error's source into Python (`__cause__` stays unset), because
//! the sources carry no information beyond their message. `XmlError` in particular has no line
//! and no column - at most the parser's message quotes an offset inside the markup it rejected
//! (`position 7` of a malformed attribute) - so a message that located a malformed document is
//! not something this crate can produce, and the docstrings of `SbmlXmlError` and of
//! `Sbml.read_str`/`Sbml.read_path` say so instead of promising a position.

use biodivine_lib_sbml::SbmlError as RustSbmlError;
use pyo3::create_exception;
use pyo3::exceptions::PyException;
use pyo3::prelude::*;

create_exception!(
    biodivine_sys.sbml,
    SbmlError,
    PyException,
    "Base class of every error the SBML bindings raise."
);
create_exception!(
    biodivine_sys.sbml,
    SbmlXmlError,
    SbmlError,
    "The document could not be parsed or serialized as XML. The message is the XML layer's own \
     report of what it refused; it carries no position in the document (no line or column), \
     because the XML layer surfaces none."
);
create_exception!(
    biodivine_sys.sbml,
    SbmlCancelledError,
    SbmlError,
    "A cancellation trigger fired while the operation was running."
);
create_exception!(
    biodivine_sys.sbml,
    SbmlDocumentError,
    SbmlError,
    "Defensive: a parsed XML document had no root element. The XML parser rejects such a \
     document first (as `SbmlXmlError`), so no operation raises this today."
);
create_exception!(
    biodivine_sys.sbml,
    SbmlUnsupportedLevelError,
    SbmlError,
    "Reserved: the document declares an SBML level/version this library does not model. Such a \
     document is read normally and reported by the `unmodelled-level` lint, so nothing raises \
     this today."
);
create_exception!(
    biodivine_sys.sbml,
    SbmlNestingDepthError,
    SbmlError,
    "The document nests deeper than `biodivine_lib_sbml::MAX_DOCUMENT_DEPTH`: the recursive passes \
     of the validation would overflow the stack, so the document is refused instead."
);
create_exception!(
    biodivine_sys.sbml,
    SbmlIoError,
    SbmlError,
    "An underlying I/O operation failed."
);

/// One exception class `to_py_err` can construct.
///
/// The `RAISED` table below is the single list tying the Rust error mapping to the Python
/// classes, so the exported-vs-raisable test reads it instead of keeping a second list of class
/// names.
pub(crate) type Raise = fn(String) -> PyErr;

const BASE: Raise = SbmlError::new_err;
const XML: Raise = SbmlXmlError::new_err;
const CANCELLED: Raise = SbmlCancelledError::new_err;
const DOCUMENT: Raise = SbmlDocumentError::new_err;
const UNSUPPORTED_LEVEL: Raise = SbmlUnsupportedLevelError::new_err;
const NESTING_DEPTH: Raise = SbmlNestingDepthError::new_err;
const IO: Raise = SbmlIoError::new_err;

/// Every exception class `to_py_err` can construct, in the order the module documents them.
///
/// Only the exported-vs-raisable test reads the list as a whole; the mapping names its entries
/// one by one.
#[cfg(test)]
pub(crate) const RAISED: &[Raise] = &[
    BASE,
    XML,
    CANCELLED,
    DOCUMENT,
    UNSUPPORTED_LEVEL,
    NESTING_DEPTH,
    IO,
];

/// The entry of the `RAISED` table that reports `error`.
fn raised(error: &RustSbmlError) -> Raise {
    match error {
        RustSbmlError::Xml(_) => XML,
        // Only the `interrupt` module registers a trigger, and it propagates whatever the signal
        // handler raised instead of this error; the mapping is the closest equivalent nonetheless.
        RustSbmlError::Cancelled(_) => CANCELLED,
        RustSbmlError::NotSbmlDocument => DOCUMENT,
        RustSbmlError::UnsupportedLevel { .. } => UNSUPPORTED_LEVEL,
        RustSbmlError::NestingTooDeep { .. } => NESTING_DEPTH,
        RustSbmlError::Io(_) => IO,
        // `SbmlError` is `#[non_exhaustive]`: a variant added later is still an error of this
        // library, so it is reported as the base class rather than as a bare `Exception`.
        _ => BASE,
    }
}

/// Maps a Rust [`SbmlError`] onto the Python exception hierarchy.
pub(crate) fn to_py_err(error: RustSbmlError) -> PyErr {
    let message = error.to_string();
    raised(&error)(message)
}

/// Turns a `Result<_, String>` conversion failure (an attribute value that does not parse, a
/// malformed identifier) into a `ValueError`.
pub(crate) fn value_err(message: String) -> PyErr {
    pyo3::exceptions::PyValueError::new_err(message)
}

/// Adds the exception classes of this module to `module`.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    module.add("SbmlError", py.get_type::<SbmlError>())?;
    module.add("SbmlXmlError", py.get_type::<SbmlXmlError>())?;
    module.add("SbmlCancelledError", py.get_type::<SbmlCancelledError>())?;
    module.add("SbmlDocumentError", py.get_type::<SbmlDocumentError>())?;
    module.add(
        "SbmlUnsupportedLevelError",
        py.get_type::<SbmlUnsupportedLevelError>(),
    )?;
    module.add(
        "SbmlNestingDepthError",
        py.get_type::<SbmlNestingDepthError>(),
    )?;
    module.add("SbmlIoError", py.get_type::<SbmlIoError>())?;
    Ok(())
}
