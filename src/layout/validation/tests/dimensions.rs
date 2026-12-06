use super::rules_of;
use crate::Sbml;

#[test]
fn check_layout_21703() {
    let doc = Sbml::read_path("test-inputs/test-layout/test_21703.xml");
    let issues = doc.unwrap().validate().unwrap();

    assert!(
        rules_of(&issues).contains("layout-21703"),
        "expected layout-21703 in {:?}",
        rules_of(&issues)
    );
}
