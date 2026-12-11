//! The blank document this crate starts from.
//!
//! [`Sbml::default`](crate::Sbml::default) does not build its document piece by piece; it parses
//! one constant string, so that the document a caller has not put anything into yet is a complete
//! document - an XML header and an `<sbml>` root that declares the core namespace of the
//! level and version the crate writes - from the first moment.

use const_format::formatcp;

use super::namespaces::URL_SBML_CORE;

/// The XML version of the header the crate writes.
const XML_VERSION: &str = "1.0";
/// The character encoding of the header the crate writes.
const XML_ENCODING: &str = "UTF-8";
/// The `standalone` declaration of the header the crate writes: the document has no external
/// markup declarations to satisfy.
const XML_STANDALONE: &str = "no";
/// The XML declaration the crate prefixes every document it writes with.
const XML_DEFAULT_HEADER: &str = formatcp!(
    "<?xml version=\'{}\' encoding=\'{}\' standalone=\'{}\'?>",
    XML_VERSION,
    XML_ENCODING,
    XML_STANDALONE
);

/// The level of the default document: Level 3, the level the crate's tables describe.
const SBML_DEFAULT_LEVEL: &str = "3";
/// The version of the default document: Version 2, the version the crate's tables describe.
///
/// The pair has to agree with [`SBML_DEFAULT_NAMESPACE`], which is what rules `20102` and
/// `20103` require of every document, and the crate's own validation of the default document
/// would report a disagreement.
const SBML_DEFAULT_VERSION: &str = "2";
/// The namespace of the default document: the Level 3 Version 2 core namespace, which is the
/// namespace this crate writes with.
const SBML_DEFAULT_NAMESPACE: &str = URL_SBML_CORE;
/// The empty `<sbml>` root of the default document, without the XML header.
const SBML_DEFAULT_ROOT: &str = formatcp!(
    "<sbml xmlns=\"{}\" level=\"{}\" version=\"{}\"></sbml>",
    SBML_DEFAULT_NAMESPACE,
    SBML_DEFAULT_LEVEL,
    SBML_DEFAULT_VERSION
);

/// The blank document this crate starts from: an XML header and an empty `<sbml>` root that
/// declares the core namespace and the level and version the crate writes, Level 3 Version 2.
///
/// [`Sbml::default`](crate::Sbml::default) is built by parsing this string, so a document a caller
/// has not put anything into yet is one the crate can read, write and check from the first moment.
pub(crate) const SBML_DEFAULT_DOCUMENT: &str =
    formatcp!("{}{}", XML_DEFAULT_HEADER, SBML_DEFAULT_ROOT);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::namespaces::level_version_of_namespace;
    use crate::constants::version::LevelVersion;
    use crate::xml::{Document, XmlElement};

    /// The default document declares the pair its namespace names, and that pair is the one the
    /// crate's tables are written for.
    ///
    /// Rules `20102` and `20103` require the `level` and `version` attributes to be consistent
    /// with the root namespace, so a default skeleton that broke that would be a document the
    /// crate's own validation reports the moment a caller creates one. The pair must also be
    /// [`LevelVersion::L3V2`], because that is the version the base tables describe and the one a
    /// detached element is checked against: a default document of any other pair would make the
    /// crate read its own skeleton with tables it does not hold.
    #[test]
    fn the_default_document_declares_the_modelled_pair() {
        let document = Document::parse_string(SBML_DEFAULT_DOCUMENT)
            .expect("The default document is well-formed XML.");
        let root = XmlElement::new(document.root().expect("The default document has a root."));
        assert_eq!(root.tag_name(), "sbml", "The root of the default document.");

        let (namespace_level, namespace_version) =
            level_version_of_namespace(&root.namespace_url());
        let level = root
            .get_attribute("level")
            .expect("The default root declares its level.")
            .parse::<u32>()
            .expect("The declared level is a number.");
        let version = root
            .get_attribute("version")
            .expect("The default root declares its version.")
            .parse::<u32>()
            .expect("The declared version is a number.");

        assert_eq!(
            (level, Some(version)),
            (namespace_level, namespace_version),
            "The default document's attributes and namespace disagree, which rules 20102 and \
             20103 report.",
        );
        assert_eq!(
            LevelVersion::from_pair(level, version),
            Some(LevelVersion::L3V2),
            "The default document is not the pair the crate's tables are written for.",
        );
    }
}
