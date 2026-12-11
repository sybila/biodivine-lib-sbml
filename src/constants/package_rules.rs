//! The document-wide passes that apply the package rules to a document.
//!
//! The rules are rows of tables, and the rows live where the schema they belong to lives: the
//! attributes an element permits, under the rule and the specification sentence each report
//! carries, are the [`PACKAGE_ATTRIBUTE_RULES`] rows of [`crate::constants::element`]; the values
//! a package's data types allow are the rows of [`crate::constants::package_value_rules`]. This
//! module holds the code that reads them: [`validate_package_attributes`] walks the rows against
//! the attributes a document writes, and [`validate_chemical_formula`] is the one value check a
//! row cannot express, the grammar of `fbc:chemicalFormula` under rule `fbc-20303`.
//!
//! Both passes are one pass over the element's own attributes with no recursion, so neither needs
//! a cancellation check of its own: the caller
//! ([`validate_package_rules`](crate::validation::validate_package_rules)) runs inside the
//! cancellable walk of [`Sbml::validate`](crate::Sbml::validate), which checks the trigger at
//! every element it visits. A pass over every element of the document rather than a step of the
//! type check reports each rule once per document - see the caller for why the type check is the
//! wrong place for a specification rule.

use crate::constants::element::PACKAGE_ATTRIBUTE_RULES;
use crate::xml::XmlElement;
use crate::SbmlIssue;
use std::collections::BTreeSet;

/// Reports the package attributes of `element` that its rules do not permit.
///
/// The check is one pass over the element's own attributes with no recursion, so it does not need a
/// cancellation check of its own: the caller
/// ([`validate_package_rules`](crate::validation::validate_package_rules)) runs inside the
/// cancellable walk of [`Sbml::validate`](crate::Sbml::validate), which checks the trigger at every
/// element it visits.
///
/// The attribute view lists a namespaced attribute once per spelling the document gives it, so the
/// check collapses the spellings first: what the specification constrains is the `(namespace, local
/// name)` pair, and that pair is what the rule reports about.
pub(crate) fn validate_package_attributes(element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let tag_name = element.tag_name();
    let raw = element.element();
    let mut seen = BTreeSet::new();
    for rule in PACKAGE_ATTRIBUTE_RULES {
        if rule.element != tag_name.as_str() {
            continue;
        }
        // A rule the document's own version of the package leaves out is not one the document has
        // to satisfy: the appendix of that version says so, and the withdrawal table is where that
        // is recorded (Flux Balance Constraints Version 3 retires `fbc-20205`, which is the one row
        // of this table that is version-dependent today).
        if crate::constants::packages::is_withdrawn_for_element(element, rule.package, rule.id) {
            continue;
        }
        for (name, _value) in raw.attributes() {
            let Some(namespace) = name.namespace() else {
                continue;
            };
            // Any *published version* of the package the row names: a document that uses FBC
            // Version 1 keeps the same attribute in the Version 1 URL, and the row states the
            // attribute set of the element, not of one version of it.
            if !crate::constants::namespaces::is_package_namespace_of(
                namespace.uri(),
                rule.package.0,
            ) {
                continue;
            }
            let local = name.local_name_str();
            if rule.permitted.contains(&local)
                || !seen.insert((namespace.uri().to_string(), local.to_string()))
            {
                continue;
            }
            let message = format!(
                "The attribute [{}:{}] of the element <{tag_name}> is not permitted here. {}",
                rule.package.0, local, rule.message
            );
            issues.push(SbmlIssue::new(rule.id, element, message));
        }
    }
}

/// Whether `formula` is a chemical formula as the FBC specification defines the attribute's value.
///
/// ### Rule `fbc-20303`
/// "The attribute `fbc:chemicalFormula` on a `Species` must have a value of data type `string`", and
/// the attribute's own section of the specification says what that string is: a formula "consists
/// only of atomic names (as in the Periodic Table) ... and their occurrence", the generic components
/// are the symbols `R` and `X`, and "the undefined parenthesised group index `(…)n` may also be
/// used ... a parenthesized group may only be followed by the subscript `n`; integer values, for
/// example `(…)2`, and expressions such as `(…)n-1` are considered invalid chemical formula".
///
/// The grammar that sentence describes is therefore
///
/// ```text
/// formula := part+
/// part    := symbol count? | '(' formula ')' 'n'
/// symbol  := [A-Z][a-z]*
/// count   := [0-9]+
/// ```
///
/// and it is what this function implements, with the two lexical details the specification's
/// examples settle: a symbol has to begin with a capital letter (`S2o1`, `a0` and `asC1` are
/// invalid), and the only character a parenthesised group may be followed by is a lower-case `n`
/// (`(N2)4` is invalid, `(CH2)n` - the specification's own example - is valid).
///
/// The check applies to the `chemicalFormula` attribute in *any* published FBC namespace, so it
/// reaches the Version 1 and Version 3 documents too: the syntax of the attribute is the same in
/// all three, which is why this rule is version-independent and sits on the declaration gate rather
/// than behind the modelled version.
fn chemical_formula_is_valid(formula: &str) -> bool {
    let bytes = formula.as_bytes();
    if bytes.is_empty() {
        return false;
    }
    let mut index = 0;
    let mut parser = FormulaParser {
        bytes,
        index: &mut index,
    };
    parser.formula().is_some() && index == bytes.len()
}

/// The position of the parser in [`chemical_formula_is_valid`].
///
/// A tiny recursive-descent parser, so that the grammar above is the code rather than a comment
/// about the code. `None` means "the input does not continue as a formula from here", which is the
/// only failure the grammar has.
struct FormulaParser<'a> {
    bytes: &'a [u8],
    index: &'a mut usize,
}

impl FormulaParser<'_> {
    /// `formula := part+`.
    fn formula(&mut self) -> Option<()> {
        self.part()?;
        while self
            .peek()
            .is_some_and(|it| it.is_ascii_uppercase() || it == b'(')
        {
            self.part()?;
        }
        Some(())
    }

    /// `part := symbol count? | '(' formula ')' 'n'`.
    fn part(&mut self) -> Option<()> {
        if self.peek() == Some(b'(') {
            self.advance(1);
            self.formula()?;
            if self.peek() != Some(b')') {
                return None;
            }
            self.advance(1);
            // "a parenthesized group may only be followed by the subscript n": the whole token is
            // `(…)n`, so a group that is not followed by the `n` is not a part.
            if self.peek() != Some(b'n') {
                return None;
            }
            self.advance(1);
            return Some(());
        }
        let symbol = self.peek()?;
        if !symbol.is_ascii_uppercase() {
            return None;
        }
        self.advance(1);
        while self.peek().is_some_and(|it| it.is_ascii_lowercase()) {
            self.advance(1);
        }
        while self.peek().is_some_and(|it| it.is_ascii_digit()) {
            self.advance(1);
        }
        Some(())
    }

    /// The byte at the current position, if the input has not ended.
    fn peek(&self) -> Option<u8> {
        self.bytes.get(*self.index).copied()
    }

    /// Moves the position forward by `count` bytes.
    fn advance(&mut self, count: usize) {
        *self.index += count;
    }
}

/// Reports every `fbc:chemicalFormula` of `element` that is not a formula, under rule `fbc-20303`.
///
/// The attribute is looked up in every published FBC namespace, so the rule reaches a document that
/// declares any of them; the check is one attribute read per element and needs no cancellation of
/// its own (see [`validate_package_attributes`]).
pub(crate) fn validate_chemical_formula(element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    if element.tag_name() != "species" {
        return;
    }
    let raw = element.element();
    // The attribute view lists a namespaced attribute once per spelling the document gives it, so a
    // check that reports per attribute has to collapse the spellings: the `(namespace, local name)`
    // pair is what the specification constrains, and it is what the rule reports about.
    let mut seen = BTreeSet::new();
    for (name, value) in raw.attributes() {
        let Some(namespace) = name.namespace() else {
            continue;
        };
        if name.local_name_str() != "chemicalFormula"
            || !crate::constants::namespaces::is_package_namespace_of(namespace.uri(), "fbc")
            || !seen.insert((
                namespace.uri().to_string(),
                name.local_name_str().to_string(),
            ))
        {
            continue;
        }
        if chemical_formula_is_valid(value.as_str()) {
            continue;
        }
        let message = format!(
            "The value '{}' of the attribute [fbc:chemicalFormula] of <species> is not a chemical \
             formula. A formula consists of the atomic names of the periodic table (and the generic \
             symbols R and X) followed by their occurrence, and a parenthesised group may only be \
             followed by the subscript 'n'.",
            value.as_str()
        );
        issues.push(SbmlIssue::new("fbc-20303", element, message));
    }
}

#[cfg(test)]
mod tests {
    use crate::constants::namespaces::{URL_PACKAGE_LAYOUT, URL_PACKAGE_QUAL};
    use crate::Sbml;

    /// The rule ids of a document's issues, for the tests that ask about a rule.
    fn issues_of(document: &str) -> Vec<String> {
        Sbml::read_str(document)
            .expect("The test document is well formed.")
            .validate()
            .expect("The tests register no cancellation trigger.")
            .into_iter()
            .map(|issue| issue.rule().to_string())
            .collect()
    }

    /// A document with one `<layout:listOfSubGlyphs>` carrying `attributes`.
    fn document_with_sub_glyphs(attributes: &str) -> String {
        format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                     xmlns:layout="{URL_PACKAGE_LAYOUT}" level="3" version="1"
                     layout:required="false">
                 <model id="m">
                   <layout:listOfLayouts>
                     <layout:layout layout:id="l">
                       <layout:dimensions layout:width="1" layout:height="1"/>
                       <layout:listOfAdditionalGraphicalObjects>
                         <layout:generalGlyph layout:id="g">
                           <layout:boundingBox>
                             <layout:position layout:x="0" layout:y="0"/>
                             <layout:dimensions layout:width="1" layout:height="1"/>
                           </layout:boundingBox>
                           <layout:listOfSubGlyphs {attributes}/>
                         </layout:generalGlyph>
                       </layout:listOfAdditionalGraphicalObjects>
                     </layout:layout>
                   </layout:listOfLayouts>
                 </model>
               </sbml>"#
        )
    }

    #[test]
    fn a_layout_attribute_the_element_does_not_permit_is_reported_under_its_rule() {
        let issues = issues_of(&document_with_sub_glyphs(r#"layout:compartment="c""#));

        assert!(
            issues.contains(&"layout-20813".to_string()),
            "The Layout attribute must be reported under its rule: {issues:?}"
        );
    }

    /// A document in which every Layout class carries `layout:bogus`, an attribute none of them
    /// permits, and every class carries the children the package requires of it.
    ///
    /// A row of this table fires only on the element it names, so the two mistakes that would make
    /// one dead - a mistyped element name, or an element the document walk does not reach - are
    /// invisible on the corpus, where a rule's own fail documents are filed under the rule's
    /// directory and a dead row simply leaves them counted as misses. This document is the
    /// reachability proof for the Layout rows, one element of every class at a time, and its
    /// permitted twin below is the proof of the other direction.
    const LAYOUT_DOCUMENT_WITH_A_BOGUS_ATTRIBUTE: &str = r#"<sbml
            xmlns="http://www.sbml.org/sbml/level3/version1/core"
            xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
            xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
            level="3" version="1" layout:required="false">
          <model id="m">
            <layout:listOfLayouts layout:bogus="x">
              <layout:layout layout:id="l" layout:bogus="x">
                <layout:dimensions layout:width="1" layout:height="1" layout:bogus="x"/>
                <layout:listOfCompartmentGlyphs layout:bogus="x">
                  <layout:compartmentGlyph layout:id="cg" layout:bogus="x">
                    <layout:boundingBox>
                      <layout:position layout:x="0" layout:y="0" layout:bogus="x"/>
                      <layout:dimensions layout:width="1" layout:height="1"/>
                    </layout:boundingBox>
                  </layout:compartmentGlyph>
                </layout:listOfCompartmentGlyphs>
                <layout:listOfSpeciesGlyphs layout:bogus="x">
                  <layout:speciesGlyph layout:id="sg" layout:bogus="x">
                    <layout:boundingBox>
                      <layout:position layout:x="0" layout:y="0"/>
                      <layout:dimensions layout:width="1" layout:height="1"/>
                    </layout:boundingBox>
                  </layout:speciesGlyph>
                </layout:listOfSpeciesGlyphs>
                <layout:listOfReactionGlyphs layout:bogus="x">
                  <layout:reactionGlyph layout:id="rg" layout:bogus="x">
                    <layout:boundingBox>
                      <layout:position layout:x="0" layout:y="0"/>
                      <layout:dimensions layout:width="1" layout:height="1"/>
                    </layout:boundingBox>
                    <layout:curve>
                      <layout:listOfCurveSegments>
                        <layout:curveSegment xsi:type="CubicBezier">
                          <layout:start layout:x="0" layout:y="0" layout:bogus="x"/>
                          <layout:basePoint1 layout:x="1" layout:y="1" layout:bogus="x"/>
                          <layout:basePoint2 layout:x="2" layout:y="2" layout:bogus="x"/>
                          <layout:end layout:x="3" layout:y="3" layout:bogus="x"/>
                        </layout:curveSegment>
                      </layout:listOfCurveSegments>
                    </layout:curve>
                    <layout:listOfSpeciesReferenceGlyphs layout:bogus="x">
                      <layout:speciesReferenceGlyph layout:id="srg" layout:speciesGlyph="sg"
                                                   layout:bogus="x"/>
                    </layout:listOfSpeciesReferenceGlyphs>
                  </layout:reactionGlyph>
                </layout:listOfReactionGlyphs>
                <layout:listOfAdditionalGraphicalObjects layout:bogus="x">
                  <layout:generalGlyph layout:id="gg" layout:bogus="x">
                    <layout:boundingBox>
                      <layout:position layout:x="0" layout:y="0"/>
                      <layout:dimensions layout:width="1" layout:height="1"/>
                    </layout:boundingBox>
                    <layout:listOfReferenceGlyphs layout:bogus="x">
                      <layout:referenceGlyph layout:id="rg2" layout:glyph="cg" layout:bogus="x"/>
                    </layout:listOfReferenceGlyphs>
                    <layout:listOfSubGlyphs layout:bogus="x"/>
                  </layout:generalGlyph>
                  <layout:graphicalObject layout:id="go" layout:bogus="x">
                    <layout:boundingBox>
                      <layout:position layout:x="0" layout:y="0"/>
                      <layout:dimensions layout:width="1" layout:height="1"/>
                    </layout:boundingBox>
                  </layout:graphicalObject>
                </layout:listOfAdditionalGraphicalObjects>
                <layout:listOfTextGlyphs layout:bogus="x">
                  <layout:textGlyph layout:id="tg" layout:bogus="x">
                    <layout:boundingBox>
                      <layout:position layout:x="0" layout:y="0"/>
                      <layout:dimensions layout:width="1" layout:height="1"/>
                    </layout:boundingBox>
                  </layout:textGlyph>
                </layout:listOfTextGlyphs>
              </layout:layout>
            </layout:listOfLayouts>
          </model>
        </sbml>"#;

    /// The rule ids the document above must report, and how many elements of each there are (the
    /// five `<point>`s of the curve are one rule, `layout-21203`, and one report each).
    const LAYOUT_ATTRIBUTE_RULES: &[(&str, usize)] = &[
        ("layout-20204", 1),
        ("layout-20305", 1),
        ("layout-20307", 1),
        ("layout-20309", 1),
        ("layout-20311", 1),
        ("layout-20313", 1),
        ("layout-20316", 1),
        ("layout-20404", 1),
        ("layout-20504", 1),
        ("layout-20604", 1),
        ("layout-20704", 1),
        ("layout-20711", 1),
        ("layout-20804", 1),
        ("layout-20811", 1),
        ("layout-20813", 1),
        ("layout-20904", 1),
        ("layout-21004", 1),
        ("layout-21104", 1),
        ("layout-21203", 5),
        ("layout-21703", 1),
    ];

    #[test]
    fn every_layout_attribute_set_rule_reaches_its_own_element() {
        let issues = issues_of(LAYOUT_DOCUMENT_WITH_A_BOGUS_ATTRIBUTE);
        for &(id, count) in LAYOUT_ATTRIBUTE_RULES {
            assert_eq!(
                issues.iter().filter(|it| it.as_str() == id).count(),
                count,
                "`{id}` must be reported by every element of its class: {issues:?}"
            );
        }
    }

    /// The same document with every class carrying the attributes the specification permits for it -
    /// the required ones and the optional ones, because a row states what an element *permits*.
    const PERMITTED_LAYOUT_ATTRIBUTES_DOCUMENT: &str = r#"<sbml
            xmlns="http://www.sbml.org/sbml/level3/version1/core"
            xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
            xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
            level="3" version="1" layout:required="false">
          <model id="m">
            <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
            <listOfSpecies>
              <species id="s" compartment="c" constant="false" hasOnlySubstanceUnits="false"
                       boundaryCondition="false"/>
            </listOfSpecies>
            <layout:listOfLayouts>
              <layout:layout layout:id="l" layout:name="the layout">
                <layout:dimensions layout:width="1" layout:height="1" layout:id="d1"
                                   layout:depth="0"/>
                <layout:listOfCompartmentGlyphs>
                  <layout:compartmentGlyph layout:id="cg" layout:compartment="c"
                                           layout:order="0">
                    <layout:boundingBox layout:id="bb">
                      <layout:position layout:x="0" layout:y="0" layout:id="p0" layout:z="0"/>
                      <layout:dimensions layout:width="1" layout:height="1"/>
                    </layout:boundingBox>
                  </layout:compartmentGlyph>
                </layout:listOfCompartmentGlyphs>
                <layout:listOfSpeciesGlyphs>
                  <layout:speciesGlyph layout:id="sg" layout:species="s">
                    <layout:boundingBox>
                      <layout:position layout:x="0" layout:y="0"/>
                      <layout:dimensions layout:width="1" layout:height="1"/>
                    </layout:boundingBox>
                  </layout:speciesGlyph>
                </layout:listOfSpeciesGlyphs>
                <layout:listOfReactionGlyphs>
                  <layout:reactionGlyph layout:id="rg">
                    <layout:boundingBox>
                      <layout:position layout:x="0" layout:y="0"/>
                      <layout:dimensions layout:width="1" layout:height="1"/>
                    </layout:boundingBox>
                    <layout:curve>
                      <layout:listOfCurveSegments>
                        <layout:curveSegment xsi:type="CubicBezier">
                          <layout:start layout:x="0" layout:y="0" layout:id="q0"
                                        layout:z="0"/>
                          <layout:basePoint1 layout:x="1" layout:y="1" layout:id="q1"/>
                          <layout:basePoint2 layout:x="2" layout:y="2" layout:id="q2"/>
                          <layout:end layout:x="3" layout:y="3" layout:id="q3"/>
                        </layout:curveSegment>
                      </layout:listOfCurveSegments>
                    </layout:curve>
                    <layout:listOfSpeciesReferenceGlyphs>
                      <layout:speciesReferenceGlyph layout:id="srg" layout:speciesGlyph="sg"
                                                   layout:role="substrate"/>
                    </layout:listOfSpeciesReferenceGlyphs>
                  </layout:reactionGlyph>
                </layout:listOfReactionGlyphs>
                <layout:listOfAdditionalGraphicalObjects>
                  <layout:generalGlyph layout:id="gg" layout:reference="s">
                    <layout:boundingBox>
                      <layout:position layout:x="0" layout:y="0"/>
                      <layout:dimensions layout:width="1" layout:height="1"/>
                    </layout:boundingBox>
                    <layout:listOfReferenceGlyphs>
                      <layout:referenceGlyph layout:id="gref" layout:glyph="cg"
                                            layout:reference="s" layout:role="substrate"/>
                    </layout:listOfReferenceGlyphs>
                  </layout:generalGlyph>
                  <layout:graphicalObject layout:id="go">
                    <layout:boundingBox>
                      <layout:position layout:x="0" layout:y="0"/>
                      <layout:dimensions layout:width="1" layout:height="1"/>
                    </layout:boundingBox>
                  </layout:graphicalObject>
                </layout:listOfAdditionalGraphicalObjects>
                <layout:listOfTextGlyphs>
                  <layout:textGlyph layout:id="tg" layout:graphicalObject="sg"
                                   layout:text="S" layout:originOfText="s">
                    <layout:boundingBox>
                      <layout:position layout:x="0" layout:y="0"/>
                      <layout:dimensions layout:width="1" layout:height="1"/>
                    </layout:boundingBox>
                  </layout:textGlyph>
                </layout:listOfTextGlyphs>
              </layout:layout>
            </layout:listOfLayouts>
          </model>
        </sbml>"#;

    #[test]
    fn the_permitted_layout_attributes_of_every_class_are_not_reported() {
        // The corpus is the real oracle for this direction (7825 documents, 175 of which write
        // `layout:originOfText`), but a corpus comparison of a rule's *own* documents cannot say
        // whether a row permits too little: that shows up as a report no expectation file lists, on
        // a document filed under another rule. This document states each class's full permitted set
        // once, by hand, including the names the corpus writes most often.
        let issues = issues_of(PERMITTED_LAYOUT_ATTRIBUTES_DOCUMENT);
        for &(id, _) in LAYOUT_ATTRIBUTE_RULES {
            assert!(
                !issues.contains(&id.to_string()),
                "`{id}` must accept the attributes the specification permits: {issues:?}"
            );
        }
    }

    /// A document in which every Qualitative Models class and container carries `qual:bogus`, which
    /// none of them permits, and the second half of the pair: the same document with the attributes
    /// each class permits.
    ///
    /// The package's attribute-set rules are read by the suite's documents as *value-level* reports
    /// (`qual-20303` on a `qual:maxLevel` of the wrong type, say), so no corpus document says whether
    /// the package half of a class's attribute set is checked at all; a row of this table is the only
    /// thing that can report it, and it fires only on the element it names. These two documents are
    /// the proof that each row reaches its element and that each permitted set is wide enough.
    fn qual_document(bogus: bool) -> String {
        let extra = if bogus { r#" qual:bogus="x""# } else { "" };
        format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                     xmlns:qual="{URL_PACKAGE_QUAL}" level="3" version="1" qual:required="false">
                 <model id="m">
                   <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <qual:listOfQualitativeSpecies{extra}>
                     <qual:qualitativeSpecies qual:id="q" qual:compartment="c"
                                              qual:constant="false" qual:name="q"
                                              qual:initialLevel="0" qual:maxLevel="1"{extra}/>
                   </qual:listOfQualitativeSpecies>
                   <qual:listOfTransitions{extra}>
                     <qual:transition qual:id="t" qual:name="t"{extra}>
                       <qual:listOfInputs{extra}>
                         <qual:input qual:id="i" qual:name="i" qual:qualitativeSpecies="q"
                                     qual:transitionEffect="consumption" qual:sign="positive"
                                     qual:thresholdLevel="0"{extra}/>
                       </qual:listOfInputs>
                       <qual:listOfOutputs{extra}>
                         <qual:output qual:id="o" qual:name="o" qual:qualitativeSpecies="q"
                                      qual:transitionEffect="production" qual:outputLevel="1"{extra}/>
                       </qual:listOfOutputs>
                       <qual:listOfFunctionTerms{extra}>
                         <qual:defaultTerm qual:resultLevel="0"{extra}/>
                         <qual:functionTerm qual:resultLevel="1"{extra}>
                           <math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math>
                         </qual:functionTerm>
                       </qual:listOfFunctionTerms>
                     </qual:transition>
                   </qual:listOfTransitions>
                 </model>
               </sbml>"#
        )
    }

    /// The rule ids the bogus document must report, and how many elements of each class the document
    /// has (the five containers and the six classes are one element each).
    const QUAL_ATTRIBUTE_RULES: &[&str] = &[
        "qual-20205",
        "qual-20206",
        "qual-20303",
        "qual-20403",
        "qual-20410",
        "qual-20411",
        "qual-20412",
        "qual-20503",
        "qual-20603",
        "qual-20703",
        "qual-20803",
    ];

    #[test]
    fn every_qual_attribute_set_rule_reaches_its_own_element() {
        let issues = issues_of(&qual_document(true));
        for &id in QUAL_ATTRIBUTE_RULES {
            assert_eq!(
                issues.iter().filter(|it| it.as_str() == id).count(),
                1,
                "`{id}` must be reported by the one element of its class: {issues:?}"
            );
        }
    }

    /// A document in which every FBC class the crate models carries `fbc:bogus`, which none of them
    /// permits: the reachability proof for the package's attribute-set rows, one element of each
    /// class per document (the corpus is the proof for the other direction, but it cannot see a row
    /// that never fires - `fbc-20212`'s element carries no FBC attribute in any corpus document).
    #[test]
    fn every_fbc_attribute_set_rule_reaches_its_own_element() {
        let document = format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                     xmlns:fbc="{}" fbc:required="false">
                 <model id="m" fbc:bogus="x">
                   <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <fbc:listOfObjectives fbc:activeObjective="o1" fbc:bogus="x">
                     <fbc:objective fbc:id="o1" fbc:type="maximize" fbc:bogus="x">
                       <fbc:listOfFluxObjectives>
                         <fbc:fluxObjective fbc:reaction="r1" fbc:coefficient="1" fbc:bogus="x"/>
                       </fbc:listOfFluxObjectives>
                     </fbc:objective>
                   </fbc:listOfObjectives>
                   <fbc:listOfGeneProducts fbc:bogus="x">
                     <fbc:geneProduct fbc:id="g1" fbc:label="G1" fbc:bogus="x"/>
                   </fbc:listOfGeneProducts>
                   <listOfReactions>
                     <reaction id="r1" reversible="false">
                       <fbc:geneProductAssociation fbc:id="a1" fbc:bogus="x">
                         <fbc:geneProductRef fbc:geneProduct="g1" fbc:bogus="x"/>
                       </fbc:geneProductAssociation>
                     </reaction>
                   </listOfReactions>
                 </model>
               </sbml>"#,
            crate::FBC_NAMESPACE_URLS[0]
        );
        let issues = issues_of(&document);
        for id in [
            "fbc-20206",
            "fbc-20209",
            "fbc-20212",
            "fbc-20503",
            "fbc-20603",
            "fbc-20803",
            "fbc-20903",
            "fbc-21203",
        ] {
            assert_eq!(
                issues.iter().filter(|it| it.as_str() == id).count(),
                1,
                "`{id}` must be reported by the one element of its class: {issues:?}"
            );
        }
    }

    #[test]
    fn the_permitted_qual_attributes_of_every_class_are_not_reported() {
        // The same document with each class's full permitted set, required and optional names
        // alike: nothing here may be reported, which is the direction a corpus comparison cannot
        // measure (a row that permits too little reports a document filed under another rule).
        let issues = issues_of(&qual_document(false));
        for &id in QUAL_ATTRIBUTE_RULES {
            assert!(
                !issues.contains(&id.to_string()),
                "`{id}` must accept the attributes the specification permits: {issues:?}"
            );
        }
    }

    #[test]
    fn a_bad_chemical_formula_is_reported_under_fbc_20303_and_a_good_one_is_not() {
        // The rule has to reach a document of *any* published FBC version, because the syntax of the
        // attribute is the same in all of them; the corpus's 17 failing documents are spread over the
        // three published versions (eight bind Version 1, eight Version 2 and one Version 3) and its
        // 3 passing ones are one per version.
        for formula in ["S2o1", "(N2)4", "H 2 O", "_H2O", "a0"] {
            let issues = issues_of(&species_document(formula, 0));
            assert!(
                issues.contains(&"fbc-20303".to_string()),
                "'{formula}' must be reported: {issues:?}"
            );
        }
        for formula in ["AsC1", "C2H4O2(CH2)n", "H2O"] {
            let issues = issues_of(&species_document(formula, 0));
            assert!(
                !issues.contains(&"fbc-20303".to_string()),
                "'{formula}' must not be reported: {issues:?}"
            );
        }
    }

    /// Each rule is reported once per element.
    ///
    /// The attribute view lists a namespaced attribute once per spelling, and the walk of the type
    /// check visits an element once per accessor that reaches it, so both halves of the pass have a
    /// way to produce the same report twice. The comparison of the suite is per `(document, rule)`
    /// *set*, so a duplicated report moves no census number - which is exactly why it needs its own
    /// test rather than a metric.
    #[test]
    fn each_package_rule_is_reported_once_per_element() {
        let formula = issues_of(&species_document("0", 0));
        assert_eq!(
            formula.iter().filter(|rule| *rule == "fbc-20303").count(),
            1,
            "The bad formula is reported once: {formula:?}"
        );
        let attribute = issues_of(&document_with_sub_glyphs("layout:compartment=\"c\""));
        assert_eq!(
            attribute
                .iter()
                .filter(|rule| *rule == "layout-20813")
                .count(),
            1,
            "The unpermitted attribute is reported once: {attribute:?}"
        );
    }

    /// A Level 3 Version 1 document with one species carrying `fbc:chemicalFormula="formula"`, in
    /// the FBC version the corpus uses (`version` is the index into `FBC_NAMESPACE_URLS`).
    fn species_document(formula: &str, version: usize) -> String {
        format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                     xmlns:fbc="{}" fbc:required="false">
                 <model id="m">
                   <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <listOfSpecies>
                     <species id="s" compartment="c" constant="false"
                              fbc:chemicalFormula="{formula}"/>
                   </listOfSpecies>
                 </model>
               </sbml>"#,
            crate::FBC_NAMESPACE_URLS[version]
        )
    }

    #[test]
    fn the_formula_rule_reaches_every_published_fbc_version() {
        for version in 0..crate::FBC_NAMESPACE_URLS.len() {
            let issues = issues_of(&species_document("S2o1", version));
            assert!(
                issues.contains(&"fbc-20303".to_string()),
                "The rule must reach version {}: {issues:?}",
                crate::FBC_NAMESPACE_URLS[version]
            );
        }
    }

    #[test]
    fn the_core_attributes_the_element_permits_are_not_reported() {
        let issues = issues_of(&document_with_sub_glyphs(
            r#"metaid="m1" sboTerm="SBO:0000001""#,
        ));

        assert!(
            !issues.contains(&"layout-20813".to_string()),
            "The row permits the two core attributes: {issues:?}"
        );
    }

    #[test]
    fn the_formula_grammar_accepts_the_specifications_own_examples() {
        // The specification's section on the attribute lists these as formulas (`C10H12N5O13P3`,
        // `RCONH2` and `COX` are Hill-system and generic-symbol examples, `C2H4O2(CH2)n` is the
        // parenthesised group), and the corpus's passing documents use `AsC1` and `S20`.
        for formula in [
            "C10H12N5O13P3",
            "RCONH2",
            "COX",
            "C2H4O2(CH2)n",
            "AsC1",
            "S20",
            "H2O",
        ] {
            assert!(
                super::chemical_formula_is_valid(formula),
                "'{formula}' is a chemical formula."
            );
        }
    }

    #[test]
    fn the_formula_grammar_rejects_what_the_specification_calls_invalid() {
        // "Integer values, for example (…)2, and expressions such as (…)n-1 are considered invalid
        // chemical formula", and a symbol has to begin with a capital letter.
        for formula in [
            "(N2)4", "(N2)n-1", "H 2 O", "a0", "_H2O", "S2o1", "0", "asC1", "aS2o1", "", "()n",
            "(H2O)",
        ] {
            assert!(
                !super::chemical_formula_is_valid(formula),
                "'{formula}' is not a chemical formula."
            );
        }
    }

    /// The comp and Required Elements rows fire on one document each: every element the rows name
    /// carries an attribute its package does not permit.
    ///
    /// The rows of the other packages are pinned where their elements live - the `multi`, `arrays`,
    /// `distrib` and `dyn` test modules keep a firing document per rule, and the corpus has a case
    /// for every Layout, FBC and Groups row - but the comp module checks content models and
    /// resolution rather than attribute sets, and `req` pins its two item rules elsewhere, so the
    /// rows of the two packages that no other test exercises fire here.
    #[test]
    fn the_comp_and_req_rows_fire_on_a_planted_attribute() {
        let reports_of = |document: &str| {
            Sbml::read_str(document)
                .expect("The test document is well formed.")
                .validate()
                .expect("The tests register no cancellation trigger.")
                .into_iter()
                .map(|issue| issue.rule())
                .collect::<Vec<_>>()
        };
        for &(document, expected) in COMP_AND_REQ_FIRING_DOCUMENTS {
            let reported = reports_of(document);
            for rule in expected {
                assert_eq!(
                    reported.iter().filter(|it| *it == rule).count(),
                    1,
                    "`{rule}` on the document\n{document}"
                );
            }
        }
    }

    /// One document per package for the firing test above: the rules each document's planted
    /// attributes must fire, once each.
    const COMP_AND_REQ_FIRING_DOCUMENTS: &[(&str, &[&str])] = &[
        // The comp rows: one planted `comp:bogus` on every element the rows name.
        (
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                 xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                 level="3" version="1" comp:required="true">
               <comp:listOfModelDefinitions comp:bogus="x">
                 <comp:modelDefinition id="d"/>
               </comp:listOfModelDefinitions>
               <comp:listOfExternalModelDefinitions comp:bogus="x">
                 <comp:externalModelDefinition comp:id="e" comp:source="d.xml" comp:bogus="x"/>
               </comp:listOfExternalModelDefinitions>
               <model id="m">
                 <comp:listOfSubmodels comp:bogus="x">
                   <comp:submodel comp:id="s" comp:modelRef="d" comp:bogus="x">
                     <comp:listOfDeletions comp:bogus="x">
                       <comp:deletion comp:id="dd" comp:portRef="p" comp:bogus="x"/>
                     </comp:listOfDeletions>
                   </comp:submodel>
                 </comp:listOfSubmodels>
                 <comp:listOfPorts comp:bogus="x">
                   <comp:port comp:id="p" comp:idRef="m" comp:bogus="x">
                     <comp:sBaseRef comp:portRef="p" comp:bogus="x"/>
                   </comp:port>
                 </comp:listOfPorts>
                 <listOfSpecies>
                   <species id="sp" compartment="c" constant="false" hasOnlySubstanceUnits="false"
                            boundaryCondition="false">
                     <comp:listOfReplacedElements comp:bogus="x">
                       <comp:replacedElement comp:submodelRef="s" comp:idRef="sp" comp:bogus="x"/>
                     </comp:listOfReplacedElements>
                     <comp:replacedBy comp:submodelRef="s" comp:idRef="sp" comp:bogus="x"/>
                   </species>
                 </listOfSpecies>
               </model>
             </sbml>"#,
            &[
                "comp-20103",
                "comp-20209",
                "comp-20210",
                "comp-20303",
                "comp-20505",
                "comp-20506",
                "comp-20606",
                "comp-20607",
                "comp-20713",
                "comp-20803",
                "comp-20903",
                "comp-21003",
                "comp-21103",
            ],
        ),
        // The one Required Elements row: a planted `req:bogus` on the list the rule is about.
        (
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                 xmlns:req="http://www.sbml.org/sbml/level3/version1/req/version1"
                 level="3" version="1" req:required="false">
               <model id="m">
                 <listOfSpecies>
                   <species id="s" compartment="c" constant="false" hasOnlySubstanceUnits="false"
                            boundaryCondition="false">
                     <req:listOfChangedMaths req:bogus="x">
                       <req:changedMath req:id="cm" req:viableWithoutChange="true"
                                        req:changedBy="http://www.sbml.org/sbml/level3/version1/distrib/version1"/>
                     </req:listOfChangedMaths>
                   </species>
                 </listOfSpecies>
               </model>
             </sbml>"#,
            &["req-20103"],
        ),
    ];
}
