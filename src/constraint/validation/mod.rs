//! The rules of the Flux Balance Constraints package: the per-element checks of its classes, and
//! the document pass behind its identifier rule ([`validate_fbc`]).

mod association;
mod document;
mod fbc_reaction;
mod fbc_species;
mod flux_objective;
mod gene_product;
mod gene_product_association;
mod objective;

#[cfg(test)]
mod tests;

pub(crate) use document::validate_fbc;
