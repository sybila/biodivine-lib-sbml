//! The terms of the Systems Biology Ontology and their parents.
//!
//! GENERATED FILE - DO NOT EDIT. Regenerate it with
//! `python3 scripts/gen_sbo_table.py --obo <the ontology file>`, and never by hand: the
//! verification gate compares this file with what the script produces from the ontology file.
//!
//! # The source, and its licence
//!
//! The table is generated from the Systems Biology Ontology, <https://www.ebi.ac.uk/sbo/>,
//! version 28:08:2021 03:13. The ontology is licensed under the Artistic License 2.0; this file carries
//! the term identifiers and the `is_a` links the ontology states, which is the whole of what the
//! crate reads from it. The ontology file is a download and not a source of this repository, so
//! it is not committed; the content hash below stands in for a source commit and identifies the
//! exact file this table was generated from:
//!
//! ```text
//! sha256 76fd0f7588d6d9707288c6a62f34f7d47843aa5bf64328255e20df54bea41479
//! ```
//!
//! # What the table holds, and what it is for
//!
//! One row per term, in the order of the term identifiers: the identifier and the identifiers of
//! its direct `is_a` parents, sorted. A term may have several parents (the ontology allows it),
//! and a term with no `is_a` line has none.
//!
//! The rules that read the table compare two `sboTerm` values a document writes. Rule
//! `groups-20312` is the one today: two `listOfMembers` objects that reference the same object
//! should carry consistent `sboTerm` values, and two values are consistent when their ancestry -
//! each term with itself, following `is_a` in both directions - meets in a term other than the
//! ontology's root (`SBO:0000000`), so that two terms of different branches of the ontology are
//! not consistent while a term and its descendant are. A term the table does not hold is not
//! compared: the crate reports nothing about a value it cannot place in the ontology, which is
//! the crate's rule that an unknown fact is reported nowhere.

/// One term of the ontology: its identifier and its direct parents.
pub(crate) struct SboTerm {
    /// The identifier of the term, as a document writes it (`SBO:0000003`).
    pub(crate) id: &'static str,
    /// The identifiers of the term's direct `is_a` parents, sorted, empty for a term with none.
    pub(crate) parents: &'static [&'static str],
}

/// Every term of the ontology, ordered by identifier.
///
/// The order is what makes [`sbo_term`] a binary search.
pub(crate) static SBO_TERMS: &[SboTerm] = &[
    SboTerm {
        id: "SBO:0000000",
        parents: &[],
    },
    SboTerm {
        id: "SBO:0000001",
        parents: &["SBO:0000064"],
    },
    SboTerm {
        id: "SBO:0000002",
        parents: &["SBO:0000545"],
    },
    SboTerm {
        id: "SBO:0000003",
        parents: &["SBO:0000000"],
    },
    SboTerm {
        id: "SBO:0000004",
        parents: &["SBO:0000000"],
    },
    SboTerm {
        id: "SBO:0000005",
        parents: &["SBO:0000064"],
    },
    SboTerm {
        id: "SBO:0000006",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000007",
        parents: &["SBO:0000235"],
    },
    SboTerm {
        id: "SBO:0000008",
        parents: &["SBO:0000004"],
    },
    SboTerm {
        id: "SBO:0000009",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000010",
        parents: &["SBO:0000003"],
    },
    SboTerm {
        id: "SBO:0000011",
        parents: &["SBO:0000003"],
    },
    SboTerm {
        id: "SBO:0000012",
        parents: &["SBO:0000001"],
    },
    SboTerm {
        id: "SBO:0000013",
        parents: &["SBO:0000459"],
    },
    SboTerm {
        id: "SBO:0000014",
        parents: &["SBO:0000241"],
    },
    SboTerm {
        id: "SBO:0000015",
        parents: &["SBO:0000010"],
    },
    SboTerm {
        id: "SBO:0000016",
        parents: &["SBO:0000009"],
    },
    SboTerm {
        id: "SBO:0000017",
        parents: &["SBO:0000009"],
    },
    SboTerm {
        id: "SBO:0000018",
        parents: &["SBO:0000009"],
    },
    SboTerm {
        id: "SBO:0000019",
        parents: &["SBO:0000003"],
    },
    SboTerm {
        id: "SBO:0000020",
        parents: &["SBO:0000019"],
    },
    SboTerm {
        id: "SBO:0000021",
        parents: &["SBO:0000459"],
    },
    SboTerm {
        id: "SBO:0000022",
        parents: &["SBO:0000016", "SBO:0000153"],
    },
    SboTerm {
        id: "SBO:0000023",
        parents: &["SBO:0000017", "SBO:0000153"],
    },
    SboTerm {
        id: "SBO:0000024",
        parents: &["SBO:0000018", "SBO:0000153"],
    },
    SboTerm {
        id: "SBO:0000025",
        parents: &["SBO:0000035"],
    },
    SboTerm {
        id: "SBO:0000026",
        parents: &["SBO:0000006"],
    },
    SboTerm {
        id: "SBO:0000027",
        parents: &["SBO:0000193"],
    },
    SboTerm {
        id: "SBO:0000028",
        parents: &["SBO:0000150", "SBO:0000326"],
    },
    SboTerm {
        id: "SBO:0000029",
        parents: &["SBO:0000028"],
    },
    SboTerm {
        id: "SBO:0000030",
        parents: &["SBO:0000028"],
    },
    SboTerm {
        id: "SBO:0000031",
        parents: &["SBO:0000028"],
    },
    SboTerm {
        id: "SBO:0000032",
        parents: &["SBO:0000016", "SBO:0000156"],
    },
    SboTerm {
        id: "SBO:0000033",
        parents: &["SBO:0000017", "SBO:0000156"],
    },
    SboTerm {
        id: "SBO:0000034",
        parents: &["SBO:0000018", "SBO:0000156"],
    },
    SboTerm {
        id: "SBO:0000035",
        parents: &["SBO:0000022", "SBO:0000154"],
    },
    SboTerm {
        id: "SBO:0000036",
        parents: &["SBO:0000023", "SBO:0000154"],
    },
    SboTerm {
        id: "SBO:0000037",
        parents: &["SBO:0000024", "SBO:0000154"],
    },
    SboTerm {
        id: "SBO:0000038",
        parents: &["SBO:0000032"],
    },
    SboTerm {
        id: "SBO:0000039",
        parents: &["SBO:0000033"],
    },
    SboTerm {
        id: "SBO:0000040",
        parents: &["SBO:0000034"],
    },
    SboTerm {
        id: "SBO:0000041",
        parents: &["SBO:0000012"],
    },
    SboTerm {
        id: "SBO:0000042",
        parents: &["SBO:0000012"],
    },
    SboTerm {
        id: "SBO:0000043",
        parents: &["SBO:0000041"],
    },
    SboTerm {
        id: "SBO:0000044",
        parents: &["SBO:0000041"],
    },
    SboTerm {
        id: "SBO:0000045",
        parents: &["SBO:0000041"],
    },
    SboTerm {
        id: "SBO:0000046",
        parents: &["SBO:0000009"],
    },
    SboTerm {
        id: "SBO:0000047",
        parents: &["SBO:0000043", "SBO:0000163"],
    },
    SboTerm {
        id: "SBO:0000048",
        parents: &["SBO:0000154", "SBO:0000162"],
    },
    SboTerm {
        id: "SBO:0000049",
        parents: &["SBO:0000044", "SBO:0000163"],
    },
    SboTerm {
        id: "SBO:0000050",
        parents: &["SBO:0000045"],
    },
    SboTerm {
        id: "SBO:0000051",
        parents: &["SBO:0000005"],
    },
    SboTerm {
        id: "SBO:0000052",
        parents: &["SBO:0000050", "SBO:0000163"],
    },
    SboTerm {
        id: "SBO:0000053",
        parents: &["SBO:0000045"],
    },
    SboTerm {
        id: "SBO:0000054",
        parents: &["SBO:0000053", "SBO:0000163"],
    },
    SboTerm {
        id: "SBO:0000055",
        parents: &["SBO:0000041"],
    },
    SboTerm {
        id: "SBO:0000056",
        parents: &["SBO:0000055"],
    },
    SboTerm {
        id: "SBO:0000057",
        parents: &["SBO:0000056", "SBO:0000163"],
    },
    SboTerm {
        id: "SBO:0000058",
        parents: &["SBO:0000055"],
    },
    SboTerm {
        id: "SBO:0000059",
        parents: &["SBO:0000058", "SBO:0000163"],
    },
    SboTerm {
        id: "SBO:0000060",
        parents: &["SBO:0000055"],
    },
    SboTerm {
        id: "SBO:0000061",
        parents: &["SBO:0000060", "SBO:0000163"],
    },
    SboTerm {
        id: "SBO:0000062",
        parents: &["SBO:0000004"],
    },
    SboTerm {
        id: "SBO:0000063",
        parents: &["SBO:0000004"],
    },
    SboTerm {
        id: "SBO:0000064",
        parents: &["SBO:0000000"],
    },
    SboTerm {
        id: "SBO:0000065",
        parents: &["SBO:0000155", "SBO:0000162"],
    },
    SboTerm {
        id: "SBO:0000066",
        parents: &["SBO:0000022", "SBO:0000155"],
    },
    SboTerm {
        id: "SBO:0000067",
        parents: &["SBO:0000023", "SBO:0000155"],
    },
    SboTerm {
        id: "SBO:0000068",
        parents: &["SBO:0000024", "SBO:0000155"],
    },
    SboTerm {
        id: "SBO:0000069",
        parents: &["SBO:0000042"],
    },
    SboTerm {
        id: "SBO:0000070",
        parents: &["SBO:0000069"],
    },
    SboTerm {
        id: "SBO:0000071",
        parents: &["SBO:0000069"],
    },
    SboTerm {
        id: "SBO:0000072",
        parents: &["SBO:0000071"],
    },
    SboTerm {
        id: "SBO:0000073",
        parents: &["SBO:0000071"],
    },
    SboTerm {
        id: "SBO:0000074",
        parents: &["SBO:0000069"],
    },
    SboTerm {
        id: "SBO:0000075",
        parents: &["SBO:0000074"],
    },
    SboTerm {
        id: "SBO:0000076",
        parents: &["SBO:0000074"],
    },
    SboTerm {
        id: "SBO:0000077",
        parents: &["SBO:0000074"],
    },
    SboTerm {
        id: "SBO:0000078",
        parents: &["SBO:0000042"],
    },
    SboTerm {
        id: "SBO:0000079",
        parents: &["SBO:0000078"],
    },
    SboTerm {
        id: "SBO:0000080",
        parents: &["SBO:0000078"],
    },
    SboTerm {
        id: "SBO:0000081",
        parents: &["SBO:0000078"],
    },
    SboTerm {
        id: "SBO:0000082",
        parents: &["SBO:0000081"],
    },
    SboTerm {
        id: "SBO:0000083",
        parents: &["SBO:0000081"],
    },
    SboTerm {
        id: "SBO:0000084",
        parents: &["SBO:0000078"],
    },
    SboTerm {
        id: "SBO:0000085",
        parents: &["SBO:0000084"],
    },
    SboTerm {
        id: "SBO:0000086",
        parents: &["SBO:0000084"],
    },
    SboTerm {
        id: "SBO:0000087",
        parents: &["SBO:0000084"],
    },
    SboTerm {
        id: "SBO:0000088",
        parents: &["SBO:0000042"],
    },
    SboTerm {
        id: "SBO:0000089",
        parents: &["SBO:0000088"],
    },
    SboTerm {
        id: "SBO:0000090",
        parents: &["SBO:0000089"],
    },
    SboTerm {
        id: "SBO:0000091",
        parents: &["SBO:0000089"],
    },
    SboTerm {
        id: "SBO:0000092",
        parents: &["SBO:0000089"],
    },
    SboTerm {
        id: "SBO:0000093",
        parents: &["SBO:0000092"],
    },
    SboTerm {
        id: "SBO:0000094",
        parents: &["SBO:0000092"],
    },
    SboTerm {
        id: "SBO:0000095",
        parents: &["SBO:0000089"],
    },
    SboTerm {
        id: "SBO:0000096",
        parents: &["SBO:0000095"],
    },
    SboTerm {
        id: "SBO:0000097",
        parents: &["SBO:0000095"],
    },
    SboTerm {
        id: "SBO:0000098",
        parents: &["SBO:0000095"],
    },
    SboTerm {
        id: "SBO:0000099",
        parents: &["SBO:0000088"],
    },
    SboTerm {
        id: "SBO:0000100",
        parents: &["SBO:0000099"],
    },
    SboTerm {
        id: "SBO:0000101",
        parents: &["SBO:0000099"],
    },
    SboTerm {
        id: "SBO:0000102",
        parents: &["SBO:0000099"],
    },
    SboTerm {
        id: "SBO:0000103",
        parents: &["SBO:0000102"],
    },
    SboTerm {
        id: "SBO:0000104",
        parents: &["SBO:0000102"],
    },
    SboTerm {
        id: "SBO:0000105",
        parents: &["SBO:0000099"],
    },
    SboTerm {
        id: "SBO:0000106",
        parents: &["SBO:0000105"],
    },
    SboTerm {
        id: "SBO:0000107",
        parents: &["SBO:0000105"],
    },
    SboTerm {
        id: "SBO:0000108",
        parents: &["SBO:0000105"],
    },
    SboTerm {
        id: "SBO:0000109",
        parents: &["SBO:0000042"],
    },
    SboTerm {
        id: "SBO:0000110",
        parents: &["SBO:0000109"],
    },
    SboTerm {
        id: "SBO:0000111",
        parents: &["SBO:0000110"],
    },
    SboTerm {
        id: "SBO:0000112",
        parents: &["SBO:0000110"],
    },
    SboTerm {
        id: "SBO:0000113",
        parents: &["SBO:0000110"],
    },
    SboTerm {
        id: "SBO:0000114",
        parents: &["SBO:0000113"],
    },
    SboTerm {
        id: "SBO:0000115",
        parents: &["SBO:0000113"],
    },
    SboTerm {
        id: "SBO:0000116",
        parents: &["SBO:0000110"],
    },
    SboTerm {
        id: "SBO:0000117",
        parents: &["SBO:0000116"],
    },
    SboTerm {
        id: "SBO:0000118",
        parents: &["SBO:0000116"],
    },
    SboTerm {
        id: "SBO:0000119",
        parents: &["SBO:0000116"],
    },
    SboTerm {
        id: "SBO:0000120",
        parents: &["SBO:0000109"],
    },
    SboTerm {
        id: "SBO:0000121",
        parents: &["SBO:0000120"],
    },
    SboTerm {
        id: "SBO:0000122",
        parents: &["SBO:0000120"],
    },
    SboTerm {
        id: "SBO:0000123",
        parents: &["SBO:0000120"],
    },
    SboTerm {
        id: "SBO:0000124",
        parents: &["SBO:0000123"],
    },
    SboTerm {
        id: "SBO:0000125",
        parents: &["SBO:0000123"],
    },
    SboTerm {
        id: "SBO:0000126",
        parents: &["SBO:0000120"],
    },
    SboTerm {
        id: "SBO:0000127",
        parents: &["SBO:0000126"],
    },
    SboTerm {
        id: "SBO:0000128",
        parents: &["SBO:0000126"],
    },
    SboTerm {
        id: "SBO:0000129",
        parents: &["SBO:0000126"],
    },
    SboTerm {
        id: "SBO:0000130",
        parents: &["SBO:0000109"],
    },
    SboTerm {
        id: "SBO:0000131",
        parents: &["SBO:0000130"],
    },
    SboTerm {
        id: "SBO:0000132",
        parents: &["SBO:0000130"],
    },
    SboTerm {
        id: "SBO:0000133",
        parents: &["SBO:0000130"],
    },
    SboTerm {
        id: "SBO:0000134",
        parents: &["SBO:0000133"],
    },
    SboTerm {
        id: "SBO:0000135",
        parents: &["SBO:0000133"],
    },
    SboTerm {
        id: "SBO:0000136",
        parents: &["SBO:0000130"],
    },
    SboTerm {
        id: "SBO:0000137",
        parents: &["SBO:0000136"],
    },
    SboTerm {
        id: "SBO:0000138",
        parents: &["SBO:0000136"],
    },
    SboTerm {
        id: "SBO:0000139",
        parents: &["SBO:0000136"],
    },
    SboTerm {
        id: "SBO:0000140",
        parents: &["SBO:0000043", "SBO:0000166"],
    },
    SboTerm {
        id: "SBO:0000141",
        parents: &["SBO:0000044", "SBO:0000166"],
    },
    SboTerm {
        id: "SBO:0000142",
        parents: &["SBO:0000050", "SBO:0000166"],
    },
    SboTerm {
        id: "SBO:0000143",
        parents: &["SBO:0000053", "SBO:0000166"],
    },
    SboTerm {
        id: "SBO:0000144",
        parents: &["SBO:0000056", "SBO:0000166"],
    },
    SboTerm {
        id: "SBO:0000145",
        parents: &["SBO:0000058", "SBO:0000166"],
    },
    SboTerm {
        id: "SBO:0000146",
        parents: &["SBO:0000060", "SBO:0000166"],
    },
    SboTerm {
        id: "SBO:0000147",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000148",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000149",
        parents: &["SBO:0000157"],
    },
    SboTerm {
        id: "SBO:0000150",
        parents: &["SBO:0000268"],
    },
    SboTerm {
        id: "SBO:0000151",
        parents: &["SBO:0000150"],
    },
    SboTerm {
        id: "SBO:0000152",
        parents: &["SBO:0000150"],
    },
    SboTerm {
        id: "SBO:0000153",
        parents: &["SBO:0000009"],
    },
    SboTerm {
        id: "SBO:0000154",
        parents: &["SBO:0000153"],
    },
    SboTerm {
        id: "SBO:0000155",
        parents: &["SBO:0000153"],
    },
    SboTerm {
        id: "SBO:0000156",
        parents: &["SBO:0000009"],
    },
    SboTerm {
        id: "SBO:0000157",
        parents: &["SBO:0000188"],
    },
    SboTerm {
        id: "SBO:0000158",
        parents: &["SBO:0000382"],
    },
    SboTerm {
        id: "SBO:0000159",
        parents: &["SBO:0000009"],
    },
    SboTerm {
        id: "SBO:0000160",
        parents: &["SBO:0000153", "SBO:0000159"],
    },
    SboTerm {
        id: "SBO:0000161",
        parents: &["SBO:0000156", "SBO:0000159"],
    },
    SboTerm {
        id: "SBO:0000162",
        parents: &["SBO:0000046", "SBO:0000153"],
    },
    SboTerm {
        id: "SBO:0000163",
        parents: &["SBO:0000041"],
    },
    SboTerm {
        id: "SBO:0000164",
        parents: &["SBO:0000005"],
    },
    SboTerm {
        id: "SBO:0000165",
        parents: &["SBO:0000005"],
    },
    SboTerm {
        id: "SBO:0000166",
        parents: &["SBO:0000041"],
    },
    SboTerm {
        id: "SBO:0000167",
        parents: &["SBO:0000375"],
    },
    SboTerm {
        id: "SBO:0000168",
        parents: &["SBO:0000374"],
    },
    SboTerm {
        id: "SBO:0000169",
        parents: &["SBO:0000168"],
    },
    SboTerm {
        id: "SBO:0000170",
        parents: &["SBO:0000168"],
    },
    SboTerm {
        id: "SBO:0000171",
        parents: &["SBO:0000170"],
    },
    SboTerm {
        id: "SBO:0000172",
        parents: &["SBO:0000170"],
    },
    SboTerm {
        id: "SBO:0000173",
        parents: &["SBO:0000237"],
    },
    SboTerm {
        id: "SBO:0000174",
        parents: &["SBO:0000237"],
    },
    SboTerm {
        id: "SBO:0000175",
        parents: &["SBO:0000237"],
    },
    SboTerm {
        id: "SBO:0000176",
        parents: &["SBO:0000167"],
    },
    SboTerm {
        id: "SBO:0000177",
        parents: &["SBO:0000176"],
    },
    SboTerm {
        id: "SBO:0000178",
        parents: &["SBO:0000182"],
    },
    SboTerm {
        id: "SBO:0000179",
        parents: &["SBO:0000176"],
    },
    SboTerm {
        id: "SBO:0000180",
        parents: &["SBO:0000176"],
    },
    SboTerm {
        id: "SBO:0000181",
        parents: &["SBO:0000176"],
    },
    SboTerm {
        id: "SBO:0000182",
        parents: &["SBO:0000176"],
    },
    SboTerm {
        id: "SBO:0000183",
        parents: &["SBO:0000205"],
    },
    SboTerm {
        id: "SBO:0000184",
        parents: &["SBO:0000205"],
    },
    SboTerm {
        id: "SBO:0000185",
        parents: &["SBO:0000167"],
    },
    SboTerm {
        id: "SBO:0000186",
        parents: &["SBO:0000046"],
    },
    SboTerm {
        id: "SBO:0000187",
        parents: &["SBO:0000005"],
    },
    SboTerm {
        id: "SBO:0000188",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000189",
        parents: &["SBO:0000188"],
    },
    SboTerm {
        id: "SBO:0000190",
        parents: &["SBO:0000382"],
    },
    SboTerm {
        id: "SBO:0000191",
        parents: &["SBO:0000193"],
    },
    SboTerm {
        id: "SBO:0000192",
        parents: &["SBO:0000001"],
    },
    SboTerm {
        id: "SBO:0000193",
        parents: &["SBO:0000308"],
    },
    SboTerm {
        id: "SBO:0000194",
        parents: &["SBO:0000193"],
    },
    SboTerm {
        id: "SBO:0000195",
        parents: &["SBO:0000192"],
    },
    SboTerm {
        id: "SBO:0000196",
        parents: &["SBO:0000226"],
    },
    SboTerm {
        id: "SBO:0000197",
        parents: &["SBO:0000196"],
    },
    SboTerm {
        id: "SBO:0000198",
        parents: &["SBO:0000192"],
    },
    SboTerm {
        id: "SBO:0000199",
        parents: &["SBO:0000028"],
    },
    SboTerm {
        id: "SBO:0000200",
        parents: &["SBO:0000176"],
    },
    SboTerm {
        id: "SBO:0000201",
        parents: &["SBO:0000200"],
    },
    SboTerm {
        id: "SBO:0000202",
        parents: &["SBO:0000200"],
    },
    SboTerm {
        id: "SBO:0000203",
        parents: &["SBO:0000232"],
    },
    SboTerm {
        id: "SBO:0000204",
        parents: &["SBO:0000205"],
    },
    SboTerm {
        id: "SBO:0000205",
        parents: &["SBO:0000375"],
    },
    SboTerm {
        id: "SBO:0000206",
        parents: &["SBO:0000020"],
    },
    SboTerm {
        id: "SBO:0000207",
        parents: &["SBO:0000020"],
    },
    SboTerm {
        id: "SBO:0000208",
        parents: &["SBO:0000176"],
    },
    SboTerm {
        id: "SBO:0000209",
        parents: &["SBO:0000176"],
    },
    SboTerm {
        id: "SBO:0000210",
        parents: &["SBO:0000182"],
    },
    SboTerm {
        id: "SBO:0000211",
        parents: &["SBO:0000182"],
    },
    SboTerm {
        id: "SBO:0000212",
        parents: &["SBO:0000208", "SBO:0000210"],
    },
    SboTerm {
        id: "SBO:0000213",
        parents: &["SBO:0000208", "SBO:0000211"],
    },
    SboTerm {
        id: "SBO:0000214",
        parents: &["SBO:0000210"],
    },
    SboTerm {
        id: "SBO:0000215",
        parents: &["SBO:0000210"],
    },
    SboTerm {
        id: "SBO:0000216",
        parents: &["SBO:0000210"],
    },
    SboTerm {
        id: "SBO:0000217",
        parents: &["SBO:0000210"],
    },
    SboTerm {
        id: "SBO:0000218",
        parents: &["SBO:0000210"],
    },
    SboTerm {
        id: "SBO:0000219",
        parents: &["SBO:0000210"],
    },
    SboTerm {
        id: "SBO:0000220",
        parents: &["SBO:0000210"],
    },
    SboTerm {
        id: "SBO:0000221",
        parents: &["SBO:0000210"],
    },
    SboTerm {
        id: "SBO:0000222",
        parents: &["SBO:0000221"],
    },
    SboTerm {
        id: "SBO:0000223",
        parents: &["SBO:0000221"],
    },
    SboTerm {
        id: "SBO:0000224",
        parents: &["SBO:0000210"],
    },
    SboTerm {
        id: "SBO:0000225",
        parents: &["SBO:0000346"],
    },
    SboTerm {
        id: "SBO:0000226",
        parents: &["SBO:0000360"],
    },
    SboTerm {
        id: "SBO:0000227",
        parents: &["SBO:0000226"],
    },
    SboTerm {
        id: "SBO:0000228",
        parents: &["SBO:0000227"],
    },
    SboTerm {
        id: "SBO:0000229",
        parents: &["SBO:0000227"],
    },
    SboTerm {
        id: "SBO:0000230",
        parents: &["SBO:0000227"],
    },
    SboTerm {
        id: "SBO:0000231",
        parents: &["SBO:0000000"],
    },
    SboTerm {
        id: "SBO:0000232",
        parents: &["SBO:0000231"],
    },
    SboTerm {
        id: "SBO:0000233",
        parents: &["SBO:0000210"],
    },
    SboTerm {
        id: "SBO:0000234",
        parents: &["SBO:0000004"],
    },
    SboTerm {
        id: "SBO:0000235",
        parents: &["SBO:0000000"],
    },
    SboTerm {
        id: "SBO:0000236",
        parents: &["SBO:0000000"],
    },
    SboTerm {
        id: "SBO:0000237",
        parents: &["SBO:0000374"],
    },
    SboTerm {
        id: "SBO:0000238",
        parents: &["SBO:0000237"],
    },
    SboTerm {
        id: "SBO:0000239",
        parents: &["SBO:0000168"],
    },
    SboTerm {
        id: "SBO:0000240",
        parents: &["SBO:0000236"],
    },
    SboTerm {
        id: "SBO:0000241",
        parents: &["SBO:0000236"],
    },
    SboTerm {
        id: "SBO:0000242",
        parents: &["SBO:0000241"],
    },
    SboTerm {
        id: "SBO:0000243",
        parents: &["SBO:0000240", "SBO:0000404"],
    },
    SboTerm {
        id: "SBO:0000244",
        parents: &["SBO:0000241"],
    },
    SboTerm {
        id: "SBO:0000245",
        parents: &["SBO:0000240"],
    },
    SboTerm {
        id: "SBO:0000246",
        parents: &["SBO:0000245"],
    },
    SboTerm {
        id: "SBO:0000247",
        parents: &["SBO:0000240"],
    },
    SboTerm {
        id: "SBO:0000248",
        parents: &["SBO:0000245"],
    },
    SboTerm {
        id: "SBO:0000249",
        parents: &["SBO:0000248"],
    },
    SboTerm {
        id: "SBO:0000250",
        parents: &["SBO:0000246"],
    },
    SboTerm {
        id: "SBO:0000251",
        parents: &["SBO:0000246"],
    },
    SboTerm {
        id: "SBO:0000252",
        parents: &["SBO:0000246"],
    },
    SboTerm {
        id: "SBO:0000253",
        parents: &["SBO:0000240"],
    },
    SboTerm {
        id: "SBO:0000254",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000255",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000256",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000257",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000258",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000259",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000260",
        parents: &["SBO:0000267", "SBO:0000270"],
    },
    SboTerm {
        id: "SBO:0000261",
        parents: &["SBO:0000282"],
    },
    SboTerm {
        id: "SBO:0000262",
        parents: &["SBO:0000458"],
    },
    SboTerm {
        id: "SBO:0000263",
        parents: &["SBO:0000308"],
    },
    SboTerm {
        id: "SBO:0000264",
        parents: &["SBO:0000263"],
    },
    SboTerm {
        id: "SBO:0000265",
        parents: &["SBO:0000275"],
    },
    SboTerm {
        id: "SBO:0000266",
        parents: &["SBO:0000442"],
    },
    SboTerm {
        id: "SBO:0000267",
        parents: &["SBO:0000273"],
    },
    SboTerm {
        id: "SBO:0000268",
        parents: &["SBO:0000001"],
    },
    SboTerm {
        id: "SBO:0000269",
        parents: &["SBO:0000268"],
    },
    SboTerm {
        id: "SBO:0000270",
        parents: &["SBO:0000430"],
    },
    SboTerm {
        id: "SBO:0000271",
        parents: &["SBO:0000270"],
    },
    SboTerm {
        id: "SBO:0000272",
        parents: &["SBO:0000188"],
    },
    SboTerm {
        id: "SBO:0000273",
        parents: &["SBO:0000430"],
    },
    SboTerm {
        id: "SBO:0000274",
        parents: &["SBO:0000273", "SBO:0000379"],
    },
    SboTerm {
        id: "SBO:0000275",
        parents: &["SBO:0000430"],
    },
    SboTerm {
        id: "SBO:0000276",
        parents: &["SBO:0000275"],
    },
    SboTerm {
        id: "SBO:0000277",
        parents: &["SBO:0000276"],
    },
    SboTerm {
        id: "SBO:0000278",
        parents: &["SBO:0000404"],
    },
    SboTerm {
        id: "SBO:0000279",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000280",
        parents: &["SBO:0000241"],
    },
    SboTerm {
        id: "SBO:0000281",
        parents: &["SBO:0000193"],
    },
    SboTerm {
        id: "SBO:0000282",
        parents: &["SBO:0000281", "SBO:0000309"],
    },
    SboTerm {
        id: "SBO:0000283",
        parents: &["SBO:0000282", "SBO:0000310"],
    },
    SboTerm {
        id: "SBO:0000284",
        parents: &["SBO:0000241"],
    },
    SboTerm {
        id: "SBO:0000285",
        parents: &["SBO:0000240"],
    },
    SboTerm {
        id: "SBO:0000286",
        parents: &["SBO:0000253"],
    },
    SboTerm {
        id: "SBO:0000287",
        parents: &["SBO:0000193"],
    },
    SboTerm {
        id: "SBO:0000288",
        parents: &["SBO:0000193"],
    },
    SboTerm {
        id: "SBO:0000289",
        parents: &["SBO:0000003"],
    },
    SboTerm {
        id: "SBO:0000290",
        parents: &["SBO:0000240"],
    },
    SboTerm {
        id: "SBO:0000291",
        parents: &["SBO:0000240"],
    },
    SboTerm {
        id: "SBO:0000292",
        parents: &["SBO:0000062"],
    },
    SboTerm {
        id: "SBO:0000293",
        parents: &["SBO:0000062"],
    },
    SboTerm {
        id: "SBO:0000294",
        parents: &["SBO:0000063"],
    },
    SboTerm {
        id: "SBO:0000295",
        parents: &["SBO:0000063"],
    },
    SboTerm {
        id: "SBO:0000296",
        parents: &["SBO:0000253"],
    },
    SboTerm {
        id: "SBO:0000297",
        parents: &["SBO:0000296"],
    },
    SboTerm {
        id: "SBO:0000298",
        parents: &["SBO:0000241"],
    },
    SboTerm {
        id: "SBO:0000299",
        parents: &["SBO:0000241"],
    },
    SboTerm {
        id: "SBO:0000300",
        parents: &["SBO:0000006"],
    },
    SboTerm {
        id: "SBO:0000301",
        parents: &["SBO:0000035"],
    },
    SboTerm {
        id: "SBO:0000302",
        parents: &["SBO:0000036"],
    },
    SboTerm {
        id: "SBO:0000303",
        parents: &["SBO:0000308"],
    },
    SboTerm {
        id: "SBO:0000304",
        parents: &["SBO:0000303"],
    },
    SboTerm {
        id: "SBO:0000305",
        parents: &["SBO:0000303"],
    },
    SboTerm {
        id: "SBO:0000306",
        parents: &["SBO:0000303", "SBO:0000309"],
    },
    SboTerm {
        id: "SBO:0000307",
        parents: &["SBO:0000306", "SBO:0000310"],
    },
    SboTerm {
        id: "SBO:0000308",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000309",
        parents: &["SBO:0000308"],
    },
    SboTerm {
        id: "SBO:0000310",
        parents: &["SBO:0000309"],
    },
    SboTerm {
        id: "SBO:0000311",
        parents: &["SBO:0000278"],
    },
    SboTerm {
        id: "SBO:0000312",
        parents: &["SBO:0000278"],
    },
    SboTerm {
        id: "SBO:0000313",
        parents: &["SBO:0000334"],
    },
    SboTerm {
        id: "SBO:0000314",
        parents: &["SBO:0000334"],
    },
    SboTerm {
        id: "SBO:0000315",
        parents: &["SBO:0000241"],
    },
    SboTerm {
        id: "SBO:0000316",
        parents: &["SBO:0000334"],
    },
    SboTerm {
        id: "SBO:0000317",
        parents: &["SBO:0000241"],
    },
    SboTerm {
        id: "SBO:0000318",
        parents: &["SBO:0000334"],
    },
    SboTerm {
        id: "SBO:0000319",
        parents: &["SBO:0000334"],
    },
    SboTerm {
        id: "SBO:0000320",
        parents: &["SBO:0000025"],
    },
    SboTerm {
        id: "SBO:0000321",
        parents: &["SBO:0000025"],
    },
    SboTerm {
        id: "SBO:0000322",
        parents: &["SBO:0000027"],
    },
    SboTerm {
        id: "SBO:0000323",
        parents: &["SBO:0000027"],
    },
    SboTerm {
        id: "SBO:0000324",
        parents: &["SBO:0000186", "SBO:0000350"],
    },
    SboTerm {
        id: "SBO:0000325",
        parents: &["SBO:0000186", "SBO:0000353"],
    },
    SboTerm {
        id: "SBO:0000326",
        parents: &["SBO:0000269"],
    },
    SboTerm {
        id: "SBO:0000327",
        parents: &["SBO:0000247"],
    },
    SboTerm {
        id: "SBO:0000328",
        parents: &["SBO:0000247"],
    },
    SboTerm {
        id: "SBO:0000329",
        parents: &["SBO:0000404"],
    },
    SboTerm {
        id: "SBO:0000330",
        parents: &["SBO:0000211"],
    },
    SboTerm {
        id: "SBO:0000331",
        parents: &["SBO:0000009", "SBO:0000346"],
    },
    SboTerm {
        id: "SBO:0000332",
        parents: &["SBO:0000331"],
    },
    SboTerm {
        id: "SBO:0000333",
        parents: &["SBO:0000049"],
    },
    SboTerm {
        id: "SBO:0000334",
        parents: &["SBO:0000404"],
    },
    SboTerm {
        id: "SBO:0000335",
        parents: &["SBO:0000354"],
    },
    SboTerm {
        id: "SBO:0000336",
        parents: &["SBO:0000010"],
    },
    SboTerm {
        id: "SBO:0000337",
        parents: &["SBO:0000281"],
    },
    SboTerm {
        id: "SBO:0000338",
        parents: &["SBO:0000035", "SBO:0000038"],
    },
    SboTerm {
        id: "SBO:0000339",
        parents: &["SBO:0000036", "SBO:0000341"],
    },
    SboTerm {
        id: "SBO:0000340",
        parents: &["SBO:0000037", "SBO:0000341"],
    },
    SboTerm {
        id: "SBO:0000341",
        parents: &["SBO:0000154"],
    },
    SboTerm {
        id: "SBO:0000342",
        parents: &["SBO:0000375"],
    },
    SboTerm {
        id: "SBO:0000343",
        parents: &["SBO:0000342"],
    },
    SboTerm {
        id: "SBO:0000344",
        parents: &["SBO:0000342"],
    },
    SboTerm {
        id: "SBO:0000345",
        parents: &["SBO:0000255"],
    },
    SboTerm {
        id: "SBO:0000346",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000347",
        parents: &["SBO:0000346"],
    },
    SboTerm {
        id: "SBO:0000348",
        parents: &["SBO:0000009", "SBO:0000346"],
    },
    SboTerm {
        id: "SBO:0000349",
        parents: &["SBO:0000035"],
    },
    SboTerm {
        id: "SBO:0000350",
        parents: &["SBO:0000048"],
    },
    SboTerm {
        id: "SBO:0000352",
        parents: &["SBO:0000046", "SBO:0000156"],
    },
    SboTerm {
        id: "SBO:0000353",
        parents: &["SBO:0000352"],
    },
    SboTerm {
        id: "SBO:0000354",
        parents: &["SBO:0000240"],
    },
    SboTerm {
        id: "SBO:0000355",
        parents: &["SBO:0000064"],
    },
    SboTerm {
        id: "SBO:0000356",
        parents: &["SBO:0000035"],
    },
    SboTerm {
        id: "SBO:0000357",
        parents: &["SBO:0000375"],
    },
    SboTerm {
        id: "SBO:0000358",
        parents: &["SBO:0000375"],
    },
    SboTerm {
        id: "SBO:0000359",
        parents: &["SBO:0000355"],
    },
    SboTerm {
        id: "SBO:0000360",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000361",
        parents: &["SBO:0000360"],
    },
    SboTerm {
        id: "SBO:0000362",
        parents: &["SBO:0000359"],
    },
    SboTerm {
        id: "SBO:0000363",
        parents: &["SBO:0000282"],
    },
    SboTerm {
        id: "SBO:0000364",
        parents: &["SBO:0000188"],
    },
    SboTerm {
        id: "SBO:0000365",
        parents: &["SBO:0000154", "SBO:0000160"],
    },
    SboTerm {
        id: "SBO:0000366",
        parents: &["SBO:0000155", "SBO:0000160"],
    },
    SboTerm {
        id: "SBO:0000367",
        parents: &["SBO:0000161"],
    },
    SboTerm {
        id: "SBO:0000368",
        parents: &["SBO:0000161"],
    },
    SboTerm {
        id: "SBO:0000369",
        parents: &["SBO:0000354"],
    },
    SboTerm {
        id: "SBO:0000370",
        parents: &["SBO:0000027"],
    },
    SboTerm {
        id: "SBO:0000371",
        parents: &["SBO:0000370"],
    },
    SboTerm {
        id: "SBO:0000372",
        parents: &["SBO:0000370"],
    },
    SboTerm {
        id: "SBO:0000373",
        parents: &["SBO:0000027"],
    },
    SboTerm {
        id: "SBO:0000374",
        parents: &["SBO:0000231"],
    },
    SboTerm {
        id: "SBO:0000375",
        parents: &["SBO:0000231"],
    },
    SboTerm {
        id: "SBO:0000376",
        parents: &["SBO:0000178"],
    },
    SboTerm {
        id: "SBO:0000377",
        parents: &["SBO:0000176"],
    },
    SboTerm {
        id: "SBO:0000378",
        parents: &["SBO:0000270"],
    },
    SboTerm {
        id: "SBO:0000379",
        parents: &["SBO:0000430"],
    },
    SboTerm {
        id: "SBO:0000380",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000381",
        parents: &["SBO:0000380"],
    },
    SboTerm {
        id: "SBO:0000382",
        parents: &["SBO:0000380"],
    },
    SboTerm {
        id: "SBO:0000383",
        parents: &["SBO:0000381"],
    },
    SboTerm {
        id: "SBO:0000384",
        parents: &["SBO:0000381"],
    },
    SboTerm {
        id: "SBO:0000385",
        parents: &["SBO:0000381"],
    },
    SboTerm {
        id: "SBO:0000386",
        parents: &["SBO:0000378"],
    },
    SboTerm {
        id: "SBO:0000387",
        parents: &["SBO:0000270"],
    },
    SboTerm {
        id: "SBO:0000388",
        parents: &["SBO:0000378"],
    },
    SboTerm {
        id: "SBO:0000389",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000390",
        parents: &["SBO:0000389"],
    },
    SboTerm {
        id: "SBO:0000391",
        parents: &["SBO:0000064"],
    },
    SboTerm {
        id: "SBO:0000392",
        parents: &["SBO:0000374"],
    },
    SboTerm {
        id: "SBO:0000393",
        parents: &["SBO:0000168"],
    },
    SboTerm {
        id: "SBO:0000394",
        parents: &["SBO:0000168"],
    },
    SboTerm {
        id: "SBO:0000395",
        parents: &["SBO:0000375"],
    },
    SboTerm {
        id: "SBO:0000396",
        parents: &["SBO:0000375"],
    },
    SboTerm {
        id: "SBO:0000397",
        parents: &["SBO:0000375"],
    },
    SboTerm {
        id: "SBO:0000398",
        parents: &["SBO:0000374"],
    },
    SboTerm {
        id: "SBO:0000399",
        parents: &["SBO:0000211"],
    },
    SboTerm {
        id: "SBO:0000400",
        parents: &["SBO:0000211"],
    },
    SboTerm {
        id: "SBO:0000401",
        parents: &["SBO:0000211"],
    },
    SboTerm {
        id: "SBO:0000402",
        parents: &["SBO:0000182"],
    },
    SboTerm {
        id: "SBO:0000403",
        parents: &["SBO:0000402"],
    },
    SboTerm {
        id: "SBO:0000404",
        parents: &["SBO:0000241"],
    },
    SboTerm {
        id: "SBO:0000405",
        parents: &["SBO:0000240"],
    },
    SboTerm {
        id: "SBO:0000406",
        parents: &["SBO:0000240"],
    },
    SboTerm {
        id: "SBO:0000407",
        parents: &["SBO:0000169"],
    },
    SboTerm {
        id: "SBO:0000408",
        parents: &["SBO:0000003"],
    },
    SboTerm {
        id: "SBO:0000409",
        parents: &["SBO:0000236"],
    },
    SboTerm {
        id: "SBO:0000410",
        parents: &["SBO:0000290"],
    },
    SboTerm {
        id: "SBO:0000411",
        parents: &["SBO:0000170"],
    },
    SboTerm {
        id: "SBO:0000412",
        parents: &["SBO:0000231"],
    },
    SboTerm {
        id: "SBO:0000413",
        parents: &["SBO:0000374"],
    },
    SboTerm {
        id: "SBO:0000414",
        parents: &["SBO:0000413"],
    },
    SboTerm {
        id: "SBO:0000415",
        parents: &["SBO:0000413"],
    },
    SboTerm {
        id: "SBO:0000416",
        parents: &["SBO:0000390"],
    },
    SboTerm {
        id: "SBO:0000417",
        parents: &["SBO:0000390"],
    },
    SboTerm {
        id: "SBO:0000418",
        parents: &["SBO:0000286"],
    },
    SboTerm {
        id: "SBO:0000419",
        parents: &["SBO:0000286"],
    },
    SboTerm {
        id: "SBO:0000420",
        parents: &["SBO:0000286", "SBO:0000296"],
    },
    SboTerm {
        id: "SBO:0000421",
        parents: &["SBO:0000286"],
    },
    SboTerm {
        id: "SBO:0000422",
        parents: &["SBO:0000261"],
    },
    SboTerm {
        id: "SBO:0000423",
        parents: &["SBO:0000194"],
    },
    SboTerm {
        id: "SBO:0000424",
        parents: &["SBO:0000194"],
    },
    SboTerm {
        id: "SBO:0000425",
        parents: &["SBO:0000268"],
    },
    SboTerm {
        id: "SBO:0000426",
        parents: &["SBO:0000425"],
    },
    SboTerm {
        id: "SBO:0000427",
        parents: &["SBO:0000426"],
    },
    SboTerm {
        id: "SBO:0000428",
        parents: &["SBO:0000426"],
    },
    SboTerm {
        id: "SBO:0000429",
        parents: &["SBO:0000268"],
    },
    SboTerm {
        id: "SBO:0000430",
        parents: &["SBO:0000269"],
    },
    SboTerm {
        id: "SBO:0000431",
        parents: &["SBO:0000425"],
    },
    SboTerm {
        id: "SBO:0000432",
        parents: &["SBO:0000429"],
    },
    SboTerm {
        id: "SBO:0000433",
        parents: &["SBO:0000429"],
    },
    SboTerm {
        id: "SBO:0000434",
        parents: &["SBO:0000429"],
    },
    SboTerm {
        id: "SBO:0000435",
        parents: &["SBO:0000429"],
    },
    SboTerm {
        id: "SBO:0000436",
        parents: &["SBO:0000429"],
    },
    SboTerm {
        id: "SBO:0000437",
        parents: &["SBO:0000326"],
    },
    SboTerm {
        id: "SBO:0000438",
        parents: &["SBO:0000326"],
    },
    SboTerm {
        id: "SBO:0000439",
        parents: &["SBO:0000326"],
    },
    SboTerm {
        id: "SBO:0000440",
        parents: &["SBO:0000430"],
    },
    SboTerm {
        id: "SBO:0000441",
        parents: &["SBO:0000275"],
    },
    SboTerm {
        id: "SBO:0000442",
        parents: &["SBO:0000265"],
    },
    SboTerm {
        id: "SBO:0000443",
        parents: &["SBO:0000430"],
    },
    SboTerm {
        id: "SBO:0000444",
        parents: &["SBO:0000443"],
    },
    SboTerm {
        id: "SBO:0000445",
        parents: &["SBO:0000444"],
    },
    SboTerm {
        id: "SBO:0000446",
        parents: &["SBO:0000444"],
    },
    SboTerm {
        id: "SBO:0000447",
        parents: &["SBO:0000444"],
    },
    SboTerm {
        id: "SBO:0000448",
        parents: &["SBO:0000444"],
    },
    SboTerm {
        id: "SBO:0000449",
        parents: &["SBO:0000447"],
    },
    SboTerm {
        id: "SBO:0000450",
        parents: &["SBO:0000448"],
    },
    SboTerm {
        id: "SBO:0000451",
        parents: &["SBO:0000430"],
    },
    SboTerm {
        id: "SBO:0000452",
        parents: &["SBO:0000451"],
    },
    SboTerm {
        id: "SBO:0000453",
        parents: &["SBO:0000451"],
    },
    SboTerm {
        id: "SBO:0000454",
        parents: &["SBO:0000430"],
    },
    SboTerm {
        id: "SBO:0000455",
        parents: &["SBO:0000454"],
    },
    SboTerm {
        id: "SBO:0000456",
        parents: &["SBO:0000430"],
    },
    SboTerm {
        id: "SBO:0000457",
        parents: &["SBO:0000456"],
    },
    SboTerm {
        id: "SBO:0000458",
        parents: &["SBO:0000430"],
    },
    SboTerm {
        id: "SBO:0000459",
        parents: &["SBO:0000019"],
    },
    SboTerm {
        id: "SBO:0000460",
        parents: &["SBO:0000013"],
    },
    SboTerm {
        id: "SBO:0000461",
        parents: &["SBO:0000459"],
    },
    SboTerm {
        id: "SBO:0000462",
        parents: &["SBO:0000459"],
    },
    SboTerm {
        id: "SBO:0000463",
        parents: &["SBO:0000303"],
    },
    SboTerm {
        id: "SBO:0000464",
        parents: &["SBO:0000375"],
    },
    SboTerm {
        id: "SBO:0000465",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000466",
        parents: &["SBO:0000465"],
    },
    SboTerm {
        id: "SBO:0000467",
        parents: &["SBO:0000465"],
    },
    SboTerm {
        id: "SBO:0000468",
        parents: &["SBO:0000465"],
    },
    SboTerm {
        id: "SBO:0000469",
        parents: &["SBO:0000413"],
    },
    SboTerm {
        id: "SBO:0000470",
        parents: &["SBO:0000540"],
    },
    SboTerm {
        id: "SBO:0000471",
        parents: &["SBO:0000196"],
    },
    SboTerm {
        id: "SBO:0000472",
        parents: &["SBO:0000196"],
    },
    SboTerm {
        id: "SBO:0000473",
        parents: &["SBO:0000552"],
    },
    SboTerm {
        id: "SBO:0000474",
        parents: &["SBO:0000064"],
    },
    SboTerm {
        id: "SBO:0000475",
        parents: &["SBO:0000474"],
    },
    SboTerm {
        id: "SBO:0000476",
        parents: &["SBO:0000347"],
    },
    SboTerm {
        id: "SBO:0000477",
        parents: &["SBO:0000346"],
    },
    SboTerm {
        id: "SBO:0000478",
        parents: &["SBO:0000193"],
    },
    SboTerm {
        id: "SBO:0000479",
        parents: &["SBO:0000478"],
    },
    SboTerm {
        id: "SBO:0000480",
        parents: &["SBO:0000478"],
    },
    SboTerm {
        id: "SBO:0000481",
        parents: &["SBO:0000380"],
    },
    SboTerm {
        id: "SBO:0000482",
        parents: &["SBO:0000009"],
    },
    SboTerm {
        id: "SBO:0000483",
        parents: &["SBO:0000482"],
    },
    SboTerm {
        id: "SBO:0000484",
        parents: &["SBO:0000482"],
    },
    SboTerm {
        id: "SBO:0000485",
        parents: &["SBO:0000046"],
    },
    SboTerm {
        id: "SBO:0000486",
        parents: &["SBO:0000381"],
    },
    SboTerm {
        id: "SBO:0000487",
        parents: &["SBO:0000474"],
    },
    SboTerm {
        id: "SBO:0000488",
        parents: &["SBO:0000487"],
    },
    SboTerm {
        id: "SBO:0000489",
        parents: &["SBO:0000487"],
    },
    SboTerm {
        id: "SBO:0000490",
        parents: &["SBO:0000188"],
    },
    SboTerm {
        id: "SBO:0000491",
        parents: &["SBO:0000009"],
    },
    SboTerm {
        id: "SBO:0000492",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000493",
        parents: &["SBO:0000241"],
    },
    SboTerm {
        id: "SBO:0000494",
        parents: &["SBO:0000493"],
    },
    SboTerm {
        id: "SBO:0000495",
        parents: &["SBO:0000493"],
    },
    SboTerm {
        id: "SBO:0000496",
        parents: &["SBO:0000493"],
    },
    SboTerm {
        id: "SBO:0000497",
        parents: &["SBO:0000389"],
    },
    SboTerm {
        id: "SBO:0000498",
        parents: &["SBO:0000381"],
    },
    SboTerm {
        id: "SBO:0000499",
        parents: &["SBO:0000231"],
    },
    SboTerm {
        id: "SBO:0000500",
        parents: &["SBO:0000343"],
    },
    SboTerm {
        id: "SBO:0000501",
        parents: &["SBO:0000343"],
    },
    SboTerm {
        id: "SBO:0000502",
        parents: &["SBO:0000343"],
    },
    SboTerm {
        id: "SBO:0000503",
        parents: &["SBO:0000361"],
    },
    SboTerm {
        id: "SBO:0000504",
        parents: &["SBO:0000361"],
    },
    SboTerm {
        id: "SBO:0000505",
        parents: &["SBO:0000518"],
    },
    SboTerm {
        id: "SBO:0000506",
        parents: &["SBO:0000504"],
    },
    SboTerm {
        id: "SBO:0000507",
        parents: &["SBO:0000517"],
    },
    SboTerm {
        id: "SBO:0000508",
        parents: &["SBO:0000503"],
    },
    SboTerm {
        id: "SBO:0000509",
        parents: &["SBO:0000196"],
    },
    SboTerm {
        id: "SBO:0000510",
        parents: &["SBO:0000504"],
    },
    SboTerm {
        id: "SBO:0000511",
        parents: &["SBO:0000503"],
    },
    SboTerm {
        id: "SBO:0000512",
        parents: &["SBO:0000196"],
    },
    SboTerm {
        id: "SBO:0000513",
        parents: &["SBO:0000504"],
    },
    SboTerm {
        id: "SBO:0000514",
        parents: &["SBO:0000508"],
    },
    SboTerm {
        id: "SBO:0000515",
        parents: &["SBO:0000509"],
    },
    SboTerm {
        id: "SBO:0000516",
        parents: &["SBO:0000510"],
    },
    SboTerm {
        id: "SBO:0000517",
        parents: &["SBO:0000503"],
    },
    SboTerm {
        id: "SBO:0000518",
        parents: &["SBO:0000196"],
    },
    SboTerm {
        id: "SBO:0000519",
        parents: &["SBO:0000504"],
    },
    SboTerm {
        id: "SBO:0000520",
        parents: &["SBO:0000517"],
    },
    SboTerm {
        id: "SBO:0000521",
        parents: &["SBO:0000518"],
    },
    SboTerm {
        id: "SBO:0000522",
        parents: &["SBO:0000519"],
    },
    SboTerm {
        id: "SBO:0000523",
        parents: &["SBO:0000517"],
    },
    SboTerm {
        id: "SBO:0000524",
        parents: &["SBO:0000518"],
    },
    SboTerm {
        id: "SBO:0000525",
        parents: &["SBO:0000519"],
    },
    SboTerm {
        id: "SBO:0000526",
        parents: &["SBO:0000344"],
    },
    SboTerm {
        id: "SBO:0000527",
        parents: &["SBO:0000001"],
    },
    SboTerm {
        id: "SBO:0000528",
        parents: &["SBO:0000527"],
    },
    SboTerm {
        id: "SBO:0000529",
        parents: &["SBO:0000527"],
    },
    SboTerm {
        id: "SBO:0000530",
        parents: &["SBO:0000527"],
    },
    SboTerm {
        id: "SBO:0000531",
        parents: &["SBO:0000527"],
    },
    SboTerm {
        id: "SBO:0000532",
        parents: &["SBO:0000527"],
    },
    SboTerm {
        id: "SBO:0000533",
        parents: &["SBO:0000461"],
    },
    SboTerm {
        id: "SBO:0000534",
        parents: &["SBO:0000461"],
    },
    SboTerm {
        id: "SBO:0000535",
        parents: &["SBO:0000461"],
    },
    SboTerm {
        id: "SBO:0000536",
        parents: &["SBO:0000207"],
    },
    SboTerm {
        id: "SBO:0000537",
        parents: &["SBO:0000207"],
    },
    SboTerm {
        id: "SBO:0000538",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000539",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000540",
        parents: &["SBO:0000360"],
    },
    SboTerm {
        id: "SBO:0000541",
        parents: &["SBO:0000540"],
    },
    SboTerm {
        id: "SBO:0000542",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000543",
        parents: &["SBO:0000296"],
    },
    SboTerm {
        id: "SBO:0000544",
        parents: &["SBO:0000000"],
    },
    SboTerm {
        id: "SBO:0000545",
        parents: &["SBO:0000000"],
    },
    SboTerm {
        id: "SBO:0000546",
        parents: &["SBO:0000545"],
    },
    SboTerm {
        id: "SBO:0000547",
        parents: &["SBO:0000234"],
    },
    SboTerm {
        id: "SBO:0000548",
        parents: &["SBO:0000547"],
    },
    SboTerm {
        id: "SBO:0000549",
        parents: &["SBO:0000547"],
    },
    SboTerm {
        id: "SBO:0000550",
        parents: &["SBO:0000544"],
    },
    SboTerm {
        id: "SBO:0000551",
        parents: &["SBO:0000555"],
    },
    SboTerm {
        id: "SBO:0000552",
        parents: &["SBO:0000550"],
    },
    SboTerm {
        id: "SBO:0000553",
        parents: &["SBO:0000552"],
    },
    SboTerm {
        id: "SBO:0000554",
        parents: &["SBO:0000552"],
    },
    SboTerm {
        id: "SBO:0000555",
        parents: &["SBO:0000557"],
    },
    SboTerm {
        id: "SBO:0000556",
        parents: &["SBO:0000557"],
    },
    SboTerm {
        id: "SBO:0000557",
        parents: &["SBO:0000550"],
    },
    SboTerm {
        id: "SBO:0000558",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000559",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000560",
        parents: &["SBO:0000163"],
    },
    SboTerm {
        id: "SBO:0000561",
        parents: &["SBO:0000166"],
    },
    SboTerm {
        id: "SBO:0000562",
        parents: &["SBO:0000045"],
    },
    SboTerm {
        id: "SBO:0000563",
        parents: &["SBO:0000562"],
    },
    SboTerm {
        id: "SBO:0000564",
        parents: &["SBO:0000562"],
    },
    SboTerm {
        id: "SBO:0000565",
        parents: &["SBO:0000545"],
    },
    SboTerm {
        id: "SBO:0000566",
        parents: &["SBO:0000538"],
    },
    SboTerm {
        id: "SBO:0000567",
        parents: &["SBO:0000565"],
    },
    SboTerm {
        id: "SBO:0000568",
        parents: &["SBO:0000565"],
    },
    SboTerm {
        id: "SBO:0000569",
        parents: &["SBO:0000391"],
    },
    SboTerm {
        id: "SBO:0000570",
        parents: &["SBO:0000569"],
    },
    SboTerm {
        id: "SBO:0000571",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000572",
        parents: &["SBO:0000571"],
    },
    SboTerm {
        id: "SBO:0000573",
        parents: &["SBO:0000572"],
    },
    SboTerm {
        id: "SBO:0000574",
        parents: &["SBO:0000573"],
    },
    SboTerm {
        id: "SBO:0000575",
        parents: &["SBO:0000573"],
    },
    SboTerm {
        id: "SBO:0000576",
        parents: &["SBO:0000571"],
    },
    SboTerm {
        id: "SBO:0000577",
        parents: &["SBO:0000576"],
    },
    SboTerm {
        id: "SBO:0000578",
        parents: &["SBO:0000577"],
    },
    SboTerm {
        id: "SBO:0000579",
        parents: &["SBO:0000577"],
    },
    SboTerm {
        id: "SBO:0000580",
        parents: &["SBO:0000571"],
    },
    SboTerm {
        id: "SBO:0000581",
        parents: &["SBO:0000580"],
    },
    SboTerm {
        id: "SBO:0000582",
        parents: &["SBO:0000581"],
    },
    SboTerm {
        id: "SBO:0000583",
        parents: &["SBO:0000581"],
    },
    SboTerm {
        id: "SBO:0000584",
        parents: &["SBO:0000346"],
    },
    SboTerm {
        id: "SBO:0000585",
        parents: &["SBO:0000347"],
    },
    SboTerm {
        id: "SBO:0000586",
        parents: &["SBO:0000346"],
    },
    SboTerm {
        id: "SBO:0000587",
        parents: &["SBO:0000185"],
    },
    SboTerm {
        id: "SBO:0000588",
        parents: &["SBO:0000185"],
    },
    SboTerm {
        id: "SBO:0000589",
        parents: &["SBO:0000205"],
    },
    SboTerm {
        id: "SBO:0000590",
        parents: &["SBO:0000369"],
    },
    SboTerm {
        id: "SBO:0000591",
        parents: &["SBO:0000464"],
    },
    SboTerm {
        id: "SBO:0000592",
        parents: &["SBO:0000361"],
    },
    SboTerm {
        id: "SBO:0000593",
        parents: &["SBO:0000592"],
    },
    SboTerm {
        id: "SBO:0000594",
        parents: &["SBO:0000003"],
    },
    SboTerm {
        id: "SBO:0000595",
        parents: &["SBO:0000019"],
    },
    SboTerm {
        id: "SBO:0000596",
        parents: &["SBO:0000019"],
    },
    SboTerm {
        id: "SBO:0000597",
        parents: &["SBO:0000020"],
    },
    SboTerm {
        id: "SBO:0000598",
        parents: &[],
    },
    SboTerm {
        id: "SBO:0000599",
        parents: &["SBO:0000473"],
    },
    SboTerm {
        id: "SBO:0000600",
        parents: &["SBO:0000599"],
    },
    SboTerm {
        id: "SBO:0000601",
        parents: &["SBO:0000599"],
    },
    SboTerm {
        id: "SBO:0000602",
        parents: &["SBO:0000546"],
    },
    SboTerm {
        id: "SBO:0000603",
        parents: &["SBO:0000011"],
    },
    SboTerm {
        id: "SBO:0000604",
        parents: &["SBO:0000015"],
    },
    SboTerm {
        id: "SBO:0000605",
        parents: &["SBO:0000244"],
    },
    SboTerm {
        id: "SBO:0000606",
        parents: &["SBO:0000244"],
    },
    SboTerm {
        id: "SBO:0000607",
        parents: &["SBO:0000296"],
    },
    SboTerm {
        id: "SBO:0000608",
        parents: &["SBO:0000607"],
    },
    SboTerm {
        id: "SBO:0000609",
        parents: &["SBO:0000607"],
    },
    SboTerm {
        id: "SBO:0000610",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000611",
        parents: &["SBO:0000009"],
    },
    SboTerm {
        id: "SBO:0000612",
        parents: &["SBO:0000613"],
    },
    SboTerm {
        id: "SBO:0000613",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000614",
        parents: &["SBO:0000612"],
    },
    SboTerm {
        id: "SBO:0000615",
        parents: &["SBO:0000612"],
    },
    SboTerm {
        id: "SBO:0000616",
        parents: &["SBO:0000613"],
    },
    SboTerm {
        id: "SBO:0000617",
        parents: &["SBO:0000581"],
    },
    SboTerm {
        id: "SBO:0000618",
        parents: &["SBO:0000581"],
    },
    SboTerm {
        id: "SBO:0000619",
        parents: &["SBO:0000580"],
    },
    SboTerm {
        id: "SBO:0000620",
        parents: &["SBO:0000619"],
    },
    SboTerm {
        id: "SBO:0000621",
        parents: &["SBO:0000619"],
    },
    SboTerm {
        id: "SBO:0000622",
        parents: &["SBO:0000619"],
    },
    SboTerm {
        id: "SBO:0000623",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000624",
        parents: &["SBO:0000694"],
    },
    SboTerm {
        id: "SBO:0000625",
        parents: &["SBO:0000613"],
    },
    SboTerm {
        id: "SBO:0000626",
        parents: &["SBO:0000625"],
    },
    SboTerm {
        id: "SBO:0000627",
        parents: &["SBO:0000631"],
    },
    SboTerm {
        id: "SBO:0000628",
        parents: &["SBO:0000631"],
    },
    SboTerm {
        id: "SBO:0000629",
        parents: &["SBO:0000395"],
    },
    SboTerm {
        id: "SBO:0000630",
        parents: &["SBO:0000395"],
    },
    SboTerm {
        id: "SBO:0000631",
        parents: &["SBO:0000375"],
    },
    SboTerm {
        id: "SBO:0000632",
        parents: &["SBO:0000631"],
    },
    SboTerm {
        id: "SBO:0000633",
        parents: &["SBO:0000473"],
    },
    SboTerm {
        id: "SBO:0000634",
        parents: &["SBO:0000354"],
    },
    SboTerm {
        id: "SBO:0000635",
        parents: &["SBO:0000354"],
    },
    SboTerm {
        id: "SBO:0000636",
        parents: &["SBO:0000021"],
    },
    SboTerm {
        id: "SBO:0000637",
        parents: &["SBO:0000021"],
    },
    SboTerm {
        id: "SBO:0000638",
        parents: &["SBO:0000020"],
    },
    SboTerm {
        id: "SBO:0000639",
        parents: &["SBO:0000020"],
    },
    SboTerm {
        id: "SBO:0000640",
        parents: &["SBO:0000020"],
    },
    SboTerm {
        id: "SBO:0000641",
        parents: &["SBO:0000303"],
    },
    SboTerm {
        id: "SBO:0000642",
        parents: &["SBO:0000644"],
    },
    SboTerm {
        id: "SBO:0000643",
        parents: &["SBO:0000644"],
    },
    SboTerm {
        id: "SBO:0000644",
        parents: &["SBO:0000003"],
    },
    SboTerm {
        id: "SBO:0000645",
        parents: &["SBO:0000003"],
    },
    SboTerm {
        id: "SBO:0000646",
        parents: &["SBO:0000042"],
    },
    SboTerm {
        id: "SBO:0000647",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000648",
        parents: &["SBO:0000647"],
    },
    SboTerm {
        id: "SBO:0000649",
        parents: &["SBO:0000241"],
    },
    SboTerm {
        id: "SBO:0000650",
        parents: &["SBO:0000375"],
    },
    SboTerm {
        id: "SBO:0000651",
        parents: &["SBO:0000375"],
    },
    SboTerm {
        id: "SBO:0000652",
        parents: &["SBO:0000182"],
    },
    SboTerm {
        id: "SBO:0000653",
        parents: &["SBO:0000182"],
    },
    SboTerm {
        id: "SBO:0000654",
        parents: &["SBO:0000655"],
    },
    SboTerm {
        id: "SBO:0000655",
        parents: &["SBO:0000167"],
    },
    SboTerm {
        id: "SBO:0000656",
        parents: &["SBO:0000182"],
    },
    SboTerm {
        id: "SBO:0000657",
        parents: &["SBO:0000655"],
    },
    SboTerm {
        id: "SBO:0000658",
        parents: &["SBO:0000655"],
    },
    SboTerm {
        id: "SBO:0000659",
        parents: &["SBO:0000654"],
    },
    SboTerm {
        id: "SBO:0000660",
        parents: &["SBO:0000654"],
    },
    SboTerm {
        id: "SBO:0000661",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000662",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000663",
        parents: &["SBO:0000545"],
    },
    SboTerm {
        id: "SBO:0000664",
        parents: &["SBO:0000003"],
    },
    SboTerm {
        id: "SBO:0000665",
        parents: &["SBO:0000182"],
    },
    SboTerm {
        id: "SBO:0000666",
        parents: &["SBO:0000002"],
    },
    SboTerm {
        id: "SBO:0000667",
        parents: &["SBO:0000666"],
    },
    SboTerm {
        id: "SBO:0000668",
        parents: &["SBO:0000241"],
    },
    SboTerm {
        id: "SBO:0000669",
        parents: &["SBO:0000668"],
    },
    SboTerm {
        id: "SBO:0000670",
        parents: &["SBO:0000668"],
    },
    SboTerm {
        id: "SBO:0000671",
        parents: &["SBO:0000013"],
    },
    SboTerm {
        id: "SBO:0000672",
        parents: &["SBO:0000176"],
    },
    SboTerm {
        id: "SBO:0000673",
        parents: &["SBO:0000611"],
    },
    SboTerm {
        id: "SBO:0000674",
        parents: &["SBO:0000611"],
    },
    SboTerm {
        id: "SBO:0000675",
        parents: &["SBO:0000293"],
    },
    SboTerm {
        id: "SBO:0000676",
        parents: &["SBO:0000293"],
    },
    SboTerm {
        id: "SBO:0000677",
        parents: &["SBO:0000294"],
    },
    SboTerm {
        id: "SBO:0000678",
        parents: &["SBO:0000294"],
    },
    SboTerm {
        id: "SBO:0000679",
        parents: &["SBO:0000295"],
    },
    SboTerm {
        id: "SBO:0000680",
        parents: &["SBO:0000295"],
    },
    SboTerm {
        id: "SBO:0000681",
        parents: &["SBO:0000004"],
    },
    SboTerm {
        id: "SBO:0000682",
        parents: &["SBO:0000681"],
    },
    SboTerm {
        id: "SBO:0000683",
        parents: &["SBO:0000681"],
    },
    SboTerm {
        id: "SBO:0000684",
        parents: &["SBO:0000683"],
    },
    SboTerm {
        id: "SBO:0000685",
        parents: &["SBO:0000683"],
    },
    SboTerm {
        id: "SBO:0000686",
        parents: &["SBO:0000683"],
    },
    SboTerm {
        id: "SBO:0000687",
        parents: &["SBO:0000683"],
    },
    SboTerm {
        id: "SBO:0000688",
        parents: &["SBO:0000683"],
    },
    SboTerm {
        id: "SBO:0000689",
        parents: &["SBO:0000683"],
    },
    SboTerm {
        id: "SBO:0000690",
        parents: &["SBO:0000689"],
    },
    SboTerm {
        id: "SBO:0000691",
        parents: &["SBO:0000689"],
    },
    SboTerm {
        id: "SBO:0000692",
        parents: &["SBO:0000694"],
    },
    SboTerm {
        id: "SBO:0000693",
        parents: &["SBO:0000004"],
    },
    SboTerm {
        id: "SBO:0000694",
        parents: &["SBO:0000693"],
    },
    SboTerm {
        id: "SBO:0000695",
        parents: &["SBO:0000182"],
    },
];

/// The row of the term `id`, if the ontology holds it.
///
/// The search is the binary search the ordered table allows; a document writes one `sboTerm` per
/// element, so a scan would be invisible, and the table is the one place the crate keeps data
/// whose size a tool can move.
pub(crate) fn sbo_term(id: &str) -> Option<&'static SboTerm> {
    SBO_TERMS
        .binary_search_by(|term| term.id.cmp(id))
        .ok()
        .map(|index| &SBO_TERMS[index])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_ordered_and_unique() {
        let ids: Vec<&str> = SBO_TERMS.iter().map(|term| term.id).collect();
        let mut sorted = ids.clone();
        sorted.sort_unstable();
        assert_eq!(
            ids, sorted,
            "the rows must stay in the order of the identifiers"
        );
        let unique: std::collections::BTreeSet<&str> = ids.iter().copied().collect();
        assert_eq!(unique.len(), ids.len(), "no term may appear twice");
    }

    #[test]
    fn every_parent_is_a_term_of_the_table() {
        for term in SBO_TERMS {
            for parent in term.parents {
                assert!(
                    sbo_term(parent).is_some(),
                    "{} names the parent {}, which the table does not hold",
                    term.id,
                    parent
                );
            }
        }
    }

    #[test]
    fn the_root_is_present_and_childless() {
        // The root of the ontology is a term like any other; the rules that read the table treat
        // it as the bottom of the hierarchy, which the table itself does not state.
        let root = sbo_term("SBO:0000000").expect("the ontology holds its root");
        assert!(root.parents.is_empty());
    }

    #[test]
    fn a_known_term_finds_its_parents() {
        // The two terms of the corpus's groups-20312 documents, which pin the shape of the data
        // the consistency rule reads.
        let participant = sbo_term("SBO:0000003").expect("SBO:0000003");
        assert_eq!(participant.parents, &["SBO:0000000"]);
        let parameter = sbo_term("SBO:0000002").expect("SBO:0000002");
        assert_eq!(parameter.parents, &["SBO:0000545"]);
    }
}
