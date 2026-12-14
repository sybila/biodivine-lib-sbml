//! The shared members of every wrapper class of the generated layer.
//!
//! The generated classes (`src/generated/`) repeat the same handful of shapes hundreds of times:
//! a property getter, a property setter, a child getter. What each shape *does* is written once,
//! here, as generic helpers over the library's own view traits ([`XmlProperty`], [`XmlChild`]);
//! the generator emits one small method per member that calls the helper with the accessor's view.
//! A reviewer who wants to read what `getFoo()` actually does reads this file, not the generated
//! code. (The Python layer solves the same problem with a `class_macro.rs` macro and a text
//! equality check; `wasm-bindgen` has no macro inheritance to drive, so the shared code is
//! helpers instead of a macro, and the generator's own `--check` is what keeps the two in step.)
//!
//! The helpers carry the no-panic rule of the workbench specification (section 5.1, rule 3): every
//! library call that can fail arrives here as a `Result` and leaves as a [`ValueFailure`], which
//! the generated method turns into the [`SbmlValueError`] throw with [`js_result`]. The `_checked`
//! semantics are exposed under the plain names: nothing in this file can panic.
//!
//! [`SbmlValueError`]: crate::error::VALUE_ERROR_NAME

use biodivine_lib_sbml::xml::{XmlChild, XmlProperty, XmlWrapper};
use wasm_bindgen::convert::ReturnWasmAbi;
use wasm_bindgen::prelude::*;

use crate::error::{self, ValueFailure};
use crate::values::WasmValue;

/// Turns the `Result` of a helper into the value the generated method returns: the value on
/// success, the [`SbmlValueError`](crate::error::VALUE_ERROR_NAME) throw on failure.
///
/// This is the only place a helper result becomes a thrown value, so the failure model of the
/// whole layer is one function long.
pub fn js_result<T: ReturnWasmAbi>(result: Result<T, ValueFailure>) -> T {
    match result {
        Ok(value) => value,
        Err(failure) => wasm_bindgen::throw_val(failure.into_error()),
    }
}

/// [`js_result`] for the helpers whose success value is nothing: the generated setter methods
/// return `undefined` on success and throw on failure.
pub fn js_unit(result: Result<(), ValueFailure>) {
    match result {
        Ok(()) => (),
        Err(failure) => wasm_bindgen::throw_val(failure.into_error()),
    }
}

/// Reads one property attribute into a JavaScript value.
///
/// The result is `undefined` when the attribute is absent, the typed value when it is readable,
/// and a [`ValueFailure`] that carries the attribute name and the raw text when it is set but not
/// usable: an identifier that is not an identifier and an enumeration value the document does not
/// spell read as *absent* from the library's typed view (the attribute tables report them as their
/// own issue), so `get_raw` is what tells an absent attribute from a broken one.
pub fn prop_get<T: WasmValue, P: XmlProperty<T>>(view: &P) -> Result<JsValue, ValueFailure> {
    let attribute = view.simple_name().to_string();
    match view.get_checked() {
        Ok(Some(value)) => Ok(value.to_js()),
        Ok(None) => match view.get_raw() {
            Some(raw) => Err(ValueFailure::new(
                &attribute,
                Some(raw.clone()),
                format!("`{raw}` is not a valid {}", T::type_name()),
            )),
            None => Ok(JsValue::UNDEFINED),
        },
        Err(message) => Err(ValueFailure::new(&attribute, view.get_raw(), message)),
    }
}

/// Writes one property attribute from a JavaScript value.
///
/// `undefined` and `null` clear the attribute; any other value is converted by [`WasmValue`],
/// which fails on anything the type does not accept.
pub fn prop_set<T: WasmValue, P: XmlProperty<T>>(
    view: &P,
    value: &JsValue,
) -> Result<(), ValueFailure> {
    if value.is_undefined() || value.is_null() {
        return prop_clear(view);
    }
    let attribute = view.simple_name().to_string();
    let parsed = T::from_js(value)
        .map_err(|message| ValueFailure::new(&attribute, view.get_raw(), message))?;
    match <T as biodivine_lib_sbml::xml::XmlPropertyType>::set(&parsed) {
        Some(text) => view
            .set_raw(text)
            .map_err(|message| ValueFailure::new(&attribute, view.get_raw(), message)),
        // A type whose "written form" is the absence of the attribute (a value that equals the
        // document's default) writes as a clear, the same way the Rust `set_some` does.
        None => prop_clear(view),
    }
}

/// The write half of a *required* property: clearing it is refused, because a required attribute
/// that is missing makes the document invalid in a way the form cannot express.
pub fn prop_set_required<T: WasmValue, P: XmlProperty<T>>(
    view: &P,
    value: &JsValue,
) -> Result<(), ValueFailure> {
    if value.is_undefined() || value.is_null() {
        return Err(ValueFailure::new(
            view.simple_name(),
            None,
            "the attribute is required and cannot be cleared; pass `undefined` only for an \
             optional attribute",
        ));
    }
    prop_set(view, value)
}

/// Removes one property attribute from the element.
pub fn prop_clear<T: WasmValue, P: XmlProperty<T>>(view: &P) -> Result<(), ValueFailure> {
    let attribute = view.simple_name().to_string();
    view.clear()
        .map_err(|message| ValueFailure::new(&attribute, view.get_raw(), message))
}

/// The child element of a child view, or `None` when it is absent.
///
/// The raw element is what comes back: the generated code wraps it in the child class, which is
/// the one piece of information the helper cannot know.
pub fn child_get<T: XmlWrapper, C: XmlChild<T>>(
    view: &C,
) -> Option<biodivine_lib_sbml::xml::XmlElement> {
    XmlChild::get_raw(view)
}

/// Creates the list element of an optional list view if it does not exist, and returns it.
///
/// This is the `get_or_create` of the Rust view, in the list shape: the library implements
/// `XmlChildDefault` for every optional view over an `XmlList` (the list element is created as a
/// bare `listOf*` element), so no empty constructor is needed. The library documents the only
/// panic of the call (a child whose namespace cannot be declared) as out of reach for an accessor
/// of this crate's packages, and the workbench only creates children through accessors, so the
/// call is not guarded further.
pub fn child_create_list<
    E: XmlWrapper,
    C: biodivine_lib_sbml::xml::XmlChildDefault<biodivine_lib_sbml::xml::XmlList<E>>,
>(
    view: &C,
) -> biodivine_lib_sbml::xml::XmlList<E> {
    biodivine_lib_sbml::xml::XmlChildDefault::get_or_create(view)
}

/// Removes the child element of a child view, and returns what was removed (`None` when there was
/// nothing to remove).
pub fn child_clear<T: XmlWrapper, C: XmlChild<T>>(
    view: &C,
) -> Option<biodivine_lib_sbml::xml::XmlElement> {
    XmlChild::clear_raw(view)
}

/// The use-after-free throw of one class, as the closure form `unwrap_or_else` wants.
pub fn freed(class: &str) -> ! {
    wasm_bindgen::throw_val(error::freed_error(class))
}

/// The use-after-free throw of one class, in the `Result` shape the hand-written classes use.
pub fn freed_result<T>(class: &str) -> Result<T, ValueFailure> {
    Err(ValueFailure::new(
        class,
        None,
        format!(
            "this `{class}` object was freed; its methods throw instead of trapping, so a use \
             after free is recoverable"
        ),
    ))
}
