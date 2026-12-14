//! How an attribute value crosses the boundary: one trait, [`WasmValue`], implemented for every
//! value type the library's attribute tables use.
//!
//! The conversions follow the workbench specification (section 5.1, rules 3–5):
//!
//!   * `SId`, `MetaId` and `SboTerm` cross as strings and are validated on the way in; an invalid
//!     value throws with a message that explains the syntax.
//!   * numbers cross as JS `number` (a numeric string is accepted too, so a form field can hand
//!     over what it holds), booleans as `boolean` (the strings `"true"`/`"false"` too), and the
//!     enumerations as the strings the document spells.
//!   * a malformed value never escapes as a Rust panic: it becomes the [`SbmlValueError`] of the
//!     [`crate::error`] module, which carries the attribute name and the raw text.
//!
//! [`SbmlValueError`]: crate::error::VALUE_ERROR_NAME

use biodivine_lib_sbml::core::{MetaId, SId, SboTerm};
use biodivine_lib_sbml::xml::XmlPropertyType;
use wasm_bindgen::prelude::*;

/// One attribute value type of the library, and how it crosses the boundary as a JavaScript value.
///
/// Every implementation covers both directions and neither can panic: the read half turns the
/// library's `Result` into a failure message, the write half turns a JavaScript value into the
/// Rust type or fails with one.
pub trait WasmValue: XmlPropertyType {
    /// The name of the type in error messages (the Rust spelling).
    fn type_name() -> &'static str;

    /// The value as a JavaScript value: strings, numbers, booleans, exactly as the document spells
    /// them.
    fn to_js(&self) -> JsValue;

    /// Reads one JavaScript value into the Rust type, throwing [`SbmlValueError`] on anything
    /// that is not one.
    ///
    /// [`SbmlValueError`]: crate::error::VALUE_ERROR_NAME
    fn from_js(value: &JsValue) -> Result<Self, String>
    where
        Self: Sized;
}

impl WasmValue for String {
    fn type_name() -> &'static str {
        "String"
    }

    fn to_js(&self) -> JsValue {
        JsValue::from_str(self)
    }

    fn from_js(value: &JsValue) -> Result<Self, String> {
        value
            .as_string()
            .ok_or_else(|| "expected a string value".to_string())
    }
}

impl WasmValue for bool {
    fn type_name() -> &'static str {
        "bool"
    }

    fn to_js(&self) -> JsValue {
        JsValue::from_bool(*self)
    }

    fn from_js(value: &JsValue) -> Result<Self, String> {
        if let Some(boolean) = value.as_bool() {
            return Ok(boolean);
        }
        match value.as_string().as_deref() {
            Some("true") => Ok(true),
            Some("false") => Ok(false),
            _ => Err("expected a boolean value (or the string \"true\"/\"false\")".to_string()),
        }
    }
}

impl WasmValue for f64 {
    fn type_name() -> &'static str {
        "f64"
    }

    fn to_js(&self) -> JsValue {
        JsValue::from_f64(*self)
    }

    fn from_js(value: &JsValue) -> Result<Self, String> {
        if let Some(number) = value.as_f64() {
            return Ok(number);
        }
        match value.as_string() {
            // A form field hands over its text: scientific notation and the other XML Schema
            // spellings of a double parse through Rust's own reader, which is the one the library
            // reads with.
            Some(text) => text
                .trim()
                .parse::<f64>()
                .map_err(|_| format!("`{text}` is not a number")),
            None => Err("expected a number".to_string()),
        }
    }
}

impl WasmValue for u32 {
    fn type_name() -> &'static str {
        "u32"
    }

    fn to_js(&self) -> JsValue {
        JsValue::from_f64(*self as f64)
    }

    fn from_js(value: &JsValue) -> Result<Self, String> {
        if let Some(number) = value.as_f64() {
            return u32_from_f64(number);
        }
        match value.as_string() {
            Some(text) => text
                .trim()
                .parse::<u32>()
                .map_err(|_| format!("`{text}` is not a whole number")),
            None => Err("expected a whole number".to_string()),
        }
    }
}

/// The integer half of [`WasmValue for u32`], shared by both accepted spellings.
fn u32_from_f64(number: f64) -> Result<u32, String> {
    if number.fract() != 0.0 || !(u32::MIN as f64..=u32::MAX as f64).contains(&number) {
        return Err(format!(
            "`{number}` is not a whole number in the range of a 32-bit unsigned integer"
        ));
    }
    Ok(number as u32)
}

/// The identifier newtypes: they cross as strings and are validated on the way in. The message of
/// a rejected value explains the syntax the library's own pattern enforces (workbench spec,
/// section 5.1, rule 5), because the library's conversion names the type but not the pattern.
macro_rules! identifier_type {
    ($rust:ty, $name:literal, $syntax:literal) => {
        impl WasmValue for $rust {
            fn type_name() -> &'static str {
                $name
            }

            fn to_js(&self) -> JsValue {
                JsValue::from_str(self.as_str())
            }

            fn from_js(value: &JsValue) -> Result<Self, String> {
                let text = value
                    .as_string()
                    .ok_or_else(|| "expected a string value".to_string())?;
                <$rust>::try_from(text.as_str())
                    .map_err(|_| format!("`{text}` is not a valid {}: {}", $name, $syntax))
            }
        }
    };
}

identifier_type!(
    SId,
    "SId",
    "it must start with a letter or an underscore and continue with letters, digits or underscores"
);
identifier_type!(
    MetaId,
    "MetaId",
    "it must be an XML 1.0 ID: it starts with a letter, an underscore or a colon, and continues \
     with letters, digits, dots, hyphens, underscores or colons"
);
identifier_type!(
    SboTerm,
    "SboTerm",
    "it is the literal prefix `SBO:` followed by exactly seven digits, as in `SBO:0000000`"
);

/// The value enumerations: they cross as the strings the document spells, read and written through
/// their [`XmlPropertyType`] conversion, so the binding and the library can never disagree about
/// the spelling of a value.
macro_rules! enum_value_type {
    ($rust:ty, $name:literal) => {
        impl WasmValue for $rust {
            fn type_name() -> &'static str {
                $name
            }

            fn to_js(&self) -> JsValue {
                // `XmlPropertyType::set` is the spelling the document uses; every enumeration of
                // this crate spells every one of its values, so the fallback is unreachable, and
                // `Display` is the same string anyway.
                JsValue::from_str(
                    &<Self as XmlPropertyType>::set(self).unwrap_or_else(|| self.to_string()),
                )
            }

            fn from_js(value: &JsValue) -> Result<Self, String> {
                let text = value
                    .as_string()
                    .ok_or_else(|| "expected a string value".to_string())?;
                // An enumeration reads a value it does not know as absent or as an error (the
                // same contract as `SId`: the attribute tables report the malformed attribute as
                // their own issue); for a *write* there is no "absent", so both become the
                // failure.
                match <Self as XmlPropertyType>::try_get(Some(text.trim())) {
                    Ok(Some(value)) => Ok(value),
                    _ => Err(format!(
                        "`{text}` is not one of the values the document spells for {}",
                        <Self as WasmValue>::type_name()
                    )),
                }
            }
        }
    };
}

enum_value_type!(biodivine_lib_sbml::core::BaseUnit, "BaseUnit");
enum_value_type!(biodivine_lib_sbml::math::CnType, "CnType");
enum_value_type!(biodivine_lib_sbml::constraint::FbcType, "FbcType");
enum_value_type!(biodivine_lib_sbml::groups::GroupKind, "GroupKind");
enum_value_type!(biodivine_lib_sbml::layout::Role, "Role");
enum_value_type!(biodivine_lib_sbml::layout::XsiType, "LayoutXsiType");
enum_value_type!(biodivine_lib_sbml::multi::Relation, "Relation");
enum_value_type!(
    biodivine_lib_sbml::multi::RepresentationType,
    "RepresentationType"
);
enum_value_type!(biodivine_lib_sbml::multi::BindingStatus, "BindingStatus");
enum_value_type!(biodivine_lib_sbml::qual::Sign, "Sign");
enum_value_type!(
    biodivine_lib_sbml::qual::TransitionInputEffect,
    "TransitionInputEffect"
);
enum_value_type!(
    biodivine_lib_sbml::qual::TransitionOutputEffect,
    "TransitionOutputEffect"
);

// The tests below exercise JavaScript values, and the interop has no host-target
// runtime: they run under `wasm-pack test --node` (the the `JsValue` interop has no host-target runtime).
#[cfg(all(test, target_arch = "wasm32"))]
mod tests {
    use super::*;

    #[wasm_bindgen_test::wasm_bindgen_test]
    fn numbers_accept_both_spellings() {
        assert_eq!(
            <f64 as WasmValue>::from_js(&JsValue::from_f64(2.5)).unwrap(),
            2.5
        );
        assert_eq!(<f64 as WasmValue>::from_js(&"1e3".into()).unwrap(), 1000.0);
        assert!(<f64 as WasmValue>::from_js(&"1 bad".into()).is_err());
        assert_eq!(
            <u32 as WasmValue>::from_js(&JsValue::from_f64(7.0)).unwrap(),
            7
        );
        assert!(<u32 as WasmValue>::from_js(&JsValue::from_f64(7.5)).is_err());
    }

    #[wasm_bindgen_test::wasm_bindgen_test]
    fn identifiers_validate_on_the_way_in() {
        assert_eq!(
            <SId as WasmValue>::from_js(&"glucose".into())
                .unwrap()
                .as_str(),
            "glucose"
        );
        // The rejected message explains the syntax (workbench spec, section 5.1, rule 5), it is
        // not the library's bare "does not represent a valid SId".
        let failure = <SId as WasmValue>::from_js(&"1 bad".into()).unwrap_err();
        assert!(
            failure.contains("letter"),
            "the syntax is explained: {failure}"
        );
        assert!(<MetaId as WasmValue>::from_js(&"_meta1".into()).is_ok());
        let failure = <MetaId as WasmValue>::from_js(&"1 bad".into()).unwrap_err();
        assert!(
            failure.contains("XML 1.0 ID"),
            "the syntax is explained: {failure}"
        );
        assert!(<SboTerm as WasmValue>::from_js(&"SBO:0000000".into()).is_ok());
        let failure = <SboTerm as WasmValue>::from_js(&"SBML:0000000".into()).unwrap_err();
        assert!(
            failure.contains("SBO:"),
            "the syntax is explained: {failure}"
        );
    }

    #[wasm_bindgen_test::wasm_bindgen_test]
    fn enumerations_cross_as_the_document_spells() {
        use biodivine_lib_sbml::qual::Sign;
        let value = <Sign as WasmValue>::from_js(&"positive".into()).unwrap();
        assert_eq!(value.to_js().as_string().unwrap(), "positive");
        assert!(<Sign as WasmValue>::from_js(&"nonsense".into()).is_err());
    }
}
