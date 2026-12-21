//! Custom PyO3 [`FromPyObject`] extractors.

use crate::internal::pyutils;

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

    #[inline(always)]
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
