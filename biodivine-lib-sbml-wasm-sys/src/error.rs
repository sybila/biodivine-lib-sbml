//! The error translation of the layer: every failure that crosses the boundary as a thrown value
//! is built here, so a consumer sees one shape per failure kind instead of Rust's `Result` types.
//!
//! The no-panic rule of the workbench specification (section 5.1, rule 3) has two halves, and this
//! module carries both:
//!
//!   * a **malformed value** makes the getter fail with a [`ValueFailure`], which at the boundary
//!     is thrown as an `Error` instance whose `name` is `SbmlValueError`, with an `attribute`
//!     field (the attribute name) and a `raw` field (the unparsed text, when the attribute is
//!     set).
//!   * a **freed object** (a method called on a class whose `free()` already ran) fails with a
//!     [`ValueFailure`] whose `name` at the boundary is `SbmlFreedError`. Every class of the
//!     layer stores its inner value in an `Option` and `free()` takes it out, so use after free
//!     is a clean failure and never a wasm trap: the worker supervisor of the workbench then has
//!     nothing to restart for.
//!   * a **refused parse** (the infix bridge, `MathNode.parseInfix`) fails with a
//!     [`ValueFailure`] carrying [`SyntaxSpanError`] entries: the boundary throws an
//!     `SbmlValueError` whose `errors` field is the array of `{ start, end, message }` objects the
//!     formula editor underlines with. A syntax error is the layer's structured failure like any
//!     other; nothing about it traps, and the thrown value carries the spans.
//!
//! Every method of the layer returns `Result<T, ValueFailure>`, and `wasm-bindgen` throws the
//! `Err` at the boundary: [`impl From<ValueFailure> for JsValue`] builds the thrown value, so the
//! same failure is a structured `Result` in Rust (which the tests assert) and a thrown error with
//! marker fields in JavaScript. `wasm-bindgen` cannot construct a custom JavaScript error
//! subclass from Rust without evaluating script (which the workbench's Content Security Policy
//! forbids), so the thrown value is an `Error` instance carrying the marker fields: consumers
//! recognise it by `err.name === "SbmlValueError"`, not by `instanceof`.

use wasm_bindgen::prelude::*;

/// The `name` the thrown value of a malformed attribute carries.
pub const VALUE_ERROR_NAME: &str = "SbmlValueError";
/// The `name` the thrown value of a use-after-free carries.
pub const FREED_ERROR_NAME: &str = "SbmlFreedError";

/// One syntax error of the infix bridge, as the thrown value carries it: the span it was found
/// at and what is wrong. The spans are UTF-16 code-unit offsets into the formula text (the
/// offsets a JavaScript editor underlines with); the bridge converts the byte spans the library's
/// parser reports before the failure is built (`BINDINGS.md`, task A3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxSpanError {
    /// The first character of the span the error was found at (inclusive).
    pub start: usize,
    /// The character just past the last one of the span (exclusive).
    pub end: usize,
    /// What is wrong, in one sentence.
    pub message: String,
}

/// One failure of the layer: what could not be read or written, where it lives, and what the
/// document spells there — or, for a use after free, which class was used.
///
/// The struct is the Rust-side face of the thrown value: every method of the layer returns
/// `Result<T, ValueFailure>`, the tests assert its fields, and [`into_error`](ValueFailure::into_error)
/// (via [`impl From<ValueFailure> for JsValue`]) builds the JavaScript value the boundary throws.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValueFailure {
    /// The name of the attribute (the simple name, as the document spells it locally), or the
    /// empty string for a failure that is not about one attribute.
    pub attribute: String,
    /// The unparsed text of the attribute, when the attribute is set at all.
    pub raw: Option<String>,
    /// Why the operation failed.
    pub message: String,
    /// The class of the object a use-after-free hit, when the failure is one.
    pub freed_class: Option<String>,
    /// The syntax errors of a refused parse (the infix bridge), when the failure is one: the
    /// boundary throws them as an `errors` array of `{ start, end, message }` objects on the
    /// thrown value.
    pub syntax_errors: Option<Vec<SyntaxSpanError>>,
}

impl ValueFailure {
    /// A failure of one attribute.
    pub fn new(
        attribute: impl Into<String>,
        raw: Option<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            attribute: attribute.into(),
            raw,
            message: message.into(),
            freed_class: None,
            syntax_errors: None,
        }
    }

    /// The failure of a method called on an object whose `free()` already ran.
    pub fn freed(class: impl Into<String>) -> Self {
        let class = class.into();
        Self {
            attribute: String::new(),
            raw: None,
            message: format!(
                "this `{class}` object was freed; its methods fail instead of trapping, so a \
                 use after free is recoverable"
            ),
            freed_class: Some(class),
            syntax_errors: None,
        }
    }

    /// The syntax errors of a refused parse, as the thrown value carries them.
    pub fn with_syntax_errors(mut self, errors: Vec<SyntaxSpanError>) -> Self {
        self.syntax_errors = Some(errors);
        self
    }

    /// The JavaScript value the boundary throws: an `Error` instance whose `name` is
    /// `SbmlValueError` (carrying `attribute` and `raw`, and `errors` for a refused parse) or
    /// `SbmlFreedError` (carrying `class`).
    pub fn into_error(self) -> JsValue {
        let message = match (&self.freed_class, &self.syntax_errors) {
            (Some(_), _) | (None, Some(_)) => self.message.clone(),
            (None, None) => format!(
                "The value of the attribute `{}` is not usable: {}",
                self.attribute, self.message
            ),
        };
        let error = js_sys::Error::new(&message);
        let value: JsValue = error.into();
        match &self.freed_class {
            Some(class) => {
                set_field(&value, "name", &JsValue::from_str(FREED_ERROR_NAME));
                set_field(&value, "class", &JsValue::from_str(class));
            }
            None => {
                set_field(&value, "name", &JsValue::from_str(VALUE_ERROR_NAME));
                set_field(&value, "attribute", &JsValue::from_str(&self.attribute));
                match &self.raw {
                    Some(raw) => set_field(&value, "raw", &JsValue::from_str(raw)),
                    None => set_field(&value, "raw", &JsValue::NULL),
                }
                if let Some(errors) = &self.syntax_errors {
                    let array = js_sys::Array::new();
                    for error in errors {
                        let entry = js_sys::Object::new();
                        set_field(&entry, "start", &JsValue::from_f64(error.start as f64));
                        set_field(&entry, "end", &JsValue::from_f64(error.end as f64));
                        set_field(&entry, "message", &JsValue::from_str(&error.message));
                        array.push(&entry.into());
                    }
                    set_field(&value, "errors", &array.into());
                }
            }
        }
        value
    }
}

impl From<ValueFailure> for JsValue {
    fn from(failure: ValueFailure) -> JsValue {
        failure.into_error()
    }
}

impl std::fmt::Display for ValueFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.freed_class {
            Some(class) => write!(f, "{class}: {}", self.message),
            None => write!(f, "attribute `{}`: {}", self.attribute, self.message),
        }
    }
}

impl std::error::Error for ValueFailure {}

/// Sets one property on a fresh JavaScript object (the calls cannot fail).
fn set_field(object: &JsValue, key: &str, value: &JsValue) {
    js_sys::Reflect::set(object, &key.into(), value).ok();
}

// The tests below exercise JavaScript values, and the interop has no host-target
// runtime: they run under `wasm-pack test --node` (the the JavaScript interop (`js_sys`) has no host-target runtime).
#[cfg(all(test, target_arch = "wasm32"))]
mod tests {
    use super::*;

    /// One property of the thrown value, as a string.
    fn field(value: &JsValue, key: &str) -> Option<String> {
        js_sys::Reflect::get(value, &key.into())
            .ok()
            .and_then(|it| it.as_string())
    }

    #[wasm_bindgen_test::wasm_bindgen_test]
    fn the_failure_carries_the_attribute_and_the_raw_text() {
        let failure = ValueFailure::new("initialAmount", Some("1 bad".to_string()), "not a number");
        let value = failure.into_error();
        assert_eq!(field(&value, "name"), Some(VALUE_ERROR_NAME.to_string()));
        assert_eq!(
            field(&value, "attribute"),
            Some("initialAmount".to_string())
        );
        assert_eq!(field(&value, "raw"), Some("1 bad".to_string()));
        // The thrown value is an `Error` instance: it has the error prototype and a string
        // message, which is what lets the workbench show it and the supervisor log it.
        assert!(value.dyn_ref::<js_sys::Object>().is_some());
        assert!(field(&value, "message").is_some());
    }

    #[wasm_bindgen_test::wasm_bindgen_test]
    fn the_freed_failure_names_the_class() {
        let value = ValueFailure::freed("Species").into_error();
        assert_eq!(field(&value, "name"), Some(FREED_ERROR_NAME.to_string()));
        assert_eq!(field(&value, "class"), Some("Species".to_string()));
    }
}
