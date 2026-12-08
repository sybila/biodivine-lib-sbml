//! The rules of the Qualitative Models package: the per-element checks of its classes, and the
//! document pass behind its identifier rule ([`validate_qual`]).

mod document;
mod qual_input;
mod qual_output;
mod qualitative_species;
mod terms;
#[cfg(test)]
mod tests;
mod transition;

pub(crate) use document::validate_qual;
