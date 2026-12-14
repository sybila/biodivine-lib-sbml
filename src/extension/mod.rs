//! The surface an SBML *package* written outside this crate uses: the cast of a core object to the
//! view the package adds ([`ExtensionOf`], [`ExtensionCast`]) and the injection of the package's
//! validation rules into a document's validation ([`ExtensionValidation`]).
//!
//! ## Overview
//!
//! SBML Level 3 is modular: a *package* adds elements and attributes of its own namespace on top of the
//! core object model, and validation rules of its own. This module is the surface a package uses when it
//! is written *outside* the crate, and it provides two mechanisms and nothing else:
//!
//!  * **The cast** ([`ExtensionOf`] + [`ExtensionCast`]). A package declares a *view* type of a core
//!    object, which holds the object and exposes the package data through the accessors of the XML layer.
//!    [`ExtensionCast::cast`] is the checked conversion: it succeeds only when the document *declares* the
//!    package, so a caller cannot read package data out of a document that does not have it.
//!    [`ExtensionCast::cast_or_activate`] is the editing-side conversion: it declares the package on the
//!    `<sbml>` element (through [`Sbml::activate_package`]) and then succeeds.
//!  * **Rule injection** ([`ExtensionValidation`]). A package describes its rules in a [`RuleSet`] and
//!    checks them the way this crate does - one function per rule, reporting through
//!    [`SbmlIssue::new_in`] - and [`Sbml::validate_with`] runs them as part of the document's validation,
//!    so a package rule appears in the report exactly as a rule of this crate does.
//!
//! ## Example
//!
//! Read an FBC attribute through a custom view of the model.
//!
//! ```rust
//! use biodivine_lib_sbml::core::Model;
//! use biodivine_lib_sbml::xml::{OptionalXmlChild, OptionalXmlProperty};
//! use biodivine_lib_sbml::{ExtensionCast, ExtensionOf, Sbml};
//!
//! // A package's view of a model: the core object, read through the package namespace.
//! struct FbcModel(Model);
//!
//! impl ExtensionOf<Model> for FbcModel {
//!     const PACKAGE: (&'static str, &'static str) =
//!         ("fbc", "http://www.sbml.org/sbml/level3/version1/fbc/version2");
//!     fn from_object(model: Model) -> Self { FbcModel(model) }
//!     fn object(&self) -> &Model { &self.0 }
//! }
//!
//! let document = Sbml::read_str(r#"
//! <sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"
//!       xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2" fbc:required="false">
//!   <model fbc:strict="true"/>
//! </sbml>"#).unwrap();
//! # assert!(document.validate().unwrap().is_empty());
//! let model = document.model().get().expect("the document has a model");
//! let view: FbcModel = model.cast().expect("the document declares the FBC package");
//! assert_eq!(view.property::<bool>("strict").get(), Some(true));
//! ```
//!
//! ## What a package needs from this crate
//!
//!  * a **namespace**, as the `(prefix, url)` pair this crate writes names with, whose URL has the
//!    shape a standard package uses: [`ExtensionOf::PACKAGE`] says what a document earns for a URL that
//!    does not, and how the type check reports it;
//!  * the **wrapper declarations** of the elements it adds: `#[derive(XmlWrapper)]` with an
//!    `#[sbml_object(..)]` attribute naming the element and the namespace. The derive generates the
//!    identity (element names, namespace, `xsi:type`) and the `new_empty(document)` constructor, and it
//!    is the same derive this crate uses for its own types;
//!  * the **accessors** of the objects it extends, built from the types of the [`xml`] module - or from
//!    the helpers of [`ExtensionOf`], which apply the package namespace;
//!  * optionally, a [`RuleSet`] and the checks that report it ([`ExtensionValidation`]).
//!
//! Everything else is public already: [`Sbml`] is the document handle,
//! [`Sbml::declared_package_prefix`] answers which prefix a document uses, and the raw [`XmlElement`] of
//! any object is always reachable.
//!
//! ## A package that is not in this crate
//!
//! A package defined outside the crate is a *separate* module (or crate) that depends on
//! `biodivine-lib-sbml`: the declarations above are public API, the derive macro is exported by
//! `sbml-macros`, and the generated code names this crate absolutely, so a declaration compiles outside
//! the crate. A package whose author wants *first-class* support is merged in instead, which is what the
//! `constraint` (FBC), `qual` and `layout` modules are.
//!
//! The worked example of a whole package is `examples/extension_example.rs`: it declares an element type,
//! a package attribute and an injected rule, and round trips the document through a file.
//!
//! ## Where to read next
//!
//! Read [`ExtensionOf`] first: it is the view, and its documentation carries the namespace rules. Then
//! [`ExtensionCast`] for the two casts and [`ExtensionValidation`] for the rules. [`crate::xml`] is what
//! the accessors of a view are built from, and [`crate::constraint`] is a package to compare one against.
//!
//! ## Outside this crate
//!
//! The book's chapter for maintainers, which covers writing a package, is
//! `biodivine-book/src/sbml/for-maintainers.md`, and what a
//! package can and cannot do from Python is `biodivine-book/src/sbml/python-usage.md`.
//!
// The names the documentation above links to without a path, imported for the documentation build
// alone (see the comment on the `#[cfg(doc)]` imports of `src/lib.rs`).
#[cfg(doc)]
use crate::{xml, xml::XmlElement, RuleSet, Sbml, SbmlIssue};

mod cast;
mod error;
mod validation;
mod view;

pub use cast::ExtensionCast;
pub use error::ExtensionError;
pub use validation::ExtensionValidation;
pub use view::ExtensionOf;

#[cfg(test)]
mod tests;
