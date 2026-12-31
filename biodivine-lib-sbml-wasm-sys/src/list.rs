//! The list classes of the generated layer: one `FooList` class per list element type.
//!
//! A list accessor of a typed class (workbench spec, section 5.1, rule 2) returns the library's
//! [`XmlList`] view of one `listOf*` element. The view borrows nothing — the list handle owns its
//! element — so the generated layer wraps it in a class of its own, and this module is the single
//! place that writes what every list class does: `length()`, `get(i)`, `insert(i, v)`,
//! `remove(i)`, `push(v)`, `pop()` and `items()`.
//!
//! The generator emits one [`sbml_wasm_list!`] invocation per list element type; the invocations
//! live in `src/generated/` beside the classes that return the lists.
//!
//! The panicking list operations of the library panic on an index outside the list, and on a
//! value that cannot be attached to it (one of another document, or an ancestor of the list);
//! the generated methods use the library's checked operations (`get_checked`, `insert_checked`,
//! `push_checked`, `remove_checked`, `pop_checked`) and fail with a
//! [`ValueFailure`](crate::error::ValueFailure) instead, so no panic crosses the boundary.
//! `insert` still rejects an index past the end of the list, unlike `insert_checked`, which
//! appends there: the JavaScript surface keeps the stricter rule.

/// Writes one list class of the generated layer.
///
/// * `$list` — the JavaScript class name (`SpeciesList`);
/// * `$rust` — the library type of the list element (`biodivine_lib_sbml::core::Species`);
/// * `$js` — the generated JavaScript class of the list element (`Species`), which must provide
///   `from_rust` and `inner_typed` (every generated typed class does).
#[macro_export]
macro_rules! sbml_wasm_list {
    ($list:ident, $rust:ty, $js:ident) => {
        #[doc = concat!(
                    "A `<listOf..>` container of `", stringify!($js), "` items, as a typed list: ",
                    "indexed reads, insertion, removal and iteration that fail instead of trapping."
                )]
        #[wasm_bindgen::prelude::wasm_bindgen]
        pub struct $list {
            inner: Option<biodivine_lib_sbml::xml::XmlList<$rust>>,
        }

        impl $list {
            /// Wraps a library list handle.
            pub(crate) fn from_rust(inner: biodivine_lib_sbml::xml::XmlList<$rust>) -> Self {
                Self { inner: Some(inner) }
            }

            /// The library handle, or the failure of a freed object.
            fn this(
                &self,
            ) -> Result<&biodivine_lib_sbml::xml::XmlList<$rust>, $crate::error::ValueFailure> {
                match &self.inner {
                    Some(inner) => Ok(inner),
                    None => Err($crate::error::ValueFailure::freed(stringify!($list))),
                }
            }

        }

        impl $list {
            /// Empties the handle, for a Rust caller: every later method fails instead of
            /// trapping. It is not exported: JavaScript's `free()` is the one `wasm-bindgen`
            /// generates, which releases the object.
            pub fn free(&mut self) {
                self.inner = None;
            }
        }

        #[wasm_bindgen::prelude::wasm_bindgen]
        impl $list {
            /// The number of items in the list.
            #[wasm_bindgen]
            pub fn length(&self) -> Result<u32, $crate::error::ValueFailure> {
                Ok(self.this()?.len() as u32)
            }

            /// The item at `index`, or a failure when the index is outside the list.
            #[wasm_bindgen]
            pub fn get(&self, index: u32) -> Result<$js, $crate::error::ValueFailure> {
                let list = self.this()?;
                match list.get_checked(index as usize) {
                    Some(item) => Ok(<$js>::from_rust(item)),
                    None => Err($crate::error::ValueFailure::new(
                        stringify!($list),
                        None,
                        format!(
                            "no item at index {index} in a list of {} item(s)",
                            list.len()
                        ),
                    )),
                }
            }

            /// Inserts `value` at `index`, shifting the later items.
            #[wasm_bindgen]
            pub fn insert(
                &self,
                index: u32,
                value: &$js,
            ) -> Result<(), $crate::error::ValueFailure> {
                let list = self.this()?;
                let value = value.inner_typed()?;
                if index as usize > list.len() {
                    return Err($crate::error::ValueFailure::new(
                        stringify!($list),
                        None,
                        format!("index {index} is outside a list of {} item(s)", list.len()),
                    ));
                }
                // A JavaScript caller reaches every attachment failure (a handle kept
                // across a re-parse belongs to the old document), so the checked
                // insertion reports it instead of panicking.
                list.insert_checked(index as usize, value)
                    .map_err(|error| {
                        $crate::error::ValueFailure::refused(stringify!($list), error)
                    })
            }

            /// Removes and returns the item at `index`.
            #[wasm_bindgen]
            pub fn remove(&self, index: u32) -> Result<$js, $crate::error::ValueFailure> {
                let list = self.this()?;
                match list.remove_checked(index as usize) {
                    Some(item) => Ok(<$js>::from_rust(item)),
                    None => Err($crate::error::ValueFailure::new(
                        stringify!($list),
                        None,
                        format!(
                            "no item at index {index} in a list of {} item(s)",
                            list.len()
                        ),
                    )),
                }
            }

            /// Appends `value` to the end of the list.
            #[wasm_bindgen]
            pub fn push(&self, value: &$js) -> Result<(), $crate::error::ValueFailure> {
                let value = value.inner_typed()?;
                self.this()?
                    .push_checked(value)
                    .map_err(|error| {
                        $crate::error::ValueFailure::refused(stringify!($list), error)
                    })
            }

            /// Removes and returns the last item, or fails when the list is empty.
            #[wasm_bindgen]
            pub fn pop(&self) -> Result<$js, $crate::error::ValueFailure> {
                let list = self.this()?;
                match list.pop_checked() {
                    Some(item) => Ok(<$js>::from_rust(item)),
                    None => Err($crate::error::ValueFailure::new(
                        stringify!($list),
                        None,
                        "the list is empty; there is nothing to pop",
                    )),
                }
            }

            /// Every item, in document order.
            #[wasm_bindgen]
            pub fn items(&self) -> Result<Vec<$js>, $crate::error::ValueFailure> {
                Ok(self
                    .this()?
                    .as_vec()
                    .into_iter()
                    .map(<$js>::from_rust)
                    .collect())
            }
        }
    };
}
