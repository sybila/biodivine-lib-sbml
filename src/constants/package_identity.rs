//! The two spellings of a package object's `id` and `name`.
//!
//! The SBML packages were written against Level 3 Version 1, whose `SBase` has no `id` and no
//! `name`, so a package class that needs them declares them in its own namespace
//! (`<qual:qualitativeSpecies qual:id="s">`). Level 3 Version 2 core moved both onto `SBase`, and
//! libSBML writes the package's `id` and `name` of a Version 2 document as the core attributes
//! (`<qual:qualitativeSpecies id="s">`), while it reads either spelling in any version. Every other
//! package attribute keeps its prefix in both versions.
//!
//! So in a Level 3 Version 2 document the unprefixed `id` and `name` of a package object *are* its
//! package identity attributes, on a class whose package declares them. This module is the one
//! place that says so; the whitelist of the core attributes, the uniqueness of the identifiers and
//! the packages' own attribute reads ask it rather than each deciding. In a Level 3 Version 1
//! document the unprefixed attributes stay what the package rules call them: core attributes the
//! class does not permit (`qual-20301` and its siblings).

use crate::constants::element::{ALLOWED_ATTRIBUTES, PACKAGE_ATTRIBUTE_RULES};
use crate::constants::namespaces::{
    is_package_namespace_of, package_of_namespace_url, separate_prefix_name,
};
use crate::constants::version::{document_level_version_or_base, LevelVersion};
use crate::xml::XmlElement;

/// The two attributes whose core spelling a Level 3 Version 2 document may use on a package object.
const IDENTITY_ATTRIBUTES: &[&str] = &["id", "name"];

/// The prefix of the package that declares the identity attribute `local` (`id` or `name`) on the
/// class of `element`, in any version of the document.
///
/// That is the package of the element's namespace, when this crate models it and its tables give
/// the element's class the package's `local`: the element's row of the package-attribute rules
/// permits it, or its row of the attribute whitelist lists `<prefix>:<local>`. Each table has rows
/// the other lacks (a `fluxObjective`'s `fbc:id` is only a rule row, a `boundingBox`'s `layout:id`
/// only a whitelist one), so either is a declaration. A class whose package declares no such
/// attribute (a `qual:functionTerm` has no `qual:id`, a `layout:speciesGlyph` no `layout:name`)
/// answers `None`: its `id` and `name`, if it had them, would be the core ones of `SBase`.
pub(crate) fn declaring_package(element: &XmlElement, local: &str) -> Option<&'static str> {
    if !IDENTITY_ATTRIBUTES.contains(&local) {
        return None;
    }
    let prefix = package_of_namespace_url(&element.namespace_url())?;
    let tag = element.tag_name();
    let in_rules = PACKAGE_ATTRIBUTE_RULES.iter().any(|rule| {
        rule.package.0 == prefix && rule.element == tag.as_str() && rule.permitted.contains(&local)
    });
    let in_whitelist = ALLOWED_ATTRIBUTES.get(tag.as_str()).is_some_and(|row| {
        row.iter()
            .any(|it| separate_prefix_name(it) == (prefix, local))
    });
    (in_rules || in_whitelist).then_some(prefix)
}

/// The prefix of the package whose `local` identity attribute the unprefixed `local` of `element`
/// stands for, if it stands for one.
///
/// That is the case when the package declares the attribute on the element's class
/// ([`declaring_package`]) and the document is read as Level 3 Version 2. The answer does not
/// depend on whether the element carries the attribute.
pub(crate) fn core_spelling_package(element: &XmlElement, local: &str) -> Option<&'static str> {
    declaring_package(element, local)
        .filter(|_| document_level_version_or_base(element) == LevelVersion::L3V2)
}

/// Whether `element` carries `local` in a published namespace of the package `prefix`.
pub(crate) fn has_prefixed(element: &XmlElement, prefix: &str, local: &str) -> bool {
    element
        .attribute_names_with_local_name(local)
        .iter()
        .any(|name| {
            name.namespace()
                .is_some_and(|it| is_package_namespace_of(it.uri(), prefix))
        })
}

/// The value of the package attribute `local` of `element`, for the package `prefix`.
///
/// The attribute in any published namespace of the package, and otherwise - for an `id` or a
/// `name` the package declares on the element's class, in a Level 3 Version 2 document - the
/// unprefixed one ([`core_spelling_package`]). This is the read every package's own checks use, so
/// a Version 2 document written by libSBML is checked like its Version 1 twin.
pub(crate) fn package_attribute(element: &XmlElement, prefix: &str, local: &str) -> Option<String> {
    let prefixed = element.attributes().into_iter().find_map(|(name, value)| {
        (name.local_name_str() == local
            && name
                .namespace()
                .is_some_and(|it| is_package_namespace_of(it.uri(), prefix)))
        .then(|| value.as_str().to_string())
    });
    prefixed.or_else(|| {
        (core_spelling_package(element, local) == Some(prefix))
            .then(|| {
                element.attributes().into_iter().find_map(|(name, value)| {
                    (name.local_name_str() == local && name.namespace().is_none())
                        .then(|| value.as_str().to_string())
                })
            })
            .flatten()
    })
}

#[cfg(test)]
mod tests {
    use crate::core::SBase;
    use crate::qual::QualitativeSpecies;
    use crate::xml::{OptionalXmlChild, RequiredXmlProperty};
    use crate::Sbml;
    use std::collections::BTreeSet;

    /// A Qualitative Models document in Level 3 `version`, whose one qualitative species carries
    /// `attributes`.
    fn document(version: u32, attributes: &str) -> String {
        format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version{version}/core" level="3" version="{version}"
                     xmlns:qual="http://www.sbml.org/sbml/level3/version1/qual/version1" qual:required="true">
                 <model id="m">
                   <listOfCompartments><compartment id="c" constant="true" units="dimensionless"/></listOfCompartments>
                   <qual:listOfQualitativeSpecies>
                     <qual:qualitativeSpecies {attributes} qual:compartment="c" qual:constant="false"/>
                   </qual:listOfQualitativeSpecies>
                 </model>
               </sbml>"#
        )
    }

    /// The rules [`document`] reports.
    fn rules(version: u32, attributes: &str) -> BTreeSet<String> {
        crate::test_support::rules_of(&document(version, attributes))
    }

    /// The core spelling of `id` and `name` is the package's in a Level 3 Version 2 document, as
    /// libSBML writes it, and nowhere else: not in Version 1, not for another attribute, and not
    /// next to the prefixed spelling of the same attribute.
    #[test]
    fn a_version_2_document_may_write_the_package_identity_unprefixed() {
        assert!(rules(2, r#"id="s" name="S""#).is_empty());
        assert!(rules(2, r#"qual:id="s" qual:name="S""#).is_empty());
        assert!(rules(1, r#"qual:id="s" qual:name="S""#).is_empty());

        assert_eq!(
            rules(1, r#"id="s""#),
            BTreeSet::from(["qual-20301".to_string()])
        );
        assert_eq!(
            rules(2, r#"id="s" qual:id="s""#),
            BTreeSet::from(["qual-20301".to_string()])
        );
        // Another attribute of the package keeps its prefix in every version.
        let other = r#"qual:id="s" maxLevel="1""#;
        assert_eq!(rules(2, other), BTreeSet::from(["qual-20301".to_string()]));
    }

    /// The unprefixed identifier is an identifier of the model: its syntax and its uniqueness are
    /// checked as the prefixed one's are, each under its rule once.
    #[test]
    fn an_unprefixed_package_identifier_is_checked_like_a_prefixed_one() {
        let document = document(2, r#"id="c""#);
        let rules = crate::test_support::rules_of(&document);
        assert_eq!(rules, BTreeSet::from(["qual-10301".to_string()]));
        let rules = crate::test_support::rules_of(&self::document(2, r#"id="1s""#));
        assert!(rules.contains("10310"), "{rules:?}");
    }

    /// A class whose package declares no `id` keeps reporting the core one in Version 2: a
    /// `functionTerm` has no identity attribute (`qual-20801`).
    #[test]
    fn a_class_without_an_identity_attribute_reports_the_core_one() {
        let document = document(2, r#"qual:id="s""#).replace(
            "</qual:listOfQualitativeSpecies>",
            r#"</qual:listOfQualitativeSpecies>
               <qual:listOfTransitions>
                 <qual:transition qual:id="t">
                   <qual:listOfOutputs>
                     <qual:output qual:qualitativeSpecies="s" qual:transitionEffect="assignmentLevel"/>
                   </qual:listOfOutputs>
                   <qual:listOfFunctionTerms>
                     <qual:defaultTerm qual:resultLevel="0"/>
                     <qual:functionTerm qual:resultLevel="1" id="f">
                       <math xmlns="http://www.w3.org/1998/Math/MathML"><true/></math>
                     </qual:functionTerm>
                   </qual:listOfFunctionTerms>
                 </qual:transition>
               </qual:listOfTransitions>"#,
        );
        let rules = crate::test_support::rules_of(&document);
        assert_eq!(rules, BTreeSet::from(["qual-20801".to_string()]));
    }

    /// A new identity attribute is written the way libSBML writes it: unprefixed in a Level 3
    /// Version 2 document and prefixed in a Version 1 one, through the class and through `SBase`
    /// alike. An attribute the element already carries keeps its spelling.
    #[test]
    fn a_new_identity_attribute_is_written_in_the_spelling_of_the_version() {
        for (version, expected) in [(2, r#" id="x""#), (1, r#" qual:id="x""#)] {
            let document = Sbml::read_str(&document(version, "")).unwrap();
            let species = document
                .model()
                .get()
                .unwrap()
                .qual_species()
                .get()
                .unwrap()
                .get(0);
            species.id().set(&crate::core::sbase::sid("x"));
            crate::xml::OptionalXmlProperty::set(&SBase::name(&species), Some(&"X".to_string()));
            let written = document.to_xml_string().unwrap();
            assert!(written.contains(expected), "L3V{version}: {written}");
            let name = if version == 2 {
                r#" name="X""#
            } else {
                r#" qual:name="X""#
            };
            assert!(written.contains(name), "L3V{version}: {written}");
            assert!(
                document.validate().unwrap().is_empty(),
                "L3V{version}: {written}"
            );
        }

        let document = Sbml::read_str(&document(2, r#"qual:id="s""#)).unwrap();
        let species: QualitativeSpecies = document
            .model()
            .get()
            .unwrap()
            .qual_species()
            .get()
            .unwrap()
            .get(0);
        species.id().set(&crate::core::sbase::sid("renamed"));
        let written = document.to_xml_string().unwrap();
        assert!(written.contains(r#"qual:id="renamed""#), "{written}");
    }
}
