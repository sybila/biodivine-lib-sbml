# Test suite utils

This internal project contains the utility code to run the official SBML syntactic
test suite: the corpus walk (`test_helper`), the document reader (`test_document`)
and the types of the report it produces.

The library imports it as a development dependency — for the corpus walk of its
integration test (`tests/corpus.rs`), the corpus gate (`examples/test-suite-syntactic.rs`)
and the harness invariants of its extension test (`tests/extension-example.rs`) —
and the crate itself depends on the library (a path dependency), because
`test_document` reads and validates a document with it. Neither crate is published.

It's not super optimized or generalized, because it basically just
needs to work in this project alone.
