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
//! The list operations of the library panic on an index outside the list; the generated methods
//! check the index first and fail with a [`ValueFailure`](crate::error::ValueFailure) instead, so
//! no panic crosses the boundary.

/// Writes one list class of the generated layer.
///
/// * `$list` — the JavaScript class name (`SpeciesList`);
/// * `$rust` — the library type of the list element (`biodivine_lib_sbml::core::Species`);
/// * `$js` — the generated JavaScript class of the list element (`Species`), which must provide
///   `from_rust` and `inner_typed` (every generated typed class does).
#[macro_export]
macro_rules! sbml_wasm_list {
    ($list:ident, $rust:ty, $js:ident) => {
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

        #[wasm_bindgen::prelude::wasm_bindgen]
        impl $list {
            /// Empties the handle; every method of a freed list fails instead of trapping.
            pub fn free(&mut self) {
                self.inner = None;
            }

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
                list.insert(index as usize, value);
                Ok(())
            }

            /// Removes and returns the item at `index`.
            #[wasm_bindgen]
            pub fn remove(&self, index: u32) -> Result<$js, $crate::error::ValueFailure> {
                let list = self.this()?;
                // The checked read doubles as the index guard: the removal itself panics outside
                // the list, and this is the boundary that keeps that panic inside the library.
                match list.get_checked(index as usize) {
                    Some(_) => Ok(<$js>::from_rust(list.remove(index as usize))),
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
                self.this()?.push(value);
                Ok(())
            }

            /// Removes and returns the last item, or fails when the list is empty.
            #[wasm_bindgen]
            pub fn pop(&self) -> Result<$js, $crate::error::ValueFailure> {
                let list = self.this()?;
                let Some(index) = list.len().checked_sub(1) else {
                    return Err($crate::error::ValueFailure::new(
                        stringify!($list),
                        None,
                        "the list is empty; there is nothing to pop",
                    ));
                };
                match list.get_checked(index) {
                    Some(_) => Ok(<$js>::from_rust(list.pop())),
                    None => Err($crate::error::ValueFailure::new(
                        stringify!($list),
                        None,
                        "the list changed under the call",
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
