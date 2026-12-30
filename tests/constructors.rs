//! The public constructors of objects with a *required* child.
//!
//! A constructor builds a fresh element and fills in what the specification requires of it. A
//! required child cannot be filled in with `RequiredXmlChild::set`, which replaces the child that
//! is there and panics when there is none, so these constructors insert the child instead. Each
//! test builds an object through its constructor alone, attaches it to a document, writes the
//! document and reads it back, so a constructor that panics, or builds an element the typed view
//! cannot read, fails here.

use biodivine_lib_sbml::core::{SBase, SId};
use biodivine_lib_sbml::layout::{
    BoundingBox, CubicBezier, Curve, Dimensions, GraphicalObject, Layout, LineSegment, Point,
    ReactionGlyph, SpeciesGlyph, SpeciesReferenceGlyph, XsiType,
};
use biodivine_lib_sbml::math::{Math, MathNode};
use biodivine_lib_sbml::qual::{AbstractTerm, DefaultTerm, FunctionTerm, Transition};
use biodivine_lib_sbml::xml::{
    Document, OptionalXmlChild, OptionalXmlProperty, RequiredXmlChild, RequiredXmlProperty,
    XmlChildDefault, XmlElement, XmlList, XmlSubtype, XmlSupertype, XmlWrapper,
};
use biodivine_lib_sbml::{
    Sbml, NS_LAYOUT, NS_QUAL, NS_SBML_CORE, URL_PACKAGE_LAYOUT, URL_PACKAGE_QUAL, URL_SBML_CORE,
};

/// A Level 3 Version 2 document that declares Layout and Qual and has an empty model.
fn document() -> Sbml {
    Sbml::read_str(&format!(
        r#"<sbml xmlns="{URL_SBML_CORE}" level="3" version="2"
                 xmlns:layout="{URL_PACKAGE_LAYOUT}" layout:required="false"
                 xmlns:qual="{URL_PACKAGE_QUAL}" qual:required="true">
             <model id="m">
               <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
               <qual:listOfQualitativeSpecies>
                 <qual:qualitativeSpecies qual:id="s" qual:compartment="c" qual:constant="false"/>
               </qual:listOfQualitativeSpecies>
             </model>
           </sbml>"#
    ))
    .expect("The test document is well formed.")
}

fn id(value: &str) -> SId {
    SId::try_from(value).expect("A valid identifier.")
}

/// The document written and read back, so the assertions read what a consumer would.
fn round_trip(document: &Sbml) -> Sbml {
    let written = document.to_xml_string().expect("The document serializes.");
    Sbml::read_str(&written).expect("The written document reads back.")
}

/// The rule ids `document` reports.
fn rules_of(document: &Sbml) -> Vec<String> {
    document
        .validate()
        .expect("No cancellation trigger is registered.")
        .into_iter()
        .map(|issue| issue.rule().to_string())
        .collect()
}

fn doc_of(sbml: &Sbml) -> Document {
    sbml.xml_element().document()
}

#[test]
fn the_layout_constructors_fill_their_required_children() {
    let sbml = document();
    let doc = doc_of(&sbml);
    let model = sbml.model().get().unwrap();

    let layout = Layout::new(
        doc.clone(),
        id("l"),
        Dimensions::new(doc.clone(), 100.0, 50.0),
    );
    model.layouts().get_or_create().push(layout);
    let layout = model.layouts().get().unwrap().get(0);

    let bounding_box = |x: f64| {
        BoundingBox::new(
            doc.clone(),
            Point::new(doc.clone(), x, 1.0),
            Dimensions::new(doc.clone(), 3.0, 4.0),
        )
    };
    layout
        .additional_graph_obj()
        .get_or_create()
        .push(GraphicalObject::new(
            doc.clone(),
            id("g"),
            bounding_box(2.0),
        ));

    let segments = XmlList::<LineSegment>::from(XmlElement::new_qualified(
        doc.clone(),
        "listOfCurveSegments",
        NS_LAYOUT,
    ));
    segments.push(LineSegment::new(
        doc.clone(),
        Point::new(doc.clone(), 0.0, 0.0),
        Point::new(doc.clone(), 5.0, 5.0),
    ));
    segments.push(LineSegment::from(
        CubicBezier::new(
            doc.clone(),
            Point::new(doc.clone(), 5.0, 5.0),
            Point::new(doc.clone(), 9.0, 9.0),
            Point::new(doc.clone(), 6.0, 5.0),
            Point::new(doc.clone(), 9.0, 8.0),
        )
        .xml_element()
        .clone(),
    ));
    let glyphs = XmlList::<SpeciesReferenceGlyph>::from(XmlElement::new_qualified(
        doc.clone(),
        "listOfSpeciesReferenceGlyphs",
        NS_LAYOUT,
    ));
    glyphs.push(SpeciesReferenceGlyph::new(doc.clone(), id("srg"), id("sg")));
    layout
        .species_glyphs()
        .get_or_create()
        .push(SpeciesGlyph::new(doc.clone(), id("sg")));
    let reaction_glyph = ReactionGlyph::new(doc.clone(), id("rg"), glyphs);
    reaction_glyph
        .curve()
        .set(Curve::new(doc.clone(), segments));
    layout
        .reaction_glyphs()
        .get_or_create()
        .push(reaction_glyph);

    let read = round_trip(&sbml);
    assert_eq!(rules_of(&read), Vec::<String>::new());
    let layout = read.model().get().unwrap().layouts().get().unwrap().get(0);
    assert_eq!(layout.id().get(), id("l"));
    assert_eq!(layout.dimensions().get().width().get(), 100.0);

    let object = layout.additional_graph_obj().get().unwrap().get(0);
    assert_eq!(object.id().get(), id("g"));
    let bounds = object.bounding_box().get();
    assert_eq!(bounds.position().get().x().get(), 2.0);
    assert_eq!(bounds.dimensions().get().height().get(), 4.0);

    let reaction_glyph = layout.reaction_glyphs().get().unwrap().get(0);
    assert_eq!(reaction_glyph.id().get(), id("rg"));
    let glyphs = reaction_glyph.species_reference_glyphs().get();
    assert_eq!(glyphs.len(), 1);
    assert_eq!(glyphs.get(0).species_glyph().get(), id("sg"));
    let segments = reaction_glyph.curve().get().unwrap().curve_segments().get();
    assert_eq!(segments.len(), 2);
    let line = segments.get(0);
    assert_eq!(line.start().get().x().get(), 0.0);
    assert_eq!(line.end().get().y().get(), 5.0);
    let bezier = CubicBezier::from(segments.get(1).xml_element().clone());
    assert_eq!(bezier.base_point1().get().unwrap().x().get(), 6.0);
    // The written variant attributes read back as the typed values.
    assert_eq!(line.xsi_type().get(), XsiType::LineSegment);
    assert_eq!(bezier.xsi_type().get(), XsiType::CubicBezier);
    assert_eq!(bezier.base_point2().get().unwrap().y().get(), 8.0);
}

#[test]
fn the_qual_constructors_fill_their_required_children() {
    let sbml = document();
    let doc = doc_of(&sbml);
    let model = sbml.model().get().unwrap();

    let terms = XmlList::<AbstractTerm>::from(XmlElement::new_qualified(
        doc.clone(),
        "listOfFunctionTerms",
        NS_QUAL,
    ));
    terms.push(DefaultTerm::new(doc.clone(), 0).upcast());
    // `s` is the qualitative species of `document`, which a `ci` of a function term may name.
    let math = Math::new(doc.clone(), MathNode::ci(doc.clone(), "s"));
    terms.push(FunctionTerm::new(doc.clone(), 1, math).upcast());
    model
        .transitions()
        .get_or_create()
        .push(Transition::new(doc.clone(), terms));

    let read = round_trip(&sbml);
    assert_eq!(rules_of(&read), Vec::<String>::new());
    let transition = read
        .model()
        .get()
        .unwrap()
        .transitions()
        .get()
        .unwrap()
        .get(0);
    let terms = transition.function_terms().get();
    assert_eq!(terms.len(), 2);
    let term = terms
        .get(1)
        .try_downcast::<FunctionTerm>()
        .expect("The second term is a function term.");
    assert_eq!(term.result_level().get(), 1);
    assert!(term.math().get().to_string().contains("<ci>s</ci>"));
}

/// A point built by [`Point::new`] is a `<position>`; a curve segment's constructor places it under
/// the name of its slot, and the identifier, the coordinates and the children of the point move
/// with it. A point that already has the slot's name is placed as it is.
#[test]
fn a_point_takes_the_name_of_its_slot_with_its_content() {
    let sbml = document();
    let doc = doc_of(&sbml);

    let start = Point::new(doc.clone(), 1.0, 2.0);
    start.id().set_some(&id("p"));
    start.annotation().set(XmlElement::new_qualified(
        doc.clone(),
        "annotation",
        NS_SBML_CORE,
    ));
    let end = Point::from(XmlElement::new_qualified(doc.clone(), "end", NS_LAYOUT));
    end.x().set(&3.0);
    end.y().set(&4.0);
    let end_element = end.xml_element().clone();

    let line = LineSegment::new(doc.clone(), start, end);
    let start = line.start().get();
    assert_eq!(start.xml_element().tag_name(), "start");
    assert_eq!(start.id().get(), Some(id("p")));
    assert_eq!(start.x().get(), 1.0);
    assert_eq!(start.y().get(), 2.0);
    assert!(start.annotation().is_set());
    assert_eq!(line.end().get().xml_element(), &end_element);

    // The variant attribute is the one the typed view reads.
    assert_eq!(line.xsi_type().get(), XsiType::LineSegment);
}

/// The same holds for a bounding box: a point of another name becomes its `<position>`.
#[test]
fn a_bounding_box_takes_its_position_under_the_slot_name() {
    let sbml = document();
    let doc = doc_of(&sbml);
    let point = Point::from(XmlElement::new_qualified(doc.clone(), "start", NS_LAYOUT));
    point.x().set(&5.0);
    point.y().set(&6.0);
    let bounds = BoundingBox::new(doc.clone(), point, Dimensions::new(doc.clone(), 1.0, 1.0));
    let position = bounds.position().get();
    assert_eq!(position.xml_element().tag_name(), "position");
    assert_eq!(position.x().get(), 5.0);
}

/// The core constructors of the three types whose `id` is required take that `id` and write it,
/// so an object built through its constructor alone carries the attribute validation requires.
/// Before `Compartment::new` took an `id` (and before `UnitDefinition` and
/// `FunctionDefinition` had a `new` at all), a model built only from constructors reported a
/// missing required `id` on each of them.
#[test]
fn the_id_bearing_core_constructors_fill_their_required_id() {
    use biodivine_lib_sbml::core::{Compartment, FunctionDefinition, UnitDefinition};

    let sbml = Sbml::default();
    let doc = doc_of(&sbml);
    let model = sbml.model().get_or_create();

    model
        .compartments()
        .get_or_create()
        .push(Compartment::new(doc.clone(), &id("cell"), true));
    model
        .unit_definitions()
        .get_or_create()
        .push(UnitDefinition::new(doc.clone(), &id("myUnit")));
    model
        .function_definitions()
        .get_or_create()
        .push(FunctionDefinition::new(doc.clone(), &id("myFunc")));

    let read = round_trip(&sbml);
    let model = read.model().get().unwrap();
    let compartment = model.compartments().get().unwrap().get(0);
    assert_eq!(compartment.id().get(), id("cell"));
    assert!(compartment.constant().get());
    assert_eq!(
        model.unit_definitions().get().unwrap().get(0).id().get(),
        id("myUnit")
    );
    assert_eq!(
        model
            .function_definitions()
            .get()
            .unwrap()
            .get(0)
            .id()
            .get(),
        id("myFunc")
    );

    let missing_id: Vec<String> = read
        .validate()
        .expect("No cancellation trigger is registered.")
        .into_iter()
        .filter(|issue| issue.message().contains("missing required attribute [id]"))
        .map(|issue| format!("{}: {}", issue.rule(), issue.message()))
        .collect();
    assert!(
        missing_id.is_empty(),
        "constructor-built objects must carry their required id: {missing_id:?}"
    );
}
