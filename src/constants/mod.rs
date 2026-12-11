//! The data tables this crate is configured by: the namespaces and package versions a document may
//! bind, the level and version a document is read as, and the default document the crate starts
//! from.
//!
//! Every table here is *data*. The modules that read them (`xml`, `core` and `validation`) hold the
//! logic, and teaching the crate a new name, package or level is a row here rather than a code
//! change; the tests that live beside the tables are what keep a row and its readers in step.
//! The element module holds two families of tables: the schema tables (what an element permits,
//! requires and types, and which namespace defines each permitted child name) and the rule-id
//! tables (the rule each schema violation is reported under), so adding a package means adding
//! rows to both.
pub(crate) mod attribute_type_rules;
pub(crate) mod deltas;
pub(crate) mod document;
pub(crate) mod element;
pub(crate) mod namespaces;
pub(crate) mod package_rules;
pub(crate) mod package_value_rules;
pub(crate) mod packages;
pub(crate) mod version;
