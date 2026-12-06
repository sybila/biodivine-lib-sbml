use super::rules_of;
use crate::Sbml;

#[test]
fn check_layout_21305() {
    let doc = Sbml::read_path("test-inputs/test-layout/test_21305.xml");
    let issues: Vec<crate::SbmlIssue> = doc.unwrap().validate().unwrap();

    assert!(
        rules_of(&issues).contains("layout-21305"),
        "expected layout-21305 in {:?}",
        rules_of(&issues)
    );
}
