use crate::cancellation::CancellationCheck;
use crate::constants::version::is_level_3_version_1;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::SbmlValidable;
use crate::core::{FunctionDefinition, MetaId, SId};
use crate::xml::{OptionalXmlChild, XmlElement, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

/// The `csymbol`s rule 20304 extends its restriction to in a Level 3 Version 1 document: the
/// rule's text names *time* and *avogadro*.
const SYMBOLS_NOT_PERMITTED_L3V1: [&str; 2] = [
    "http://www.sbml.org/sbml/symbols/time",
    "http://www.sbml.org/sbml/symbols/avogadro",
];

/// The `csymbol`s rule 20304 extends its restriction to in a Level 3 Version 2 document: the
/// Version 1 pair, plus *delay* and *rateOf*.
const SYMBOLS_NOT_PERMITTED_L3V2: [&str; 4] = [
    "http://www.sbml.org/sbml/symbols/time",
    "http://www.sbml.org/sbml/symbols/avogadro",
    "http://www.sbml.org/sbml/symbols/delay",
    "http://www.sbml.org/sbml/symbols/rateOf",
];

impl SbmlValidable for FunctionDefinition {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);
        if let Some(math) = self.math().get() {
            math.validate(issues, check)?;
            apply_rule_20304(self, math.xml_element(), issues);
        }
        Ok(())
    }
}

/// ### Rule 20304
/// Inside the `lambda` of a [FunctionDefinition], a `ci` that is not the first element within a
/// MathML `apply` may only name a `bvar` declared in that `lambda`. The restriction also applies to
/// the `csymbol`s for *time* and *avogadro*, and in Level 3 Version 2 to those for *delay* and
/// *rateOf* as well: "all model quantities and variables referenced inside a function definition
/// must be passed as arguments to that function".
///
/// A `ci` is checked against the `bvar`s of the nearest `lambda` that contains it, so a formula
/// outside any `lambda` (rule 20301's concern) is not checked here, and a content that is not an
/// identifier is reported like any other name no `bvar` declares. A restricted `csymbol` is
/// reported wherever it occurs, as an argument (*time*, *avogadro*) or as the operator of a call
/// (*delay*, *rateOf*): the test suite's expectations report both.
fn apply_rule_20304(function: &FunctionDefinition, math: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let function_id = function
        .xml_element()
        .get_attribute("id")
        .unwrap_or_default();
    let restricted_symbols: &[&str] = if is_level_3_version_1(math) {
        &SYMBOLS_NOT_PERMITTED_L3V1
    } else {
        &SYMBOLS_NOT_PERMITTED_L3V2
    };

    for element in math.recursive_child_elements() {
        let tag = element.tag_name();
        if tag != "ci" && tag != "csymbol" {
            continue;
        }
        let Some(lambda) = nearest_lambda(&element, math) else {
            continue;
        };
        let parent = element.parent();
        let name = element.interpreted_text();
        if tag == "ci" {
            let in_bvar = parent.as_ref().is_some_and(|it| it.tag_name() == "bvar");
            let is_operator = parent.as_ref().is_some_and(|it| {
                it.tag_name() == "apply" && it.get_child_at(0).as_ref() == Some(&element)
            });
            if in_bvar || is_operator || bvar_names(&lambda).contains(&name) {
                continue;
            }
        } else {
            let restricted = element
                .get_attribute("definitionURL")
                .is_some_and(|url| restricted_symbols.contains(&url.trim()));
            if !restricted {
                continue;
            }
        }
        let message = format!(
            "The variable '{name}' is not listed as a <bvar> of the function definition \
             '{function_id}': everything a function definition refers to must be passed to it \
             as an argument."
        );
        issues.push(SbmlIssue::new("20304", &element, message));
    }
}

/// The nearest `lambda` that contains `element`, without leaving `math`.
fn nearest_lambda(element: &XmlElement, math: &XmlElement) -> Option<XmlElement> {
    let mut current = element.parent();
    while let Some(ancestor) = current {
        if &ancestor == math {
            return None;
        }
        if ancestor.tag_name() == "lambda" {
            return Some(ancestor);
        }
        current = ancestor.parent();
    }
    None
}

/// The names the `bvar`s of `lambda` declare, as written (surrounding whitespace removed).
fn bvar_names(lambda: &XmlElement) -> Vec<String> {
    lambda
        .child_elements()
        .into_iter()
        .filter(|child| child.tag_name() == "bvar")
        .filter_map(|bvar| {
            bvar.child_elements()
                .into_iter()
                .find(|it| it.tag_name() == "ci")
        })
        .map(|ci| ci.interpreted_text())
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::Sbml;

    /// A document of the given Level 3 version whose model defines `f` with `lambda` as its
    /// formula, plus a second function `g` and a parameter `p` a body may (wrongly) name.
    ///
    /// Both versions use the Version 2 namespace, which is how a Version 1 document reaches the
    /// library through the test-suite harness (see the version tests of `crate::core::validation`).
    fn document(version: &str, lambda: &str) -> String {
        format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="{version}">
                 <model id="m">
                   <listOfFunctionDefinitions>
                     <functionDefinition id="g">
                       <math xmlns="http://www.w3.org/1998/Math/MathML">
                         <lambda><bvar><ci>x</ci></bvar><ci>x</ci></lambda>
                       </math>
                     </functionDefinition>
                     <functionDefinition id="f">
                       <math xmlns="http://www.w3.org/1998/Math/MathML">{lambda}</math>
                     </functionDefinition>
                   </listOfFunctionDefinitions>
                   <listOfParameters>
                     <parameter id="p" value="1" constant="true"/>
                   </listOfParameters>
                 </model>
               </sbml>"#
        )
    }

    /// The ids of the rules a document reports, in report order, without `20103`: the namespace
    /// of a Version 1 document here is the Version 2 one, which that rule reports.
    fn rules_of(document: &str) -> Vec<String> {
        Sbml::read_str(document)
            .expect("The test document is well-formed XML.")
            .validate()
            .expect("Validation cannot be cancelled here.")
            .into_iter()
            .map(|issue| issue.rule().to_string())
            .filter(|rule| rule != "20103")
            .collect()
    }

    /// ### Rule 20304
    /// A body names only its own `bvar`s, once per offending `ci`; the operator of a call (another
    /// function definition) is not a variable, and the content of the `bvar`s themselves is not
    /// checked against itself.
    #[test]
    fn a_function_body_names_only_its_own_arguments() {
        let only_arguments = "<lambda><bvar><ci>x</ci></bvar><bvar><ci> y </ci></bvar>\
                              <apply><plus/><ci>x</ci><apply><ci>g</ci><ci>y</ci></apply></apply>\
                              </lambda>";
        assert_eq!(
            rules_of(&document("2", only_arguments)),
            Vec::<String>::new()
        );

        let model_parameter = "<lambda><bvar><ci>x</ci></bvar>\
                               <apply><times/><ci>x</ci><ci>p</ci></apply></lambda>";
        assert_eq!(rules_of(&document("2", model_parameter)), ["20304"]);
        assert_eq!(rules_of(&document("1", model_parameter)), ["20304"]);

        let no_arguments = "<lambda><apply><times/><ci>x</ci><ci>y</ci></apply></lambda>";
        assert_eq!(rules_of(&document("2", no_arguments)), ["20304", "20304"]);

        let piecewise = "<lambda><bvar><ci>x</ci></bvar><piecewise><piece><ci>x</ci>\
                         <apply><gt/><ci>x</ci><ci>p</ci></apply></piece>\
                         <otherwise><ci>q</ci></otherwise></piecewise></lambda>";
        assert_eq!(rules_of(&document("2", piecewise)), ["20304", "20304"]);
    }

    /// ### Rule 20304, the restricted `csymbol`s
    /// *time* and *avogadro* are restricted in both versions; *delay* and *rateOf* only in
    /// Version 2, whose rule text adds them (the `rateOf` symbol itself is a Version 2 addition).
    #[test]
    fn the_restricted_symbols_follow_the_version() {
        let symbol = |name: &str| {
            format!(
                r#"<csymbol encoding="text" definitionURL="http://www.sbml.org/sbml/symbols/{name}">{name}</csymbol>"#
            )
        };
        let time = format!(
            "<lambda><bvar><ci>x</ci></bvar><apply><times/><ci>x</ci>{}</apply></lambda>",
            symbol("time")
        );
        assert_eq!(rules_of(&document("1", &time)), ["20304"]);
        assert_eq!(rules_of(&document("2", &time)), ["20304"]);
        let avogadro = format!(
            "<lambda><bvar><ci>x</ci></bvar><apply><times/><ci>x</ci>{}</apply></lambda>",
            symbol("avogadro")
        );
        assert_eq!(rules_of(&document("1", &avogadro)), ["20304"]);

        let delay = format!(
            "<lambda><bvar><ci>x</ci></bvar><apply>{}<ci>x</ci><cn>1</cn></apply></lambda>",
            symbol("delay")
        );
        assert_eq!(rules_of(&document("1", &delay)), Vec::<String>::new());
        assert_eq!(rules_of(&document("2", &delay)), ["20304"]);
        let rate_of = format!(
            "<lambda><bvar><ci>x</ci></bvar><apply>{}<ci>x</ci></apply></lambda>",
            symbol("rateOf")
        );
        assert_eq!(rules_of(&document("2", &rate_of)), ["20304"]);
    }
}
