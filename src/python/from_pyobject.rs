//! Custom PyO3 [`FromPyObject`] extractors.

use crate::internal::pyutils;
use crate::treedom;

/// Extracts a Python `str` (including `str` subclasses such as `StrEnum`) and parses it via [`std::str::FromStr`].
///
/// Raises `TypeError` when the Python object is not an instance of `str`, and `ValueError`
/// when `T::from_str` fails.
#[repr(transparent)]
pub struct IntoFromStr<T: std::str::FromStr>(pub T);

/// An extractor for PyO3 arguments, which is `Maybe::Undefined` by default,
/// and will be `Maybe::Defined` when user explicitly passes the specified argument.
#[derive(Default)]
pub enum Maybe<T> {
    #[default]
    Undefined,
    Defined(T),
}

/// QualName extraction from Python. Both `str` and `QualName` are acceptable.
#[repr(transparent)]
pub struct IntoQualName(pub html5ever::QualName);

/// Element attributes extraction from Python.
///
/// Accepts an `ElementAttrs`, a `dict` mapping `QualName | str` to `str`, or a `list`, `tuple`,
/// or `set` of `(QualName | str, str)` pairs (represented as 2-element `tuple` or `list` items).
#[repr(transparent)]
pub struct IntoElementAttrs(pub treedom::ElementAttrs);

/// Borrowed view over a [`BytesOrStr`] value, safe to pass across `py.detach`.
#[derive(Clone, Copy)]
pub enum BytesOrStrSlice<'a> {
    /// Raw byte slice borrowed from Python `bytes`.
    Bytes(&'a [u8]),
    /// Valid UTF-8 string slice borrowed from Python `str`.
    Str(&'a str),
}

/// Extracted Python `bytes` or `str` backing storage that keeps the buffer alive
/// without copying while the GIL is released via `py.detach`.
#[derive(pyo3::FromPyObject)]
pub enum IntoBytesOrStr {
    /// Backing storage of a Python `bytes` object.
    Bytes(pyo3::pybacked::PyBackedBytes),
    /// Backing storage of a Python `str` object.
    Str(pyo3::pybacked::PyBackedStr),
}

/// Extracted parser configuration accepting `HtmlOptions`, `XmlOptions`, `"html"`, or `"xml"`.
pub enum IntoParserOptions {
    /// HTML5 parsing configuration.
    Html(super::parser::PyHtmlOptions),
    /// XML parsing configuration.
    Xml(super::parser::PyXmlOptions),
}

/// Extracted insertion source accepting a `TreeDom` (draining its root's children)
/// or a `BaseNode` (draining the node itself, or its children if it is a `Document`).
pub enum IntoInsertSource {
    /// Source `TreeDom` whose root children will be drained.
    TreeDom(super::dom::PyTreeDom),
    /// Source `BaseNode` (or its children when `node_type` is `Document`) to drain.
    Node(super::dom::NodeState),
}

impl Default for IntoParserOptions {
    fn default() -> Self {
        Self::Html(super::parser::PyHtmlOptions::default())
    }
}

impl IntoBytesOrStr {
    /// Returns a borrowed [`BytesOrStrSlice`] referencing the underlying buffer.
    #[inline]
    pub fn as_slice(&self) -> BytesOrStrSlice<'_> {
        match self {
            Self::Bytes(b) => BytesOrStrSlice::Bytes(b),
            Self::Str(s) => BytesOrStrSlice::Str(s),
        }
    }

    /// Returns the Python `len()` of this value (bytes for `bytes`, Unicode code points for `str`).
    #[inline]
    pub fn py_len(&self) -> usize {
        match self {
            Self::Bytes(b) => b.len(),
            Self::Str(s) => s.chars().count(),
        }
    }
}

impl<T: std::str::FromStr + Default> Default for IntoFromStr<T> {
    fn default() -> Self {
        Self(T::default())
    }
}

impl<'a, 'py, T: std::str::FromStr> pyo3::FromPyObject<'a, 'py> for IntoFromStr<T> {
    type Error = pyo3::PyErr;

    fn extract(obj: pyo3::prelude::Borrowed<'a, 'py, pyo3::PyAny>) -> Result<Self, Self::Error> {
        let ptr = obj.as_ptr();

        unsafe {
            // SAFETY: `ptr` is a live borrowed `PyObject`. `PyUnicode_Check` returns a bitmask
            // (non-zero for `str` and `str` subclasses such as `StrEnum`).
            if pyo3::ffi::PyUnicode_Check(ptr) != 0 {
                let raw = pyutils::borrow_py_str_buffer(obj.py(), ptr)?;

                return T::from_str(raw).map(Self).map_err(|_| {
                    pyo3::exceptions::PyValueError::new_err(format!("invalid value: {raw}"))
                });
            }

            Err(pyo3::exceptions::PyTypeError::new_err(format!(
                "expected str, got {}",
                pyutils::get_type_name(obj.py(), ptr)
            )))
        }
    }
}

impl<'a, 'py, T> pyo3::FromPyObject<'a, 'py> for Maybe<T>
where
    T: pyo3::FromPyObject<'a, 'py>,
{
    type Error = <T as pyo3::FromPyObject<'a, 'py>>::Error;

    #[inline]
    fn extract(
        obj: pyo3::prelude::Borrowed<'a, 'py, pyo3::prelude::PyAny>,
    ) -> Result<Self, Self::Error> {
        T::extract(obj).map(Maybe::Defined)
    }
}

impl<'a, 'py> pyo3::FromPyObject<'a, 'py> for IntoQualName {
    type Error = pyo3::PyErr;

    fn extract(obj: pyo3::prelude::Borrowed<'a, 'py, pyo3::PyAny>) -> Result<Self, Self::Error> {
        if let Ok(x) = obj.cast::<super::dom::PyQualName>() {
            return Ok(Self(x.get().0.clone()));
        }

        unsafe {
            let ptr = obj.as_ptr();

            // SAFETY: `ptr` is a live borrowed `PyObject`. `PyUnicode_Check` returns a bitmask
            // (non-zero for `str` and `str` subclasses such as `StrEnum`).
            if pyo3::ffi::PyUnicode_Check(ptr) != 0 {
                let raw = pyutils::borrow_py_str_buffer(obj.py(), ptr)?;
                return Ok(Self(html5ever::QualName::new(None, html5ever::ns!(), raw.into())));
            }

            Err(pyo3::exceptions::PyTypeError::new_err(format!(
                "expected QualName or str, got {}",
                pyutils::get_type_name(obj.py(), ptr)
            )))
        }
    }
}

/// Extracts a Python `str` (including `str` subclasses such as `StrEnum`) into an [`treedom::AtomicTendril`].
#[inline]
fn extract_atomic_tendril(
    obj: pyo3::prelude::Borrowed<'_, '_, pyo3::PyAny>,
) -> pyo3::PyResult<treedom::AtomicTendril> {
    let ptr = obj.as_ptr();

    unsafe {
        // SAFETY: `ptr` is a live borrowed `PyObject`.
        if pyo3::ffi::PyUnicode_Check(ptr) != 0 {
            let raw = pyutils::borrow_py_str_buffer(obj.py(), ptr)?;
            return Ok(treedom::AtomicTendril::from(raw));
        }

        Err(pyo3::exceptions::PyTypeError::new_err(format!(
            "expected str, got {}",
            pyutils::get_type_name(obj.py(), ptr)
        )))
    }
}

/// Extracts a `(QualName, treedom::AtomicTendril)` attribute pair from a 2-element Python `tuple` or `list`.
fn extract_attr_pair<'py>(
    item: pyo3::prelude::Borrowed<'_, 'py, pyo3::PyAny>,
) -> pyo3::PyResult<(html5ever::QualName, treedom::AtomicTendril)> {
    let (key, value) = {
        if let Ok(tuple) = item.cast::<pyo3::types::PyTuple>() {
            // extract from tuple[str, str]
            use pyo3::types::PyTupleMethods;

            let len = tuple.len();
            if len != 2 {
                return Err(pyo3::exceptions::PyValueError::new_err(format!(
                    "expected attribute pair of length 2, got tuple of length {len}"
                )));
            }

            (tuple.get_item(0)?, tuple.get_item(1)?)
        } else if let Ok(list) = item.cast::<pyo3::types::PyList>() {
            // extract from list[str]
            use pyo3::types::PyListMethods;

            let len = list.len();
            if len != 2 {
                return Err(pyo3::exceptions::PyValueError::new_err(format!(
                    "expected attribute pair of length 2, got list of length {len}"
                )));
            }
            (list.get_item(0)?, list.get_item(1)?)
        } else {
            return Err(pyo3::exceptions::PyTypeError::new_err(format!(
                "expected (name, value) tuple or list, got {}",
                unsafe { pyutils::get_type_name(item.py(), item.as_ptr()) }
            )));
        }
    };

    let name = <IntoQualName as pyo3::FromPyObject>::extract(key.as_borrowed())?.0;
    let val = extract_atomic_tendril(value.as_borrowed())?;
    Ok((name, val))
}

/// Collects `(name, value)` attribute pairs from a Python container iterator into [`treedom::ElementAttrs`].
#[inline]
fn collect_attr_pairs<'py>(
    len: usize,
    iter: impl Iterator<Item = pyo3::Bound<'py, pyo3::PyAny>>,
) -> pyo3::PyResult<treedom::ElementAttrs> {
    let mut attrs = Vec::with_capacity(len);
    for item in iter {
        attrs.push(extract_attr_pair(item.as_borrowed())?);
    }
    Ok(treedom::ElementAttrs::new(attrs))
}

impl<'a, 'py> pyo3::FromPyObject<'a, 'py> for IntoElementAttrs {
    type Error = pyo3::PyErr;

    fn extract(obj: pyo3::prelude::Borrowed<'a, 'py, pyo3::PyAny>) -> Result<Self, Self::Error> {
        if let Ok(attrs) = obj.cast::<super::dom::PyElementAttrs>() {
            let node_data = attrs.get().0.get_data()?;
            return match &*node_data {
                treedom::NodeData::Element(el) => Ok(Self((*el.attrs).clone())),
                _ => unreachable!(),
            };
        }

        if let Ok(dict) = obj.cast::<pyo3::types::PyDict>() {
            use pyo3::types::PyDictMethods;

            let mut attrs = Vec::with_capacity(dict.len());

            for (key, value) in dict.iter() {
                let name = IntoQualName::extract(key.as_borrowed())?.0;
                let val = extract_atomic_tendril(value.as_borrowed())?;
                attrs.push((name, val));
            }

            return Ok(Self(treedom::ElementAttrs::new(attrs)));
        }

        if let Ok(list) = obj.cast::<pyo3::types::PyList>() {
            use pyo3::types::PyListMethods;

            return collect_attr_pairs(list.len(), list.iter()).map(Self);
        }

        if let Ok(tuple) = obj.cast::<pyo3::types::PyTuple>() {
            use pyo3::types::PyTupleMethods;

            return collect_attr_pairs(tuple.len(), tuple.iter()).map(Self);
        }

        if let Ok(set) = obj.cast::<pyo3::types::PySet>() {
            use pyo3::types::PySetMethods;

            return collect_attr_pairs(set.len(), set.iter()).map(Self);
        }

        Err(pyo3::exceptions::PyTypeError::new_err(format!(
            "expected dict, list, tuple, or set, got {}",
            unsafe { pyutils::get_type_name(obj.py(), obj.as_ptr()) }
        )))
    }
}

impl<'a, 'py> pyo3::FromPyObject<'a, 'py> for IntoParserOptions {
    type Error = pyo3::PyErr;

    fn extract(obj: pyo3::prelude::Borrowed<'a, 'py, pyo3::PyAny>) -> Result<Self, Self::Error> {
        if let Ok(opts) = obj.cast::<super::parser::PyHtmlOptions>() {
            return Ok(Self::Html(opts.get().clone()));
        }

        if let Ok(opts) = obj.cast::<super::parser::PyXmlOptions>() {
            return Ok(Self::Xml(opts.get().clone()));
        }

        unsafe {
            let ptr = obj.as_ptr();

            if pyo3::ffi::PyUnicode_Check(ptr) != 0 {
                let raw = pyutils::borrow_py_str_buffer(obj.py(), ptr)?;

                if raw.eq_ignore_ascii_case("html") {
                    return Ok(Self::Html(super::parser::PyHtmlOptions::default()));
                }
                if raw.eq_ignore_ascii_case("xml") {
                    return Ok(Self::Xml(super::parser::PyXmlOptions::default()));
                }

                return Err(pyo3::exceptions::PyValueError::new_err(format!(
                    "invalid parser options: {raw:?} (expected 'html' or 'xml')"
                )));
            }

            Err(pyo3::exceptions::PyTypeError::new_err(format!(
                "expected HtmlOptions, XmlOptions, or str, got {}",
                pyutils::get_type_name(obj.py(), ptr)
            )))
        }
    }
}

impl<'a, 'py> pyo3::FromPyObject<'a, 'py> for IntoInsertSource {
    type Error = pyo3::PyErr;

    fn extract(obj: pyo3::prelude::Borrowed<'a, 'py, pyo3::PyAny>) -> Result<Self, Self::Error> {
        if let Ok(dom) = obj.cast::<super::dom::PyTreeDom>() {
            return Ok(Self::TreeDom(dom.get().clone()));
        }

        if let Ok(node) = obj.cast::<super::dom::PyBaseNode>() {
            return Ok(Self::Node(node.get().0.clone()));
        }

        Err(pyo3::exceptions::PyTypeError::new_err(format!(
            "expected TreeDom or BaseNode, got {}",
            unsafe { pyutils::get_type_name(obj.py(), obj.as_ptr()) }
        )))
    }
}
