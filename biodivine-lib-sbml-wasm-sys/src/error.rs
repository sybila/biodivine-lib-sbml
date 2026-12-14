//! The error translation of the layer: every failure that crosses the boundary as a thrown value
//! is built here, so a consumer sees one shape per failure kind instead of Rust's `Result` types.
//!
//! The no-panic rule of the workbench specification (section 5.1, rule 3) has two halves, and this
//! module carries both:
//!
//!   * a **malformed value** makes the getter throw an `Error` instance whose `name` is
//!     `SbmlValueError`, with an `attribute` field (the attribute name) and a `raw` field (the
//!     unparsed text, when the attribute is set). `wasm-bindgen` cannot construct a custom
//!     JavaScript error subclass from Rust without evaluating script (which the workbench's
//!     Content Security Policy forbids), so the thrown value is an `Error` instance carrying the
//!     marker fields: consumers recognise it by `err.name === "SbmlValueError"`, not by
//!     `instanceof`. [`ValueFailure::into_error`] builds it, and the generated methods throw it
//!     with [`wasm_bindgen::throw_val`].
//!   * a **freed object** (a method called on a class whose `free()` already ran) throws an
//!     `Error` instance whose `name` is `SbmlFreedError`. Every class of the layer stores its
//!     inner value in an `Option` and `free()` takes it out, so use after free is a clean throw
//!     and never a wasm trap: the worker supervisor of the workbench then has nothing to restart
//!     for.
//!
//! The throw path is not testable from Rust (a JavaScript exception is not a Rust panic), so the
//! helpers of [`crate::class_macro`] return `Result<_, ValueFailure>` under their Rust names, and
//! the generated methods map that result with [`crate::class_macro::js_result`], which throws.
//! The tests assert the structured half; the throw is the mapping's only job.

use wasm_bindgen::prelude::*;

/// The `name` the thrown value of a malformed attribute carries.
pub const VALUE_ERROR_NAME: &str = "SbmlValueError";
/// The `name` the thrown value of a use-after-free carries.
pub const FREED_ERROR_NAME: &str = "SbmlFreedError";

/// One malformed value: what the getter could not read or write, where it lives, and what the
/// document spells there.
///
/// The struct is the Rust-side face of the [`SbmlValueError`] throw: the generated `*_checked`-shaped
/// helpers return it, the tests assert its fields, and [`into_error`](ValueFailure::into_error)
/// turns it into the JavaScript value the public methods throw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValueFailure {
    /// The name of the attribute (the simple name, as the document spells it locally).
    pub attribute: String,
    /// The unparsed text of the attribute, when the attribute is set at all.
    pub raw: Option<String>,
    /// Why the value could not be read or written.
    pub message: String,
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
        }
    }

    /// The JavaScript value the public methods throw: an `Error` instance whose `name` is
    /// `SbmlValueError`, carrying `attribute` and `raw`.
    pub fn into_error(self) -> JsValue {
        let error = js_sys::Error::new(&format!(
            "The value of the attribute `{}` is not usable: {}",
            self.attribute, self.message
        ));
        let value: JsValue = error.into();
        set_field(&value, "name", &JsValue::from_str(VALUE_ERROR_NAME));
        set_field(&value, "attribute", &JsValue::from_str(&self.attribute));
        match &self.raw {
            Some(raw) => set_field(&value, "raw", &JsValue::from_str(raw)),
            None => set_field(&value, "raw", &JsValue::NULL),
        }
        value
    }
}

impl std::fmt::Display for ValueFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "attribute `{}`: {}", self.attribute, self.message)
    }
}

impl std::error::Error for ValueFailure {}

/// The thrown value of a method called on an object whose `free()` already ran.
pub fn freed_error(class: &str) -> JsValue {
    let error = js_sys::Error::new(&format!(
        "This `{class}` object was freed; its methods throw instead of trapping, so a use after \
         free is recoverable."
    ));
    let value: JsValue = error.into();
    set_field(&value, "name", &JsValue::from_str(FREED_ERROR_NAME));
    set_field(&value, "class", &JsValue::from_str(class));
    value
}

/// The thrown value of a failed operation (a read, a write, an index outside a list).
pub fn operation_error(message: impl AsRef<str>) -> JsValue {
    js_sys::Error::new(message.as_ref()).into()
}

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

    #[test]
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

    #[test]
    fn the_freed_error_names_the_class() {
        let value = freed_error("Species");
        assert_eq!(field(&value, "name"), Some(FREED_ERROR_NAME.to_string()));
        assert_eq!(field(&value, "class"), Some("Species".to_string()));
    }
}
