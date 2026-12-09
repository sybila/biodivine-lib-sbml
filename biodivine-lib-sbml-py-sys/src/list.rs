//! [`PySbmlList`]: a typed list of child elements.
//!
//! In Rust a list is `XmlList<T>`, a generic container whose item type is a Rust type parameter. A
//! Python class cannot be generic over a Rust type parameter, so this module erases the parameter
//! behind a trait object: one `SbmlList` class serves every list, and the item type is recovered at
//! the boundary by the [`PySbmlClass`] implementation the wrapper classes get from their
//! declaration.
//!
//! The two directions are the reason the trait exists:
//!
//! * reading an item wraps the Rust child in its Python class (so `model.species[0]` is a
//!   `Species`, not an `Element`);
//! * writing an item unwraps the Python class back into the Rust wrapper, and a value of the wrong
//!   class is rejected with `TypeError` instead of being written into the document.

use std::sync::Arc;

use biodivine_lib_sbml::xml::{XmlElement, XmlList, XmlWrapper};
use pyo3::prelude::*;
use pyo3::types::{PyList, PySlice, PySliceMethods, PyType};
use pyo3::PyClass;

use crate::element::PyElement;
use crate::error::value_err;

/// A wrapper class: a Python class that stands for one Rust wrapper type.
///
/// The implementation is generated together with the class (see `src/generated/`), so the two
/// cannot drift apart: the `Rust` associated type is the type the class wraps, and `wrap`/`unwrap`
/// are the only two conversions the rest of the binding performs.
pub trait PySbmlClass: PyClass<BaseType = pyo3::PyAny> + Clone + Send + 'static {
    /// The Rust wrapper type this class stands for.
    type Rust: XmlWrapper + Clone + Send + Sync + 'static;

    /// Wraps a Rust wrapper in this class.
    fn from_rust(item: Self::Rust) -> Self;

    /// Unwraps this class back into the Rust wrapper it holds.
    fn into_rust(self) -> Self::Rust;

    /// Reads this class out of a Python value, or fails with `TypeError`.
    ///
    /// The generated implementation is `value.extract::<Self>()`, which is why the method exists:
    /// the extraction bound is only satisfiable for the concrete class, not for a type parameter.
    fn extract_py(value: &Bound<'_, PyAny>) -> PyResult<Self>;
}

/// What a `SbmlList` can do, independent of the item type.
trait AnySbmlList: Send + Sync {
    /// The wrapper class of the items, for the `item_type` attribute and for error messages.
    fn item_class<'py>(&self, py: Python<'py>) -> Bound<'py, PyType>;
    /// The `listOf…` element that holds the items.
    fn element(&self) -> PyElement;
    /// The number of items.
    fn len(&self) -> usize;
    /// The item at `index`, or `None` when the index is out of range.
    fn get(&self, py: Python<'_>, index: usize) -> PyResult<Option<Py<PyAny>>>;
    /// Every item, in document order.
    fn items(&self, py: Python<'_>) -> PyResult<Vec<Py<PyAny>>>;
    /// Whether `value` is one of the items, compared by the element it describes.
    fn contains(&self, value: &Bound<'_, PyAny>) -> bool;
    /// Appends an item.
    fn push(&self, py: Python<'_>, value: &Bound<'_, PyAny>) -> PyResult<()>;
    /// Inserts an item at `index` (`index == len` appends).
    fn insert(&self, py: Python<'_>, index: usize, value: &Bound<'_, PyAny>) -> PyResult<()>;
    /// Replaces the item at `index`, validating `value` before anything is removed.
    fn set(&self, py: Python<'_>, index: usize, value: &Bound<'_, PyAny>) -> PyResult<()>;
    /// Removes and returns the item at `index`.
    fn remove(&self, py: Python<'_>, index: usize) -> PyResult<Py<PyAny>>;
    /// Removes and returns the last item.
    fn pop(&self, py: Python<'_>) -> PyResult<Py<PyAny>>;
    /// Removes every item.
    fn clear(&self);
}

/// One erased list, for one item type.
struct TypedList<T: PySbmlClass> {
    inner: XmlList<T::Rust>,
}

impl<T: PySbmlClass> AnySbmlList for TypedList<T> {
    fn item_class<'py>(&self, py: Python<'py>) -> Bound<'py, PyType> {
        py.get_type::<T>()
    }

    fn element(&self) -> PyElement {
        PyElement::from(self.inner.xml_element().element().clone())
    }

    fn len(&self) -> usize {
        self.inner.len()
    }

    fn get(&self, py: Python<'_>, index: usize) -> PyResult<Option<Py<PyAny>>> {
        match self.inner.get_checked(index) {
            Some(item) => Ok(Some(wrap::<T>(py, item)?)),
            None => Ok(None),
        }
    }

    fn items(&self, py: Python<'_>) -> PyResult<Vec<Py<PyAny>>> {
        (0..self.inner.len())
            .filter_map(|index| self.inner.get_checked(index))
            .map(|item| wrap::<T>(py, item))
            .collect()
    }

    fn contains(&self, value: &Bound<'_, PyAny>) -> bool {
        // The items are wrapped afresh on every read, and a wrapper compares by identity, so
        // `==` would answer `False` for an item that is in the list. The element is what the two
        // wrappers have in common.
        let Ok(item) = T::extract_py(value) else {
            return false;
        };
        let needle = item.into_rust().xml_element().element().clone();
        (0..self.inner.len())
            .filter_map(|index| self.inner.get_checked(index))
            .any(|item| item.xml_element().element() == &needle)
    }

    fn push(&self, py: Python<'_>, value: &Bound<'_, PyAny>) -> PyResult<()> {
        let item = unwrap::<T>(py, value)?;
        self.attach(self.inner.len(), item)
    }

    fn insert(&self, py: Python<'_>, index: usize, value: &Bound<'_, PyAny>) -> PyResult<()> {
        if index > self.inner.len() {
            return Err(pyo3::exceptions::PyIndexError::new_err(format!(
                "insert index {index} is out of range for a list of {} items",
                self.inner.len()
            )));
        }
        let item = unwrap::<T>(py, value)?;
        self.attach(index, item)
    }

    fn set(&self, py: Python<'_>, index: usize, value: &Bound<'_, PyAny>) -> PyResult<()> {
        let item = unwrap::<T>(py, value)?;
        // Validate before mutating: a failed assignment leaves the list as it was.
        self.check_document(&item)?;
        self.inner.remove(index);
        self.attach(index, item)
    }

    fn remove(&self, py: Python<'_>, index: usize) -> PyResult<Py<PyAny>> {
        if index >= self.inner.len() {
            return Err(pyo3::exceptions::PyIndexError::new_err(format!(
                "remove index {index} is out of range for a list of {} items",
                self.inner.len()
            )));
        }
        wrap::<T>(py, self.inner.remove(index))
    }

    fn pop(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        if self.inner.is_empty() {
            return Err(pyo3::exceptions::PyIndexError::new_err(
                "pop from an empty list",
            ));
        }
        wrap::<T>(py, self.inner.pop())
    }

    fn clear(&self) {
        while !self.inner.is_empty() {
            self.inner.remove(0);
        }
    }
}

impl<T: PySbmlClass> TypedList<T> {
    /// Fails unless `item` belongs to the document of this list.
    fn check_document(&self, item: &T::Rust) -> PyResult<()> {
        if item.xml_element().element().document() != self.inner.xml_element().element().document()
        {
            return Err(value_err(
                "the item belongs to another document".to_string(),
            ));
        }
        Ok(())
    }

    /// Inserts an unwrapped item, moving it when it is already in this list.
    ///
    /// An element is in the tree once. When the item is already here, it is taken out first: the
    /// underlying insert computes its index after detaching the child, so passing a child that is
    /// already in the tree would panic.
    fn attach(&self, index: usize, item: T::Rust) -> PyResult<()> {
        self.check_document(&item)?;
        let needle = item.xml_element().element().clone();
        let mut index = index.min(self.inner.len());
        if let Some(position) = (0..self.inner.len()).find(|position| {
            self.inner
                .get_checked(*position)
                .map(|item| item.xml_element().element() == &needle)
                .unwrap_or(false)
        }) {
            self.inner.remove(position);
            if position < index {
                index -= 1;
            }
        }
        self.inner.insert(index, item);
        Ok(())
    }
}

/// Wraps a Rust item in its Python class.
fn wrap<T: PySbmlClass>(py: Python<'_>, item: T::Rust) -> PyResult<Py<PyAny>> {
    Ok(Py::new(py, T::from_rust(item))?.into_any())
}

/// Unwraps a Python item back into its Rust wrapper.
fn unwrap<T: PySbmlClass>(py: Python<'_>, value: &Bound<'_, PyAny>) -> PyResult<T::Rust> {
    let item = T::extract_py(value).map_err(|_| {
        pyo3::exceptions::PyTypeError::new_err(format!(
            "expected an object of class `{}`, got `{}`",
            py.get_type::<T>()
                .name()
                .map(|it| it.to_string())
                .unwrap_or_default(),
            value
                .get_type()
                .name()
                .map(|it| it.to_string())
                .unwrap_or_else(|_| "?".to_string())
        ))
    })?;
    Ok(item.into_rust())
}

/// A list of SBML child elements.
///
/// The list is a live view of the document, not a copy: reading an item reads the element, and
/// appending, inserting or removing an item edits the document. Every item is returned as its
/// typed class.
///
/// It behaves like a Python sequence - `len`, integer indexing with negative indices, slicing,
/// iteration and `in` - with three differences worth knowing:
///
/// * iteration is a snapshot: the items are collected when the iterator is created, so appending
///   to the list inside a `for` loop does not extend the loop;
/// * an item is a live handle to its element, so a change made through it is visible in the
///   document, and a change made to the document is visible through it;
/// * `in` compares the element each wrapper describes, because two reads of the same item are two
///   different wrapper objects (the wrappers themselves compare by identity).
///
/// An element appears in the tree at most once: appending or inserting an item that is already in
/// the list moves it rather than duplicating it.
///
/// A slice returns a plain Python list (a snapshot); it is not a second view of the document, and
/// slicing is read-only (a slice cannot be assigned or deleted). There is no `index`, `count` or
/// `extend`.
///
/// The list is `frozen`: an attribute cannot be assigned on it, while the document behind it can
/// still be edited.
#[pyclass(
    name = "SbmlList",
    module = "biodivine_sys.sbml",
    frozen,
    from_py_object
)]
#[derive(Clone)]
pub struct PySbmlList {
    inner: Arc<dyn AnySbmlList>,
}

impl PySbmlList {
    /// Erases the item type of a Rust list.
    pub(crate) fn new<T: PySbmlClass>(inner: XmlList<T::Rust>) -> Self {
        PySbmlList {
            inner: Arc::new(TypedList::<T> { inner }),
        }
    }

    /// The Rust list of this object, for a constructor that takes one.
    ///
    /// A constructor such as `Curve::new(document, segments)` takes the list itself rather than
    /// items, so the binding hands it the list element behind this object.
    pub(crate) fn rust_list<T: XmlWrapper>(&self) -> XmlList<T> {
        XmlList::from(XmlElement::new(self.inner.element().rust_element().clone()))
    }
}

/// Resolves an index for a read, a write or a deletion: a negative index counts from the end.
fn checked_index(len: usize, index: isize, message: &str) -> PyResult<usize> {
    let len = isize::try_from(len).expect("a list length fits in an isize");
    let index = if index < 0 { len + index } else { index };
    if index < 0 || index >= len {
        return Err(pyo3::exceptions::PyIndexError::new_err(message.to_string()));
    }
    Ok(usize::try_from(index).expect("the index is non-negative"))
}

/// Resolves an index for an insertion, with the clamping `list.insert` defines: a negative index
/// counts from the end, an index below zero inserts at the front, one above the length appends.
fn insertion_index(len: usize, index: isize) -> usize {
    let len = isize::try_from(len).expect("a list length fits in an isize");
    let index = if index < 0 { len + index } else { index };
    usize::try_from(index.clamp(0, len)).expect("the clamped index is in range")
}

#[pymethods]
impl PySbmlList {
    fn __len__(&self) -> usize {
        self.inner.len()
    }

    fn __getitem__(&self, py: Python<'_>, index: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        if let Ok(index) = index.extract::<isize>() {
            let index = checked_index(self.inner.len(), index, "list index out of range")?;
            return self
                .inner
                .get(py, index)?
                .ok_or_else(|| pyo3::exceptions::PyIndexError::new_err("list index out of range"));
        }
        if let Ok(slice) = index.cast::<PySlice>() {
            let len = isize::try_from(self.inner.len()).expect("a list length fits in an isize");
            let indices = slice.indices(len)?;
            let mut items = Vec::with_capacity(indices.slicelength);
            let mut position = indices.start;
            for _ in 0..indices.slicelength {
                // Every index the slice yields is in range, so the `else` only keeps the FFI path
                // free of a panic.
                if let Some(item) = self.inner.get(
                    py,
                    usize::try_from(position).expect("a slice index is in range"),
                )? {
                    items.push(item);
                }
                position += indices.step;
            }
            return Ok(PyList::new(py, items)?.into_any().unbind());
        }
        Err(pyo3::exceptions::PyTypeError::new_err(format!(
            "list indices must be integers or slices, not {}",
            index
                .get_type()
                .name()
                .map(|it| it.to_string())
                .unwrap_or_else(|_| "?".to_string())
        )))
    }

    fn __iter__(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let items = PyList::new(py, self.inner.items(py)?)?;
        Ok(items.call_method0("__iter__")?.unbind())
    }

    fn __setitem__(&self, py: Python<'_>, index: isize, value: &Bound<'_, PyAny>) -> PyResult<()> {
        let index = checked_index(
            self.inner.len(),
            index,
            "list assignment index out of range",
        )?;
        self.inner.set(py, index, value)
    }

    fn __delitem__(&self, py: Python<'_>, index: isize) -> PyResult<()> {
        let index = checked_index(self.inner.len(), index, "list index out of range")?;
        self.inner.remove(py, index).map(|_| ())
    }

    fn __contains__(&self, value: &Bound<'_, PyAny>) -> bool {
        self.inner.contains(value)
    }

    /// Appends an item to the end of the list.
    fn append(&self, py: Python<'_>, value: &Bound<'_, PyAny>) -> PyResult<()> {
        self.inner.push(py, value)
    }

    /// Inserts an item before `index`.
    ///
    /// A negative index counts from the end; an index past the end appends (the Python
    /// `list.insert` rule).
    fn insert(&self, py: Python<'_>, index: isize, value: &Bound<'_, PyAny>) -> PyResult<()> {
        self.inner
            .insert(py, insertion_index(self.inner.len(), index), value)
    }

    /// Removes and returns the item at `index` (the last item when no index is given).
    #[pyo3(signature = (index = None))]
    fn pop(&self, py: Python<'_>, index: Option<isize>) -> PyResult<Py<PyAny>> {
        match index {
            None => self.inner.pop(py),
            Some(index) => {
                let index = checked_index(self.inner.len(), index, "pop index out of range")?;
                self.inner.remove(py, index)
            }
        }
    }

    /// Removes every item.
    fn clear(&self) {
        self.inner.clear();
    }

    /// The class of the items of this list.
    #[getter]
    fn item_type<'py>(&self, py: Python<'py>) -> Bound<'py, PyType> {
        self.inner.item_class(py)
    }

    /// The element that holds the items (the `listOf…` element).
    #[getter]
    fn element(&self) -> PyElement {
        self.inner.element()
    }

    fn __repr__(&self, py: Python<'_>) -> String {
        let class = self.inner.item_class(py);
        let name = class.name().map(|it| it.to_string()).unwrap_or_default();
        format!("SbmlList[{name}]({} items)", self.inner.len())
    }
}
