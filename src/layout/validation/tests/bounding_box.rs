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

/// The rule is about a `depth` without a `z`. The other three combinations are permitted.
#[test]
fn a_depth_is_permitted_with_a_z_and_a_z_without_a_depth() {
    let fixture = std::fs::read_to_string("test-inputs/test-layout/test_21305.xml").unwrap();
    let with_z = r#"layout:y="10" layout:z="10"/>"#;
    let both = fixture.replace(r#"layout:y="10"/>"#, with_z);
    let only_z = both.replace(r#" layout:depth="10""#, "");
    let neither = fixture.replace(r#" layout:depth="10""#, "");
    assert!(both.contains("layout:z") && !only_z.contains("layout:depth"));
    for document in [both, only_z, neither] {
        let issues = Sbml::read_str(&document).unwrap().validate().unwrap();
        assert!(
            !rules_of(&issues).contains("layout-21305"),
            "{issues:?} in {document}"
        );
    }
}
