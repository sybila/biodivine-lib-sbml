mod association;
mod attribute_sets;
mod document;
mod fbc_reaction;
mod flux_bounds;
mod gene_product;
mod objective;
mod package_version;
mod unreadable_attributes;

/// The crate's example FBC document (`test-inputs/test-fbc/example_fbc.xml`), edited.
///
/// The tests of this module that need a document with a few lines changed build that document
/// here from the example instead of keeping a near-copy fixture: every replacement must apply
/// exactly once, so a changed base document fails the test loudly rather than silently
/// validating a different one.
pub(super) fn example_fbc_with(edits: &[(&str, &str)]) -> String {
    let base = std::fs::read_to_string("test-inputs/test-fbc/example_fbc.xml")
        .expect("the example FBC document is readable");
    let mut result = base;
    for (old, new) in edits {
        let found = result.matches(old).count();
        assert_eq!(
            found, 1,
            "the base document holds {found} copies of {old:?}"
        );
        result = result.replacen(old, new, 1);
    }
    result
}
