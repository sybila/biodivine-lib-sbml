use std::str::FromStr;

use crate::cancellation::CancellationCheck;
use crate::constants::element::{
    MATHEMATICAL_IDENTIFIER_EXTENSIONS, MATHML_ALLOWED_CHILDREN_BY_ATTR, MATHML_ALLOWED_TYPES,
    MATHML_BINARY_OPERATORS, MATHML_PACKAGE_DEFINITION_URLS, MATHML_PACKAGE_PERMITTED_ELEMENTS,
    MATHML_UNARY_OPERATORS,
};
use crate::constants::namespaces::URL_MATHML;
use crate::core::validation::{
    apply_rule_10313, get_allowed_children, is_level_3_version_1, matches_unit_sid_pattern,
};
use crate::core::{BaseUnit, FunctionDefinition, KineticLaw, Model, SId};
use crate::math::Math;
use crate::validation::{with_model_index_of, ModelIndex, ObjectClass};
use crate::xml::{XmlElement, XmlWrapper};
use crate::{Sbml, SbmlIssue, SbmlResult};

/// The `definitionURL` value of the `rateOf` csymbol, the one symbol of the SBML subset that
/// takes an identifier for its single argument. Rules 10223, 10224 and 10225 all recognize a
/// call of the symbol by this URL, so it is spelled once.
const RATE_OF_DEFINITION_URL: &str = "http://www.sbml.org/sbml/symbols/rateOf";

/// The definition URL of the delay csymbol: the Level 2 text states the delay function's form
/// (`delay(x, d)`, two arguments), and rule 10218 checks the argument count of an apply headed
/// by it.
const DELAY_SYMBOL_URL: &str = "http://www.sbml.org/sbml/symbols/delay";

impl Math {
    /// ### Applies rules:
    ///  - **[10202](Math::apply_rule_10202)** - Validates list of permitted elements within [Math] element, plus the elements a declared package adds to it, and reports non-whitespace character data in element-only content.
    ///  - **[10203](Math::apply_rule_10203)** - Ensures *encoding* attribute correct placement.
    ///  - **[10204](Math::apply_rule_10204)** - Ensures *definitionURL* attribute correct placement.
    ///  - **[10205](Math::apply_rule_10205)** - Ensures *definitionURL* attribute correct value.
    ///  - **[10206](Math::apply_rule_10206)** - Ensures *type* attribute correct placement.
    ///  - **[10207](Math::apply_rule_10207)** - Ensures *type* attribute correct value.
    ///  - **[10208](Math::apply_rule_10208)** - Validates *lambda* element usage.
    ///  - **[10214](Math::apply_rule_10214)** - Validates first *ci* element usage outside [FunctionDefinition].
    ///  - **[10215](Math::apply_rule_10215)** - Validates non-first *ci* element usage outside [FunctionDefinition].
    ///  - **[10216](Math::apply_rule_10216)** - Validates [LocalParameter](crate::core::LocalParameter) *id* occurrence.
    ///  - **[10218](Math::apply_rule_10218)** - Validates number of arguments for operators.
    ///  - **[10219](Math::apply_rule_10219)** - Validates number of arguments for [FunctionDefinition].
    ///  - **[10220](Math::apply_rule_10220)** - Ensures *units* attribute correct placement.
    ///  - **[10221](Math::apply_rule_10221)** - Ensures *units* attribute correct value.
    ///  - **[10223](Math::apply_rule_10223)** - Validates *rateOf* *csymbol* element has single argument.
    ///  - **[10224](Math::apply_rule_10224)** - Validates the argument of *rateOf* *csymbol* element.
    ///  - **[10225](Math::apply_rule_10225)** - Validates the value of argument of *rateOf* *csymbol* element.
    ///  - **10209, 10210, 10211, 10212, 10213** - The five rules of the formula's own value types,
    ///    reported by the formula-type check (`src/core/validation/formula_type.rs`): a Level 3
    ///    Version 1 rule family; the Version 2 text withdraws all five.
    ///
    /// Rule **10201** is applied as part of the type check, because without it,
    /// we cannot create a valid [Math] element.
    ///
    /// ### The rule the containers state: 10217
    /// - **10217** - "The MathML formulas in the following elements must yield numeric values" - is
    ///   checked, but not here: it is a rule of the *containers* (the kinetic law, the rules, the
    ///   event delay and the event assignments must carry numeric formulas), and the container
    ///   checks report it from each container's own validation (`src/core/validation/
    ///   formula_type.rs`). Every rule this formula walk once ignored is checked now.
    ///
    ///
    /// # Errors
    ///
    /// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of
    /// the current thread has fired; the checks below walk the whole formula, so the step of the
    /// walk that accounts for this formula consults the triggers too.
    ///
    /// Every rule method this walk calls assumes the walk's own guarantees, which is why their
    /// model and parent lookups do not check for failure: the object walk reaches a `<math>`
    /// element only inside a `<model>`, and only as somebody's child.
    pub(crate) fn validate(
        &self,
        issues: &mut Vec<SbmlIssue>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        self.apply_rule_10202(issues);
        self.apply_rule_10203(issues);
        self.apply_rule_10204(issues);
        self.apply_rule_10205(issues);
        self.apply_rule_10206(issues);
        self.apply_rule_10207(issues);
        self.apply_rule_10208(issues);
        // The three reference checks share one index of the enclosing model: the one the walk
        // registered for that model, or one built for this call when the check runs outside the
        // walk (see `src/validation/model_index.rs`). One lookup per formula replaces the
        // identifier lists every check used to collect for itself, which made validation
        // quadratic in the size of the model.
        with_model_index_of(self.xml_element(), |index| {
            self.apply_rule_10214(issues, index);
            self.apply_rule_10215(issues, index);
            self.apply_rule_10216(issues, index);
        });
        self.apply_rule_10218(issues);
        self.apply_rule_10219(issues);
        self.apply_rule_10220(issues);
        self.apply_rule_10221(issues);
        // The five rules of the formula's own types (10209 to 10213), which read the value type
        // the formula-type inference gives to every subexpression. They are Level 3 Version 1
        // rules - the Version 2 text withdraws all five - and the check gates itself.
        crate::core::validation::formula_type::check_formula_rules(self.xml_element(), issues);
        // The three `rateOf` rules are new in Level 3 Version 2 (the specification marks them with
        // `\validationRuleVerTwo`), and no rule of the same number exists in Version 1, so a
        // Version 1 document is not checked against them: the `rateOf` symbol itself is a Version 2
        // addition, which is why the Version 1 specification has nothing to say about it.
        if !is_level_3_version_1(self.xml_element()) {
            self.apply_rule_10223(issues);
            // The `rateOf` rules ask the same model questions for every formula, so they read
            // the index of the enclosing model too, rather than rebuilding the rule lists and
            // re-scanning the model's objects for every formula (see
            // `src/validation/model_index.rs`).
            with_model_index_of(self.xml_element(), |index| {
                self.apply_rule_10224(issues, index);
                self.apply_rule_10225(issues, index);
            });
        }
        // Rule 10222 (Level 2 Version 5 alone): no ci may name a zero-dimensional compartment.
        // The check gates itself.
        self.apply_rule_10222(issues);
        self.apply_rule_10311(issues);
        self.apply_rule_10313(issues);

        Ok(())
    }

    /// ### Rule 10202
    /// Validates that only the allowed subset of **MathML** child elements are present within
    /// a [Math] element. An SBML package may allow new MathML elements to be added to this list,
    /// and if so, the package must define **required="true"** on the SBML container element
    /// [**sbml**](crate::Sbml).
    ///
    /// The permitted set is the core list of the document's level for every document, plus the
    /// elements of [`MATHML_PACKAGE_PERMITTED_ELEMENTS`] for each package the document declares
    /// (today the Arrays package's `vector` and `selector`). A disallowed element is reported under
    /// this rule even in a document that declares such a package: what a package adds is a
    /// permission, and the prohibition the document broke is this rule's. The message names the set
    /// the document would have permitted, so a reader of an Arrays document learns that `vector` and
    /// `selector` are legal without opening the specification.
    ///
    /// The same rule answers for character data in element-only content. Every permitted element
    /// except `ci`, `cn`, `csymbol` and `annotation` (whose payload is text) and `annotation-xml`
    /// (whose payload is arbitrary markup) holds elements only: the SBML MathML schema gives
    /// `math`, `apply`, `lambda` and the rest element-only content, and the operators and constants
    /// are empty. Non-whitespace character data directly inside such an element is therefore not
    /// content the typed tree can hold, so it is reported here, once per element, instead of
    /// vanishing from the formula. Whitespace between elements is formatting and stays silent.
    pub(crate) fn apply_rule_10202(&self, issues: &mut Vec<SbmlIssue>) {
        let allowed_children = get_allowed_children(self.xml_element());

        // Built at most once per formula, and only when a child is not a core element, so a document
        // that uses no element of a package never pays for it.
        let build_permitted = || {
            let mut permitted = allowed_children.to_vec();
            for extension in MATHML_PACKAGE_PERMITTED_ELEMENTS {
                // A package extends the rule only for the documents that declare it, which is
                // the condition core rule 10202 states and the one the Distributions extension of
                // rule 10205 reads: the namespace is declared on the `<sbml>` element and a
                // `required` attribute stands beside it in that namespace, whatever its value.
                let Some(document) = Sbml::try_for_child_element(self.xml_element()) else {
                    continue;
                };
                if document.declared_package_prefix(extension.package).is_ok() {
                    permitted.extend_from_slice(extension.permitted);
                }
            }
            permitted
        };
        let mut permitted: Option<Vec<&'static str>> = None;
        for child in self.xml_element().recursive_child_elements() {
            let child_tag_name = child.tag_name();
            if allowed_children.contains(&child_tag_name.as_str()) {
                continue;
            }
            let permitted = permitted.get_or_insert_with(&build_permitted);
            if permitted.contains(&child_tag_name.as_str()) {
                continue;
            }
            let message = format!(
                "Unknown child <{child_tag_name}> of element <math>. Permitted elements are: \
                 {permitted:?}"
            );
            issues.push(SbmlIssue::new("10202", &child, message));
        }

        // Character data directly inside an element-only element: the candidates are collected
        // first, in document order, and the permitted set is built only when one exists. An
        // element outside the permitted set is already reported above, so its character data is
        // not reported a second time; the `annotation-xml` payload and any non-MathML subtree
        // are not formula content and are not descended into.
        const TEXT_BEARING: &[&str] = &["ci", "cn", "csymbol", "annotation"];
        let mut stray_text: Vec<(XmlElement, String)> = Vec::new();
        let mut pending = vec![self.xml_element().clone()];
        while let Some(element) = pending.pop() {
            if element.namespace_url() != URL_MATHML || (element.tag_name() == "annotation-xml") {
                continue;
            }
            for child in element.child_elements().into_iter().rev() {
                pending.push(child);
            }
            let name = element.tag_name();
            if TEXT_BEARING.contains(&name.as_str()) {
                continue;
            }
            let stray = element
                .element()
                .node()
                .children()
                .into_iter()
                .find_map(|child| {
                    child
                        .text()
                        .map(|text| text.as_str().trim().to_string())
                        .or_else(|| child.cdata().map(|cdata| cdata.as_str().trim().to_string()))
                        .filter(|text| !text.is_empty())
                });
            if let Some(text) = stray {
                stray_text.push((element, text));
            }
        }
        if !stray_text.is_empty() {
            let permitted = permitted.get_or_insert_with(&build_permitted);
            for (element, text) in stray_text {
                let name = element.tag_name();
                // The permitted set is the children of `<math>`, so it does not name `math`
                // itself; the root is element-only by the same schema and is checked above.
                if name != "math" && !permitted.contains(&name.as_str()) {
                    continue;
                }
                let message = format!(
                    "Character data '{text}' inside <{name}> is not permitted: <{name}> has \
                     element-only content, so the text has no place in the formula."
                );
                issues.push(SbmlIssue::new("10202", &element, message));
            }
        }
    }

    // The package-extension sentence is data, not code: no package of the registry extends
    // this rule today (the registry's two extensions are rule 10202's permitted elements
    // and rule 10205's definition URLs), so the permitted set is the core one until a row
    // says otherwise.
    /// ### Rule 10203
    /// In the SBML subset of MathML 2.0, the MathML attribute **encoding** is only permitted on
    /// **csymbol**, **annotation** and **annotation-xml**. No other MathML elements may have
    /// an **encoding** attribute. An SBML package may allow the encoding attribute on other
    /// elements, and if so, the package must define **required="true"** on the SBML container
    /// element [**sbml**](crate::Sbml).
    pub(crate) fn apply_rule_10203(&self, issues: &mut Vec<SbmlIssue>) {
        let allowed = MATHML_ALLOWED_CHILDREN_BY_ATTR["encoding"];
        let relevant_children = self
            .xml_element()
            .recursive_child_elements_filtered(|it| it.has_attribute("encoding"));

        for child in relevant_children {
            let name = child.tag_name();
            if !allowed.contains(&name.as_str()) {
                let message = format!(
                    "Attribute [encoding] found on element <{name}>, which is forbidden. \
                        Attribute [encoding] is only permitted on <csymbol>, <annotation> and <annotation-xml>."
                );
                issues.push(SbmlIssue::new("10203", &child, message));
            }
        }
    }

    // The package-extension sentence is data, not code: no package of the registry extends
    // this rule today (the registry's two extensions are rule 10202's permitted elements
    // and rule 10205's definition URLs), so the permitted set is the core one until a row
    // says otherwise.
    /// ### Rule 10204
    /// In the SBML subset of MathML 2.0, the MathML attribute **definitionURL** is only permitted
    /// on **ci**, **csymbol** and **semantics**. No other MathML elements may have a
    /// **definitionURL** attribute. An SBML package may allow the definitionURL attribute on other
    /// elements, and if so, the package must define **required="true"** on the SBML container
    /// element [**sbml**](crate::Sbml).
    ///
    /// The permitted elements are the ones the document's own level states: the Level 2 texts
    /// narrow the set by version - Version 2 permits `csymbol` alone, Versions 3 and 4 add
    /// `semantics`, and Version 5 (like both Level 3 versions) adds `ci` - and the suite's
    /// documents of the rule pin each of them (`10204-fail-01-01` to `-06` against the Level 2
    /// versions, `10204-pass-00-13-sev1-l2v5` and the Level 3 pass documents against the wider
    /// set). A document whose level does not resolve keeps the widest set.
    pub(crate) fn apply_rule_10204(&self, issues: &mut Vec<SbmlIssue>) {
        let allowed = allowed_definition_url_elements(self.xml_element());
        let allowed_names = allowed.join(", ");
        let relevant_children = self
            .xml_element()
            .recursive_child_elements_filtered(|it| it.has_attribute("definitionURL"));

        for child in relevant_children {
            let name = child.tag_name();
            if !allowed.contains(&name.as_str()) {
                let message = format!(
                    "Attribute [definitionURL] found on element <{name}>, which is forbidden. \
                        Attribute [definitionURL] is only permitted on {allowed_names}."
                );
                issues.push(SbmlIssue::new("10204", &child, message));
            }
        }
    }

    /// ### Rule 10205
    /// In SBML Level 3, the only values permitted for the attribute **definitionURL** on a
    /// **csymbol** are "**<http://www.sbml.org/sbml/symbols/time>**",
    /// "**<http://www.sbml.org/sbml/symbols/delay>**",
    /// "**<http://www.sbml.org/sbml/symbols/avogadro>**", and
    /// "**<http://www.sbml.org/sbml/symbols/rateOf>**". An SBML package may allow new values for the
    /// definitionURL attribute of a csymbol, and if so, the package must define **required="true"**
    /// on the SBML container element [**sbml**](crate::Sbml).
    ///
    /// The permitted set is the one the document's own level states: the Level 2 texts permit
    /// `time` and `delay` alone (the suite's `10205-fail-01-08-10215-sev2-l2v5` is the `avogadro`
    /// symbol on a Level 2 document), the Level 3 Version 1 text adds `avogadro`, and the Level 3
    /// Version 2 text adds `rateOf`. A document whose level does not resolve keeps the full set.
    pub(crate) fn apply_rule_10205(&self, issues: &mut Vec<SbmlIssue>) {
        let children_of_interest = self
            .xml_element()
            .recursive_child_elements_filtered(|child| {
                child.tag_name() == "csymbol" && child.has_attribute("definitionURL")
            });

        // The permitted set is the core list for every document, and the package rows of
        // `MATHML_PACKAGE_DEFINITION_URLS` for the packages the document declares. It is built at
        // most once per formula, and only when a value is not one of the core symbols, so a
        // document that uses no package symbol never pays for it.
        let mut permitted: Option<Vec<&'static str>> = None;
        let core_urls = core_definition_urls(self.xml_element());
        for child in children_of_interest {
            // Unwrap is safe, because we only consider children where the attribute is set.
            let value = child.get_attribute("definitionURL").unwrap();
            if core_urls.contains(&value.as_str()) {
                continue;
            }
            let permitted = permitted.get_or_insert_with(|| {
                let mut permitted = core_urls.to_vec();
                for extension in MATHML_PACKAGE_DEFINITION_URLS {
                    // A package extends the rule only for the documents that declare it, which is
                    // the specification's own condition ("the package must define
                    // required='true' on the SBML container element"). The declaration is read
                    // exactly as `Sbml::declared_package_prefix` reads it, so a package declared
                    // under another prefix, or in another published version, is found just the
                    // same; the extension is keyed by the package, so the package's own module
                    // (`crate::distrib`) and this table cannot disagree about which symbols it adds.
                    let Some(document) = Sbml::try_for_child_element(self.xml_element()) else {
                        continue;
                    };
                    if document.declared_package_prefix(extension.package).is_ok() {
                        permitted.extend_from_slice(extension.permitted);
                    }
                }
                permitted
            });
            if permitted.iter().any(|it| *it == value) {
                continue;
            }
            let message = format!(
                "Invalid definitionURL value found '{value}'. Permitted values are: {permitted:?}"
            );
            issues.push(SbmlIssue::new("10205", &child, message));
        }
    }
}

/// The `definitionURL` values the core rule `10205` permits at the level of `element`'s document:
/// the Level 2 texts name `time` and `delay` alone, the Level 3 Version 1 text adds `avogadro`,
/// and the Level 3 Version 2 text adds `rateOf`. A document whose level does not resolve keeps the
/// full set (the reports-less side of brief 3.4: an unreadable root has its own report, and the
/// formula checks do not invent a version for it).
fn core_definition_urls(element: &XmlElement) -> &'static [&'static str] {
    use crate::constants::version::{document_level_version, LevelVersion};
    const TIME: &str = "http://www.sbml.org/sbml/symbols/time";
    const DELAY: &str = "http://www.sbml.org/sbml/symbols/delay";
    const AVOGADRO: &str = "http://www.sbml.org/sbml/symbols/avogadro";
    match document_level_version(element) {
        Some(level_version) if level_version.level() == 2 => &[TIME, DELAY],
        Some(LevelVersion::L3V1) => &[TIME, DELAY, AVOGADRO],
        _ => crate::constants::element::MATHML_ALLOWED_DEFINITION_URLS,
    }
}

/// The elements that may carry a `definitionURL` at the level of `element`'s document: rule
/// `10204` states a wider set at Level 3 (and Level 2 Version 5) than at the earlier Level 2
/// versions, whose texts permit `csymbol` alone (Version 2) or `csymbol` and `semantics`
/// (Versions 3 and 4). A document whose level does not resolve keeps the widest set.
fn allowed_definition_url_elements(element: &XmlElement) -> &'static [&'static str] {
    use crate::constants::version::{document_level_version, LevelVersion};
    match document_level_version(element) {
        Some(LevelVersion::L2V1) | Some(LevelVersion::L2V2) => &["csymbol"],
        Some(LevelVersion::L2V3) | Some(LevelVersion::L2V4) => &["csymbol", "semantics"],
        _ => MATHML_ALLOWED_CHILDREN_BY_ATTR["definitionURL"],
    }
}

impl Math {
    // The package-extension sentence is data, not code: no package of the registry extends
    // this rule today (the registry's two extensions are rule 10202's permitted elements
    // and rule 10205's definition URLs), so the permitted set is the core one until a row
    // says otherwise.
    /// ### Rule 10206
    /// In the SBML subset of MathML 2.0, the MathML attribute **type** is only permitted on the
    /// **cn**
    /// construct. **No** other MathML elements may have a type attribute. An SBML package may allow
    /// the type attribute on other elements, and if so, the package must define **required="true"**
    /// on the SBML container element [**sbml**](crate::Sbml).
    pub(crate) fn apply_rule_10206(&self, issues: &mut Vec<SbmlIssue>) {
        let children_of_interest = self
            .xml_element()
            .recursive_child_elements_filtered(|child| child.has_attribute("type"));

        for child in children_of_interest {
            let name = child.tag_name();
            if !MATHML_ALLOWED_CHILDREN_BY_ATTR["type"].contains(&name.as_str()) {
                let message = format!(
                    "Attribute [type] found on element <{name}>, which is forbidden. \
                        Attribute [type] is only permitted on <cn>."
                );
                issues.push(SbmlIssue::new("10206", &child, message));
            }
        }
    }

    // The package-extension sentence is data, not code: no package of the registry extends
    // this rule today (the registry's two extensions are rule 10202's permitted elements
    // and rule 10205's definition URLs), so the permitted set is the core one until a row
    // says otherwise.
    /// ### Rule 10207
    /// The only permitted values for the attribute **type** on MathML cn elements are
    /// "**e-notation**", "**real**", "**integer**", and "**rational**". An SBML package may
    /// allow new values for the type attribute, and if so, the package must define
    /// **required="true"** on the SBML container element [**sbml**](crate::Sbml).
    ///
    /// The rule reads the attribute on the `cn` elements only: a `type` on any other element is
    /// the misplaced-attribute report of rule 10206, and the value on it is nothing this rule's
    /// text states (the suite's `10206-fail-01-08-sev2-l2v3` lists 10206 alone on a `type` carried
    /// by an `apply`).
    pub(crate) fn apply_rule_10207(&self, issues: &mut Vec<SbmlIssue>) {
        let children_of_interest = self
            .xml_element()
            .recursive_child_elements_filtered(|child| {
                child.tag_name() == "cn" && child.has_attribute("type")
            });

        for child in children_of_interest {
            let value = child.get_attribute("type").unwrap();

            if !MATHML_ALLOWED_TYPES.contains(&value.as_str()) {
                let message = format!(
                    "Invalid type value found '{value}'. Permitted values are: \
                    'e-notation', 'real', 'integer' and 'rational'"
                );
                issues.push(SbmlIssue::new("10207", &child, message));
            }
        }
    }

    // The package-extension sentence is data, not code: no package of the registry extends
    // this rule today (the registry's two extensions are rule 10202's permitted elements
    // and rule 10205's definition URLs), so the permitted set is the core one until a row
    // says otherwise.
    /// ### Rule 10208
    /// MathML **lambda** elements are only permitted as either the first element inside the
    /// **Math** element of a [**FunctionDefinition**](FunctionDefinition) object,
    /// or as the first element of a **semantics** element immediately inside the **Math** element
    /// of a [**FunctionDefinition**](FunctionDefinition) object. MathML **lambda**
    /// elements may not be used elsewhere in an SBML model. An SBML package may allow **lambda**
    /// elements on other elements, and if so, the package must define **required="true"** on the
    /// SBML container element [**sbml**](crate::Sbml).
    pub(crate) fn apply_rule_10208(&self, issues: &mut Vec<SbmlIssue>) {
        let children_of_interest = self
            .xml_element()
            .recursive_child_elements_filtered(|child| child.tag_name() == "lambda");

        for child in children_of_interest {
            // The parent must exist, because these are children of this math element.
            // Furthermore, we also assume that if the parent is `math`, then it must have
            // a parent, and if it is `semantics`, then its parent must have a parent as well.
            // This should be a reasonable assumption for any SBML document that is valid-enough
            // to get to this point.
            let parent = child.parent().unwrap();
            let parent_name = parent.tag_name();

            if parent_name == "math" {
                let grandparent = parent.parent().unwrap();
                Self::validate_lambda_placement(child, parent, grandparent, issues);
            } else if parent_name == "semantics" {
                let grandparent = parent.parent().unwrap();
                let top_parent = grandparent.parent().unwrap();
                Self::validate_lambda_placement(child, parent, top_parent, issues);
            } else {
                let message = format!(
                    "Invalid immediate parent of <lambda>. Only <math> and <semantics> are \
                        valid immediate parents. Actual parent: <{parent_name}>"
                );
                issues.push(SbmlIssue::new("10208", &child, message));
            }
        }
    }

    /// Checks if:
    ///  1. top-level parent of **lambda** is a [**FunctionDefinition**](FunctionDefinition).
    ///  2. **lambda** is the first child of its immediate parent
    fn validate_lambda_placement(
        child: XmlElement,
        parent: XmlElement,
        toplevel_parent: XmlElement,
        issues: &mut Vec<SbmlIssue>,
    ) {
        let toplevel_parent = toplevel_parent.tag_name();
        if toplevel_parent != "functionDefinition" {
            // the (great)grandparent of <lambda> must be <functionDefinition>
            let message = format!(
                "A <lambda> found in invalid scope of <{toplevel_parent}>. \
                The <lambda> can be located only within <functionDefinition> (in <math>)."
            );
            issues.push(SbmlIssue::new("10208", &child, message));
            return;
        }

        let is_first_child = parent
            .get_child_at(0)
            .map(|it| it.xml_element().element() == child.xml_element().element())
            .unwrap_or(false);

        if !is_first_child {
            // the <lambda> must be the first child inside <math> (or <semantics>)
            let message = "The <lambda> must be the first element within <math>.".to_string();
            issues.push(SbmlIssue::new("10208", &child, message));
        }
    }

    /// ### Rule 10214
    /// Outside a [FunctionDefinition] object, if a MathML **ci** element is the first element
    /// within a MathML apply element, then the **ci** element's value can only be chosen from
    /// the set of identifiers of [FunctionDefinition] objects defined in the enclosing
    /// SBML [Model] object.
    pub(crate) fn apply_rule_10214(&self, issues: &mut Vec<SbmlIssue>, index: &ModelIndex) {
        let parent_name = self.xml_element().parent().unwrap().tag_name();

        if parent_name != "functionDefinition" {
            let children_of_interest =
                self.xml_element()
                    .recursive_child_elements_filtered(|child| {
                        child.tag_name() == "apply" && {
                            child
                                .get_child_at(0)
                                .map(|it| it.tag_name() == "ci")
                                .unwrap_or(false)
                        }
                    });

            for child in children_of_interest {
                // This unwrap must succeed because we enforced that ci is the first child.
                let value = child.get_child_at(0).unwrap().interpreted_text();
                // A content that is not an SId is not the identifier of any function definition,
                // so it violates the rule as written; it is reported here rather than skipped,
                // since no other rule reports it.
                if SId::try_from(value.as_str())
                    .map(|id| !index.has_class(id.as_str(), ObjectClass::FunctionDefinition))
                    .unwrap_or(true)
                {
                    let value_id = value;
                    let message = format!(
                        "Function '{value_id}' not defined. \
                            Function referred by <ci> must be defined in <functionDefinition> object \
                            with relevant identifier (id)."
                    );
                    issues.push(SbmlIssue::new("10214", &child, message));
                }
            }
        }
    }

    /// ### Rule 10215
    /// Outside a [FunctionDefinition] object, if a MathML **ci** element is not the first element within
    /// a MathML **apply**, then the **ci** element's value may only be chosen from the following set of
    /// identifiers: the identifiers of [Species](crate::core::Species), [Compartment](crate::core::Compartment), [Parameter](crate::core::Parameter), [SpeciesReference](crate::core::SpeciesReference)
    /// and [Reaction](crate::core::Reaction) objects defined in the enclosing [Model] object; the identifiers of
    /// [LocalParameter](crate::core::LocalParameter) objects that are children of the [Reaction](crate::core::Reaction) in which the
    /// [FunctionDefinition] appears (if it appears inside the [Math] object of a [KineticLaw]),
    /// and any identifiers (in the SId namespace of the model) belonging to an
    /// object class defined by an SBML Level 3 package as having mathematical meaning.
    ///
    /// The last clause is the one the crate cannot spell out in the list above, because it depends on
    /// the packages a document declares. The classes it covers are data, one row per package in
    /// [`MATHEMATICAL_IDENTIFIER_EXTENSIONS`], and two of them exist today, both in the Qual package:
    /// the `id` of a `qualitativeSpecies` of the model, and the `id` of an `input` of the transition
    /// that contains the formula. The second one is scoped: the Qual specification's section on the
    /// Input class says "The `id` of the `Input` represents this value and can be used in the `math`
    /// element of a `FunctionTerm`", and that is the only place it is visible, exactly as a
    /// [LocalParameter](crate::core::LocalParameter) is visible only in its own reaction.
    pub(crate) fn apply_rule_10215(&self, issues: &mut Vec<SbmlIssue>, index: &ModelIndex) {
        let is_out_of_function_definition =
            FunctionDefinition::for_child_element(self.xml_element()).is_none();

        if !is_out_of_function_definition {
            return;
        }

        let model = Model::for_child_element(self.xml_element()).unwrap();
        // The package classes are read through their table on every formula, as they always were:
        // they are the identifiers the core classes of the index do not carry, and the table is
        // the one place that reads them.
        let package_identifiers = package_mathematical_identifiers(self.xml_element(), &model);

        // Every `ci` except the first child of an `apply` (the function a call names, which is
        // rule 10214's): an argument, but also a `ci` that is the whole formula or the content of
        // a `piece`, `otherwise`, `degree` or `logbase`, which the rule's "not the first element
        // within a MathML apply" covers as well.
        let ci_elements = self
            .xml_element()
            .recursive_child_elements_filtered(|child| child.tag_name() == "ci")
            .into_iter()
            .filter(|ci| {
                !ci.parent().is_some_and(|parent| {
                    parent.tag_name() == "apply"
                        && parent
                            .get_child_at(0)
                            .is_some_and(|first| first.xml_element() == ci.xml_element())
                })
            });

        for ci in ci_elements {
            let value = ci.interpreted_text();
            // A content that is not an SId (which Section 3.4.3 requires of `ci` content, with no
            // rule id of its own) is not one of the identifiers the rule permits either, so it is
            // reported under this id rather than skipped.
            let known = SId::try_from(value.as_str())
                .map(|id| {
                    index
                        .classes_of(id.as_str())
                        .is_some_and(|classes| classes.iter().copied().any(is_10215_class))
                        || package_identifiers.contains(&id)
                })
                .unwrap_or(false);
            if !known {
                let message =
                    format!("Invalid identifier value '{value}' in <ci>. Identifier not found.");
                issues.push(SbmlIssue::new("10215", &ci, message));
            }
        }
    }

    /// ### Rule 10216
    /// The id attribute value of a [LocalParameter](crate::core::LocalParameter) object defined within a [KineticLaw] object may only be
    /// used, in core, in MathML ci elements within the math element of that same [KineticLaw]; in other
    /// words, the identifier of the [LocalParameter](crate::core::LocalParameter) object is not visible to other parts of the model outside
    /// of that [Reaction](crate::core::Reaction) instance. In package constructs, the **id** attribute value of a [LocalParameter](crate::core::LocalParameter) object
    /// may only be used in MathML ci elements or as the target of an SIdRef attribute if that package
    /// construct is a child of the parent [Reaction](crate::core::Reaction).
    pub(crate) fn apply_rule_10216(&self, issues: &mut Vec<SbmlIssue>, index: &ModelIndex) {
        // The scope of the formula: the local parameters of the kinetic law it is inside, which
        // the index does not carry because the scope is per law and the law is the formula's own.
        let scoped_local_param_ids = match KineticLaw::for_child_element(self.xml_element()) {
            Some(k) => k.local_parameter_identifiers(),
            None => Vec::new(),
        };

        // A `bvar` child that is not an SId is skipped: no rule of the specification
        // states the syntax of `bvar` content, so this check does not invent one.
        let b_variables = self
            .xml_element()
            .recursive_child_elements()
            .into_iter()
            .filter(|child| child.tag_name() == "bvar")
            .filter_map(|bvar| bvar.get_child_at(0).map(|it| it.interpreted_text()))
            .filter_map(|it| SId::try_from(it).ok())
            .collect::<Vec<SId>>();

        let ci_elements = self
            .xml_element()
            .recursive_child_elements_filtered(|child| child.tag_name() == "ci");

        for ci in ci_elements {
            let value = ci.interpreted_text();
            // A content that is not an SId is skipped: no rule of the specification
            // states the syntax of `ci` content (10214 and 10215 constrain the
            // choice among identifiers), so this check does not invent one.
            let Ok(value_id) = SId::try_from(value) else {
                continue;
            };
            // The index answers for the whole model what the check used to collect from every
            // reaction of it: an identifier of the model that is a local parameter. An identifier
            // can carry objects of more than one class - a species reference of the model and a
            // local parameter of one of its kinetic laws may share it - and the reach of the check
            // is that *an* object of the class carries the identifier, which is what the local
            // parameter list it read before answered. A formula whose own kinetic law carries it
            // names it in scope; one outside every kinetic law has no scope to carry it in.
            if !b_variables.contains(&value_id)
                && index.has_class(value_id.as_str(), ObjectClass::LocalParameter)
                && !scoped_local_param_ids.contains(&value_id)
            {
                let message = format!("A <localParameter> identifier '{value_id}' found out of scope of its <KineticLaw>");
                issues.push(SbmlIssue::new("10216", &ci, message));
            }
        }
    }

    /// ### Rule 10218
    /// A MathML operator must be supplied the number of arguments appropriate for that operator.
    pub(crate) fn apply_rule_10218(&self, issues: &mut Vec<SbmlIssue>) {
        let apply_elements = self
            .xml_element()
            .recursive_child_elements_filtered(|child| child.tag_name() == "apply");

        for apply in apply_elements {
            let children = apply.child_elements();
            if children.is_empty() {
                // An `<apply>` with no child supplies no operator at all, which is the one count
                // no operator accepts, so it is reported here - otherwise a formula such as
                // `<math><apply/></math>` would pass every rule of the crate. The exception is
                // an empty `<apply/>` that is the whole body of a `<lambda>`: rule 20305 reports
                // that function definition (its body is neither Boolean nor numeric), and the
                // suite's documents of that shape - the only ones of the corpus with an empty
                // `<apply/>` - list 20305 alone, so the same fault is not reported twice.
                let is_lambda_body = apply
                    .parent()
                    .is_some_and(|parent| parent.tag_name() == "lambda");
                if !is_lambda_body {
                    let message = "No operator specified in <apply>.".to_string();
                    issues.push(SbmlIssue::new("10218", &apply, message));
                }
                continue;
            }
            let operator = children[0].tag_name();
            // The delay csymbol: the Level 2 text states its form - "the delay function has the
            // form delay(x, d), taking two arguments" (the built-in symbols section, stated
            // identically from Version 2 on) - and an apply headed by it is an operator
            // application like any other, so a wrong argument count is this rule's subject. The
            // check reads the written definitionURL; a malformed or absent one is another rule's
            // shape and stays silent (brief 3.4).
            let delay_arity = operator.as_str() == "csymbol"
                && children[0]
                    .get_attribute("definitionURL")
                    .is_some_and(|url| url.trim() == DELAY_SYMBOL_URL);
            // The `<logbase>` of a `<log>` is a qualifier that names the base of the logarithm, not
            // an argument of it.
            let arg_count = children[1..]
                .iter()
                .filter(|child| !(operator == "log" && child.tag_name() == "logbase"))
                .count();

            if delay_arity {
                if arg_count != 2 {
                    let message = format!(
                        "Invalid number ({arg_count}) of arguments for the delay operator. The \
                         delay function has the form delay(x, d) and takes two arguments."
                    );
                    issues.push(SbmlIssue::new("10218", &apply, message));
                }
                continue;
            }
            if MATHML_UNARY_OPERATORS.contains(&operator.as_str()) {
                // <minus> is allowed to have 1 OR 2 arguments
                if operator == "minus" && arg_count != 1 && arg_count != 2 {
                    let message = format!(
                        "Invalid number ({arg_count}) of arguments for operator <minus>. \
                                The operator <minus> can take either 1 or 2 arguments."
                    );
                    issues.push(SbmlIssue::new("10218", &apply, message));
                } else if operator != "minus" && arg_count != 1 {
                    let message = format!(
                        "Invalid number ({arg_count}) of arguments for unary operator <{operator}>"
                    );
                    issues.push(SbmlIssue::new("10218", &apply, message));
                }
            } else if MATHML_BINARY_OPERATORS.contains(&operator.as_str()) {
                // root is allowed to have 1 OR 2 arguments
                if operator == "root" && arg_count != 1 && arg_count != 2 {
                    let message = format!(
                        "Invalid number ({arg_count}) of arguments for operator <root>. \
                                The operator <root> can take either 1 or 2 arguments."
                    );
                    issues.push(SbmlIssue::new("10218", &apply, message));
                } else if operator != "root" && arg_count != 2 {
                    let message = format!("Invalid number ({arg_count}) of arguments for binary operator <{operator}>.");
                    issues.push(SbmlIssue::new("10218", &apply, message));
                }
            }
        }

        let piecewise_elements = self
            .xml_element()
            .recursive_child_elements_filtered(|child| child.tag_name() == "piecewise");

        for e in piecewise_elements {
            // Explicitly handle the piecewise operator that is technically n-ary, but must
            // have at least one child.
            let children = e.child_elements();
            if children.is_empty() {
                let message = format!(
                    "Invalid number ({}) of arguments for the operator <piecewise>. \
                        The operator <piecewise> must contain at least one <piece> or <otherwise> element.",
                    children.len()
                );
                issues.push(SbmlIssue::new("10218", &e, message));
                continue;
            }

            // A `<piece>` supplies exactly two arguments: the condition and the value. The suite
            // reports a malformed piece once per `<piecewise>` - 10218-fail-02-10 holds two
            // malformed pieces and its expectation file lists a single 10218 - so the first
            // malformed piece of a piecewise is the one reported, and the reading the suite's
            // documents support. libSBML goes further and reports an argument-count violation at
            // most once per document; that multiplicity is libSBML's own and is not reproduced
            // here, but no suite document reaches it.
            if let Some(bad) = children
                .iter()
                .find(|child| child.tag_name() == "piece" && child.child_elements().len() != 2)
            {
                let arg_count = bad.child_elements().len();
                let message = format!(
                    "Invalid number ({arg_count}) of arguments for the operator <piece>. \
                        The operator <piece> must contain exactly two elements, the condition \
                        and the value."
                );
                issues.push(SbmlIssue::new("10218", bad, message));
            }
        }
    }

    /// ### Rule 10219
    /// The number of arguments used in a call to a function defined by a [FunctionDefinition] object must
    /// equal the number of arguments accepted by that function, if defined. In other words, it must equal
    /// the number of MathML **bvar** elements inside the **lambda** element of the function definition, if
    /// present.
    pub(crate) fn apply_rule_10219(&self, issues: &mut Vec<SbmlIssue>) {
        let model = Model::for_child_element(self.xml_element()).unwrap();

        let apply_elements = self
            .xml_element()
            .recursive_child_elements_filtered(|child| child.tag_name() == "apply");
        // Collected once for the formula: every `apply` below asks the same set.
        let func_identifiers = model.function_definition_identifiers();

        for apply in apply_elements {
            let children = apply.child_elements();
            let Some(function_call) = children.first() else {
                continue;
            };

            if function_call.tag_name() != "ci" {
                continue;
            }

            let arg_count = children.len() - 1;
            let id = function_call.interpreted_text();
            // A content that is not an SId is skipped: no rule of the specification
            // states the syntax of `ci` content (10214 and 10215 constrain the
            // choice among identifiers), so this check does not invent one.
            let Ok(id) = SId::try_from(id) else {
                continue;
            };

            if func_identifiers.contains(&id) {
                // Only check argument count if the function is actually declared.
                if let Some(expected_args) = model.function_definition_arguments(id.as_str()) {
                    if arg_count != expected_args {
                        let message = format!(
                            "Invalid number of arguments ({arg_count}) provided for function '{id}'. \
                                The function '{id}' takes {expected_args} arguments."
                        );
                        issues.push(SbmlIssue::new("10219", function_call, message));
                    }
                }
            }
        }
    }

    // The package-extension sentence is data, not code: no package of the registry extends
    // this rule today (the registry's two extensions are rule 10202's permitted elements
    // and rule 10205's definition URLs), so the permitted set is the core one until a row
    // says otherwise.
    /// ### Rule 10220
    /// The SBML attribute **units** may only be added to MathML **cn** elements; no other MathML elements
    /// are permitted to have the **units** attribute. An SBML package may allow the **units** attribute
    /// on other elements, and if so, the package must define **required="true"** on the SBML container
    /// element [**sbml**](crate::Sbml).
    pub(crate) fn apply_rule_10220(&self, issues: &mut Vec<SbmlIssue>) {
        let children_of_interest = self
            .xml_element()
            .recursive_child_elements_filtered(|child| child.has_attribute("units"));

        for child in children_of_interest {
            let name = child.tag_name();

            if !MATHML_ALLOWED_CHILDREN_BY_ATTR["units"].contains(&name.as_str()) {
                let message = format!(
                    "Attribute [units] found on element <{name}>, which is forbidden. \
                        Attribute [units] is only permitted on <cn>."
                );
                issues.push(SbmlIssue::new("10220", &child, message));
            }
        }
    }

    /// ### Rule 10221
    /// The value of the SBML attribute units on a MathML cn element must be chosen from either the
    /// set of identifiers of UnitDefinition objects in the model, or the set of base units defined by SBML.
    pub(crate) fn apply_rule_10221(&self, issues: &mut Vec<SbmlIssue>) {
        let unit_identifiers = Model::for_child_element(self.xml_element())
            .unwrap()
            .unit_definition_identifiers();
        let cn_elements = self
            .xml_element()
            .recursive_child_elements_filtered(|child| {
                child.tag_name() == "cn" && child.has_attribute("units")
            });

        for cn in cn_elements {
            // We can unwrap because we selected only elements where `units` attribute is set.
            let value = cn.get_attribute("units").unwrap();
            // A content that is not an SId is skipped: no rule of the specification
            // states the syntax of `ci` content (10214 and 10215 constrain the
            // choice among identifiers), so this check does not invent one.
            let Ok(value_id) = SId::try_from(value) else {
                continue;
            };

            if !unit_identifiers.contains(&value_id)
                && BaseUnit::from_str(value_id.as_str()).is_err()
            {
                let message = format!(
                    "Invalid unit identifier '{value_id}' found. \
                        Only identifiers of <unitDefinition> objects and base units can be used in <cn>."
                );
                issues.push(SbmlIssue::new("10221", &cn, message));
            }
        }
    }

    /// ### Rule 10223
    /// The single argument for the *rateOf* **csymbol** function must be a **ci** element.
    pub(crate) fn apply_rule_10223(&self, issues: &mut Vec<SbmlIssue>) {
        let children_of_interest = self
            .xml_element()
            .recursive_child_elements_filtered(|child| {
                child.tag_name() == "apply" && {
                    if let Some(first_child) = child.get_child_at(0) {
                        first_child
                            .get_attribute("definitionURL")
                            .is_some_and(|url| url == RATE_OF_DEFINITION_URL)
                    } else {
                        false
                    }
                }
            });

        for child in children_of_interest {
            let apply_children = child.child_elements();

            if apply_children.len() != 2 {
                let message = format!(
                    "Invalid number ({}) of arguments provided for rateOf <csymbol>. \
                         The call of rateOf <csymbol> must have precisely one argument.",
                    apply_children.len() - 1
                );
                issues.push(SbmlIssue::new("10223", &child, message));
            } else {
                // This unwrap is ok because we only selected elements with at least one child.
                let argument_name = apply_children.last().unwrap().tag_name();

                if argument_name != "ci" {
                    let message = format!(
                        "Invalid argument <{argument_name}> provided for <csymbol>.\
                             The rateOf <csymbol> must have <ci> as its only argument."
                    );
                    issues.push(SbmlIssue::new("10223", &child, message));
                }
            }
        }
    }

    /// ### Rule 10224
    /// The target of a *rateOf* **csymbol** function must not appear as the *variable* of an
    /// [AssignmentRule](crate::core::rule::AssignmentRule), nor may its value be determined by an
    /// [AlgebraicRule](crate::core::rule::AlgebraicRule).
    pub(crate) fn apply_rule_10224(&self, issues: &mut Vec<SbmlIssue>, index: &ModelIndex) {
        for ci in self.rate_of_targets() {
            let value = ci.interpreted_text();
            // A content that is not an SId is skipped: no rule of the specification
            // states the syntax of `ci` content (10214 and 10215 constrain the
            // choice among identifiers), so this check does not invent one.
            let Ok(value_id) = SId::try_from(value) else {
                continue;
            };
            let is_target_constant = index.is_rateof_target_constant(value_id.as_str());

            if index.contains_assignment_rule_variable(value_id.as_str()) {
                let message = format!(
                    "The value of target ('{value_id}') of rateOf <csymbol> \
                found as a variable of <assignmentRule>."
                );
                issues.push(SbmlIssue::new("10224", &ci, message));
            } else if !is_target_constant
                && index.contains_algebraic_rule_ci_variable(value_id.as_str())
            {
                let message = format!(
                    "The value of target ('{value_id}') of rateOf <csymbol> \
                determined by an <algebraicRule>."
                );
                issues.push(SbmlIssue::new("10224", &ci, message));
            }
        }
    }

    /// ### Rule 10225
    /// If the target of a *rateOf* **csymbol** function is a [Species](crate::core::species::Species) with a
    /// *hasOnlySubstanceUnits* value of *"false"*, the **compartment** of that [Species](crate::core::species::Species)
    /// must not appear as the *variable* of an [AssignmentRule](crate::core::rule::AssignmentRule),
    /// nor may its *size* be determined by an [AlgebraicRule](crate::core::rule::AlgebraicRule).
    pub(crate) fn apply_rule_10225(&self, issues: &mut Vec<SbmlIssue>, index: &ModelIndex) {
        for ci in self.rate_of_targets() {
            let value = ci.interpreted_text();

            let Some(species) = index.species_by_id(value.as_str()) else {
                continue;
            };

            // The species and the compartment are other objects than the one the walk guards, so
            // an attribute of theirs may be missing or malformed. The type check reports that, and
            // this rule has nothing to compare.
            if species.has_only_substance_units != Some(false) {
                continue;
            }
            let Some(compartment_id) = &species.compartment else {
                continue;
            };
            let Some(constant) = index.compartment_constant(compartment_id) else {
                continue;
            };

            if index.contains_assignment_rule_variable(compartment_id) {
                let message = format!("The <compartment> with id '{compartment_id}' found as the [variable] of an <assignmentRule>.");
                issues.push(SbmlIssue::new("10225", &ci, message));
            } else if constant == Some(false)
                && index.contains_algebraic_rule_ci_variable(compartment_id)
            {
                let message = format!("The <compartment>'s size with id '{compartment_id}' is possible to determine by an <algebraicRule>.");
                issues.push(SbmlIssue::new("10225", &ci, message));
            }
        }
    }

    /// The `<ci>` target of every well-formed `rateOf` call in this formula: an `<apply>` whose
    /// first child is the csymbol of [`RATE_OF_DEFINITION_URL`] and whose second child is the
    /// `<ci>` the symbol takes.
    ///
    /// Rules 10224 and 10225 read the same calls, so the shape they accept is stated once here.
    /// An `<apply>` that is not a call of this shape is rule 10223's to report.
    fn rate_of_targets(&self) -> Vec<XmlElement> {
        let applies = self
            .xml_element()
            .recursive_child_elements_filtered(|child| {
                child.tag_name() == "apply" && {
                    let children = child.child_elements();
                    if children.len() < 2 {
                        false
                    } else {
                        let is_rate_of = children[0]
                            .get_attribute("definitionURL")
                            .is_some_and(|url| url == RATE_OF_DEFINITION_URL);
                        is_rate_of && children[1].tag_name() == "ci"
                    }
                }
            });
        // The second child of a filtered `<apply>` is the `<ci>` the symbol takes; the filter
        // guarantees it exists, and `nth` answers the question without indexing.
        applies
            .into_iter()
            .filter_map(|apply| apply.child_elements().into_iter().nth(1))
            .collect()
    }

    /// ### Rule 10222
    /// The value of a `ci` element may not be the identifier of a [Compartment](crate::core::Compartment)
    /// with a `spatialDimensions` value of 0. The rule is stated by Level 2 Version 5 alone - the
    /// Version 5 text, its single suite document - and the check is silent at every other level and
    /// version.
    ///
    /// A zero-dimensional compartment has no size (the family of rules 20501 and 20502 states as
    /// much), so a formula that names one as a quantity has nothing to name. The check walks every
    /// `ci` of the formula - the object walk reaches every `<math>` element as somebody's child, so
    /// every formula the walk validates is covered (the rules, the kinetic laws, the event
    /// formulas, the constraint and the initial assignment; the `stoichiometryMath` of the content
    /// model carries no typed class in this crate and the walk does not reach it) - and compares
    /// its value (whitespace removed, as every reading of a `ci` here does) with the written
    /// `spatialDimensions` of the model's compartments, through the set the model index computes
    /// once per model (shared with rule 20806). A `ci` inside a kinetic law that names one of the
    /// law's local parameters names the parameter, which shadows the compartment of the same
    /// identifier, and stays silent. A `ci` the model cannot place, or a compartment whose value
    /// the type check reports, states nothing and stays silent (brief 3.4).
    ///
    /// The formula of a [FunctionDefinition] states no reference
    /// of its own and stays out: inside a lambda every `ci` is either a `bvar` of the lambda - a
    /// name the lambda binds, not a reference (the oracle experiment of W9.2: a `bvar` named like
    /// a zero-dimensional compartment reports nothing) - or a reference the rules of the lambda own
    /// (20304 for the arguments, 20302 for the call positions, 20303 for the definition's own
    /// identifier), and a reference to a model entity there is already reported by one of them
    /// (brief 3.5: the reference implementation reports 20304 alone on such a document). The
    /// report sits on the `ci`, one per violating `ci`.
    pub(crate) fn apply_rule_10222(&self, issues: &mut Vec<SbmlIssue>) {
        use crate::constants::version::{document_level_version, LevelVersion};
        let Some(version) = document_level_version(self.xml_element()) else {
            return;
        };
        if version != LevelVersion::L2V5 {
            return;
        }
        let xml_element = self.xml_element();
        if xml_element
            .parent()
            .is_some_and(|parent| parent.tag_name() == "functionDefinition")
        {
            return;
        }
        if crate::core::Model::for_child_element(xml_element).is_none() {
            return;
        }
        let zero = crate::validation::with_model_index_of(xml_element, |index| {
            index.zero_dimensional_compartments().clone()
        });
        if zero.is_empty() {
            return;
        }
        // The local parameters of the kinetic law the formula is inside shadow the model's
        // identifiers, as rule 10216 reads the same scope.
        let locals: Vec<String> = KineticLaw::for_child_element(xml_element)
            .map(|law| {
                law.local_parameter_identifiers()
                    .into_iter()
                    .map(|id| id.as_str().to_string())
                    .collect()
            })
            .unwrap_or_default();
        for element in xml_element.recursive_child_elements() {
            if element.tag_name() != "ci" {
                continue;
            }
            let name = element.interpreted_text();
            if zero.contains(&name) && !locals.contains(&name) {
                let message = format!(
                    "The <ci> ('{name}') names a <compartment> with a spatialDimensions of 0: a \
                     formula may not use a compartment with no dimensions as a quantity."
                );
                issues.push(SbmlIssue::new("10222", &element, &message));
            }
        }
    }

    /// ### Rule 10311
    /// The SBML *units* attribute on MathML **cn** elements must always conform to the syntax of the
    /// SBML data type **UnitSId**. Full description of the rule [here](crate::core::validation::apply_rule_10311).
    pub(crate) fn apply_rule_10311(&self, issues: &mut Vec<SbmlIssue>) {
        let cn_elements = self
            .xml_element()
            .recursive_child_elements_filtered(|child| {
                child.tag_name() == "cn" && child.has_attribute("units")
            });

        for cn in cn_elements {
            let value = cn.get_attribute("units");

            if !matches_unit_sid_pattern(value.as_deref()) {
                // The filter above selected `<cn>` elements that have the attribute, so the
                // value is present and the report can name it.
                let message = format!(
                    "The [units] value ('{0}') does not conform to the syntax of UnitSId data type.",
                    value.unwrap()
                );
                issues.push(SbmlIssue::new("10311", self.xml_element(), message))
            }
        }
    }

    /// ### Rule 10313
    /// The *units* attribute on MathML **ci** elements must be the identifier of a
    /// [UnitDefinition](crate::core::unit_definition::UnitDefinition) in the [Model], or the
    /// identifier of a predefined unit in SBML. Full description of the rule [here](apply_rule_10313);
    pub(crate) fn apply_rule_10313(&self, issues: &mut Vec<SbmlIssue>) {
        let ci_elements = self
            .xml_element()
            .recursive_child_elements_filtered(|child| {
                child.tag_name() == "ci" && child.has_attribute("units")
            });

        for ci in ci_elements {
            // A content that is not an SId is skipped: no rule of the specification
            // states the syntax of `ci` content (10214 and 10215 constrain the
            // choice among identifiers), so this check does not invent one.
            let value = ci
                .get_attribute("units")
                .and_then(|it| SId::try_from(it).ok());
            apply_rule_10313(ci.tag_name().as_str(), value, self.xml_element(), issues);
        }
    }
}

/// Whether `class` is one of the classes a `ci` outside a [FunctionDefinition] may name under rule
/// 10215: the identifiers of Species, Compartment, Parameter, SpeciesReference and Reaction objects
/// of the enclosing model, and of LocalParameter objects of the model.
///
/// A `<modifierSpeciesReference>` is a class of its own and is *not* in the set: the rule names
/// `SpeciesReference` objects, and the identifier lists the check read before the index carried the
/// reactants' and the products' references only, so a modifier's identifier was not one the rule
/// admitted and still is not.
fn is_10215_class(class: ObjectClass) -> bool {
    matches!(
        class,
        ObjectClass::Species
            | ObjectClass::Compartment
            | ObjectClass::Parameter
            | ObjectClass::SpeciesReference
            | ObjectClass::Reaction
            | ObjectClass::LocalParameter
    )
}

/// The identifiers that the packages a document declares contribute to rule 10215.
///
/// The rows are [`MATHEMATICAL_IDENTIFIER_EXTENSIONS`]; this function is the one place that reads
/// them, so a package that gains a class with mathematical meaning is a row and nothing else.
/// Every identifier is read by its expanded name and a value that does not parse is skipped rather
/// than unwrapped: the malformed attribute is reported by the rule that states the attribute, and
/// a parent rule of the formula must not panic on it.
///
/// The Level 3 Version 2 texts of rules `20801`, `20901`, `20902` and `21211` widen their
/// permitted targets by the same clause, and they read the table through this function too (see
/// `crate::core::validation::reference_rules`); `math` is the element the local scope is resolved
/// from, and an element that has no transition ancestor contributes no scoped identifier.
pub(crate) fn package_mathematical_identifiers(math: &XmlElement, model: &Model) -> Vec<SId> {
    let mut identifiers = Vec::new();
    for row in MATHEMATICAL_IDENTIFIER_EXTENSIONS {
        let prefix = row.package.0;
        for (container, item) in row.model_scope {
            for list in package_children(model.xml_element(), prefix, container) {
                identifiers.extend(package_item_identifiers(&list, prefix, item));
            }
        }
        if let Some((owner, container, item)) = row.local_scope {
            let scope = math.ancestor_matching(owner, |url| {
                crate::constants::namespaces::is_package_namespace_of(url, prefix)
            });
            if let Some(scope) = scope {
                for list in package_children(&scope, prefix, container) {
                    identifiers.extend(package_item_identifiers(&list, prefix, item));
                }
            }
        }
    }
    identifiers
}

/// The children of `element` that have the given local name in a published namespace of `prefix`.
fn package_children(element: &XmlElement, prefix: &str, local_name: &str) -> Vec<XmlElement> {
    element.child_elements_filtered(|child| {
        child.tag_name() == local_name
            && crate::constants::namespaces::is_package_namespace_of(
                child.namespace_url().as_str(),
                prefix,
            )
    })
}

/// The `id` of every item of `list` that is a `local_name` of the package `prefix`.
fn package_item_identifiers(list: &XmlElement, prefix: &str, local_name: &str) -> Vec<SId> {
    package_children(list, prefix, local_name)
        .iter()
        .filter_map(|item| package_id_attribute(item, prefix))
        .collect()
}

/// The `id` attribute of a package element, read by expanded name, or `None` when it is absent or is
/// not an `SId`.
fn package_id_attribute(element: &XmlElement, prefix: &str) -> Option<SId> {
    element.attributes().iter().find_map(|(attribute, value)| {
        (attribute.local_name_str() == "id"
            && attribute.namespace().is_some_and(|namespace| {
                crate::constants::namespaces::is_package_namespace_of(namespace.uri(), prefix)
            }))
        .then(|| SId::try_from(value.as_str().trim()).ok())
        .flatten()
    })
}

#[cfg(test)]
mod tests {

    use super::{package_mathematical_identifiers, MATHEMATICAL_IDENTIFIER_EXTENSIONS};
    use crate::math::Math;
    use crate::xml::{Document, OptionalXmlChild, SbmlObject, XmlElement, XmlWrapper};
    use crate::{Sbml, SbmlIssue};

    /// The Distributions examples of the specification repository, in `test-inputs/distrib/`.
    ///
    /// They are copied verbatim; `test-inputs/README.md` records the source path and the SHA-256 of
    /// each one.
    const DISTRIB_EXAMPLES: [&str; 4] = [
        "confidence-intervals.xml",
        "example_mh_mech.xml",
        "pkpd.xml",
        "user-defined.xml",
    ];

    const DISTRIB: &str = "http://www.sbml.org/sbml/level3/version1/distrib/version1";
    const CORE_L3V1: &str = "http://www.sbml.org/sbml/level3/version1/core";

    /// The issues of a document.
    fn issues_of(document: &str) -> Vec<SbmlIssue> {
        Sbml::read_str(document)
            .expect("the test document is well-formed XML")
            .validate()
            .expect("validation cannot be cancelled")
    }

    /// The `definitionURL` value the tests use: the Distributions symbol rule 10205 is extended with.
    const NORMAL: &str = "http://www.sbml.org/sbml/symbols/distrib/normal";

    /// A Level 3 Version 1 document whose root declares `declarations` and whose model carries one
    /// `<csymbol>` with the given `definitionURL`.
    fn document_with_csymbol(declarations: &str, definition_url: &str) -> String {
        format!(
            r#"<sbml xmlns="{CORE_L3V1}" level="3" version="1" {declarations}>
                 <model id="m">
                   <listOfParameters><parameter id="V" constant="true"/></listOfParameters>
                   <listOfInitialAssignments>
                     <initialAssignment symbol="V">
                       <math xmlns="http://www.w3.org/1998/Math/MathML">
                         <apply>
                           <csymbol encoding="text" definitionURL="{definition_url}">normal</csymbol>
                           <ci>V</ci>
                         </apply>
                       </math>
                     </initialAssignment>
                   </listOfInitialAssignments>
                 </model>
               </sbml>"#
        )
    }

    /// ### Rule 10205, and rule `distrib-10205` of the Distributions package
    ///
    /// The specification examples are valid documents, and three of the four release-generation
    /// examples use a `csymbol` whose `definitionURL` is one of the twelve values the Distributions
    /// package adds to the permitted set. They are copied into `test-inputs/distrib/` so that this
    /// stays pinned: a rule that admits only the four core symbols reports five false-positive Errors
    /// over these documents (`pkpd.xml` 3, `example_mh_mech.xml` 1, `user-defined.xml` 1).
    ///
    /// The assertion is that the report of each document is empty. The package is typed
    /// (`crate::distrib`), so the documents earn neither a false positive from the math rule nor the
    /// `unmodelled-package` lint, and the package's own rules find nothing in a document the
    /// specification ships as valid.
    #[test]
    fn the_distrib_examples_validate_without_a_false_positive() {
        for name in DISTRIB_EXAMPLES {
            let path = format!("test-inputs/distrib/{name}");
            let document = Sbml::read_path(&path)
                .unwrap_or_else(|it| panic!("{path} must be a readable document: {it}"));
            let issues = document.validate().expect("validation cannot be cancelled");

            let reported = issues
                .iter()
                .map(|it| it.rule().to_string())
                .collect::<Vec<_>>();
            assert!(
                reported.is_empty(),
                "{name} is a valid Distributions document and should report nothing: {reported:?} \
                 ({:?})",
                issues.iter().map(|it| it.message()).collect::<Vec<_>>()
            );
        }
    }

    /// ### Rule 10205
    /// A `definitionURL` that neither the core nor a declared package permits is reported, and the
    /// message lists what the document would have permitted.
    #[test]
    fn an_unpermitted_definition_url_is_reported() {
        let document = document_with_csymbol("", "http://example.org/a-symbol");
        let issues = issues_of(&document);
        assert_eq!(
            issues.iter().filter(|it| it.rule() == "10205").count(),
            1,
            "{:?}",
            issues.iter().map(|it| it.rule()).collect::<Vec<_>>()
        );
    }

    /// ### Rule 10205
    /// The Distributions symbols are permitted only for a document that declares the package: the
    /// core rule's permitted set is closed, and the extension is the package's.
    #[test]
    fn a_package_symbol_is_reported_when_the_package_is_not_declared() {
        // No declaration at all.
        let document = document_with_csymbol("", NORMAL);
        assert!(issues_of(&document).iter().any(|it| it.rule() == "10205"));

        // The namespace is declared, but without the `<prefix>:required` attribute that makes it a
        // package declaration (`Sbml::declared_package_prefix` is what reads it, and the
        // specification's own sentence for the extension asks for `required="true"`).
        let document = document_with_csymbol(&format!(r#"xmlns:distrib="{DISTRIB}""#), NORMAL);
        let issues = issues_of(&document);
        let report = issues
            .iter()
            .find(|it| it.rule() == "10205")
            .expect("a declaration without `required` does not extend the rule");
        // The message names the value that failed and the set the document would have permitted,
        // which is the core set alone here.
        assert!(report.message().contains(NORMAL), "{}", report.message());
        assert!(
            !report.message().contains("distrib/uniform"),
            "{}",
            report.message()
        );
    }

    /// ### Rule 10205
    /// A declared Distributions package extends the permitted set, and a declaration that says the
    /// package is optional extends it as well: `required="false"` says a consumer may ignore the
    /// package, not that its symbols are unknown.
    #[test]
    fn a_declared_package_extends_the_permitted_set() {
        for required in ["true", "false"] {
            let document = document_with_csymbol(
                &format!(r#"xmlns:distrib="{DISTRIB}" distrib:required="{required}""#),
                NORMAL,
            );
            let issues = issues_of(&document);
            assert!(
                !issues.iter().any(|it| it.rule() == "10205"),
                "required=\"{required}\" ({:?})",
                issues.iter().map(|it| it.rule()).collect::<Vec<_>>()
            );
        }
    }

    /// ### Rule 10205
    /// The report of a value nobody permits lists the package's values when the document declares
    /// the package, so a reader can see what would have been accepted instead.
    #[test]
    fn the_report_lists_the_extended_set_of_a_declared_package() {
        let document = document_with_csymbol(
            &format!(r#"xmlns:distrib="{DISTRIB}" distrib:required="true""#),
            "http://example.org/a-symbol",
        );
        let issues = issues_of(&document);
        let report = issues
            .iter()
            .find(|it| it.rule() == "10205")
            .expect("the value is not permitted by the core or by the package");
        assert!(
            report.message().contains("distrib/uniform"),
            "{}",
            report.message()
        );
        assert!(
            report
                .message()
                .contains("http://www.sbml.org/sbml/symbols/time"),
            "the core symbols stay in the list: {}",
            report.message()
        );
    }

    /// The namespace of the Arrays package, as the specification's example declares it.
    const ARRAYS: &str = "http://www.sbml.org/sbml/level3/version1/arrays/version1";

    /// A Level 3 Version 1 document whose root declares `declarations` and whose model carries one
    /// `math` element holding `expression`.
    ///
    /// The document names a parameter `V` and assigns its initial value, so the formula is one the
    /// core rules of a document read; what the tests assert about is the element names inside it.
    fn document_with_math(declarations: &str, expression: &str) -> String {
        format!(
            r#"<sbml xmlns="{CORE_L3V1}" level="3" version="1" {declarations}>
                 <model id="m">
                   <listOfParameters><parameter id="V" constant="true"/></listOfParameters>
                   <listOfInitialAssignments>
                     <initialAssignment symbol="V">
                       <math xmlns="http://www.w3.org/1998/Math/MathML">
                         {expression}
                       </math>
                     </initialAssignment>
                   </listOfInitialAssignments>
                 </model>
               </sbml>"#
        )
    }

    /// The `10202` reports of a document, in report order.
    fn math_element_reports(document: &str) -> Vec<String> {
        issues_of(document)
            .into_iter()
            .filter(|it| it.rule() == "10202")
            .map(|it| it.message().to_string())
            .collect()
    }

    /// ### Rule 10202, and rule `arrays-10205` of the Arrays package
    ///
    /// The specification's own Arrays example is a valid document, and its `math` elements contain
    /// `<selector/>`: core rule 10202 does not permit that element on its own, and the package's rule
    /// `arrays-10205` is what adds it ("The following is a list of the additional MathML 2.0 elements
    /// permitted in the Arrays package: `vector` and `selector`").
    ///
    /// The assertion is the whole report, not the absence of `10202`. The package is typed, so no
    /// `unmodelled-package` lint is expected either; the three reports the document does earn are rule
    /// `arrays-20115`'s, one per species that names the arrayed compartment `s` and carries no index for
    /// it ([`crate::arrays`] states that finding), and none of them is a MathML rule.
    #[test]
    fn the_arrays_example_has_no_mathml_report() {
        let document = Sbml::read_path("test-inputs/arrays/arrays-example1.xml")
            .expect("the specification's Arrays example is a readable document");
        let reported = document
            .validate()
            .expect("validation cannot be cancelled")
            .into_iter()
            .map(|it| it.rule().to_string())
            .collect::<Vec<_>>();
        assert_eq!(
            reported,
            vec![
                "arrays-20115".to_string(),
                "arrays-20115".to_string(),
                "arrays-20115".to_string()
            ],
            "the example reports no MathML rule: the three reports are 20115's"
        );
        assert!(
            !reported.iter().any(|it| it.starts_with("102")),
            "no MathML rule reports the example's formula: {reported:?}"
        );
    }

    /// ### Rule 10202
    /// A `selector` is permitted only for a document that declares the Arrays package: the core
    /// rule's permitted set is closed, and the extension is the package's.
    ///
    /// The document here writes `selector` twice, which is what the specification's example does, so
    /// the count is the one the example would earn without the extension.
    #[test]
    fn a_selector_is_reported_when_the_package_is_not_declared() {
        let expression = r#"<apply><selector/><ci>V</ci><cn>0</cn></apply>
                            <apply><selector/><ci>V</ci><cn>0</cn></apply>"#;
        let reports = math_element_reports(&document_with_math("", expression));
        assert_eq!(reports.len(), 2, "{reports:?}");
        assert!(reports[0].contains("selector"), "{}", reports[0]);
    }

    /// ### Rule 10202
    /// A namespace declaration without the `required` attribute beside it is not a package
    /// declaration: `Sbml::declared_package_prefix` asks for the attribute, so the element stays
    /// reported.
    #[test]
    fn a_declaration_without_the_required_attribute_does_not_extend_the_math_rule() {
        let expression = r#"<apply><selector/><ci>V</ci><cn>0</cn></apply>"#;
        let reports = math_element_reports(&document_with_math(
            &format!(r#"xmlns:arrays="{ARRAYS}""#),
            expression,
        ));
        assert_eq!(reports.len(), 1, "{reports:?}");
    }

    /// ### Rule 10202
    /// A declared Arrays package extends the permitted set with `vector` and `selector`, and a
    /// declaration that says the package is optional extends it as well: `required="false"` says a
    /// consumer may ignore the package, not that its elements are unknown.
    #[test]
    fn a_declared_arrays_package_extends_the_permitted_mathml_elements() {
        // The two element uses of the specification: a `selector` over an arrayed identifier, and a
        // `selector` over a `vector` literal.
        let identifiers = r#"<apply><selector/><ci>V</ci><cn>0</cn></apply>"#;
        let vector = r#"<apply><selector/><vector><cn>3</cn><cn>2</cn><cn>1</cn></vector><cn>0</cn></apply>"#;
        for expression in [identifiers, vector] {
            for required in ["true", "false"] {
                let document = document_with_math(
                    &format!(r#"xmlns:arrays="{ARRAYS}" arrays:required="{required}""#),
                    expression,
                );
                assert!(
                    math_element_reports(&document).is_empty(),
                    "required=\"{required}\": {expression}"
                );
            }
        }
    }

    /// ### Rule 10202: character data in element-only content
    /// `<math>3</math>` and `<apply><plus/>3<ci>x</ci></apply>` are not legal MathML: `math`
    /// and `apply` hold elements only, and Content MathML has no implicit `cn` for stray text.
    /// The typed tree drops the text, so the check reports it under 10202, once per element,
    /// instead of letting the document validate as clean.
    #[test]
    fn stray_character_data_in_element_only_content_is_reported() {
        // Text directly inside the root.
        let reports = math_element_reports(&document_with_math("", "3"));
        assert_eq!(reports.len(), 1, "{reports:?}");
        assert!(reports[0].contains("<math>"), "{}", reports[0]);
        assert!(reports[0].contains("'3'"), "{}", reports[0]);

        // Text between the operator and an argument of an `apply` (the issue's second example).
        let reports =
            math_element_reports(&document_with_math("", "<apply><plus/>3<ci>V</ci></apply>"));
        assert_eq!(reports.len(), 1, "{reports:?}");
        assert!(reports[0].contains("<apply>"), "{}", reports[0]);

        // Nested containers and an empty operator element are element-only as well.
        for (expression, element) in [
            (
                "<piecewise><piece><cn>1</cn>oops<true/></piece></piecewise>",
                "<piece>",
            ),
            ("<apply><plus>3</plus><cn>1</cn></apply>", "<plus>"),
            (
                "<lambda>oops<bvar><ci>x</ci></bvar><ci>x</ci></lambda>",
                "<lambda>",
            ),
            ("<degree>2<cn>3</cn></degree>", "<degree>"),
        ] {
            let reports = math_element_reports(&document_with_math("", expression));
            assert_eq!(reports.len(), 1, "{expression}: {reports:?}");
            assert!(reports[0].contains(element), "{expression}: {}", reports[0]);
        }

        // Two stray parents report in document order, once each.
        let reports = math_element_reports(&document_with_math(
            "",
            "<apply><plus/>3<ci>V</ci><apply><times/>4<cn>1</cn></apply></apply>",
        ));
        assert_eq!(reports.len(), 2, "{reports:?}");
        assert!(reports[0].contains("<apply>"), "{}", reports[0]);
        assert!(reports[1].contains("<apply>"), "{}", reports[1]);

        // CDATA is character data too.
        let reports = math_element_reports(&document_with_math("", "<![CDATA[3]]>"));
        assert_eq!(reports.len(), 1, "{reports:?}");
        assert!(reports[0].contains("<math>"), "{}", reports[0]);
    }

    /// ### Rule 10202: character data that is legal stays silent
    /// Whitespace between elements is formatting, and the text payloads of `ci`, `cn`,
    /// `csymbol` and `annotation` are the content of those elements. The `annotation-xml`
    /// payload is arbitrary markup, so nothing inside it is formula content either.
    #[test]
    fn legal_text_and_whitespace_are_not_reported() {
        for expression in [
            "<apply>\n  <plus/>\n  <ci> V </ci>\n  <cn type=\"integer\">3</cn>\n</apply>",
            "<apply><plus/><ci>V</ci><cn type=\"rational\">1<sep/>2</cn></apply>",
            "<apply><csymbol encoding=\"text\" definitionURL=\"http://www.sbml.org/sbml/symbols/time\">time</csymbol><ci>V</ci></apply>",
            "<semantics><ci>V</ci><annotation encoding=\"text\">hello</annotation></semantics>",
            "<semantics><ci>V</ci><annotation-xml encoding=\"text\">hello</annotation-xml></semantics>",
            "<semantics><ci>V</ci><annotation-xml encoding=\"text\"><apply>stray</apply></annotation-xml></semantics>",
        ] {
            assert!(
                math_element_reports(&document_with_math("", expression)).is_empty(),
                "{expression}"
            );
        }
    }

    /// ### Rule 10202: character data of a disallowed or foreign element is not a second report
    /// A `<matrix>` is already reported for the element itself, so its text is not reported
    /// again; an element in another namespace is not a MathML element at all.
    #[test]
    fn character_data_of_a_disallowed_or_foreign_element_is_not_reported_twice() {
        let reports = math_element_reports(&document_with_math("", "<matrix>3</matrix>"));
        assert_eq!(reports.len(), 1, "{reports:?}");
        assert!(reports[0].contains("matrix"), "{}", reports[0]);

        let reports = math_element_reports(&document_with_math(
            "",
            r#"<foo:apply xmlns:foo="urn:foo">3</foo:apply>"#,
        ));
        assert!(reports.is_empty(), "{reports:?}");
    }

    /// ### Rule 10202: character data in a package element follows the package declaration
    /// A `vector` of a declared Arrays document is a permitted element-only element, so text
    /// inside it is reported; without the declaration the element itself is the report.
    #[test]
    fn stray_character_data_in_a_vector_follows_the_arrays_declaration() {
        let declared = document_with_math(
            &format!(r#"xmlns:arrays="{ARRAYS}" arrays:required="true""#),
            "<vector>3<cn>1</cn></vector>",
        );
        let reports = math_element_reports(&declared);
        assert_eq!(reports.len(), 1, "{reports:?}");
        assert!(reports[0].contains("<vector>"), "{}", reports[0]);

        let undeclared =
            math_element_reports(&document_with_math("", "<vector>3<cn>1</cn></vector>"));
        assert_eq!(undeclared.len(), 1, "{undeclared:?}");
        assert!(undeclared[0].contains("vector"), "{}", undeclared[0]);
    }

    /// ### Rule 10202, outside an `<sbml>` document
    /// `Math::validate` only runs inside an SBML document, but the permitted-set builder of
    /// rule 10202 also answers for a formula whose root is not `<sbml>`: there is no package
    /// declaration to extend the core set with, so a disallowed element and stray character
    /// data are reported against the core set alone.
    #[test]
    fn rule_10202_reports_a_formula_outside_an_sbml_document() {
        let reports_of = |source: &str| {
            let document = Document::parse_string(source).expect("the probe is well-formed XML");
            let math_element = XmlElement::new(document.root().expect("the probe has a root"))
                .child_elements()
                .into_iter()
                .find(|it| it.tag_name() == "math")
                .expect("the probe holds a math element");
            let math = Math::try_from_element(math_element).expect("the element is a Math");
            let mut issues = Vec::new();
            math.apply_rule_10202(&mut issues);
            issues
        };
        let issues = reports_of(
            r#"<probe><math xmlns="http://www.w3.org/1998/Math/MathML"><matrix>3</matrix></math></probe>"#,
        );
        assert_eq!(issues.len(), 1, "{issues:?}");
        assert_eq!(issues[0].rule(), "10202");
        assert!(
            issues[0].message().contains("matrix"),
            "{}",
            issues[0].message()
        );
        let issues = reports_of(
            r#"<probe><math xmlns="http://www.w3.org/1998/Math/MathML">3</math></probe>"#,
        );
        assert_eq!(issues.len(), 1, "{issues:?}");
        assert_eq!(issues[0].rule(), "10202");
        assert!(
            issues[0].message().contains("<math>"),
            "{}",
            issues[0].message()
        );
    }

    /// The issues of a document read from a fixture, which is how the qual tests read theirs.
    fn issues_of_path(path: &str) -> Vec<SbmlIssue> {
        Sbml::read_path(path)
            .expect("the fixture is a readable XML document")
            .validate()
            .expect("validation cannot be cancelled")
    }

    /// The reports of one rule, as messages.
    fn reports_of_rule(issues: &[SbmlIssue], rule: &str) -> Vec<String> {
        issues
            .iter()
            .filter(|it| it.rule() == rule)
            .map(|it| it.message().to_string())
            .collect()
    }

    /// The Qual fixture of the rule 10215 tests: an initial assignment that reads a qualitative
    /// species, and a transition whose function term reads the id of its input.
    const QUAL_IDENTIFIERS: &str = "test-inputs/test-qual/test_qual_10215_identifiers.xml";

    /// ### Rule 10215, and the model-scope class the Qual package contributes to it
    ///
    /// The rule admits "any identifiers ... belonging to an object class defined by an SBML Level 3
    /// package as having mathematical meaning", and a `qualitativeSpecies` of the Qual package is
    /// such a class. The fixture's initial assignment names one, and the fixture is otherwise a
    /// valid document: a rule 10215 check that knows only the core classes reports the qualitative
    /// species as an unknown identifier, which is the false positive
    /// [`MATHEMATICAL_IDENTIFIER_EXTENSIONS`] removes.
    #[test]
    fn a_qualitative_species_id_is_an_identifier_of_rule_10215() {
        let issues = issues_of_path(QUAL_IDENTIFIERS);
        let reports = reports_of_rule(&issues, "10215");
        assert!(reports.is_empty(), "{reports:?}");
    }

    /// ### Rule 10215, negative case
    ///
    /// The extension admits the package's classes, it does not stop the rule from reporting: an
    /// identifier that no class of the document defines is reported once, under the rule's own id.
    #[test]
    fn an_identifier_no_class_defines_is_reported_by_rule_10215() {
        let source = std::fs::read_to_string(QUAL_IDENTIFIERS)
            .expect("the fixture is readable")
            // The fixture names `A` twice (the initial assignment and the function term), so the
            // replacement is limited to the first occurrence: the assertion is about one report.
            .replacen("<ci>A</ci>", "<ci>not_an_identifier</ci>", 1);
        let reports = reports_of_rule(&issues_of(&source), "10215");
        assert_eq!(reports.len(), 1, "{reports:?}");
        assert!(reports[0].contains("not_an_identifier"), "{}", reports[0]);
    }

    /// ### Rule 10215, and the two scopes a package class can have
    ///
    /// The table states, per package, which classes contribute identifiers and where those
    /// identifiers are visible. This test enumerates the rows and asks the collector for the
    /// fixture's identifiers on the function term's formula, which is the place where both scopes
    /// are in play: the qualitative species is visible model-wide, the input id only inside its
    /// transition. A row whose names no element of its package carries contributes nothing and fails
    /// here, which is what keeps the next package's row from being written blind.
    #[test]
    fn the_mathematical_identifier_rows_are_usable() {
        let source = std::fs::read_to_string(QUAL_IDENTIFIERS).expect("the fixture is readable");
        let document = Sbml::read_str(&source).expect("the fixture is well-formed XML");
        let model = document.model().get().expect("the fixture has a model");
        let math = document
            .xml_element()
            .recursive_child_elements_filtered(|child| child.tag_name() == "math")
            .into_iter()
            .find(|it| {
                it.ancestor_matching("functionTerm", |url| {
                    crate::constants::namespaces::is_package_namespace_of(url, "qual")
                })
                .is_some()
            })
            .expect("the fixture has a function term formula");

        let identifiers = package_mathematical_identifiers(&math, &model);
        for row in MATHEMATICAL_IDENTIFIER_EXTENSIONS {
            assert!(
                crate::constants::namespaces::package_urls_of(row.package.0).is_some(),
                "the row's package `{}` has no published namespace",
                row.package.0
            );
            assert!(
                !row.model_scope.is_empty() || row.local_scope.is_some(),
                "the row of `{}` names no class",
                row.package.0
            );
        }
        assert!(
            identifiers.iter().any(|it| it.as_str() == "A"),
            "{identifiers:?}"
        );
        assert!(
            identifiers.iter().any(|it| it.as_str() == "theta_A"),
            "{identifiers:?}"
        );
    }

    /// ### Rule 10202
    /// The extension widens the permitted set, it does not exempt the document: an element that
    /// neither the core nor the package permits is still reported in a document that declares the
    /// package, and the report names the set the document would have permitted.
    ///
    /// The element is a leaf on purpose. The check compares every descendant of the `math` element
    /// against one flat set, so an unpermitted element that has children reports once per element
    /// (`<matrix><matrixrow/></matrix>` reports twice), which is the pre-existing shape of the check
    /// and not a property of this extension.
    #[test]
    fn an_element_no_package_permits_is_reported_in_a_declared_arrays_document() {
        let reports = math_element_reports(&document_with_math(
            &format!(r#"xmlns:arrays="{ARRAYS}" arrays:required="true""#),
            "<matrix/>",
        ));
        assert_eq!(reports.len(), 1, "{reports:?}");
        assert!(reports[0].contains("matrix"), "{}", reports[0]);
        // The message lists what the document would have permitted, so a reader of an Arrays
        // document learns that `vector` and `selector` are legal there.
        assert!(
            reports[0].contains("Permitted elements are:"),
            "{}",
            reports[0]
        );
        assert!(reports[0].contains("selector"), "{}", reports[0]);
    }

    /// A Level 3 Version 2 document with parameters `p1` (constant) and `p2` (whose `constant`
    /// attribute is `p2_constant`), an algebraic rule `p2 + 2 = 0`, and an initial assignment of
    /// `p1` that takes `rateOf(p2)`. It is the corpus case `10224-fail-01-02` with a variable
    /// `constant` attribute.
    fn document_with_algebraic_rate_of_target(p2_constant: &str) -> String {
        format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
                 <model>
                   <listOfParameters>
                     <parameter id="p1" value="1" units="dimensionless" constant="true"/>
                     <parameter id="p2" value="1" units="dimensionless" {p2_constant}/>
                   </listOfParameters>
                   <listOfRules>
                     <algebraicRule>
                       <math xmlns="http://www.w3.org/1998/Math/MathML">
                         <apply><plus/><ci> p2 </ci><cn> 2 </cn></apply>
                       </math>
                     </algebraicRule>
                   </listOfRules>
                   <listOfInitialAssignments>
                     <initialAssignment symbol="p1">
                       <math xmlns="http://www.w3.org/1998/Math/MathML">
                         <apply>
                           <csymbol encoding="text" definitionURL="http://www.sbml.org/sbml/symbols/rateOf"> r </csymbol>
                           <ci> p2 </ci>
                         </apply>
                       </math>
                     </initialAssignment>
                   </listOfInitialAssignments>
                 </model>
               </sbml>"#
        )
    }

    /// The issues of rule 10224 in a document.
    fn rule_10224_issues(document: &str) -> Vec<SbmlIssue> {
        issues_of(document)
            .into_iter()
            .filter(|issue| issue.rule() == "10224")
            .collect()
    }

    /// ### Rule 10224, the algebraic rule branch
    ///
    /// The target of a `rateOf` csymbol must not have its value determined by an algebraic rule.
    /// A variable parameter that appears in an algebraic rule is such a target, so taking its
    /// `rateOf` is reported once, at the `<ci>` of the `rateOf` call.
    #[test]
    fn a_rate_of_a_variable_parameter_in_an_algebraic_rule_is_reported() {
        let issues = rule_10224_issues(&document_with_algebraic_rate_of_target(
            r#"constant="false""#,
        ));
        assert_eq!(issues.len(), 1, "{issues:?}");
        assert!(issues[0].message().contains("algebraicRule"), "{issues:?}");
    }

    /// ### Rule 10224, the algebraic rule branch
    ///
    /// An algebraic rule cannot determine a constant quantity, so a constant parameter that
    /// appears in one is a valid `rateOf` target.
    #[test]
    fn a_rate_of_a_constant_parameter_in_an_algebraic_rule_is_not_reported() {
        let issues = rule_10224_issues(&document_with_algebraic_rate_of_target(
            r#"constant="true""#,
        ));
        assert!(issues.is_empty(), "{issues:?}");
    }

    /// ### Rule 10224, an unreadable `constant` attribute
    ///
    /// Whether an algebraic rule determines the target depends on its `constant` attribute. A
    /// missing or malformed one is reported by the attribute checks of the parameter, and rule
    /// 10224 neither panics on it nor reports a second issue.
    #[test]
    fn a_rate_of_a_target_with_an_unreadable_constant_is_not_reported() {
        for attribute in ["", r#"constant="maybe""#] {
            let document = document_with_algebraic_rate_of_target(attribute);
            assert!(
                rule_10224_issues(&document).is_empty(),
                "{attribute}: {:?}",
                issues_of(&document)
            );
        }
    }

    /// A generated Level 3 Version 2 model with `COUNT` assignment-rule parameters, `COUNT`
    /// algebraic-rule parameters, `COUNT` initial assignments taking `rateOf` of one of the
    /// two, and a species per compartment whose compartment is an assignment-rule variable
    /// for the first half and appears in an algebraic rule for the second.
    ///
    /// The shape is the one that was quadratic: every formula used to rebuild the
    /// assignment-rule and algebraic-rule lists of the whole model, so validation grew with
    /// the square of the number of rules. The test pins the linear shape instead: one model
    /// index for the whole validation call, every `rateOf` reported by the rule that owns
    /// it, and a bound generous enough for a debug build but far below the minutes the
    /// per-formula lists took at this size in release.
    #[test]
    fn a_large_level_3_version_2_model_validates_from_one_model_index() {
        use crate::validation::{index_constructions, open_registrations};
        const COUNT: usize = 5000;
        let mathml = "http://www.w3.org/1998/Math/MathML";
        let rate_of = |target: &str| {
            format!(
                r#"<apply><csymbol encoding="text" definitionURL="http://www.sbml.org/sbml/symbols/rateOf">r</csymbol><ci>{target}</ci></apply>"#
            )
        };
        let mut parameters = String::new();
        let mut compartments = String::new();
        let mut species = String::new();
        let mut rules = String::new();
        let mut initial_assignments = String::new();
        for i in 0..COUNT {
            parameters.push_str(&format!(
                r#"<parameter id="p{i}" value="1" constant="false"/>"#
            ));
            parameters.push_str(&format!(
                r#"<parameter id="q{i}" value="1" constant="false"/>"#
            ));
            parameters.push_str(&format!(
                r#"<parameter id="r{i}" value="1" constant="false"/>"#
            ));
            // The first half of the rateOf targets is an assignment-rule variable, the
            // second half appears only in an algebraic rule.
            if i < COUNT / 2 {
                rules.push_str(&format!(
                    r#"<assignmentRule variable="p{i}"><math xmlns="{mathml}"><cn>1</cn></math></assignmentRule>"#
                ));
            } else {
                rules.push_str(&format!(
                    r#"<algebraicRule><math xmlns="{mathml}"><apply><plus/><ci>q{i}</ci><cn>1</cn></apply></math></algebraicRule>"#
                ));
            }
            let target = if i < COUNT / 2 {
                format!("p{i}")
            } else {
                format!("q{i}")
            };
            initial_assignments.push_str(&format!(
                r#"<initialAssignment symbol="r{i}"><math xmlns="{mathml}">{}</math></initialAssignment>"#,
                rate_of(&target)
            ));
            // A species per compartment: the compartment is an assignment-rule variable
            // for the first half and an algebraic-rule ci for the second, so every
            // rateOf of a species reports 10225.
            compartments.push_str(&format!(
                r#"<compartment id="d{i}" spatialDimensions="3" constant="false"/>"#
            ));
            species.push_str(&format!(
                r#"<species id="s{i}" compartment="d{i}" hasOnlySubstanceUnits="false" constant="false"/>"#
            ));
            if i < COUNT / 2 {
                rules.push_str(&format!(
                    r#"<assignmentRule variable="d{i}"><math xmlns="{mathml}"><cn>1</cn></math></assignmentRule>"#
                ));
            } else {
                rules.push_str(&format!(
                    r#"<algebraicRule><math xmlns="{mathml}"><ci>d{i}</ci></math></algebraicRule>"#
                ));
            }
            initial_assignments.push_str(&format!(
                r#"<initialAssignment symbol="r{i}"><math xmlns="{mathml}">{}</math></initialAssignment>"#,
                rate_of(&format!("s{i}"))
            ));
        }
        let document = format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
                 <model>
                   <listOfCompartments>{compartments}</listOfCompartments>
                   <listOfSpecies>{species}</listOfSpecies>
                   <listOfParameters>{parameters}</listOfParameters>
                   <listOfRules>{rules}</listOfRules>
                   <listOfInitialAssignments>{initial_assignments}</listOfInitialAssignments>
                 </model>
               </sbml>"#
        );
        let sbml = Sbml::read_str(&document).expect("the generated document is well-formed XML");
        let before = index_constructions();
        let started = std::time::Instant::now();
        let issues = sbml.validate().expect("validation runs");
        let elapsed = started.elapsed();
        assert_eq!(
            index_constructions(),
            before + 1,
            "one model index for the whole validation call: {issues:?}"
        );
        assert_eq!(open_registrations(), 0, "no registration outlives the call");
        assert!(
            elapsed < std::time::Duration::from_secs(30),
            "validation of {COUNT} rateOf targets took {elapsed:?}"
        );
        assert_eq!(
            issues.iter().filter(|it| it.rule() == "10224").count(),
            COUNT,
            "every rateOf of a rule-determined parameter reports 10224: {:?}",
            issues.iter().map(|it| it.rule()).collect::<Vec<_>>()
        );
        assert_eq!(
            issues.iter().filter(|it| it.rule() == "10225").count(),
            COUNT,
            "every rateOf of a species in a rule-determined compartment reports 10225"
        );
    }

    /// A Level 3 Version 2 document with the parameter `p`, the function `f` and the given
    /// assignment rule formula. The rule assigns to `tgt`, not to `p`: a formula that names `p`
    /// must not incidentally close a self-cycle of the assignment (rule 20906, which these tests
    /// predate), and `tgt` keeps every formula below cycle-free whatever it references.
    fn document_with_formula(formula: &str) -> String {
        format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
                 <model id="m">
                   <listOfFunctionDefinitions>
                     <functionDefinition id="f">
                       <math xmlns="http://www.w3.org/1998/Math/MathML">
                         <lambda><bvar><ci>x</ci></bvar><ci>x</ci></lambda>
                       </math>
                     </functionDefinition>
                   </listOfFunctionDefinitions>
                   <listOfParameters>
                     <parameter id="p" value="1" constant="false"/>
                     <parameter id="tgt" value="0" constant="false"/>
                   </listOfParameters>
                   <listOfRules>
                     <assignmentRule variable="tgt">
                       <math xmlns="http://www.w3.org/1998/Math/MathML">{formula}</math>
                     </assignmentRule>
                   </listOfRules>
                 </model>
               </sbml>"#
        )
    }

    /// The ids of the rules a formula reports, in report order.
    fn rules_of_formula(formula: &str) -> Vec<String> {
        issues_of(&document_with_formula(formula))
            .into_iter()
            .map(|issue| issue.rule().to_string())
            .collect()
    }

    /// ### Rules 10214 and 10215, a `ci` that is not an identifier
    /// Section 3.4.3 requires the content of a `ci` to be an SId and gives the requirement no rule
    /// id; content that is not one cannot be one of the identifiers rules 10214 and 10215 permit,
    /// so the two rules report it - once each, where a malformed and an undefined name used to
    /// differ in that the first one was skipped.
    #[test]
    fn a_ci_that_is_not_an_identifier_is_reported() {
        let argument = "<apply><plus/><ci>1x</ci><cn>1</cn></apply>";
        assert_eq!(rules_of_formula(argument), ["10215"]);
        let function = "<apply><ci>f g</ci><cn>1</cn></apply>";
        assert_eq!(rules_of_formula(function), ["10214"]);
        // The surrounding whitespace of a `ci` is not part of its content.
        let padded = "<apply><plus/><ci>  p  </ci><apply><ci> f </ci><cn>1</cn></apply></apply>";
        assert_eq!(rules_of_formula(padded), Vec::<String>::new());
    }

    /// ### Rule 10215, a `ci` that is not an argument
    /// The rule covers every `ci` that is "not the first element within a MathML apply", which
    /// includes one that is not inside an `apply` at all: the whole formula, a `piece` or
    /// `otherwise` of a `piecewise`, or the content of a `degree` or `logbase`.
    #[test]
    fn a_ci_outside_an_apply_names_a_model_identifier() {
        assert_eq!(rules_of_formula("<ci>p</ci>"), Vec::<String>::new());
        assert_eq!(rules_of_formula("<ci>q</ci>"), ["10215"]);
        assert_eq!(rules_of_formula("<ci>1x</ci>"), ["10215"]);
        let piecewise = "<piecewise><piece><ci>q</ci><true/></piece>\
                         <otherwise><ci>r</ci></otherwise></piecewise>";
        assert_eq!(rules_of_formula(piecewise), ["10215", "10215"]);
        let root = "<apply><root/><degree><ci>q</ci></degree><ci>p</ci></apply>";
        assert_eq!(rules_of_formula(root), ["10215"]);
    }
}

/// The Level 2 Version 5 documents of the zero-dimensional compartment rule (10222): stated by
/// the Version 5 text alone, its single suite document among them.
#[cfg(test)]
mod zero_dimensional_tests {
    use crate::Sbml;

    /// The specification rules `document` reports, without the library's own diagnostics (the
    /// Level 2 documents carry the `partially-checked-level` lint).
    fn spec_rules(document: &str) -> Vec<String> {
        let sbml = Sbml::read_str(document).expect("the test document is well-formed XML");
        sbml.validate()
            .expect("validation runs")
            .iter()
            .map(|issue| issue.rule().to_string())
            .filter(|id| {
                crate::validation::RuleSet::CORE
                    .get(id)
                    .map(|rule| rule.kind != crate::validation::RuleKind::LibraryLint)
                    .unwrap_or(true)
            })
            .collect()
    }

    /// A Level 2 document of the given version whose model body is `body`.
    fn l2(version: &str, body: &str) -> String {
        let namespace = if version == "1" {
            "http://www.sbml.org/sbml/level2".to_string()
        } else {
            format!("http://www.sbml.org/sbml/level2/version{version}")
        };
        format!(
            r#"<sbml xmlns="{namespace}" level="2" version="{version}"><model>{body}</model></sbml>"#
        )
    }

    const MATH: &str = "http://www.w3.org/1998/Math/MathML";

    /// The suite's shape: an assignment whose formula multiplies a parameter by a zero-dimensional
    /// compartment.
    fn suite_shape(version: &str) -> String {
        l2(
            version,
            &format!(
                r#"<listOfCompartments>
                     <compartment id="c" spatialDimensions="0"/>
                     <compartment id="d" spatialDimensions="2" size="1"/>
                   </listOfCompartments>
                   <listOfParameters>
                     <parameter id="p" value="1" constant="false"/>
                     <parameter id="p1" value="1" constant="false"/>
                   </listOfParameters>
                   <listOfRules>
                     <assignmentRule variable="p">
                       <math xmlns="{MATH}"><apply><times/><ci>p1</ci><ci> c </ci></apply></math>
                     </assignmentRule>
                   </listOfRules>"#
            ),
        )
    }

    /// Rule 10222: no `ci` of a formula may name a zero-dimensional compartment.
    #[test]
    fn the_ci_may_not_name_a_zero_dimensional_compartment() {
        // The suite's document (Version 5): the breaking shape reports only 10222, and the
        // whitespace around the ci value does not hide it.
        let breaking = suite_shape("5");
        assert_eq!(
            spec_rules(&breaking),
            vec!["10222".to_string()],
            "L2V5: the suite's shape reports only 10222"
        );
        // The same formula over a compartment with dimensions: silent.
        let passing = l2(
            "5",
            &format!(
                r#"<listOfCompartments><compartment id="d" spatialDimensions="2" size="1"/></listOfCompartments>
                   <listOfParameters>
                     <parameter id="p" value="1" constant="false"/>
                     <parameter id="p1" value="1" constant="false"/>
                   </listOfParameters>
                   <listOfRules>
                     <assignmentRule variable="p">
                       <math xmlns="{MATH}"><apply><times/><ci>p1</ci><ci>d</ci></apply></math>
                     </assignmentRule>
                   </listOfRules>"#
            ),
        );
        assert_eq!(
            spec_rules(&passing),
            Vec::<String>::new(),
            "L2V5: a compartment with dimensions is silent"
        );
        // Two violating cis: two reports, one per ci.
        let two = l2(
            "5",
            &format!(
                r#"<listOfCompartments>
                     <compartment id="c" spatialDimensions="0"/>
                     <compartment id="c2" spatialDimensions="0"/>
                   </listOfCompartments>
                   <listOfParameters><parameter id="p" value="1" constant="false"/></listOfParameters>
                   <listOfRules>
                     <assignmentRule variable="p">
                       <math xmlns="{MATH}"><apply><times/><ci>c</ci><ci>c2</ci></apply></math>
                     </assignmentRule>
                   </listOfRules>"#
            ),
        );
        assert_eq!(
            spec_rules(&two),
            vec!["10222".to_string(), "10222".to_string()],
            "L2V5: two violating cis report twice"
        );
        // The formula of a function definition states no reference of its own: the lambda's rules
        // own it (20304 reports the compartment as a non-bvar), and this check stays silent.
        let function_body = l2(
            "5",
            &format!(
                r#"<listOfCompartments><compartment id="c" spatialDimensions="0"/></listOfCompartments>
                   <listOfFunctionDefinitions>
                     <functionDefinition id="f">
                       <math xmlns="{MATH}">
                         <lambda><bvar><ci>x</ci></bvar>
                           <apply><times/><ci>c</ci><ci>x</ci></apply>
                         </lambda>
                       </math>
                     </functionDefinition>
                   </listOfFunctionDefinitions>"#
            ),
        );
        let rules = spec_rules(&function_body);
        assert!(
            !rules.contains(&"10222".to_string()),
            "L2V5: the function body is the lambda rules' document: {rules:?}"
        );
        // Versions 2 to 4 and Level 3: silent (the rule is stated by Version 5 alone).
        for version in ["2", "3", "4"] {
            let rules = spec_rules(&suite_shape(version));
            assert!(
                !rules.contains(&"10222".to_string()),
                "L2V{version}: the rule is stated by Version 5 alone: {rules:?}"
            );
        }
        let level_3 = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1">
  <model>
    <listOfCompartments><compartment id="c" spatialDimensions="0"/></listOfCompartments>
    <listOfParameters><parameter id="p" value="1" constant="false"/></listOfParameters>
    <listOfRules>
      <assignmentRule variable="p">
        <math xmlns="http://www.w3.org/1998/Math/MathML"><apply><times/><ci>p</ci><ci>c</ci></apply></math>
      </assignmentRule>
    </listOfRules>
  </model>
</sbml>"#;
        let rules = spec_rules(level_3);
        assert!(
            !rules.contains(&"10222".to_string()),
            "Level 3 states no 10222: {rules:?}"
        );
    }

    /// Rule 10222 reads the kinetic law's scope: a local parameter named like a zero-dimensional
    /// compartment shadows it, so a `ci` of that name in the law's formula names the parameter.
    /// The message reads as one sentence.
    #[test]
    fn a_local_parameter_shadows_a_zero_dimensional_compartment() {
        let document = |local: &str| {
            l2(
                "5",
                &format!(
                    r#"<listOfCompartments>
                         <compartment id="c" spatialDimensions="0"/>
                         <compartment id="d" spatialDimensions="3" size="1"/>
                       </listOfCompartments>
                       <listOfSpecies><species id="s" compartment="d" initialAmount="1"/></listOfSpecies>
                       <listOfReactions><reaction id="r">
                         <listOfReactants><speciesReference species="s"/></listOfReactants>
                         <kineticLaw>
                           <math xmlns="{MATH}"><apply><times/><ci>c</ci><ci>s</ci></apply></math>
                           <listOfParameters>{local}</listOfParameters>
                         </kineticLaw>
                       </reaction></listOfReactions>"#
                ),
            )
        };
        let shadowed = spec_rules(&document(r#"<parameter id="c" value="1"/>"#));
        assert!(
            !shadowed.contains(&"10222".to_string()),
            "the local parameter shadows the compartment: {shadowed:?}"
        );
        let unshadowed = document(r#"<parameter id="k" value="1"/>"#);
        let sbml = crate::Sbml::read_str(&unshadowed).expect("well-formed");
        let issues = sbml.validate().expect("validation runs");
        let issue = issues
            .iter()
            .find(|issue| issue.rule() == "10222")
            .expect("the compartment is named");
        assert!(
            !issue.message().contains('\\') && !issue.message().contains("  "),
            "the message is one sentence: {:?}",
            issue.message()
        );
    }
}
