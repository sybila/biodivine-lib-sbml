//! The tests of the `annotations` module.

use super::*;
use crate::core::SBase;
use crate::xml::{OptionalXmlChild, OptionalXmlProperty, XmlWrapper};
use crate::{Sbml, NS_BQMODEL, URL_BQBIOL};

const DOCUMENT: &str = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
<listOfCompartments>
  <compartment id="c" constant="true" metaid="meta_c"/>
</listOfCompartments>
<listOfSpecies>
  <species id="s" compartment="c" initialAmount="1" metaid="meta_s"
           hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true"/>
</listOfSpecies>
  </model>
</sbml>"#;

fn document() -> Sbml {
    Sbml::read_str(DOCUMENT).expect("the test document is well-formed XML")
}

fn species(document: &Sbml) -> crate::core::Species {
    document
        .model()
        .get()
        .expect("a model")
        .species()
        .get()
        .expect("a species list")
        .get(0)
}

fn compartment(document: &Sbml) -> crate::core::Compartment {
    document
        .model()
        .get()
        .expect("a model")
        .compartments()
        .get()
        .expect("a compartment list")
        .get(0)
}

/// An object with no `<annotation>` has no statements.
#[test]
fn an_object_without_an_annotation_has_no_statements() {
    let document = document();
    assert!(species(&document).qualifier_statements().is_empty());
    assert!(!species(&document).remove_qualifier_statement(
        URL_BQBIOL,
        "is",
        "urn:miriam:chebi:CHEBI:15393"
    ));
}

/// Repeated qualifier elements merge, `rdf:li` entries of one `rdf:Bag` keep their
/// order, and a `rdf:Description` for another `metaid` is not this object's.
#[test]
fn statements_merge_repeated_qualifiers_and_ignore_other_descriptions() {
    let document = Sbml::read_str(
        r##"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
<listOfSpecies>
  <species id="s" compartment="c" initialAmount="1" metaid="meta_s"
           hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true">
    <annotation>
      <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
               xmlns:bqbiol="http://biomodels.net/biology-qualifiers/">
        <rdf:Description rdf:about="#meta_s">
          <bqbiol:is>
            <rdf:Bag>
              <rdf:li rdf:resource="urn:miriam:chebi:CHEBI:15393"/>
              <rdf:li rdf:resource="urn:miriam:chebi:CHEBI:15394"/>
            </rdf:Bag>
          </bqbiol:is>
          <bqbiol:isDescribedBy>
            <rdf:Bag>
              <rdf:li rdf:resource="urn:miriam:pubmed:19233211"/>
            </rdf:Bag>
          </bqbiol:isDescribedBy>
          <bqbiol:is>
            <rdf:Bag>
              <rdf:li rdf:resource="urn:miriam:chebi:CHEBI:15395"/>
            </rdf:Bag>
          </bqbiol:is>
        </rdf:Description>
        <rdf:Description rdf:about="#someone_else">
          <bqbiol:is>
            <rdf:Bag>
              <rdf:li rdf:resource="urn:miriam:chebi:CHEBI:99999"/>
            </rdf:Bag>
          </bqbiol:is>
        </rdf:Description>
      </rdf:RDF>
    </annotation>
  </species>
</listOfSpecies>
  </model>
</sbml>"##,
    )
    .expect("the test document is well-formed XML");
    let statements = species(&document).qualifier_statements();
    assert_eq!(statements.len(), 2);
    assert_eq!(statements[0].namespace, URL_BQBIOL);
    assert_eq!(statements[0].qualifier, "is");
    assert_eq!(
        statements[0].resources,
        [
            "urn:miriam:chebi:CHEBI:15393",
            "urn:miriam:chebi:CHEBI:15394",
            "urn:miriam:chebi:CHEBI:15395"
        ]
    );
    assert_eq!(statements[1].qualifier, "isDescribedBy");
    assert_eq!(statements[1].resources, ["urn:miriam:pubmed:19233211"]);
}

/// A `rdf:about` that is a URI ending in `#metaid` names the object, and the
/// qualifier of a document that binds the namespaces under other prefixes is read
/// the same way.
#[test]
fn statements_are_read_by_expanded_name_and_uri_about() {
    let document = Sbml::read_str(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
<listOfSpecies>
  <species id="s" compartment="c" initialAmount="1" metaid="meta_s"
           hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true">
    <annotation>
      <r:RDF xmlns:r="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
             xmlns:bio="http://biomodels.net/biology-qualifiers/">
        <r:Description r:about="http://example.org/model#meta_s">
          <bio:is><r:Bag><r:li r:resource="urn:miriam:chebi:CHEBI:15393"/></r:Bag></bio:is>
        </r:Description>
      </r:RDF>
    </annotation>
  </species>
</listOfSpecies>
  </model>
</sbml>"#,
    )
    .expect("the test document is well-formed XML");
    let statements = species(&document).qualifier_statements();
    assert_eq!(statements.len(), 1);
    assert_eq!(statements[0].resources, ["urn:miriam:chebi:CHEBI:15393"]);
}

/// Adding to an object with a `metaid` builds the whole chain linked to it, and a
/// second add reuses the qualifier element instead of duplicating it.
#[test]
fn add_builds_the_chain_and_reuses_the_qualifier() {
    let document = document();
    let species = species(&document);
    species
        .add_qualifier_statement(NS_BQBIOL, "is", "urn:miriam:chebi:CHEBI:15393")
        .expect("the add is valid");
    let xml = document.to_xml_string().expect("the document serializes");
    assert!(xml.contains(r##"rdf:about="#meta_s""##), "{xml}");
    assert!(xml.contains("<bqbiol:is"), "{xml}");
    assert!(xml.contains(r#"xmlns:bqbiol="http://biomodels.net/biology-qualifiers/""#));

    // The duplicate is a no-op, and the second resource joins the same Bag.
    species
        .add_qualifier_statement(NS_BQBIOL, "is", "urn:miriam:chebi:CHEBI:15393")
        .expect("the duplicate add is valid");
    species
        .add_qualifier_statement(NS_BQBIOL, "is", "urn:miriam:chebi:CHEBI:15394")
        .expect("the second add is valid");
    let statements = species.qualifier_statements();
    assert_eq!(statements.len(), 1);
    assert_eq!(
        statements[0].resources,
        [
            "urn:miriam:chebi:CHEBI:15393",
            "urn:miriam:chebi:CHEBI:15394"
        ]
    );
    assert_eq!(
        document
            .to_xml_string()
            .expect("the document serializes")
            .matches("<bqbiol:is")
            .count(),
        1,
        "one qualifier element holds both resources"
    );
    assert!(document
        .validate()
        .expect("the document validates")
        .is_empty());
}

/// An object without a `metaid` gets one, and the `rdf:Description` points at it.
#[test]
fn add_generates_a_metaid_when_the_object_has_none() {
    let document = Sbml::read_str(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
<listOfCompartments><compartment id="c" constant="true" metaid="metaid-1"/></listOfCompartments>
<listOfSpecies>
  <species id="s" compartment="c" initialAmount="1"
           hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true"/>
</listOfSpecies>
  </model>
</sbml>"#,
    )
    .expect("the test document is well-formed XML");
    let species = species(&document);
    assert!(species.meta_id().get().is_none());
    species
        .add_qualifier_statement(NS_BQBIOL, "is", "urn:miriam:chebi:CHEBI:15393")
        .expect("the add is valid");
    // `metaid-1` is taken by the compartment, so the species gets the next one.
    assert_eq!(
        species.meta_id().get().map(|it| it.as_str().to_string()),
        Some("metaid-2".to_string())
    );
    let xml = document.to_xml_string().expect("the document serializes");
    assert!(xml.contains(r##"rdf:about="#metaid-2""##), "{xml}");
    assert_eq!(species.qualifier_statements().len(), 1);
}

/// Adding a qualifier the object already has in the single-`rdf:resource` form
/// moves that resource into an `rdf:Bag` instead of dropping it.
#[test]
fn add_converts_the_single_resource_form_to_a_bag() {
    let document = Sbml::read_str(
        r##"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
<listOfSpecies>
  <species id="s" compartment="c" initialAmount="1" metaid="meta_s"
           hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true">
    <annotation>
      <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
               xmlns:bqbiol="http://biomodels.net/biology-qualifiers/">
        <rdf:Description rdf:about="#meta_s">
          <bqbiol:is rdf:resource="urn:miriam:chebi:CHEBI:15393"/>
        </rdf:Description>
      </rdf:RDF>
    </annotation>
  </species>
</listOfSpecies>
  </model>
</sbml>"##,
    )
    .expect("the test document is well-formed XML");
    let species = species(&document);
    assert_eq!(
        species.qualifier_statements()[0].resources,
        ["urn:miriam:chebi:CHEBI:15393"]
    );
    species
        .add_qualifier_statement(NS_BQBIOL, "is", "urn:miriam:chebi:CHEBI:15394")
        .expect("the add is valid");
    assert_eq!(
        species.qualifier_statements()[0].resources,
        [
            "urn:miriam:chebi:CHEBI:15393",
            "urn:miriam:chebi:CHEBI:15394"
        ]
    );
}

/// Removing one resource keeps the others; removing the last one prunes the
/// `rdf:Bag`, the qualifier, the description, the `rdf:RDF` and the annotation.
#[test]
fn remove_prunes_the_emptied_containers() {
    let document = document();
    let species = species(&document);
    species
        .add_qualifier_statement(NS_BQBIOL, "is", "urn:miriam:chebi:CHEBI:15393")
        .expect("the first add is valid");
    species
        .add_qualifier_statement(NS_BQBIOL, "is", "urn:miriam:chebi:CHEBI:15394")
        .expect("the second add is valid");
    species
        .add_qualifier_statement(NS_BQMODEL, "isDescribedBy", "urn:miriam:pubmed:19233211")
        .expect("the third add is valid");

    assert!(species.remove_qualifier_statement(URL_BQBIOL, "is", "urn:miriam:chebi:CHEBI:15393"));
    let statements = species.qualifier_statements();
    assert_eq!(statements.len(), 2);
    assert_eq!(statements[0].resources, ["urn:miriam:chebi:CHEBI:15394"]);

    // Removing what is not there changes nothing.
    let before = document.to_xml_string().expect("the document serializes");
    assert!(!species.remove_qualifier_statement(URL_BQBIOL, "is", "urn:miriam:chebi:CHEBI:15393"));
    assert_eq!(
        before,
        document.to_xml_string().expect("the document serializes")
    );

    assert!(species.remove_qualifier_statement(URL_BQBIOL, "is", "urn:miriam:chebi:CHEBI:15394"));
    assert!(species.remove_qualifier_statement(
        URL_BQMODEL,
        "isDescribedBy",
        "urn:miriam:pubmed:19233211"
    ));
    assert!(species.qualifier_statements().is_empty());
    assert!(
        !species.annotation().is_set(),
        "the empty annotation is pruned"
    );
    // The metaid stays: other objects may point at it.
    assert_eq!(
        species.meta_id().get().map(|it| it.as_str().to_string()),
        Some("meta_s".to_string())
    );
    assert!(document
        .validate()
        .expect("the document validates")
        .is_empty());
}

/// `remove_qualifier` drops every resource of one qualifier and leaves the others.
#[test]
fn remove_qualifier_drops_the_whole_qualifier() {
    let document = document();
    let species = species(&document);
    species
        .add_qualifier_statement(NS_BQBIOL, "is", "urn:miriam:chebi:CHEBI:15393")
        .expect("the first add is valid");
    species
        .add_qualifier_statement(NS_BQBIOL, "is", "urn:miriam:chebi:CHEBI:15394")
        .expect("the second add is valid");
    species
        .add_qualifier_statement(NS_BQMODEL, "isDescribedBy", "urn:miriam:pubmed:19233211")
        .expect("the third add is valid");
    assert!(species.remove_qualifier(URL_BQBIOL, "is"));
    let statements = species.qualifier_statements();
    assert_eq!(statements.len(), 1);
    assert_eq!(statements[0].qualifier, "isDescribedBy");
    assert!(!species.remove_qualifier(URL_BQBIOL, "is"));
}

/// A refused add (empty resource, unusable qualifier) writes nothing.
#[test]
fn a_refused_add_leaves_the_document_unchanged() {
    let document = document();
    let species = species(&document);
    let before = document.to_xml_string().expect("the document serializes");
    assert_eq!(
        species.add_qualifier_statement(NS_BQBIOL, "is", "  "),
        Err(AnnotationError::EmptyResource)
    );
    assert!(matches!(
        species.add_qualifier_statement(NS_BQBIOL, "not:a:name", "urn:miriam:x:1"),
        Err(AnnotationError::InvalidQualifier { .. })
    ));
    assert_eq!(
        before,
        document.to_xml_string().expect("the document serializes")
    );
    assert!(species.meta_id().get().is_some(), "no metaid was generated");
}

/// A namespace pair with an invalid or reserved prefix is refused with
/// `AnnotationError::InvalidNamespace`, not a panic: the validation goes through
/// the `Namespace` constructors, whose `Result` names the problem. The document
/// is unchanged and no `metaid` is generated, because the namespace is checked
/// before the `metaid` handling writes anything.
#[test]
fn an_invalid_namespace_prefix_is_refused_without_a_write() {
    let document = Sbml::read_str(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
<listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
<listOfSpecies>
  <species id="s" compartment="c" initialAmount="1"
           hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true"/>
</listOfSpecies>
  </model>
</sbml>"#,
    )
    .expect("the test document is well-formed XML");
    let species = species(&document);
    let before = document.to_xml_string().expect("the document serializes");
    for namespace in [
        ("bad prefix", URL_BQBIOL),
        ("1bad", URL_BQBIOL),
        ("bad:prefix", URL_BQBIOL),
        ("xmlns", URL_BQBIOL),
        ("xml", "http://example.org/not-the-xml-namespace"),
        ("", ""),
    ] {
        assert!(
            matches!(
                species.add_qualifier_statement(namespace, "is", "urn:miriam:chebi:CHEBI:15393"),
                Err(AnnotationError::InvalidNamespace { .. })
            ),
            "{namespace:?} is refused"
        );
    }
    assert_eq!(
        before,
        document.to_xml_string().expect("the document serializes"),
        "a refused add writes nothing"
    );
    assert!(
        species.meta_id().get().is_none(),
        "a refused add generates no metaid"
    );
}

/// The RDF namespace is not a qualifier vocabulary: an add in it is refused,
/// because `qualifier_statements` skips `rdf:` children as structure and a
/// written `rdf:is` would be a statement the read half cannot see.
#[test]
fn the_rdf_namespace_is_refused_as_a_qualifier_namespace() {
    let document = document();
    let species = species(&document);
    let before = document.to_xml_string().expect("the document serializes");
    assert!(matches!(
        species.add_qualifier_statement(crate::NS_RDF, "is", "urn:miriam:chebi:CHEBI:15393"),
        Err(AnnotationError::InvalidNamespace { .. })
    ));
    // The URL is refused whatever prefix it is bound under.
    assert!(matches!(
        species.add_qualifier_statement(
            ("bqbiol", crate::URL_RDF),
            "is",
            "urn:miriam:chebi:CHEBI:15393"
        ),
        Err(AnnotationError::InvalidNamespace { .. })
    ));
    assert_eq!(
        before,
        document.to_xml_string().expect("the document serializes")
    );
    assert!(species.qualifier_statements().is_empty());
}

/// The `identifiers.org` mapping: MIRIAM URNs and OBO PURLs become
/// `identifiers.org` URLs, everything else is left alone.
#[test]
fn identifiers_org_url_maps_the_miriam_and_obo_forms() {
    assert_eq!(
        identifiers_org_url("urn:miriam:pubmed:19233211").as_deref(),
        Some("https://identifiers.org/pubmed:19233211")
    );
    assert_eq!(
        identifiers_org_url("urn:miriam:chebi:CHEBI:15393").as_deref(),
        Some("https://identifiers.org/chebi:CHEBI:15393")
    );
    assert_eq!(
        identifiers_org_url("http://purl.obolibrary.org/obo/CHEBI_15393").as_deref(),
        Some("https://identifiers.org/CHEBI:15393")
    );
    assert_eq!(
        identifiers_org_url("https://purl.obolibrary.org/obo/GO_0008150").as_deref(),
        Some("https://identifiers.org/GO:0008150")
    );
    assert_eq!(
        identifiers_org_url("https://identifiers.org/pubmed:19233211").as_deref(),
        Some("https://identifiers.org/pubmed:19233211")
    );
    assert_eq!(identifiers_org_url("urn:casq:function:FAS"), None);
    assert_eq!(identifiers_org_url("urn:miriam:pubmed"), None);
    assert_eq!(identifiers_org_url("http://example.org/x"), None);
}

/// The fixture models carry real MIRIAM annotations: every statement read from
/// them is a `bqbiol:` statement with `urn:` resources.
#[test]
fn the_fixture_models_read_their_miriam_annotations() {
    let document = Sbml::read_path("test-inputs/model.sbml").expect("the fixture reads");
    let model = document.model().get().expect("a model");
    let statements = model.qualifier_statements();
    assert!(!statements.is_empty(), "the model carries annotations");
    assert!(statements.iter().all(|it| it.namespace == URL_BQBIOL));
    assert!(statements
        .iter()
        .flat_map(|it| &it.resources)
        .all(|it| it.starts_with("http://identifiers.org/")));
    // The fixture model declares its species qualitatively.
    let species = model
        .qual_species()
        .get()
        .expect("a qualitative species list");
    let mut total = 0;
    for index in 0..species.len() {
        total += species.get(index).qualifier_statements().len();
    }
    assert!(total > 0, "the species carry annotations");
}

/// An add survives a serialization round trip unchanged.
#[test]
fn an_added_statement_round_trips() {
    let document = document();
    let compartment = compartment(&document);
    compartment
        .add_qualifier_statement(NS_BQMODEL, "is", "urn:miriam:biomodels.db:BIOMD0000000001")
        .expect("the add is valid");
    let before = compartment.qualifier_statements();
    let written = document.to_xml_string().expect("the document serializes");
    let reread = Sbml::read_str(&written).expect("the written document reads back");
    let compartment = reread
        .model()
        .get()
        .expect("a model")
        .compartments()
        .get()
        .expect("a compartment list")
        .get(0);
    assert_eq!(compartment.qualifier_statements(), before);
}

/// A new `<annotation>` is written before the object's other children: SBML
/// requires `notes` and `annotation` first, so adding a statement to a model
/// with a `<listOfCompartments>` puts the annotation ahead of it.
#[test]
fn a_new_annotation_is_written_before_the_other_children() {
    let document = document();
    let model = document.model().get().expect("a model");
    model
        .add_qualifier_statement(NS_BQBIOL, "is", "urn:miriam:chebi:CHEBI:15393")
        .expect("the add is valid");
    let children = model.xml_element().child_elements();
    assert_eq!(
        children[0].tag_name(),
        "annotation",
        "the annotation comes first: {:?}",
        children.iter().map(|it| it.tag_name()).collect::<Vec<_>>()
    );
    assert_eq!(
        children[1].tag_name(),
        "listOfCompartments",
        "the other children follow"
    );
}

/// An object without a `metaid` whose annotation already holds a description
/// adopts that description's `rdf:about` as its `metaid`, so the statements
/// the annotation already held stay readable after the add.
#[test]
fn add_adopts_the_existing_descriptions_about_as_the_metaid() {
    let document = Sbml::read_str(
        r##"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
    <annotation>
      <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
               xmlns:bqbiol="http://biomodels.net/biology-qualifiers/">
        <rdf:Description rdf:about="#old">
          <bqbiol:is>
            <rdf:Bag>
              <rdf:li rdf:resource="urn:a"/>
            </rdf:Bag>
          </bqbiol:is>
        </rdf:Description>
      </rdf:RDF>
    </annotation>
    <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
  </model>
</sbml>"##,
    )
    .expect("the test document is well-formed XML");
    let model = document.model().get().expect("a model");
    assert_eq!(model.qualifier_statements().len(), 1);
    model
        .add_qualifier_statement(NS_BQBIOL, "is", "urn:b")
        .expect("the add is valid");
    assert_eq!(
        model.meta_id().get().map(|it| it.as_str().to_string()),
        Some("old".to_string()),
        "the existing rdf:about became the object's metaid"
    );
    let statements = model.qualifier_statements();
    assert_eq!(statements.len(), 1);
    assert_eq!(statements[0].resources, ["urn:a", "urn:b"]);
    let xml = document.to_xml_string().expect("the document serializes");
    assert_eq!(xml.matches("<rdf:Description").count(), 1, "{xml}");
}

/// When the existing description's `rdf:about` is not a usable `metaid`, the
/// add generates one and repoints the description to it, keeping its
/// statements readable.
#[test]
fn add_repoints_a_description_whose_about_is_not_a_metaid() {
    let document = Sbml::read_str(
        r##"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
    <annotation>
      <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
               xmlns:bqbiol="http://biomodels.net/biology-qualifiers/">
        <rdf:Description rdf:about="#1bad">
          <bqbiol:is>
            <rdf:Bag>
              <rdf:li rdf:resource="urn:a"/>
            </rdf:Bag>
          </bqbiol:is>
        </rdf:Description>
      </rdf:RDF>
    </annotation>
  </model>
</sbml>"##,
    )
    .expect("the test document is well-formed XML");
    let model = document.model().get().expect("a model");
    model
        .add_qualifier_statement(NS_BQBIOL, "is", "urn:b")
        .expect("the add is valid");
    assert_eq!(
        model.meta_id().get().map(|it| it.as_str().to_string()),
        Some("metaid-1".to_string())
    );
    assert_eq!(
        model.qualifier_statements()[0].resources,
        ["urn:a", "urn:b"]
    );
    let xml = document.to_xml_string().expect("the document serializes");
    assert!(xml.contains(r##"rdf:about="#metaid-1""##), "{xml}");
}

/// The compartment of the fixture document is reachable through the same API as
/// the species: the methods are on `SBase`, so any object carries them, not one class.
#[test]
fn the_api_works_on_any_object_element() {
    let document = document();
    let compartment = compartment(&document);
    compartment
        .add_qualifier_statement(NS_BQBIOL, "isPartOf", "urn:miriam:ncbitaxon:9606")
        .expect("the add is valid");
    assert_eq!(compartment.qualifier_statements()[0].qualifier, "isPartOf");
}

/// A qualifier holding its resources in an `rdf:Seq` (or directly as `rdf:li`
/// children) is read, and an add joins the shape it already has instead of
/// inventing a second container.
#[test]
fn statements_read_seq_and_direct_li_shapes_and_add_joins_them() {
    let document = Sbml::read_str(
        r##"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
<listOfSpecies>
  <species id="s" compartment="c" initialAmount="1" metaid="meta_s"
           hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true">
    <annotation>
      <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
               xmlns:bqbiol="http://biomodels.net/biology-qualifiers/">
        <rdf:Description rdf:about="#meta_s">
          <bqbiol:is>
            <rdf:Seq>
              <rdf:li rdf:resource="urn:miriam:chebi:CHEBI:15393"/>
            </rdf:Seq>
          </bqbiol:is>
          <bqbiol:isDescribedBy>
            <rdf:li rdf:resource="urn:miriam:pubmed:19233211"/>
          </bqbiol:isDescribedBy>
        </rdf:Description>
      </rdf:RDF>
    </annotation>
  </species>
</listOfSpecies>
  </model>
</sbml>"##,
    )
    .expect("the test document is well-formed XML");
    let species = species(&document);
    let statements = species.qualifier_statements();
    assert_eq!(statements.len(), 2);
    assert_eq!(statements[0].resources, ["urn:miriam:chebi:CHEBI:15393"]);
    assert_eq!(statements[1].resources, ["urn:miriam:pubmed:19233211"]);

    species
        .add_qualifier_statement(NS_BQBIOL, "isDescribedBy", "urn:miriam:pubmed:23973961")
        .expect("the add is valid");
    let statements = species.qualifier_statements();
    assert_eq!(
        statements[1].resources,
        ["urn:miriam:pubmed:19233211", "urn:miriam:pubmed:23973961"]
    );
    // The direct-`rdf:li` shape is kept: no `rdf:Bag` was invented.
    let xml = document.to_xml_string().expect("the document serializes");
    assert!(xml.contains("<bqbiol:isDescribedBy>"), "{xml}");
    assert!(
        !xml.contains("<bqbiol:isDescribedBy>\n                <rdf:Bag>"),
        "{xml}"
    );
}

/// Removing the only resource of a single-`rdf:resource` qualifier prunes the
/// qualifier element itself, and an object without a `metaid` reads and
/// removes the descriptions its annotation carries.
#[test]
fn remove_from_the_single_resource_form_and_without_a_metaid() {
    let document = Sbml::read_str(
        r##"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
<listOfSpecies>
  <species id="s" compartment="c" initialAmount="1"
           hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true">
    <annotation>
      <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
               xmlns:bqbiol="http://biomodels.net/biology-qualifiers/">
        <rdf:Description rdf:about="#whoever">
          <bqbiol:is rdf:resource="urn:miriam:chebi:CHEBI:15393"/>
        </rdf:Description>
      </rdf:RDF>
    </annotation>
  </species>
</listOfSpecies>
  </model>
</sbml>"##,
    )
    .expect("the test document is well-formed XML");
    let species = species(&document);
    assert_eq!(species.qualifier_statements().len(), 1);
    assert!(species.remove_qualifier_statement(URL_BQBIOL, "is", "urn:miriam:chebi:CHEBI:15393"));
    assert!(species.qualifier_statements().is_empty());
    assert!(!species.annotation().is_set());
}

/// `qualifier_namespace` maps exactly the three qualifier vocabularies, and a
/// namespace written with an empty prefix (a default-namespace qualifier) is
/// usable and readable back.
#[test]
fn qualifier_namespace_maps_the_three_vocabularies_and_empty_prefix_writes() {
    assert_eq!(qualifier_namespace(URL_BQBIOL), Some(NS_BQBIOL));
    assert_eq!(qualifier_namespace(crate::URL_BQMODEL), Some(NS_BQMODEL));
    assert_eq!(
        qualifier_namespace(crate::URL_DUBLIN_CORE),
        Some(crate::NS_DUBLIN_CORE)
    );
    assert_eq!(qualifier_namespace(crate::URL_RDF), None);
    assert_eq!(qualifier_namespace("http://example.org/qualifiers/"), None);

    let document = document();
    let species = species(&document);
    species
        .add_qualifier_statement(("", URL_BQBIOL), "is", "urn:miriam:chebi:CHEBI:15393")
        .expect("an empty prefix writes a default-namespace qualifier");
    assert_eq!(
        species.qualifier_statements()[0].resources,
        ["urn:miriam:chebi:CHEBI:15393"]
    );
}

/// The `AnnotationError` display names the refusal, for the three variants.
#[test]
fn annotation_errors_display_their_refusal() {
    assert!(AnnotationError::EmptyResource
        .to_string()
        .contains("non-empty"));
    assert!(AnnotationError::InvalidNamespace {
        namespace: ("bad prefix", URL_BQBIOL),
        message: "not an NCName".to_string(),
    }
    .to_string()
    .contains("not an NCName"));
    assert!(AnnotationError::InvalidQualifier {
        qualifier: "not:a:name".to_string(),
        message: "bad local name".to_string(),
    }
    .to_string()
    .contains("not:a:name"));
}

/// The `identifiers.org` mapping keeps an `http:` `identifiers.org` URL and
/// refuses malformed `urn:miriam:` / OBO forms.
#[test]
fn identifiers_org_url_refuses_malformed_forms() {
    assert_eq!(
        identifiers_org_url("http://identifiers.org/pubmed:19233211").as_deref(),
        Some("http://identifiers.org/pubmed:19233211")
    );
    assert_eq!(identifiers_org_url("urn:miriam::1"), None);
    assert_eq!(identifiers_org_url("urn:miriam:pubmed:"), None);
    assert_eq!(
        identifiers_org_url("http://purl.obolibrary.org/obo/CHEBI"),
        None
    );
    assert_eq!(
        identifiers_org_url("http://purl.obolibrary.org/obo/_15393"),
        None
    );
}

/// A qualifier element holding no resource is not a statement: an empty
/// `<bqbiol:is/>` is not reported, next to a real statement.
#[test]
fn an_empty_qualifier_is_not_reported() {
    let document = Sbml::read_str(
        r##"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
<listOfSpecies>
  <species id="s" compartment="c" initialAmount="1" metaid="meta_s"
           hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true">
    <annotation>
      <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
               xmlns:bqbiol="http://biomodels.net/biology-qualifiers/">
        <rdf:Description rdf:about="#meta_s">
          <bqbiol:is/>
          <bqbiol:isDescribedBy>
            <rdf:Bag>
              <rdf:li rdf:resource="urn:miriam:pubmed:19233211"/>
            </rdf:Bag>
          </bqbiol:isDescribedBy>
        </rdf:Description>
      </rdf:RDF>
    </annotation>
  </species>
</listOfSpecies>
  </model>
</sbml>"##,
    )
    .expect("the test document is well-formed XML");
    let statements = species(&document).qualifier_statements();
    assert_eq!(statements.len(), 1);
    assert_eq!(statements[0].qualifier, "isDescribedBy");
}

/// Pruning is per description: removing a resource from one description
/// prunes that description when it empties, but a pre-existing empty
/// description of the same object that the removal did not touch stays.
#[test]
fn remove_prunes_only_the_description_it_touched() {
    let document = Sbml::read_str(
        r##"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
<listOfSpecies>
  <species id="s" compartment="c" initialAmount="1" metaid="meta_s"
           hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true">
    <annotation>
      <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
               xmlns:bqbiol="http://biomodels.net/biology-qualifiers/">
        <rdf:Description rdf:about="#meta_s">
          <bqbiol:is>
            <rdf:Bag>
              <rdf:li rdf:resource="urn:miriam:chebi:CHEBI:15393"/>
            </rdf:Bag>
          </bqbiol:is>
        </rdf:Description>
        <rdf:Description rdf:about="#meta_s"/>
      </rdf:RDF>
    </annotation>
  </species>
</listOfSpecies>
  </model>
</sbml>"##,
    )
    .expect("the test document is well-formed XML");
    let species = species(&document);
    assert!(species.remove_qualifier_statement(URL_BQBIOL, "is", "urn:miriam:chebi:CHEBI:15393"));
    let xml = document.to_xml_string().expect("the document serializes");
    assert_eq!(
        xml.matches("<rdf:Description").count(),
        1,
        "the touched description is pruned, the untouched empty one stays: {xml}"
    );
    assert!(species.annotation().is_set());
}
