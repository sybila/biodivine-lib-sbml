//! Print the public metadata of the object model, one record per line, for the binding
//! generators.
//!
//! The Python and wasm generators used to recover the declared identity of every wrapper
//! type, the subtype dispatch order and the spellings of the document enumerations by
//! regex-scanning the Rust source. This probe prints the same facts from the public data
//! API instead: [`biodivine_lib_sbml::xml::object_types`] for the types (its rows are built
//! from the `#[sbml_object(..)]` declarations, so they cannot drift from them) and the
//! `ALL` constants of the enumerations for their spellings.
//!
//!     cargo run --quiet --example probe_object_metadata
//!
//! The output is two kinds of pipe-separated records:
//!
//! ```text
//! type|<type name>|<path>|<module>|<package>|<element names, comma-joined>|<namespace prefix>|<namespace url>|<xsi:type or ->|<supertype or ->|<has constructor 1/0>
//! enum|<rust path>|<spellings, comma-joined>
//! ```
//!
//! The generators parse this dump instead of the crate's sources; a fact the dump does not
//! carry (the package of an individual attribute accessor, which only the accessor's view
//! reports at run time) is still read from the accessor, and the generator says so.
use biodivine_lib_sbml::constraint::FbcType;
use biodivine_lib_sbml::core::BaseUnit;
use biodivine_lib_sbml::groups::GroupKind;
use biodivine_lib_sbml::layout::{Role, XsiType};
use biodivine_lib_sbml::math::CnType;
use biodivine_lib_sbml::multi::{BindingStatus, Relation, RepresentationType};
use biodivine_lib_sbml::qual::{Sign, TransitionInputEffect, TransitionOutputEffect};
use biodivine_lib_sbml::xml::object_types;
use std::fmt::Display;

fn main() {
    for row in object_types() {
        println!(
            "type|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
            row.type_name(),
            row.path(),
            row.module(),
            row.package(),
            row.element_names().join(","),
            row.namespace().0,
            row.namespace().1,
            row.xsi_type().unwrap_or("-"),
            row.supertype().unwrap_or("-"),
            u8::from(row.has_constructor()),
        );
    }
    print_enums();
}

/// One `enum` record per document-spelling enumeration, in declaration order of the `ALL`.
fn print_enums() {
    enum_record("biodivine_lib_sbml::core::BaseUnit", BaseUnit::ALL);
    enum_record("biodivine_lib_sbml::math::CnType", CnType::ALL);
    enum_record("biodivine_lib_sbml::constraint::FbcType", FbcType::ALL);
    enum_record("biodivine_lib_sbml::groups::GroupKind", GroupKind::ALL);
    enum_record("biodivine_lib_sbml::layout::Role", Role::ALL);
    enum_record("biodivine_lib_sbml::layout::XsiType", XsiType::ALL);
    enum_record("biodivine_lib_sbml::multi::Relation", Relation::ALL);
    enum_record(
        "biodivine_lib_sbml::multi::RepresentationType",
        RepresentationType::ALL,
    );
    enum_record(
        "biodivine_lib_sbml::multi::BindingStatus",
        BindingStatus::ALL,
    );
    enum_record("biodivine_lib_sbml::qual::Sign", Sign::ALL);
    enum_record(
        "biodivine_lib_sbml::qual::TransitionInputEffect",
        TransitionInputEffect::ALL,
    );
    enum_record(
        "biodivine_lib_sbml::qual::TransitionOutputEffect",
        TransitionOutputEffect::ALL,
    );
}

fn enum_record<T: Display>(path: &str, values: &[T]) {
    let spellings = values.iter().map(ToString::to_string).collect::<Vec<_>>();
    println!("enum|{}|{}", path, spellings.join(","));
}
