use crate::core::SBase;
use crate::xml::{OptionalXmlChild, OptionalXmlProperty};
use crate::Sbml;

/// The phage lambda example adapted from the specification validates cleanly: the fixture is a
/// whole document of the package, and the object model reports nothing about it.
#[test]
fn check_valid() {
    let doc = Sbml::read_path("test-inputs/test-qual/basic_example.xml").unwrap();

    let issues = doc.validate().unwrap();
    assert_eq!(issues.len(), 0, "{issues:#?}");
}

/// ### Rule 10215 applies to the formula of a function term
///
/// A function term is a formula site like a kinetic law or an assignment rule, and its formula is
/// validated by the same rules. The valid fixture's function term reads an input id and a
/// qualitative species id, the two Qual classes the rule admits through its "an object class defined
/// by an SBML Level 3 package as having mathematical meaning" clause, so the document reports
/// nothing; the invalid fixture's function term reads an identifier the model does not declare, so
/// exactly one report comes back, for that formula and no other.
///
/// The first fixture would report two false positives if rule 10215 knew only the core classes, and
/// the second would report nothing at all until the term's formula is walked.
#[test]
fn check_qual_10215_function_terms() {
    let document =
        Sbml::read_path("test-inputs/test-qual/test_qual_10215_identifiers.xml").unwrap();
    assert_eq!(document.validate().unwrap(), Vec::new());

    let document =
        Sbml::read_path("test-inputs/test-qual/test_qual_10215_function_term.xml").unwrap();
    let issues = document.validate().unwrap();
    assert_eq!(issues.len(), 1, "{issues:?}");
    assert_eq!(issues[0].rule(), "10215");
    assert!(
        issues[0].message().contains("theta_undefined"),
        "{}",
        issues[0].message()
    );
}

/// A formula of a function term resolves back to the transition that contains it.
///
/// [`Transition::for_child_element`] is the Qual counterpart of `KineticLaw::for_child_element`: a
/// caller that holds a `Math` element (the object model hands the formula out, not the term) can find
/// the transition whose function term it belongs to, which is where the input ids visible to the
/// formula are declared.
#[test]
fn a_function_term_formula_resolves_to_its_transition() {
    use crate::qual::Transition;
    use crate::xml::XmlWrapper;

    let document =
        Sbml::read_path("test-inputs/test-qual/test_qual_10215_identifiers.xml").unwrap();
    let formula = document
        .xml_element()
        .recursive_child_elements_filtered(|child| child.tag_name() == "math")
        .into_iter()
        .find(|it| {
            it.ancestor_matching("functionTerm", |url| {
                crate::constants::namespaces::is_package_namespace_of(url, "qual")
            })
            .is_some()
        })
        .expect("The fixture has a function term formula.");
    let transition =
        Transition::for_child_element(&formula).expect("The formula belongs to a transition.");

    assert_eq!(transition.xml_element().tag_name(), "transition");
    assert!(crate::constants::namespaces::is_package_namespace_of(
        transition.xml_element().namespace_url().as_str(),
        "qual"
    ));
}

#[test]
fn check_qual_20409() {
    let doc = Sbml::read_path("test-inputs/test-qual/test_qual_20409.xml").unwrap();

    let issues = doc.validate().unwrap();

    assert_eq!(issues.len(), 1);
    assert_eq!(issues.first().unwrap().rule(), "qual-20409")
}

#[test]
fn check_qual_20409_b() {
    let doc = Sbml::read_path("test-inputs/test-qual/test_qual_20409_b.xml").unwrap();

    let issues = doc.validate().unwrap();

    assert_eq!(issues.len(), 1);
    assert_eq!(issues.first().unwrap().rule(), "qual-20409")
}

/// ### A transition's identifier lives in the Qual namespace
///
/// `<qual:transition>` accepts `qual:id` and `qual:name` in its own namespace; the core `id` and
/// `name` attributes are not part of its content model. The accessors therefore read the package
/// attributes, and a document that carries them round-trips them.
#[test]
fn check_transition_qual_attributes() {
    let document = Sbml::read_str(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                xmlns:qual="http://www.sbml.org/sbml/level3/version1/qual/version1"
                level="3" version="1" qual:required="false">
             <model>
               <qual:listOfTransitions>
                 <qual:transition qual:id="t1" qual:name="activation">
                   <qual:listOfFunctionTerms>
                     <qual:defaultTerm resultLevel="0"/>
                   </qual:listOfFunctionTerms>
                 </qual:transition>
               </qual:listOfTransitions>
             </model>
           </sbml>"#,
    )
    .unwrap();

    let model = document.model().get().unwrap();
    let transitions = model.transitions().get().unwrap();
    let transition = transitions.get(0);

    assert_eq!(
        transition.qual_id().get().map(|it| it.to_string()),
        Some("t1".to_string())
    );
    assert_eq!(transition.qual_name().get(), Some("activation".to_string()));
    // The `SBase` accessors of a package object read the package's attributes, so they agree with
    // the transition's own.
    assert_eq!(
        transition.id().get().map(|it| it.to_string()),
        Some("t1".to_string())
    );
    assert_eq!(transition.name().get(), Some("activation".to_string()));

    let written = document.to_xml_string().unwrap();
    assert!(written.contains(r#"qual:id="t1""#), "{written}");
    assert!(written.contains(r#"qual:name="activation""#), "{written}");
}
