//! The document-wide pass that reports the value rules of the packages.
//!
//! The rules themselves are rows in [`crate::constants::package_rules`] (the attributes an element
//! permits, and the syntax of `fbc:chemicalFormula`) and in
//! [`crate::constants::package_value_rules`] (the values a package's data types allow); this module
//! is the walk that applies all three. Both tables reach the documents of every published version of
//! their package, and the walk leaves out a rule the document's own version's appendix withdraws
//! ([`crate::constants::packages::is_withdrawn`]) - so the pass asks the same question of the same
//! table wherever a rule's reach depends on a version.
//!
//! It is a pass over every element of the document rather than a step of the type check, because a
//! type check of one element runs once per accessor that reaches it (twice for a `species` of the
//! corpus and six times for a `qualitativeSpecies`, both measured) - which is invisible while the
//! report is the library's own lint and a duplicate-report problem the moment it is a specification
//! rule. A document has one of each element, so a pass over the document reports each rule once.
//!
//! # What the walk does not read
//!
//! The content of an `annotation` and of a `notes` is free-form XML - an `Annotation` holds XML of
//! any vocabulary, a `Notes` holds XHTML - so nothing inside one is an object of the model. The walk
//! validates the payload element itself (a package attribute on the `annotation` element is reported
//! like any other misplaced attribute) and does not descend into it
//! ([`XmlElement::is_free_form_payload`]); the document-wide passes of the packages make the same
//! call, which is what keeps a `comp:submodel` or a `distrib:uncertainty` written inside an
//! annotation from being validated as an object of the document.

use crate::cancellation::CancellationCheck;
use crate::constants::package_rules::{validate_chemical_formula, validate_package_attributes};
use crate::constants::package_value_rules::value_violations;
use crate::xml::XmlElement;
use crate::{SbmlIssue, SbmlResult};

/// Report every package rule violation of the document: the attributes an element does not permit,
/// the `chemicalFormula` values that are not formulas, and the values a package's data types reject.
pub(crate) fn validate_package_rules(
    root: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    walk_and_report(root, issues, check)?;
    // The document-wide rules of the packages are passes of the same kind, and they are applied from
    // here so that the callers see one entry point: see `crate::comp::validation`,
    // `crate::groups::validation` and `crate::req::validation`. Each of them reports only the rules
    // that a per-element table cannot express.
    crate::arrays::validation::validate_arrays(root, issues, check)?;
    crate::comp::validation::validate_comp(root, issues, check)?;
    crate::constraint::validation::validate_fbc(root, issues, check)?;
    crate::distrib::validation::validate_distrib(root, issues, check)?;
    crate::r#dyn::validation::validate_dyn(root, issues, check)?;
    crate::groups::validation::validate_groups(root, issues, check)?;
    crate::multi::validation::validate_multi(root, issues, check)?;
    crate::qual::validation::validate_qual(root, issues, check)?;
    crate::req::validation::validate_req(root, issues, check)?;
    Ok(())
}

fn walk_and_report(
    element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    validate_package_attributes(element, issues);
    validate_chemical_formula(element, issues);
    value_violations(element, issues);
    for child in element.child_elements() {
        // The content of an `annotation` or a `notes` is XML of some other vocabulary, not model
        // content, so no package rule speaks about it. The payload element itself *is* validated
        // (the three calls above, which is how a package attribute on the `annotation` element is
        // reported); only the descent stops here.
        if child.is_free_form_payload() {
            continue;
        }
        walk_and_report(&child, issues, check)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::Sbml;

    /// The rule ids `document` is reported for, in the order of the report.
    fn rules_of(document: &str) -> Vec<String> {
        let sbml = Sbml::read_str(document).expect("the document is well-formed XML");
        sbml.validate()
            .expect("validation of a parsed document does not fail")
            .into_iter()
            .map(|it| it.rule().to_string())
            .collect()
    }

    /// One flavour of the defect: a document that carries a shape which is *not* an object of the
    /// model - inside the `annotation`/`notes` payload, or in a namespace that makes it a look-alike
    /// - and the same document with a real object in its place.
    struct Flavour {
        /// What the flavour is, for the assertion message.
        name: &'static str,
        /// The document with the shape where it is not a model object.
        defective: &'static str,
        /// The same document with a real object in place of the shape, where the rule must fire.
        with_the_object: &'static str,
        /// The rule the shape violates when the model holds it.
        rule: &'static str,
        /// Whether the defect was a false *negative*: there the payload document reports `rule`
        /// itself, because the payload no longer satisfies the reference. Every other flavour was
        /// a false *positive*, and the payload document must not report `rule` at all.
        false_negative: bool,
    }

    /// The one defect the document-wide walks shared: a document-wide pass reads *objects of the
    /// model*, and a shape that is not one is not its business. Two kinds of shape are not: the
    /// content of an `annotation` or a `notes`, which is XML of some other vocabulary, and an element
    /// that only *spells* itself like a model object because it is in another namespace.
    ///
    /// Every row is one pass-up of the review (the comp, groups, arrays, distributions, dynamic
    /// structures, required-elements, multi and fbc flavours, plus the two namespace-identity
    /// seats), and every row has two halves: the defective document must not report `rule`, and the
    /// twin document, which puts a real object in place of the shape, must. The twin is what keeps
    /// the test from passing on a crate that simply stopped checking the rule.
    ///
    /// The two `comp` registry rows at the end of this test have a *negative* twin instead: there the
    /// shape is a definition that must not be registered, so the twin is the same definition in the
    /// comp namespace, which must still be registered (and therefore report nothing).
    #[test]
    fn the_document_passes_read_only_objects_of_the_model() {
        let flavours = [
            Flavour {
                name: "comp: a submodel inside the payload does not miss its modelRef",
                defective: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
                                   xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                                   level="3" version="2" comp:required="true">
                             <model id="m">
                               <annotation><comp:listOfSubmodels>
                                 <comp:submodel comp:id="ghost"/>
                               </comp:listOfSubmodels></annotation>
                               <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                             </model>
                           </sbml>"#,
                with_the_object: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
                                      xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                                      level="3" version="2" comp:required="true">
                                 <model id="m">
                                   <comp:listOfSubmodels><comp:submodel comp:id="ghost"/></comp:listOfSubmodels>
                                   <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                                 </model>
                               </sbml>"#,
                rule: "comp-20607",
                false_negative: false,
            },
            Flavour {
                name: "comp: an empty listOfDeletions inside the payload has no child to miss",
                defective: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
                                   xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                                   level="3" version="2" comp:required="true">
                             <model id="m">
                               <annotation><comp:listOfDeletions/></annotation>
                               <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                             </model>
                           </sbml>"#,
                with_the_object: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
                                      xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                                      level="3" version="2" comp:required="true">
                                 <model id="m">
                                   <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                                   <comp:listOfSubmodels>
                                     <comp:submodel comp:id="sm" comp:modelRef="m">
                                       <comp:listOfDeletions/>
                                     </comp:submodel>
                                   </comp:listOfSubmodels>
                                 </model>
                               </sbml>"#,
                rule: "comp-20604",
                false_negative: false,
            },
            Flavour {
                name: "comp: a modelDefinition inside the payload defines no model",
                defective: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
                                   xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                                   level="3" version="2" comp:required="true">
                             <model id="m">
                               <annotation><comp:modelDefinition id="ghost"/></annotation>
                               <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                               <comp:listOfSubmodels>
                                 <comp:submodel comp:id="sm" comp:modelRef="ghost"/>
                               </comp:listOfSubmodels>
                             </model>
                           </sbml>"#,
                with_the_object: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
                                      xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                                      level="3" version="2" comp:required="true">
                                 <comp:listOfModelDefinitions><comp:modelDefinition id="real"/>
                                 </comp:listOfModelDefinitions>
                                 <model id="m">
                                   <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                                   <comp:listOfSubmodels>
                                     <comp:submodel comp:id="sm" comp:modelRef="ghost"/>
                                   </comp:listOfSubmodels>
                                 </model>
                               </sbml>"#,
                rule: "comp-20615",
                false_negative: true,
            },
            Flavour {
                name: "groups: a group inside the payload is no identifier of the model",
                defective: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
                                   xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1"
                                   level="3" version="2" groups:required="false">
                             <model id="m">
                               <annotation><groups:group groups:id="p"/></annotation>
                               <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                               <listOfParameters><parameter id="p" constant="true" value="1"/></listOfParameters>
                             </model>
                           </sbml>"#,
                with_the_object: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
                                      xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1"
                                      level="3" version="2" groups:required="false">
                                 <model id="m">
                                   <groups:listOfGroups>
                                     <groups:group groups:id="p" groups:kind="classification"/>
                                   </groups:listOfGroups>
                                   <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                                   <listOfParameters><parameter id="p" constant="true" value="1"/></listOfParameters>
                                 </model>
                               </sbml>"#,
                rule: "groups-10301",
                false_negative: false,
            },
            Flavour {
                name: "groups: a member inside the payload names no object",
                defective: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
                                   xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1"
                                   level="3" version="2" groups:required="false">
                             <model id="m">
                               <annotation><groups:listOfMembers>
                                 <groups:member groups:idRef="ghost"/>
                               </groups:listOfMembers></annotation>
                               <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                             </model>
                           </sbml>"#,
                with_the_object: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
                                      xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1"
                                      level="3" version="2" groups:required="false">
                                 <model id="m">
                                   <groups:listOfGroups>
                                     <groups:group groups:id="g" groups:kind="classification">
                                       <groups:listOfMembers><groups:member groups:idRef="ghost"/>
                                       </groups:listOfMembers>
                                     </groups:group>
                                   </groups:listOfGroups>
                                   <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                                 </model>
                               </sbml>"#,
                rule: "groups-20405",
                false_negative: false,
            },
            Flavour {
                name: "arrays: a parameter inside the payload does not satisfy an arrays:size",
                defective: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                                   xmlns:arrays="http://www.sbml.org/sbml/level3/version1/arrays/version1"
                                   level="3" version="1" arrays:required="true">
                             <model id="m">
                               <annotation><my:payload xmlns:my="https://example.org/my">
                                 <parameter id="ghost" constant="true" value="5"/>
                               </my:payload></annotation>
                               <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                               <listOfParameters><parameter id="arr" constant="false">
                                 <arrays:listOfDimensions>
                                   <arrays:dimension arrays:id="i" arrays:size="ghost" arrays:arrayDimension="0"/>
                                 </arrays:listOfDimensions>
                               </parameter></listOfParameters>
                             </model>
                           </sbml>"#,
                with_the_object: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                                      xmlns:arrays="http://www.sbml.org/sbml/level3/version1/arrays/version1"
                                      level="3" version="1" arrays:required="true">
                                 <model id="m">
                                   <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                                   <listOfParameters><parameter id="arr" constant="false">
                                     <arrays:listOfDimensions>
                                       <arrays:dimension arrays:id="i" arrays:size="ghost" arrays:arrayDimension="0"/>
                                     </arrays:listOfDimensions>
                                   </parameter></listOfParameters>
                                 </model>
                               </sbml>"#,
                rule: "arrays-20204",
                false_negative: true,
            },
            Flavour {
                name: "arrays: a parameter inside the payload does not shadow the model's own",
                defective: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                                   xmlns:arrays="http://www.sbml.org/sbml/level3/version1/arrays/version1"
                                   level="3" version="1" arrays:required="true">
                             <model id="m">
                               <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                               <listOfParameters>
                                 <parameter id="ghost" constant="true" value="5"/>
                                 <parameter id="arr" constant="false">
                                   <arrays:listOfDimensions>
                                     <arrays:dimension arrays:id="i" arrays:size="ghost" arrays:arrayDimension="0"/>
                                   </arrays:listOfDimensions>
                                 </parameter>
                               </listOfParameters>
                               <annotation><my:payload xmlns:my="https://example.org/my">
                                 <parameter id="ghost" constant="false" value="5"/>
                               </my:payload></annotation>
                             </model>
                           </sbml>"#,
                with_the_object: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                                      xmlns:arrays="http://www.sbml.org/sbml/level3/version1/arrays/version1"
                                      level="3" version="1" arrays:required="true">
                                 <model id="m">
                                   <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                                   <listOfParameters>
                                     <parameter id="ghost" constant="false" value="5"/>
                                     <parameter id="arr" constant="false">
                                       <arrays:listOfDimensions>
                                         <arrays:dimension arrays:id="i" arrays:size="ghost" arrays:arrayDimension="0"/>
                                       </arrays:listOfDimensions>
                                     </parameter>
                                   </listOfParameters>
                                 </model>
                               </sbml>"#,
                rule: "arrays-20205",
                false_negative: false,
            },
            Flavour {
                name: "distrib: an uncertainty inside the payload is not an object of the document",
                defective: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                                   xmlns:distrib="http://www.sbml.org/sbml/level3/version1/distrib/version1"
                                   distrib:required="true">
                             <model id="m">
                               <annotation><distrib:uncertainty distrib:bogus="1"/></annotation>
                               <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                             </model>
                           </sbml>"#,
                with_the_object: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                                      xmlns:distrib="http://www.sbml.org/sbml/level3/version1/distrib/version1"
                                      distrib:required="true">
                                 <model id="m">
                                   <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                                   <listOfSpecies>
                                     <species id="s" compartment="c" hasOnlySubstanceUnits="false"
                                              boundaryCondition="false" constant="false">
                                       <distrib:listOfUncertainties>
                                         <distrib:uncertainty distrib:bogus="1"/>
                                       </distrib:listOfUncertainties>
                                     </species>
                                   </listOfSpecies>
                                 </model>
                               </sbml>"#,
                rule: "distrib-20404",
                false_negative: false,
            },
            Flavour {
                name: "distrib: a distrib:id inside the payload is no identifier of the model",
                defective: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                                   xmlns:distrib="http://www.sbml.org/sbml/level3/version1/distrib/version1"
                                   distrib:required="true">
                             <model id="m">
                               <annotation><distrib:listOfUncertainties>
                                 <distrib:uncertainty distrib:id="shared"/>
                               </distrib:listOfUncertainties></annotation>
                               <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                               <listOfSpecies>
                                 <species id="s" compartment="c" hasOnlySubstanceUnits="false"
                                          boundaryCondition="false" constant="false">
                                   <distrib:listOfUncertainties>
                                     <distrib:uncertainty distrib:id="shared">
                                       <distrib:uncertParameter distrib:type="mean" distrib:value="1"/>
                                     </distrib:uncertainty>
                                   </distrib:listOfUncertainties>
                                 </species>
                               </listOfSpecies>
                             </model>
                           </sbml>"#,
                with_the_object: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                                      xmlns:distrib="http://www.sbml.org/sbml/level3/version1/distrib/version1"
                                      distrib:required="true">
                                 <model id="m">
                                   <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                                   <listOfSpecies>
                                     <species id="s" compartment="c" hasOnlySubstanceUnits="false"
                                              boundaryCondition="false" constant="false">
                                       <distrib:listOfUncertainties>
                                         <distrib:uncertainty distrib:id="shared">
                                           <distrib:uncertParameter distrib:type="mean" distrib:value="1"/>
                                         </distrib:uncertainty>
                                         <distrib:uncertainty distrib:id="shared">
                                           <distrib:uncertParameter distrib:type="mean" distrib:value="2"/>
                                         </distrib:uncertainty>
                                       </distrib:listOfUncertainties>
                                     </species>
                                   </listOfSpecies>
                                 </model>
                               </sbml>"#,
                rule: "distrib-10301",
                false_negative: false,
            },
            Flavour {
                name: "distrib: a distribution csymbol inside the payload has no arity",
                defective: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                                   xmlns:distrib="http://www.sbml.org/sbml/level3/version1/distrib/version1"
                                   distrib:required="true">
                             <model id="m">
                               <annotation><my:payload xmlns:my="https://example.org/my">
                                 <math xmlns="http://www.w3.org/1998/Math/MathML"><apply>
                                   <csymbol definitionURL="http://www.sbml.org/sbml/symbols/distrib/bernoulli"/>
                                 </apply></math>
                               </my:payload></annotation>
                               <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                             </model>
                           </sbml>"#,
                with_the_object: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                                      xmlns:distrib="http://www.sbml.org/sbml/level3/version1/distrib/version1"
                                      distrib:required="true">
                                 <model id="m">
                                   <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                                   <listOfParameters><parameter id="v" constant="true" value="1">
                                     <distrib:listOfUncertainties>
                                       <distrib:uncertainty>
                                         <distrib:uncertParameter distrib:type="distribution">
                                           <math xmlns="http://www.w3.org/1998/Math/MathML"><apply>
                                             <csymbol definitionURL="http://www.sbml.org/sbml/symbols/distrib/bernoulli"/>
                                           </apply></math>
                                         </distrib:uncertParameter>
                                       </distrib:uncertainty>
                                     </distrib:listOfUncertainties>
                                   </parameter></listOfParameters>
                                 </model>
                               </sbml>"#,
                rule: "distrib-10252",
                false_negative: false,
            },
            Flavour {
                name: "dyn: a dynElement inside the payload is no object of the document",
                defective: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                                   xmlns:dyn="http://www.sbml.org/sbml/level3/version1/dyn/version1"
                                   dyn:required="true">
                             <model id="m">
                               <annotation><dyn:dynElement/></annotation>
                               <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                             </model>
                           </sbml>"#,
                with_the_object: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                                      xmlns:dyn="http://www.sbml.org/sbml/level3/version1/dyn/version1"
                                      dyn:required="true">
                                 <model id="m">
                                   <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                                   <listOfEvents>
                                     <event id="e">
                                       <trigger><math xmlns="http://www.w3.org/1998/Math/MathML">
                                         <true/>
                                       </math></trigger>
                                       <dyn:listOfDynElements><dyn:dynElement/></dyn:listOfDynElements>
                                     </event>
                                   </listOfEvents>
                                 </model>
                               </sbml>"#,
                rule: "dyn-20302",
                false_negative: false,
            },
            Flavour {
                name: "req: a changedMath inside the payload is no object of the document",
                defective: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                                   xmlns:req="http://www.sbml.org/sbml/level3/version1/req/version1"
                                   req:required="false">
                             <model id="m">
                               <annotation><req:changedMath req:viableWithoutChange="false"/></annotation>
                               <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                             </model>
                           </sbml>"#,
                with_the_object: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                                      xmlns:req="http://www.sbml.org/sbml/level3/version1/req/version1"
                                      req:required="false">
                                 <model id="m">
                                   <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                                   <listOfFunctionDefinitions>
                                     <functionDefinition id="f">
                                       <req:listOfChangedMaths>
                                         <req:changedMath req:viableWithoutChange="false"/>
                                       </req:listOfChangedMaths>
                                       <math xmlns="http://www.w3.org/1998/Math/MathML"><lambda>
                                         <bvar><ci>x</ci></bvar><ci>x</ci>
                                       </lambda></math>
                                     </functionDefinition>
                                   </listOfFunctionDefinitions>
                                 </model>
                               </sbml>"#,
                rule: "req-20203",
                false_negative: false,
            },
            Flavour {
                name: "multi: a value rule does not read a multi:id inside the payload",
                defective: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
                                   xmlns:multi="http://www.sbml.org/sbml/level3/version1/multi/version1"
                                   level="3" version="2" multi:required="true">
                             <model id="m">
                               <annotation><multi:listOfSpeciesTypes>
                                 <multi:speciesType multi:id="1bad"/>
                               </multi:listOfSpeciesTypes></annotation>
                               <listOfCompartments>
                                 <compartment id="c" constant="true" size="1" multi:isType="false"/>
                               </listOfCompartments>
                             </model>
                           </sbml>"#,
                with_the_object: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
                                      xmlns:multi="http://www.sbml.org/sbml/level3/version1/multi/version1"
                                      level="3" version="2" multi:required="true">
                                 <model id="m">
                                   <multi:listOfSpeciesTypes><multi:speciesType multi:id="1bad"/>
                                   </multi:listOfSpeciesTypes>
                                   <listOfCompartments>
                                     <compartment id="c" constant="true" size="1" multi:isType="false"/>
                                   </listOfCompartments>
                                 </model>
                               </sbml>"#,
                rule: "multi-10302",
                false_negative: false,
            },
            Flavour {
                name: "multi: the notes payload is read the same way the annotation is",
                defective: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
                                   xmlns:multi="http://www.sbml.org/sbml/level3/version1/multi/version1"
                                   level="3" version="2" multi:required="true">
                             <model id="m">
                               <notes><multi:listOfSpeciesTypes>
                                 <multi:speciesType multi:id="1bad"/>
                               </multi:listOfSpeciesTypes></notes>
                               <listOfCompartments>
                                 <compartment id="c" constant="true" size="1" multi:isType="false"/>
                               </listOfCompartments>
                             </model>
                           </sbml>"#,
                with_the_object: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
                                      xmlns:multi="http://www.sbml.org/sbml/level3/version1/multi/version1"
                                      level="3" version="2" multi:required="true">
                                 <model id="m">
                                   <multi:listOfSpeciesTypes><multi:speciesType multi:id="1bad"/>
                                   </multi:listOfSpeciesTypes>
                                   <listOfCompartments>
                                     <compartment id="c" constant="true" size="1" multi:isType="false"/>
                                   </listOfCompartments>
                                 </model>
                               </sbml>"#,
                rule: "multi-10302",
                false_negative: false,
            },
            Flavour {
                name: "fbc: an FBC identifier inside the payload is not in the SId namespace",
                defective: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                                   xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
                                   fbc:required="false">
                             <model id="m">
                               <annotation><fbc:listOfGeneProducts>
                                 <fbc:geneProduct fbc:id="c"/>
                               </fbc:listOfGeneProducts></annotation>
                               <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                             </model>
                           </sbml>"#,
                with_the_object: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                                      xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
                                      fbc:required="false">
                                 <model id="m">
                                   <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                                   <fbc:listOfGeneProducts>
                                     <fbc:geneProduct fbc:id="c"/>
                                   </fbc:listOfGeneProducts>
                                 </model>
                               </sbml>"#,
                rule: "fbc-10301",
                false_negative: false,
            },
            Flavour {
                name: "groups: a foreign element spelled like a core class is no core identifier",
                defective: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
                                   xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1"
                                   xmlns:foo="https://example.org/foo"
                                   level="3" version="2" groups:required="false">
                             <model id="m">
                               <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                               <foo:compartment id="x"/>
                               <groups:listOfGroups>
                                 <groups:group groups:id="x" groups:kind="classification"/>
                               </groups:listOfGroups>
                             </model>
                           </sbml>"#,
                with_the_object: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
                                      xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1"
                                      level="3" version="2" groups:required="false">
                                 <model id="m">
                                   <listOfCompartments>
                                     <compartment id="c" constant="true" size="1"/>
                                     <compartment id="x" constant="true" size="1"/>
                                   </listOfCompartments>
                                   <groups:listOfGroups>
                                     <groups:group groups:id="x" groups:kind="classification"/>
                                   </groups:listOfGroups>
                                 </model>
                               </sbml>"#,
                rule: "groups-10301",
                false_negative: false,
            },
            Flavour {
                name: "comp: a core annotation spelled with a prefix is still the payload",
                defective: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                                   xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                                   comp:required="true">
                             <model id="m">
                               <sbml:annotation xmlns:sbml="http://www.sbml.org/sbml/level3/version1/core">
                                 <comp:modelDefinition id="ghost"/>
                               </sbml:annotation>
                               <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                               <comp:listOfSubmodels>
                                 <comp:submodel comp:id="s" comp:modelRef="ghost"/>
                               </comp:listOfSubmodels>
                             </model>
                           </sbml>"#,
                with_the_object: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                                      xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                                      comp:required="true">
                                 <comp:listOfModelDefinitions><comp:modelDefinition id="real"/>
                                 </comp:listOfModelDefinitions>
                                 <model id="m">
                                   <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                                   <comp:listOfSubmodels>
                                     <comp:submodel comp:id="s" comp:modelRef="ghost"/>
                                   </comp:listOfSubmodels>
                                 </model>
                               </sbml>"#,
                rule: "comp-20615",
                false_negative: true,
            },
            Flavour {
                name: "multi: an annotation with no namespace at all is still the payload",
                defective: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
                                   xmlns:multi="http://www.sbml.org/sbml/level3/version1/multi/version1"
                                   level="3" version="2" multi:required="true">
                             <model id="m">
                               <annotation xmlns="">
                                 <multi:listOfSpeciesTypes>
                                   <multi:speciesType multi:id="1bad"/>
                                 </multi:listOfSpeciesTypes>
                               </annotation>
                               <listOfCompartments>
                                 <compartment id="c" constant="true" size="1" multi:isType="false"/>
                               </listOfCompartments>
                             </model>
                           </sbml>"#,
                with_the_object: r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
                                      xmlns:multi="http://www.sbml.org/sbml/level3/version1/multi/version1"
                                      level="3" version="2" multi:required="true">
                                 <model id="m">
                                   <multi:listOfSpeciesTypes><multi:speciesType multi:id="1bad"/>
                                   </multi:listOfSpeciesTypes>
                                   <listOfCompartments>
                                     <compartment id="c" constant="true" size="1" multi:isType="false"/>
                                   </listOfCompartments>
                                 </model>
                               </sbml>"#,
                rule: "multi-10302",
                false_negative: false,
            },
        ];

        for flavour in flavours {
            let defective = rules_of(flavour.defective);
            if flavour.false_negative {
                assert!(
                    defective.contains(&flavour.rule.to_string()),
                    "{}: the payload no longer satisfies the reference, so the model is reported \
                     for {}, but the report is {defective:?}",
                    flavour.name,
                    flavour.rule
                );
            } else {
                assert!(
                    !defective.contains(&flavour.rule.to_string()),
                    "{}: the defective document must not report {}, but it reports {defective:?}",
                    flavour.name,
                    flavour.rule
                );
            }
            let with_the_object = rules_of(flavour.with_the_object);
            assert!(
                with_the_object.contains(&flavour.rule.to_string()),
                "{}: the twin document puts a real object in place of the shape, so {} must fire, \
                 but it reports {with_the_object:?}",
                flavour.name,
                flavour.rule
            );
        }

        // The two rows whose twin is a *negative* one: a definition that is not a model of the
        // document must not be registered, and the same definition in the comp namespace must still
        // be. A fix that simply deleted the registry would pass the first assertion and fail the
        // second.
        let registry = [
            (
                "comp: an element of another namespace spelled `model` registers no model",
                r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                          xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                          xmlns:foo="https://example.org/foo" comp:required="true">
                     <model id="m">
                       <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                       <foo:model id="ghost"/>
                       <comp:listOfSubmodels>
                         <comp:submodel comp:id="s" comp:modelRef="ghost"/>
                       </comp:listOfSubmodels>
                     </model>
                   </sbml>"#,
                r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                          xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                          xmlns:foo="https://example.org/foo" comp:required="true">
                     <comp:listOfModelDefinitions><comp:modelDefinition id="ghost"/>
                     </comp:listOfModelDefinitions>
                     <model id="m">
                       <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                       <comp:listOfSubmodels>
                         <comp:submodel comp:id="s" comp:modelRef="ghost"/>
                       </comp:listOfSubmodels>
                     </model>
                   </sbml>"#,
            ),
            (
                "comp: an element of another namespace spelled `modelDefinition` registers no model",
                r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                          xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                          xmlns:foo="https://example.org/foo" comp:required="true">
                     <model id="m">
                       <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                       <foo:modelDefinition id="ghost"/>
                       <comp:listOfSubmodels>
                         <comp:submodel comp:id="s" comp:modelRef="ghost"/>
                       </comp:listOfSubmodels>
                     </model>
                   </sbml>"#,
                r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                          xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                          xmlns:foo="https://example.org/foo" comp:required="true">
                     <model id="m">
                       <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
                       <comp:listOfModelDefinitions><comp:modelDefinition id="ghost"/>
                       </comp:listOfModelDefinitions>
                       <comp:listOfSubmodels>
                         <comp:submodel comp:id="s" comp:modelRef="ghost"/>
                       </comp:listOfSubmodels>
                     </model>
                   </sbml>"#,
            ),
        ];
        for (name, defective, with_a_comp_definition) in registry {
            assert!(
                rules_of(defective).contains(&"comp-20615".to_string()),
                "{name}: the look-alike must not be registered as a model, so comp:modelRef must \
                 not resolve, but the report is {:?}",
                rules_of(defective)
            );
            assert!(
                !rules_of(with_a_comp_definition).contains(&"comp-20615".to_string()),
                "{name}: a real <comp:modelDefinition> must still be registered, so comp:modelRef \
                 must resolve, but the report is {:?}",
                rules_of(with_a_comp_definition)
            );
        }
    }
}
