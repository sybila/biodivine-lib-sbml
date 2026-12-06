//! The firing tests of the Arrays rules.
//!
//! Every rule this crate reports under its own id has a document that violates it here. Most tests
//! assert that the document reports the rule and nothing else of the package; where one document breaks
//! two requirements, the test states the pair and why (a repeated axis number is a gap as well, an
//! operation on two vectors also has two shapes to compare).
//!
//! The documents are built in the tests rather than read from `test-inputs/`, because a document that
//! violates exactly one rule is deliberately invalid and there is nothing to copy. The one document
//! that *is* somebody else's is the specification's example, and `crate::arrays::tests` reads it.
use crate::{Sbml, SbmlIssue};

/// The core namespace of the documents the tests build.
const CORE: &str = "http://www.sbml.org/sbml/level3/version1/core";
/// The namespace of the package, as the documents declare it.
const ARRAYS: &str = "http://www.sbml.org/sbml/level3/version1/arrays/version1";

/// A document that declares the package and holds `body` in its model.
///
/// The model carries a compartment `c`, a constant parameter `n` with the value 3 and a parameter `k`
/// that is not constant, so that a test can name a constant and a non-constant value without writing
/// its own model.
fn declared(declaration: &str, body: &str) -> String {
    format!(
        r#"<sbml xmlns="{CORE}" level="3" version="1" xmlns:arrays="{ARRAYS}" {declaration}>
             <model id="m">
               <listOfParameters>
                 <parameter id="n" value="3" constant="true"/>
                 <parameter id="k" value="1" constant="false"/>
               </listOfParameters>
               {body}
             </model>
           </sbml>"#
    )
}

/// A document that declares the package as required, holding `body`.
fn document(body: &str) -> String {
    declared(r#"arrays:required="true""#, body)
}

/// A document whose root carries `declaration` instead of the package declaration.
fn document_with_root(declaration: &str) -> String {
    format!(
        r#"<sbml xmlns="{CORE}" level="3" version="1" {declaration}>
             <model id="m">
               <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
             </model>
           </sbml>"#
    )
}

/// An `initialAssignment` of the parameter `k` whose formula is `expression`.
fn value_math(expression: &str) -> String {
    format!(
        r#"<listOfInitialAssignments>
             <initialAssignment symbol="k">
               <math xmlns="http://www.w3.org/1998/Math/MathML">{expression}</math>
             </initialAssignment>
           </listOfInitialAssignments>"#
    )
}

/// The compartment `c` and a species named `id` in it, carrying `children`.
///
/// The compartment is not an array, so a species in it is the shape that reports nothing under rule
/// `arrays-20115`.
fn species(id: &str, children: &str) -> String {
    format!(
        r#"<listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
           <listOfSpecies>
             <species id="{id}" compartment="c" hasOnlySubstanceUnits="false"
                      boundaryCondition="false" constant="false">{children}</species>
           </listOfSpecies>"#
    )
}

/// A body with a compartment `a` that is an array over `axes` axes of size `n`, and one species `A`
/// that names it and carries `children`.
///
/// It is the shape the specification's own example has, so a test of an index can resolve the target of
/// its reference: a species that names an arrayed compartment carries an index for `compartment`, and
/// rule `arrays-20115` is quiet because it does.
fn arrayed(axes: u32, children: &str) -> String {
    let numbers = (0..axes)
        .map(|number| format!(r#"arrays:size="n" arrays:arrayDimension="{number}""#))
        .collect::<Vec<_>>();
    format!(
        r#"<listOfCompartments><compartment id="a" constant="true">{}</compartment></listOfCompartments>
           <listOfSpecies><species id="A" compartment="a" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false">{children}</species></listOfSpecies>"#,
        dimensions(&numbers)
    )
}

/// A `listOfDimensions` holding the given `<dimension>` elements, written as their attributes.
fn dimensions(attributes: &[String]) -> String {
    let items = attributes
        .iter()
        .map(|it| format!("<arrays:dimension {it}/>"))
        .collect::<String>();
    format!("<arrays:listOfDimensions>{items}</arrays:listOfDimensions>")
}

/// One `listOfDimensions` holding `content` verbatim, for the tests that write an element a container
/// does not permit.
fn dimensions_with(content: &str) -> String {
    format!("<arrays:listOfDimensions>{content}</arrays:listOfDimensions>")
}

/// A `listOfIndices` holding one `<index>` per `(attributes, formula)` pair.
fn indices(items: &[(&str, &str)]) -> String {
    let items = items
        .iter()
        .map(|(attributes, expression)| {
            format!(
                r#"<arrays:index {attributes}>
                     <math xmlns="http://www.w3.org/1998/Math/MathML">{expression}</math>
                   </arrays:index>"#
            )
        })
        .collect::<String>();
    format!("<arrays:listOfIndices>{items}</arrays:listOfIndices>")
}

/// One `listOfIndices` holding `content` verbatim.
fn indices_with(content: &str) -> String {
    format!("<arrays:listOfIndices>{content}</arrays:listOfIndices>")
}

/// The issues of a document.
fn issues_of(text: &str) -> Vec<SbmlIssue> {
    Sbml::read_str(text)
        .expect("The test document is well-formed XML.")
        .validate()
        .expect("Validation cannot be cancelled here.")
}

/// The ids of the package's rules that the document reports, in report order.
fn arrays_rules_of(text: &str) -> Vec<String> {
    issues_of(text)
        .into_iter()
        .filter(|it| it.rule().starts_with("arrays-"))
        .map(|it| it.rule().to_string())
        .collect()
}

/// Asserts that the document reports `rule` and no other rule of the package.
fn only(rule: &str, text: &str) {
    assert_eq!(
        arrays_rules_of(text),
        vec![rule.to_string()],
        "The document should report {rule} alone ({:?})",
        issues_of(text)
            .iter()
            .map(|it| it.message())
            .collect::<Vec<_>>()
    );
}

/// Asserts that the document reports exactly `expected`, in order.
fn exactly(expected: &[&str], text: &str) {
    assert_eq!(
        arrays_rules_of(text),
        expected.iter().map(|it| it.to_string()).collect::<Vec<_>>(),
        "({:?})",
        issues_of(text)
            .iter()
            .map(|it| it.message())
            .collect::<Vec<_>>()
    );
}

// ---------------------------------------------------------------------------------------------
// The declaration of the package
// ---------------------------------------------------------------------------------------------

/// ### Rule arrays-10201
/// The namespace is declared and `arrays:required` is not.
#[test]
fn the_package_declaration_must_be_present() {
    only(
        "arrays-10201",
        &document_with_root(&format!(r#"xmlns:arrays="{ARRAYS}""#)),
    );
}

/// ### Rule arrays-10201
/// A document that does not declare the package is not asked for the attribute.
#[test]
fn a_document_of_the_core_is_not_asked_for_the_declaration() {
    assert!(arrays_rules_of(&document_with_root("")).is_empty());
}

/// ### Rule arrays-10202
#[test]
fn the_package_declaration_must_be_a_boolean() {
    only(
        "arrays-10202",
        &declared(r#"arrays:required="perhaps""#, ""),
    );
}

/// ### Rule arrays-10203
#[test]
fn the_package_declaration_must_be_true() {
    only("arrays-10203", &declared(r#"arrays:required="false""#, ""));
}

// ---------------------------------------------------------------------------------------------
// MathML: the selector and the vector
// ---------------------------------------------------------------------------------------------

/// ### Rule arrays-10206
/// The first argument of a `selector` is a number, not an array.
#[test]
fn a_selector_over_something_that_is_not_an_array_is_reported() {
    only(
        "arrays-10206",
        &document(&value_math("<apply><selector/><cn>1</cn></apply>")),
    );
}

/// ### Rule arrays-10206
/// The first argument names an object of the model that has no dimensions.
#[test]
fn a_selector_over_an_object_that_is_not_an_array_is_reported() {
    only(
        "arrays-10206",
        &document(&value_math(
            "<apply><selector/><ci>c</ci><cn>0</cn></apply>",
        )),
    );
}

/// ### Rule arrays-10207
/// A one-dimensional vector with two position arguments.
#[test]
fn a_selector_whose_argument_count_does_not_match_is_reported() {
    only(
        "arrays-10207",
        &document(&value_math(
            "<apply><selector/><vector><cn>1</cn><cn>2</cn></vector><cn>0</cn><cn>0</cn></apply>",
        )),
    );
}

/// ### Rule arrays-10207
/// Two nested vectors and one position argument.
#[test]
fn a_selector_over_a_matrix_with_one_position_is_reported() {
    only(
        "arrays-10207",
        &document(&value_math(
            "<apply><selector/><vector><vector><cn>1</cn></vector></vector><cn>0</cn></apply>",
        )),
    );
}

/// ### Rule arrays-10208
/// A position argument names a parameter that is not constant.
#[test]
fn a_position_argument_that_is_not_statically_computable_is_reported() {
    only(
        "arrays-10208",
        &document(&value_math(
            "<apply><selector/><vector><cn>1</cn></vector><ci>k</ci></apply>",
        )),
    );
}

/// ### Rule arrays-10208
/// A position argument that names a constant parameter is permitted.
#[test]
fn a_position_argument_that_is_constant_is_permitted() {
    assert!(arrays_rules_of(&document(&value_math(
        "<apply><selector/><vector><cn>1</cn></vector><ci>n</ci></apply>",
    )))
    .is_empty());
}

/// ### Rule arrays-10209
/// A position argument that is a vector.
#[test]
fn a_position_argument_that_is_a_vector_is_reported() {
    only(
        "arrays-10209",
        &document(&value_math(
            "<apply><selector/><vector><cn>1</cn><cn>2</cn></vector><vector><cn>0</cn></vector></apply>",
        )),
    );
}

/// ### Rule arrays-10211
/// An operation whose operand is a vector.
#[test]
fn an_operation_on_a_vector_is_reported() {
    only(
        "arrays-10211",
        &document(&value_math(
            "<apply><plus/><vector><cn>1</cn><cn>2</cn></vector><cn>1</cn></apply>",
        )),
    );
}

/// ### Rule arrays-10211
/// An operation whose operand names an arrayed object.
///
/// The species `A` is arrayed and names the non-arrayed compartment `c`, so rule `arrays-20115` is
/// quiet and the operation is the only report.
#[test]
fn an_operation_on_an_arrayed_object_is_reported() {
    let body = format!(
        "{}<listOfInitialAssignments><initialAssignment symbol=\"k\"><math \
         xmlns=\"http://www.w3.org/1998/Math/MathML\"><apply><plus/><ci>A</ci><cn>1</cn></apply></math>\
         </initialAssignment></listOfInitialAssignments>",
        species(
            "A",
            &dimensions(&[r#"arrays:id="i" arrays:size="n" arrays:arrayDimension="0""#.to_string()])
        )
    );
    only("arrays-10211", &document(&body));
}

/// ### Rule arrays-10212
/// Two operands of one operation whose dimensions disagree.
///
/// The same document breaks `arrays-10211` twice: an operation with two vector operands is an operation
/// on vectors whatever their sizes are, and the two rules state different requirements. The two
/// `10211` reports are the two operands, and `10212` is the disagreement between them.
#[test]
fn operands_whose_dimensions_disagree_are_reported() {
    exactly(
        &["arrays-10211", "arrays-10211", "arrays-10212"],
        &document(&value_math(
            "<apply><plus/><vector><cn>1</cn><cn>2</cn></vector><vector><cn>1</cn></vector></apply>",
        )),
    );
}

/// ### Rule arrays-10213
/// The value of an object is a vector literal.
#[test]
fn an_object_whose_value_is_a_vector_is_reported() {
    only(
        "arrays-10213",
        &document(&value_math("<vector><cn>1</cn><cn>2</cn></vector>")),
    );
}

/// ### Rule arrays-10213
/// The value of an object is an arrayed object.
#[test]
fn an_object_whose_value_is_an_arrayed_object_is_reported() {
    let body = format!(
        "{}<listOfInitialAssignments><initialAssignment symbol=\"k\"><math \
         xmlns=\"http://www.w3.org/1998/Math/MathML\"><ci>A</ci></math></initialAssignment>\
         </listOfInitialAssignments>",
        species(
            "A",
            &dimensions(
                &[r#"arrays:id="i" arrays:size="n" arrays:arrayDimension="0""#.to_string()]
            )
        )
    );
    only("arrays-10213", &document(&body));
}

// ---------------------------------------------------------------------------------------------
// The extended SBase class
// ---------------------------------------------------------------------------------------------

/// ### Rule arrays-20101
#[test]
fn a_second_list_of_dimensions_is_reported() {
    let list = dimensions(&[r#"arrays:size="n" arrays:arrayDimension="0""#.to_string()]);
    only(
        "arrays-20101",
        &document(&species("A", &format!("{list}{list}"))),
    );
}

/// ### Rule arrays-20102
#[test]
fn a_list_of_dimensions_may_only_hold_dimensions() {
    only(
        "arrays-20102",
        &document(&species("A", &dimensions_with("<arrays:listOfIndices/>"))),
    );
}

/// ### Rule arrays-20103
#[test]
fn a_gap_in_the_axis_numbers_is_reported() {
    only(
        "arrays-20103",
        &document(&species(
            "A",
            &dimensions(&[
                r#"arrays:size="n" arrays:arrayDimension="0""#.to_string(),
                r#"arrays:size="n" arrays:arrayDimension="2""#.to_string(),
            ]),
        )),
    );
}

/// ### Rule arrays-20104
///
/// A repeated axis number is a gap as well (two axes numbered 0 leave no axis numbered 1), so the same
/// document breaks rules `arrays-20104` and `arrays-20103`.
#[test]
fn a_repeated_axis_number_is_reported() {
    exactly(
        &["arrays-20104", "arrays-20103"],
        &document(&species(
            "A",
            &dimensions(&[
                r#"arrays:size="n" arrays:arrayDimension="0""#.to_string(),
                r#"arrays:size="n" arrays:arrayDimension="0""#.to_string(),
            ]),
        )),
    );
}

/// ### Rule arrays-20105
#[test]
fn a_list_of_dimensions_permits_only_the_two_core_attributes() {
    only(
        "arrays-20105",
        &document(&species("A", r#"<arrays:listOfDimensions id="axes"/>"#)),
    );
}

/// ### Rule arrays-20106
#[test]
fn a_list_object_may_not_carry_dimensions() {
    only(
        "arrays-20106",
        &document("<listOfSpecies><arrays:listOfDimensions/></listOfSpecies>"),
    );
}

/// ### Rule arrays-20107
#[test]
fn a_model_may_not_carry_dimensions() {
    let text = format!(
        r#"<sbml xmlns="{CORE}" level="3" version="1" xmlns:arrays="{ARRAYS}" arrays:required="true">
             <model id="m">
               <arrays:listOfDimensions/>
             </model>
           </sbml>"#
    );
    only("arrays-20107", &text);
}

/// ### Rule arrays-20108
#[test]
fn a_dimension_may_not_carry_dimensions() {
    only(
        "arrays-20108",
        &document(&species(
            "A",
            &dimensions_with(
                r#"<arrays:dimension arrays:size="n" arrays:arrayDimension="0"><arrays:listOfDimensions/></arrays:dimension>"#,
            ),
        )),
    );
}

/// ### Rule arrays-20109
#[test]
fn a_second_list_of_indices_is_reported() {
    let index = (
        r#"arrays:referencedAttribute="compartment" arrays:arrayDimension="0""#,
        "<ci>n</ci>",
    );
    let list = indices(&[index]);
    only(
        "arrays-20109",
        &document(&arrayed(1, &format!("{list}{list}"))),
    );
}

/// ### Rule arrays-20110
#[test]
fn a_list_of_indices_may_only_hold_indices() {
    only(
        "arrays-20110",
        &document(&species(
            "A",
            &indices_with(r#"<arrays:dimension arrays:size="n" arrays:arrayDimension="0"/>"#),
        )),
    );
}

/// ### Rule arrays-20111
///
/// The axes 0 and 2 are both axes of the referenced compartment, so rule `arrays-20305` is quiet and the
/// gap is the only report.
#[test]
fn a_gap_in_the_index_numbers_is_reported() {
    only(
        "arrays-20111",
        &document(&arrayed(
            3,
            &indices(&[
                (
                    r#"arrays:referencedAttribute="compartment" arrays:arrayDimension="0""#,
                    "<ci>n</ci>",
                ),
                (
                    r#"arrays:referencedAttribute="compartment" arrays:arrayDimension="2""#,
                    "<ci>n</ci>",
                ),
            ]),
        )),
    );
}

/// ### Rule arrays-20112
///
/// A repeated `(attribute, axis)` pair is a gap as well, so the same document breaks `arrays-20112` and
/// `arrays-20111`.
#[test]
fn a_repeated_index_pair_is_reported() {
    exactly(
        &["arrays-20112", "arrays-20111"],
        &document(&arrayed(
            1,
            &indices(&[
                (
                    r#"arrays:referencedAttribute="compartment" arrays:arrayDimension="0""#,
                    "<ci>n</ci>",
                ),
                (
                    r#"arrays:referencedAttribute="compartment" arrays:arrayDimension="0""#,
                    "<ci>n</ci>",
                ),
            ]),
        )),
    );
}

/// ### Rule arrays-20113
#[test]
fn a_list_of_indices_permits_only_the_two_core_attributes() {
    only(
        "arrays-20113",
        &document(&species("A", r#"<arrays:listOfIndices id="first"/>"#)),
    );
}

/// ### Rule arrays-20114
#[test]
fn a_parameter_may_not_carry_indices() {
    let text = document(
        r#"<listOfParameters><parameter id="p" value="1" constant="false"><arrays:listOfIndices/></parameter></listOfParameters>"#,
    );
    only("arrays-20114", &text);
}

/// ### Rule arrays-20115
#[test]
fn a_reference_to_an_array_without_an_index_is_reported() {
    // The species names the arrayed compartment `a` and carries no index for it.
    only("arrays-20115", &document(&arrayed(1, "")));
}

/// ### Rule arrays-20115
/// An index for the reference makes the same document valid.
#[test]
fn a_reference_to_an_array_with_an_index_is_permitted() {
    assert!(arrays_rules_of(&document(&arrayed(
        1,
        &indices(&[(
            r#"arrays:referencedAttribute="compartment" arrays:arrayDimension="0""#,
            "<ci>n</ci>",
        )]),
    )))
    .is_empty());
}

// ---------------------------------------------------------------------------------------------
// The Dimension class
// ---------------------------------------------------------------------------------------------

/// ### Rule arrays-20201
#[test]
fn a_dimension_permits_only_the_two_core_attributes() {
    only(
        "arrays-20201",
        &document(&species(
            "A",
            &dimensions(&[r#"name="axis" arrays:size="n" arrays:arrayDimension="0""#.to_string()]),
        )),
    );
}

/// ### Rule arrays-20202
#[test]
fn a_dimension_must_have_its_two_attributes() {
    only(
        "arrays-20202",
        &document(&species(
            "A",
            &dimensions(&[r#"arrays:size="n""#.to_string()]),
        )),
    );
}

/// ### Rule arrays-20203
#[test]
fn a_dimension_number_must_be_a_non_negative_integer() {
    only(
        "arrays-20203",
        &document(&species(
            "A",
            &dimensions(&[r#"arrays:size="n" arrays:arrayDimension="-1""#.to_string()]),
        )),
    );
}

/// ### Rule arrays-20204
#[test]
fn a_dimension_size_must_name_an_object_of_the_model() {
    only(
        "arrays-20204",
        &document(&species(
            "A",
            &dimensions(&[r#"arrays:size="missing" arrays:arrayDimension="0""#.to_string()]),
        )),
    );
}

/// ### Rule arrays-20204
/// The value names an object of the model, but not a parameter.
#[test]
fn a_dimension_size_must_name_a_parameter() {
    only(
        "arrays-20204",
        &document(&species(
            "A",
            &dimensions(&[r#"arrays:size="c" arrays:arrayDimension="0""#.to_string()]),
        )),
    );
}

/// ### Rule arrays-20205
#[test]
fn a_dimension_size_must_be_a_constant_parameter() {
    only(
        "arrays-20205",
        &document(&species(
            "A",
            &dimensions(&[r#"arrays:size="k" arrays:arrayDimension="0""#.to_string()]),
        )),
    );
}

/// ### Rule arrays-20205
/// The parameter is constant and scalar, and its value is not a non-negative integer.
#[test]
fn a_dimension_size_must_be_a_non_negative_integer() {
    let text = declared(
        r#"arrays:required="true""#,
        &format!(
            r#"<listOfParameters><parameter id="s" value="-3" constant="true"/></listOfParameters>{}"#,
            species(
                "A",
                &dimensions(&[r#"arrays:size="s" arrays:arrayDimension="0""#.to_string()])
            )
        ),
    );
    only("arrays-20205", &text);
}

/// ### Rule arrays-20205
/// A parameter that is itself an array is not a scalar.
#[test]
fn a_dimension_size_must_be_scalar() {
    let text = declared(
        r#"arrays:required="true""#,
        &format!(
            r#"<listOfParameters><parameter id="s" value="3" constant="true">{}{}</parameter></listOfParameters>{}"#,
            dimensions(&[
                r#"arrays:size="n" arrays:arrayDimension="0""#.to_string(),
                r#"arrays:size="n" arrays:arrayDimension="1""#.to_string(),
            ]),
            dimensions(&[]),
            species(
                "A",
                &dimensions(&[r#"arrays:size="s" arrays:arrayDimension="0""#.to_string()])
            )
        ),
    );
    only("arrays-20205", &text);
}

/// ### Rule arrays-20204
/// The pass reads the model by namespace, not by tag alone.
///
/// A stray child that spells its tag `model` in a namespace no specification defines is the type
/// check's report (core rule 10102), and it must not replace the real model: the dimension names the
/// parameter `n` of the real model, and a pass that indexes the stray instead would report it as
/// naming no object of the model.
#[test]
fn a_stray_model_tag_does_not_replace_the_real_model() {
    let text = format!(
        r#"<sbml xmlns="{CORE}" level="3" version="1" xmlns:arrays="{ARRAYS}" arrays:required="true"
                     xmlns:foo="http://example.com/foo">
             <foo:model/>
             <model id="m">
               <listOfParameters><parameter id="n" value="3" constant="true"/></listOfParameters>
               <listOfSpecies>
                 <species id="A" compartment="c" hasOnlySubstanceUnits="false"
                          boundaryCondition="false" constant="false">
                   <arrays:listOfDimensions>
                     <arrays:dimension arrays:id="i" arrays:size="n" arrays:arrayDimension="0"/>
                   </arrays:listOfDimensions>
                 </species>
               </listOfSpecies>
               <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
             </model>
           </sbml>"#
    );
    // The stray child is the only report: `10102` for it, and nothing of the package, because
    // `n` is a real parameter of the real model.
    assert_eq!(
        issues_of(&text)
            .into_iter()
            .map(|it| it.rule().to_string())
            .collect::<Vec<_>>(),
        vec!["10102".to_string()]
    );
}

// ---------------------------------------------------------------------------------------------
// The Index class
// ---------------------------------------------------------------------------------------------

/// ### Rule arrays-20301
#[test]
fn an_index_permits_only_the_two_core_attributes() {
    only(
        "arrays-20301",
        &document(&arrayed(
            1,
            &indices(&[(
                r#"id="first" arrays:referencedAttribute="compartment" arrays:arrayDimension="0""#,
                "<ci>n</ci>",
            )]),
        )),
    );
}

/// ### Rule arrays-20302
#[test]
fn an_index_must_have_its_two_attributes() {
    only(
        "arrays-20302",
        &document(&species(
            "A",
            &indices(&[(r#"arrays:arrayDimension="0""#, "<ci>n</ci>")]),
        )),
    );
}

/// ### Rule arrays-20303
/// A species has no `species` attribute, so an index for one names nothing.
#[test]
fn an_index_must_name_an_attribute_of_its_object() {
    only(
        "arrays-20303",
        &document(&species(
            "A",
            &indices(&[(
                r#"arrays:referencedAttribute="species" arrays:arrayDimension="0""#,
                "<ci>n</ci>",
            )]),
        )),
    );
}

/// ### Rule arrays-20303
/// The attribute exists and is an `SIdRef`, but the object it names is not in the model.
#[test]
fn an_index_must_reference_an_object_of_the_model() {
    let body = format!(
        r#"<listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
           <listOfSpecies><species id="A" compartment="missing" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false">{}</species></listOfSpecies>"#,
        indices(&[(
            r#"arrays:referencedAttribute="compartment" arrays:arrayDimension="0""#,
            "<ci>n</ci>",
        )])
    );
    only("arrays-20303", &document(&body));
}

/// ### Rule arrays-20304
#[test]
fn an_index_number_must_be_a_non_negative_integer() {
    only(
        "arrays-20304",
        &document(&arrayed(
            1,
            &indices(&[(
                r#"arrays:referencedAttribute="compartment" arrays:arrayDimension="-1""#,
                "<ci>n</ci>",
            )]),
        )),
    );
}

/// ### Rule arrays-20305
///
/// The index selects axis 1 of a compartment that has one axis, so the same document also breaks
/// `arrays-20111` (the list has no axis 0).
#[test]
fn an_index_must_name_an_axis_of_the_referenced_object() {
    exactly(
        &["arrays-20111", "arrays-20305"],
        &document(&arrayed(
            1,
            &indices(&[(
                r#"arrays:referencedAttribute="compartment" arrays:arrayDimension="1""#,
                "<ci>n</ci>",
            )]),
        )),
    );
}

/// ### Rule arrays-20306
#[test]
fn an_index_must_have_a_formula() {
    only(
        "arrays-20306",
        &document(&arrayed(
            1,
            r#"<arrays:listOfIndices><arrays:index arrays:referencedAttribute="compartment" arrays:arrayDimension="0"/></arrays:listOfIndices>"#,
        )),
    );
}

/// ### Rule arrays-20307
#[test]
fn an_index_formula_must_be_statically_computable() {
    only(
        "arrays-20307",
        &document(&arrayed(
            1,
            &indices(&[(
                r#"arrays:referencedAttribute="compartment" arrays:arrayDimension="0""#,
                "<ci>k</ci>",
            )]),
        )),
    );
}

/// ### Rule arrays-20307
/// A formula that names the axis of the object and a constant is permitted.
#[test]
fn an_index_formula_over_an_axis_and_a_constant_is_permitted() {
    let text = document(&arrayed(
        1,
        &format!(
            "{}{}",
            dimensions(&[r#"arrays:id="i" arrays:size="n" arrays:arrayDimension="0""#.to_string()]),
            indices(&[(
                r#"arrays:referencedAttribute="compartment" arrays:arrayDimension="0""#,
                "<apply><minus/><ci>n</ci><ci>i</ci></apply>",
            )])
        ),
    ));
    assert!(
        arrays_rules_of(&text).is_empty(),
        "{:?}",
        arrays_rules_of(&text)
    );
}
