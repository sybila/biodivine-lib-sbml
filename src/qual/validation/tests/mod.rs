mod attribute_sets;
mod document;
mod transition;
mod unreadable_attributes;

use crate::Sbml;

/// The rules each fixture reports, in the order of the report.
#[test]
fn every_fixture_reports_exactly_its_rules() {
    for (name, expected) in [
        ("test_qual_20308", &["qual-20308"][..]),
        ("test_qual_20309", &["qual-20309"][..]),
        // The constant species this fixture exists for is the subject of an Output: the fault is
        // reported once, under qual-20608, the Output's rule. Rule qual-20310 states the same
        // fault from the species side and is not emitted (see the qual module page).
        ("test_qual_20310", &["qual-20608"][..]),
        ("test_qual_20409", &["qual-20409"][..]),
        ("test_qual_20409_b", &["qual-20409"][..]),
        ("test_qual_20508", &["qual-20508"][..]),
        // The specification example this fixture is copied from assigns `s_Cro` from two of its
        // transitions, so the fixture carries a `qual-20311` report beside the one it exists for;
        // the fixture stays as it is copied, and the expected list states both reports.
        ("test_qual_20509", &["qual-20311", "qual-20509"][..]),
        ("test_qual_20607", &["qual-20607"][..]),
        ("test_qual_20608", &["qual-20608"][..]),
        ("test_qual_20609", &["qual-20609"][..]),
    ] {
        let path = format!("test-inputs/test-qual/{name}.xml");
        let issues = Sbml::read_path(&path).unwrap().validate().unwrap();
        let rules: Vec<&str> = issues.iter().map(|issue| issue.rule()).collect();
        assert_eq!(rules, expected, "{name}: {issues:#?}");
    }
}
