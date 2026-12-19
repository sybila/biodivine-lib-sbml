//! The data tables this crate is configured by: the namespaces and package versions a document may
//! bind, the level and version a document is read as, and the default document the crate starts
//! from.
//!
//! Every table here is *data*. The modules that read them (`xml`, `core` and `validation`) hold the
//! logic, and teaching the crate a new name, package or level is a row here rather than a code
//! change; the tests that live beside the tables are what keep a row and its readers in step.
//! The element module holds the schema tables (what an element permits, requires and types,
//! which namespace defines each permitted child name) and the rule rows beside them: the rule-id
//! tables of the schema violations, the data-type rule of every typed core attribute
//! (`ATTRIBUTE_TYPE_RULES`) and the permitted-attribute rows of the packages
//! (`PACKAGE_ATTRIBUTE_RULES`), so adding a package means adding rows to this module.
pub(crate) mod deltas;
pub(crate) mod document;
pub(crate) mod element;
pub(crate) mod namespaces;
pub(crate) mod package_identity;
pub(crate) mod package_rules;
pub(crate) mod package_value_rules;
pub(crate) mod packages;
pub(crate) mod sbo;
pub(crate) mod version;
