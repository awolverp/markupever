//! PyO3 dict-like live view over an element's deduplicated attributes.

use crate::internal::pyutils;
use crate::python::from_pyobject;
use crate::treedom;

use super::NodeState;
use super::PyElement;
use super::PyQualName;

/// Dict-like live view over an `Element`'s attributes.
///
/// Attribute names are unique by expanded name (namespace URI and local name);
/// the prefix is ignored during lookups, updates, and removals.
#[pyo3::pyclass(name = "ElementAttrs", module = "markupever.dom", immutable_type, frozen)]
#[derive(Clone)]
#[repr(transparent)]
pub struct PyElementAttrs(pub NodeState);

#[pyo3::pymethods]
impl PyElementAttrs {
    /// Creates a live `ElementAttrs` view bound to `element`.
    #[new]
    fn __new__(element: pyo3::PyRef<'_, PyElement>) -> Self {
        Self(PyElement::to_inner(&element).clone())
    }

    /// Returns the value for `key` if present, otherwise `default`.
    #[pyo3(signature=(key, default=None))]
    fn get<'py>(
        &self,
        py: pyo3::Python<'py>,
        key: from_pyobject::IntoQualName,
        default: Option<pyo3::Py<pyo3::PyAny>>,
    ) -> pyo3::PyResult<pyo3::Py<pyo3::PyAny>> {
        let node_data = self.0.get_data()?;

        match &*node_data {
            treedom::NodeData::Element(el) => match el.attrs.get(&key.0) {
                Some(val) => Ok(pyo3::types::PyString::new(py, val).into_any().unbind()),
                None => Ok(default.unwrap_or_else(|| py.None())),
            },
            _ => unreachable!(),
        }
    }

    /// Removes `key` and returns its value, or returns `default` if provided.
    ///
    /// Raises `KeyError` if `key` is absent and no `default` was given.
    #[pyo3(signature=(key, default=from_pyobject::Maybe::Undefined))]
    fn pop<'py>(
        &self,
        py: pyo3::Python<'py>,
        key: from_pyobject::IntoQualName,
        default: from_pyobject::Maybe<pyo3::Py<pyo3::PyAny>>,
    ) -> pyo3::PyResult<pyo3::Py<pyo3::PyAny>> {
        let mut node_data = self.0.get_data()?;

        match &mut *node_data {
            treedom::NodeData::Element(el) => match el.attrs.remove(&key.0) {
                Some(val) => Ok(pyo3::types::PyString::new(py, &val).into_any().unbind()),
                None => match default {
                    from_pyobject::Maybe::Defined(d) => Ok(d),
                    from_pyobject::Maybe::Undefined => {
                        Err(pyo3::exceptions::PyKeyError::new_err(PyQualName(key.0)))
                    }
                },
            },
            _ => unreachable!(),
        }
    }

    /// Removes all attributes from the element.
    fn clear(&self) -> pyo3::PyResult<()> {
        let mut node_data = self.0.get_data()?;

        match &mut *node_data {
            treedom::NodeData::Element(el) => {
                el.attrs.clear();
                Ok(())
            }
            _ => unreachable!(),
        }
    }

    /// Returns a shallow copy of the attributes as a `dict[QualName, str]` in insertion order.
    fn to_dict<'py>(&self, py: pyo3::Python<'py>) -> pyo3::PyResult<pyutils::BoundObject<'py>> {
        // Clone cheap atom/refcount handles under the lock and release it before
        // invoking Python constructors/dict insertion under `gil_used = false`.
        let entries: Vec<(html5ever::QualName, treedom::AtomicTendril)> = {
            let node_data = self.0.get_data()?;

            match &*node_data {
                treedom::NodeData::Element(el) => {
                    el.attrs.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
                }
                _ => unreachable!(),
            }
        };

        unsafe {
            pyutils::iterator_to_dict(
                py,
                entries.into_iter().map(|(key, val)| {
                    let key = pyo3::Bound::new(py, PyQualName(key))?;
                    let val = pyo3::types::PyString::new(py, &val);

                    Ok((key.into_ptr(), val.into_ptr()))
                }),
            )
        }
    }

    /// Returns the number of attributes on the element.
    fn __len__(&self) -> pyo3::PyResult<usize> {
        let node_data = self.0.get_data()?;

        match &*node_data {
            treedom::NodeData::Element(el) => Ok(el.attrs.len()),
            _ => unreachable!(),
        }
    }

    /// Returns the value of attribute `key`, raising `KeyError` if absent.
    fn __getitem__(&self, key: from_pyobject::IntoQualName) -> pyo3::PyResult<String> {
        let node_data = self.0.get_data()?;

        match &*node_data {
            treedom::NodeData::Element(el) => el
                .attrs
                .get(&key.0)
                .map(str::to_owned)
                .ok_or_else(|| pyo3::exceptions::PyKeyError::new_err(PyQualName(key.0))),
            _ => unreachable!(),
        }
    }

    /// Sets attribute `key` to `value`, replacing any existing entry with the same expanded name.
    fn __setitem__(&self, key: from_pyobject::IntoQualName, value: &str) -> pyo3::PyResult<()> {
        let mut node_data = self.0.get_data()?;

        match &mut *node_data {
            treedom::NodeData::Element(el) => {
                el.attrs.insert(key.0, value.into());
                Ok(())
            }
            _ => unreachable!(),
        }
    }

    /// Deletes attribute `key`, raising `KeyError` if absent.
    fn __delitem__(&self, key: from_pyobject::IntoQualName) -> pyo3::PyResult<()> {
        let mut node_data = self.0.get_data()?;

        match &mut *node_data {
            treedom::NodeData::Element(el) => el
                .attrs
                .remove(&key.0)
                .map(|_| ())
                .ok_or_else(|| pyo3::exceptions::PyKeyError::new_err(PyQualName(key.0))),
            _ => unreachable!(),
        }
    }

    /// Returns whether an attribute with the same expanded name as `key` exists.
    fn __contains__(&self, key: from_pyobject::IntoQualName) -> pyo3::PyResult<bool> {
        let node_data = self.0.get_data()?;

        match &*node_data {
            treedom::NodeData::Element(el) => Ok(el.attrs.contains(&key.0)),
            _ => unreachable!(),
        }
    }

    /// Returns an iterator over the attribute `QualName` keys in insertion order.
    fn __iter__<'py>(
        &self,
        py: pyo3::Python<'py>,
    ) -> pyo3::PyResult<pyo3::Bound<'py, pyo3::PyAny>> {
        use pyo3::types::PyAnyMethods;

        self.to_dict(py)?.call_method0(pyo3::intern!(py, "__iter__"))
    }

    /// Returns a developer-facing string representation of these attributes.
    fn __repr__(&self) -> String {
        use crate::python_repr::PythonRepr;

        let dom = self.0.treedom.lock();
        match dom.arena().get_data(self.0.node_id) {
            Some(treedom::NodeData::Element(el)) => el.attrs.python_repr().into_string(),
            _ => "ElementAttrs(<no data - freed>)".to_string(),
        }
    }
}
