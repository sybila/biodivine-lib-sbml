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
//! The list operations of the library panic on an index outside the list, and on a value that
//! cannot be attached to it (one of another document, or an ancestor of the list); the generated
//! methods check the index first and attach through the DOM's checked operations, failing with a
//! [`ValueFailure`](crate::error::ValueFailure) instead, so no panic crosses the boundary.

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

            /// Places `value` before the item at `index`, or after every child of the list when
            /// `index` is `None` (or the length of the list).
            ///
            /// The library's `XmlList::insert` panics when the value cannot be attached: it
            /// belongs to another document, it is the list itself or one of its ancestors, or it
            /// is the document root. A JavaScript caller reaches every one of those cases (a
            /// handle kept across a re-parse belongs to the old document), so the attachment goes
            /// through the DOM's checked operations and the refusal comes back as a
            /// [`ValueFailure`](crate::error::ValueFailure), the way the Python layer's list does.
            fn attach(
                list: &biodivine_lib_sbml::xml::XmlList<$rust>,
                index: Option<usize>,
                value: $rust,
            ) -> Result<(), $crate::error::ValueFailure> {
                use biodivine_lib_sbml::xml::XmlWrapper;
                if !<$rust as XmlWrapper>::is_list_item(value.xml_element()) {
                    return Err($crate::error::ValueFailure::new(
                        stringify!($list),
                        None,
                        "the value is not an item of this list",
                    ));
                }
                let child = value.xml_element().element().node();
                let parent = list.xml_element().element();
                // The DOM moves the item relative to a sibling in one operation, including when
                // both elements are already in this list.
                match index.and_then(|index| list.get_checked(index)) {
                    Some(sibling) => {
                        parent.insert_before_checked(sibling.xml_element().element().node(), child)
                    }
                    None => parent.append_child_checked(child),
                }
                .map_err(|error| {
                    $crate::error::ValueFailure::refused(stringify!($list), error)
                })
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
                Self::attach(list, Some(index as usize), value)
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
                Self::attach(self.this()?, None, value)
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
