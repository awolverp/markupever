//! Custom PyO3 [`FromPyObject`] extractors.

use crate::internal::pyutils;

/// Extracts a Python `str` (including `str` subclasses such as `StrEnum`) and parses it via [`std::str::FromStr`].
///
/// Raises `TypeError` when the Python object is not an instance of `str`, and `ValueError`
/// when `T::from_str` fails.
#[repr(transparent)]
pub struct IntoFromStr<T: std::str::FromStr>(pub T);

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
