use super::rules_of;
use crate::Sbml;

#[test]
fn check_21204() {
    let doc = Sbml::read_path("test-inputs/test-layout/test_21204.xml");
    let issues = doc.unwrap().validate().unwrap();

    assert!(
        rules_of(&issues).contains("layout-21204"),
        "expected layout-21204 in {:?}",
        rules_of(&issues)
    );
}
