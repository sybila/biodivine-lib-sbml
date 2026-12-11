//! The specification rule that states the data type of a core attribute.
//!
//! The element tables say *which* attributes an element types and *what* type each one has
//! ([`crate::constants::element::ATTRIBUTE_TYPES`]), and the type check reads every one of them.
//! When the read fails, the report has to name a rule, and the core specification states the data
//! type of each typed attribute in a rule of its own: `20515` is "the attribute `size` on a
//! `Compartment` object must have a value of type `double`", `20622` is the same sentence for
//! `Species@constant`. This table is the row per rule that turns a failed read into a report under
//! the specification's id, and [`report_violation`] is the one evaluator that walks the rows.
//!
//! Where the specification states no rule for a value, the report stays the library's own
//! `SANITY_CHECK` diagnostic. That is the case for the Level 2 attributes the element tables type
//! through a delta (`species@charge`, `unit@offset`): Level 2 states no numbered validation rules,
//! so there is no id to report under.
//!
//! Two rules of the specification are deliberately absent:
//!
//!   * `20107` (the `xmlns` attribute of the document root must be a string) cannot fail: every
//!     value the parser accepts is a string, and the root's namespace declaration is not an
//!     attribute the crate reads at all.
//!   * an attribute of a *package* is typed by the package's own value rules
//!     ([`crate::constants::package_value_rules`]), not here.
//!
//! The Level 3 Version 1 and Version 2 documents number these rules identically, with one
//! exception: `reaction@fast` exists only in Version 1, where its data-type rule is `21109`;
//! Version 2 removed both the attribute and the rule.
//!
//! One row is not a lexical space but a *closed set of tokens*: `20410` states that the value of
//! `unit@kind` must be one of the base units the rule enumerates. [`report_violation`] is the same
//! for it, but the read behind it is the version-aware one
//! ([`crate::constants::deltas::ATTRIBUTE_VALUE_DELTAS`]): the enumerated set is the same 33 units
//! in both Level 3 versions and differs in Level 2, where Version 1 adds `Celsius` and every
//! version of the level lacks `avogadro`.
use crate::xml::XmlElement;
use crate::SbmlIssue;

/// One row: the rule that states the data type of one attribute of one element.
pub(crate) struct AttributeTypeRule {
    /// The element the attribute belongs to, by its local name (`compartment`).
    pub(crate) element: &'static str,
    /// The attribute, named the way `ATTRIBUTE_TYPES` names it: without a namespace prefix.
    pub(crate) attribute: &'static str,
    /// The specification rule that states the attribute's data type.
    pub(crate) rule: &'static str,
}

/// The data-type rule of every typed core attribute the specification states one for.
///
/// The order is the order of the specification (the class, then the attribute), which keeps a diff
/// of this table readable and lets a reader find the row of an element in one look.
pub(crate) const ATTRIBUTE_TYPE_RULES: &[AttributeTypeRule] = &[
    AttributeTypeRule {
        element: "sbml",
        attribute: "level",
        rule: "20105",
    },
    AttributeTypeRule {
        element: "sbml",
        attribute: "version",
        rule: "20106",
    },
    AttributeTypeRule {
        element: "unit",
        attribute: "kind",
        // The only row whose value space is a closed set of tokens rather than a lexical space:
        // `20410` enumerates the base units, and the tokens a published version adds or removes
        // are the version delta of `crate::constants::deltas::ATTRIBUTE_VALUE_DELTAS`.
        rule: "20410",
    },
    AttributeTypeRule {
        element: "unit",
        attribute: "exponent",
        rule: "20416",
    },
    AttributeTypeRule {
        element: "unit",
        attribute: "scale",
        rule: "20417",
    },
    AttributeTypeRule {
        element: "unit",
        attribute: "multiplier",
        rule: "20418",
    },
    AttributeTypeRule {
        element: "compartment",
        attribute: "spatialDimensions",
        rule: "20514",
    },
    AttributeTypeRule {
        element: "compartment",
        attribute: "size",
        rule: "20515",
    },
    AttributeTypeRule {
        element: "compartment",
        attribute: "constant",
        rule: "20516",
    },
    AttributeTypeRule {
        element: "species",
        attribute: "initialAmount",
        rule: "20618",
    },
    AttributeTypeRule {
        element: "species",
        attribute: "initialConcentration",
        rule: "20619",
    },
    AttributeTypeRule {
        element: "species",
        attribute: "hasOnlySubstanceUnits",
        rule: "20620",
    },
    AttributeTypeRule {
        element: "species",
        attribute: "boundaryCondition",
        rule: "20621",
    },
    AttributeTypeRule {
        element: "species",
        attribute: "constant",
        rule: "20622",
    },
    AttributeTypeRule {
        element: "parameter",
        attribute: "value",
        rule: "20703",
    },
    AttributeTypeRule {
        element: "parameter",
        attribute: "constant",
        rule: "20704",
    },
    AttributeTypeRule {
        element: "reaction",
        attribute: "reversible",
        rule: "21108",
    },
    // A Version 1 delta: `ATTRIBUTE_TYPE_DELTAS` adds the attribute for Level 3 Version 1 and for
    // Level 2, so the row is live for a Version 1 document and never read for a Version 2 one.
    AttributeTypeRule {
        element: "reaction",
        attribute: "fast",
        rule: "21109",
    },
    AttributeTypeRule {
        element: "speciesReference",
        attribute: "stoichiometry",
        rule: "21114",
    },
    AttributeTypeRule {
        element: "speciesReference",
        attribute: "constant",
        rule: "21115",
    },
    AttributeTypeRule {
        element: "localParameter",
        attribute: "value",
        rule: "21171",
    },
    AttributeTypeRule {
        element: "event",
        attribute: "useValuesFromTriggerTime",
        rule: "21208",
    },
    AttributeTypeRule {
        element: "trigger",
        attribute: "persistent",
        rule: "21228",
    },
    AttributeTypeRule {
        element: "trigger",
        attribute: "initialValue",
        rule: "21229",
    },
];

/// The rule that states the data type of `attribute` on `element`, if the specification states one.
///
/// The type check reports through [`report_violation`]; this is the question its tests ask, so it
/// is compiled with them.
#[cfg(test)]
pub(crate) fn rule_of(element: &str, attribute: &str) -> Option<&'static str> {
    ATTRIBUTE_TYPE_RULES
        .iter()
        .find(|row| row.element == element && row.attribute == attribute)
        .map(|row| row.rule)
}

/// Report the value of a core attribute that does not conform to the data type of the
/// specification, under the rule that states the data type.
///
/// Returns whether a row described the attribute: `false` means the specification states no rule
/// for this value, and the caller reports the library's own diagnostic instead.
pub(crate) fn report_violation(
    element: &XmlElement,
    attribute: &str,
    error: &str,
    issues: &mut Vec<SbmlIssue>,
) -> bool {
    let element_name = element.tag_name();
    for row in ATTRIBUTE_TYPE_RULES {
        if row.element != element_name.as_str() || row.attribute != attribute {
            continue;
        }
        let message = format!(
            "The value of the attribute [{attribute}] on the element <{element_name}> must \
             conform to the data type of the specification: {error}"
        );
        issues.push(SbmlIssue::new(row.rule, element, message));
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::element::ATTRIBUTE_TYPES;

    /// The core rows of the element tables that the specification states no rule for, or that are
    /// typed by a version delta which states none.
    ///
    /// A new row of `ATTRIBUTE_TYPES` in the core namespace therefore cannot be added without
    /// deciding what a failed read of it reports: either the rule of the specification, or a line
    /// in this list with the reason.
    const ROWS_WITHOUT_A_RULE: &[(&str, &str)] = &[
        // Level 2: `charge` and `offset` are added by the version deltas, and Level 2 states no
        // numbered validation rules, so the report is the library's `SANITY_CHECK`.
        ("species", "charge"),
        ("unit", "offset"),
    ];

    #[test]
    fn every_typed_core_attribute_has_a_rule_row() {
        for (element, attributes) in ATTRIBUTE_TYPES.entries() {
            for (attribute, _type_name) in attributes.iter() {
                if attribute.contains(':') {
                    // A package attribute: its value rules are the package's own.
                    continue;
                }
                let has_rule = rule_of(element, attribute).is_some();
                let exempt = ROWS_WITHOUT_A_RULE
                    .iter()
                    .any(|(it_element, it_attribute)| {
                        *it_element == *element && *it_attribute == *attribute
                    });
                assert!(
                    has_rule || exempt,
                    "The element tables type the core attribute `{element}@{attribute}` and no rule \
                     row says what a failed read reports; add the specification's rule to \
                     `ATTRIBUTE_TYPE_RULES` or the row to `ROWS_WITHOUT_A_RULE`."
                );
            }
        }
        // The version deltas type attributes the base table does not (`reaction@fast` of Level 3
        // Version 1, `species@charge` and `unit@offset` of Level 2), and a dropped rule row for one
        // of them is invisible to the loop above, because the base table never names it.
        for (element, deltas) in crate::constants::deltas::ATTRIBUTE_TYPE_DELTAS.entries() {
            for delta in deltas.iter() {
                for (attribute, _type_name) in delta.added.iter() {
                    let has_rule = rule_of(element, attribute).is_some();
                    let exempt = ROWS_WITHOUT_A_RULE
                        .iter()
                        .any(|(it_element, it_attribute)| {
                            *it_element == *element && *it_attribute == *attribute
                        });
                    assert!(
                        has_rule || exempt,
                        "The version deltas type the core attribute `{element}@{attribute}` and no \
                         rule row says what a failed read reports; add the specification's rule \
                         to `ATTRIBUTE_TYPE_RULES` or the row to `ROWS_WITHOUT_A_RULE`."
                    );
                }
            }
        }
    }

    #[test]
    fn every_rule_row_names_a_typed_attribute_and_a_registered_rule() {
        let set = &crate::RuleSet::CORE;
        for row in ATTRIBUTE_TYPE_RULES {
            assert!(
                set.get(row.rule).is_some(),
                "The rule `{}` for `{}@{}` has no descriptor in the rule table.",
                row.rule,
                row.element,
                row.attribute
            );
            let typed = ATTRIBUTE_TYPES.get(row.element).is_some_and(|attributes| {
                attributes.iter().any(|(it, _type)| *it == row.attribute)
            });
            let delta = crate::constants::deltas::ATTRIBUTE_TYPE_DELTAS
                .get(row.element)
                .is_some_and(|rows| {
                    rows.iter()
                        .any(|delta| delta.added.iter().any(|(it, _type)| *it == row.attribute))
                });
            assert!(
                typed || delta,
                "The rule row for `{}@{}` has no typed attribute behind it: the type check would \
                 never report it.",
                row.element,
                row.attribute
            );
        }
    }

    #[test]
    fn the_rows_are_unique_and_cover_every_element_once_per_attribute() {
        // The pin first: the loops above and below iterate whatever the table happens to contain,
        // so a row dropped entirely is invisible to them. The size turns a silent narrowing into
        // a failure; move it when a row is added or removed on purpose.
        assert_eq!(
            ATTRIBUTE_TYPE_RULES.len(),
            24,
            "the number of typed-attribute rule rows"
        );
        let mut seen = std::collections::BTreeSet::new();
        for row in ATTRIBUTE_TYPE_RULES {
            assert!(
                seen.insert((row.element, row.attribute)),
                "the table has two rows for `{}@{}`",
                row.element,
                row.attribute
            );
        }
        // And the rules themselves are unique: one rule states the data type of one attribute.
        let mut rules = std::collections::BTreeSet::new();
        for row in ATTRIBUTE_TYPE_RULES {
            assert!(
                rules.insert(row.rule),
                "the rule `{}` appears twice in the table",
                row.rule
            );
        }
    }
}
