/// Type alias for `pyo3::Py<pyo3::PyAny>`
pub type PyObject = pyo3::Py<pyo3::PyAny>;

/// Type alias for `pyo3::Bound<'a, pyo3::PyAny>`
pub type BoundObject<'a> = pyo3::Bound<'a, pyo3::PyAny>;

/// Type alias for `&'a pyo3::Bound<'a, pyo3::types::PyTuple>`.
/// Use it directly as `*args` argument type.
pub type ArgsType<'a> = &'a pyo3::Bound<'a, pyo3::types::PyTuple>;

/// Type alias for `&'a pyo3::Bound<'a, pyo3::types::PyDict>`.
/// Use it directly as `**kwds` argument type.
pub type KwdsType<'a> = &'a pyo3::Bound<'a, pyo3::types::PyDict>;

/// Borrow the cached UTF-8 buffer of a Python `str`.
///
/// # Safety
///
/// `ptr` must be a live unicode object (`PyUnicode_Check`) for the duration of
/// `'py`. The returned slice is valid as long as `ptr` stays alive and is not
/// mutated.
#[inline]
pub unsafe fn borrow_py_str_buffer<'py>(
    py: pyo3::Python<'py>,
    ptr: *mut pyo3::ffi::PyObject,
) -> pyo3::PyResult<&'py str> {
    let mut size: pyo3::ffi::Py_ssize_t = 0;
    let data = pyo3::ffi::PyUnicode_AsUTF8AndSize(ptr, &mut size);
    if data.is_null() {
        Err(pyo3::PyErr::fetch(py))
    } else if size < 0 {
        Err(pyo3::exceptions::PyValueError::new_err("negative UTF-8 buffer size"))
    } else {
        // SAFETY: `PyUnicode_AsUTF8AndSize` returns UTF-8; `size` is the byte
        // length. The pointer is non-null on the success path.
        Ok(std::str::from_utf8_unchecked(std::slice::from_raw_parts(
            data as *const u8,
            size as usize,
        )))
    }
}

/// Fully-qualified type name of `obj` (`int`, `rapidquery._core.dialect.PostgreSQL`, …).
///
/// Returns `"<unknown>"` if `Py_TYPE` is null or the name lookup fails.
///
/// # Safety
///
/// `obj` must be a valid, non-null `PyObject*` (a borrowed `Bound<PyAny>`
/// pointer is fine). The GIL must be held (`py`).
#[inline]
pub unsafe fn get_type_name(py: pyo3::Python<'_>, obj: *mut pyo3::ffi::PyObject) -> String {
    use pyo3::types::PyStringMethods;
    use pyo3::types::PyTypeMethods;

    let type_ = pyo3::ffi::Py_TYPE(obj);

    if type_.is_null() {
        String::from("<unknown>")
    } else {
        let obj = pyo3::types::PyType::from_borrowed_type_ptr(py, type_);

        obj.fully_qualified_name()
            .map(|x| x.to_string_lossy().into_owned())
            .unwrap_or_else(|_| String::from("<unknown>"))
    }
}

/// Converts iterators into PyDict using pyo3 FFI.
///
/// If we create a temporary `HashMap<T>` and return, pyo3 itself is responsible
/// to convert it to PyDict, which has `O(n^2)` overhead. With `iterator_to_dict`
/// we can directly convert everything into *PyDict*.
///
/// # Safety
/// Each pointer returned by the iterator must be either null or an *owned*
/// reference to a valid Python object.
///
/// On error, iteration stops and unconsumed items are not released. The
/// iterator should therefore create owned references lazily, in `next()`.
#[inline]
pub unsafe fn iterator_to_dict<'py, I>(
    py: pyo3::Python<'py>,
    iter: I,
) -> pyo3::PyResult<pyo3::Bound<'py, pyo3::PyAny>>
where
    I: Iterator<Item = pyo3::PyResult<(*mut pyo3::ffi::PyObject, *mut pyo3::ffi::PyObject)>>,
{
    let dict = pyo3::ffi::PyDict_New();
    if dict.is_null() {
        return Err(pyo3::PyErr::fetch(py));
    }

    for item in iter {
        match item {
            Ok((key, val)) => {
                if key.is_null() || val.is_null() {
                    // XDECREF is null-safe: releases whichever one is non-null.
                    pyo3::ffi::Py_XDECREF(key);
                    pyo3::ffi::Py_XDECREF(val);
                    pyo3::ffi::Py_DECREF(dict);
                    return Err(pyo3::PyErr::take(py).unwrap_or_else(|| {
                        pyo3::exceptions::PyRuntimeError::new_err(
                            "null PyObject pointer in dict iterator",
                        )
                    }));
                }

                let status = pyo3::ffi::PyDict_SetItem(dict, key, val);
                // Fetch the error before DECREFs, which can run finalizers.
                let err = (status == -1).then(|| pyo3::PyErr::fetch(py));

                // PyDict_SetItem does not steal references, so release ours.
                pyo3::ffi::Py_DECREF(key);
                pyo3::ffi::Py_DECREF(val);

                if let Some(err) = err {
                    pyo3::ffi::Py_DECREF(dict);
                    return Err(err);
                }
            }
            Err(err) => {
                pyo3::ffi::Py_DECREF(dict);
                return Err(err);
            }
        }
    }

    Ok(pyo3::Bound::from_owned_ptr(py, dict))
}

/// Converts iterators into PyTuple using pyo3 FFI.
///
/// If we create a temporary `Vec<T>` and return, pyo3 itself is responsible
/// to convert it to PyList, which has `O(n^2)` overhead. With `iterator_to_tuple`
/// we can directly convert everything into *PyTuple*.
///
/// See also [`iterator_to_list`].
///
/// # Safety
/// The items returned by the iterator must be non-null *owned* pointers, not borrowed.
#[inline]
pub unsafe fn iterator_to_tuple<
    'py,
    I: Iterator<Item = pyo3::PyResult<*mut pyo3::ffi::PyObject>>,
>(
    py: pyo3::Python<'py>,
    len: isize,
    iter: I,
) -> pyo3::PyResult<pyo3::Bound<'py, pyo3::PyAny>> {
    if len < 0 {
        return Err(pyo3::exceptions::PyValueError::new_err("tuple length must be non-negative"));
    }

    let tuple = pyo3::ffi::PyTuple_New(len);
    if tuple.is_null() {
        return Err(pyo3::PyErr::fetch(py));
    }

    let mut count: isize = 0;

    for item in iter {
        let ptr = match item {
            Ok(ptr) => ptr,
            Err(err) => {
                pyo3::ffi::Py_DECREF(tuple);
                return Err(err);
            }
        };

        if count >= len {
            pyo3::ffi::Py_XDECREF(ptr);
            pyo3::ffi::Py_DECREF(tuple);
            return Err(pyo3::exceptions::PyValueError::new_err(
                "iterator yielded more items than expected tuple length",
            ));
        }

        if ptr.is_null() {
            pyo3::ffi::Py_DECREF(tuple);
            return Err(pyo3::exceptions::PyRuntimeError::new_err(
                "null PyObject pointer in tuple iterator",
            ));
        }

        if pyo3::ffi::PyTuple_SetItem(tuple, count, ptr) == -1 {
            let err = pyo3::PyErr::fetch(py);
            pyo3::ffi::Py_DECREF(tuple);
            return Err(err);
        }

        count += 1;
    }

    if count != len {
        pyo3::ffi::Py_DECREF(tuple);
        return Err(pyo3::exceptions::PyValueError::new_err(
            "iterator yielded fewer items than expected tuple length",
        ));
    }

    Ok(pyo3::Bound::from_owned_ptr(py, tuple))
}

/// Converts iterators into PyList using pyo3 FFI.
///
/// If we create a temporary `Vec<T>` and return, pyo3 itself is responsible
/// to convert it to PyList, which has `O(n^2)` overhead. With `iterator_to_list`
/// we can directly convert everything into *PyList*.
///
/// See also [`iterator_to_tuple`].
///
/// # Safety
/// The items returned by the iterator must be non-null *owned* pointers, not borrowed.
#[inline]
pub unsafe fn iterator_to_list<
    'py,
    I: Iterator<Item = pyo3::PyResult<*mut pyo3::ffi::PyObject>>,
>(
    py: pyo3::Python<'py>,
    iter: I,
) -> pyo3::PyResult<pyo3::Bound<'py, pyo3::PyAny>> {
    let list = pyo3::ffi::PyList_New(0);
    if list.is_null() {
        return Err(pyo3::PyErr::fetch(py));
    }

    for item in iter {
        match item {
            Ok(ptr) => {
                if ptr.is_null() {
                    pyo3::ffi::Py_DECREF(list);
                    return Err(pyo3::exceptions::PyRuntimeError::new_err(
                        "null PyObject pointer in list iterator",
                    ));
                }

                // `PyList_Append` increments `ptr`'s refcount rather than stealing it.
                let rc = pyo3::ffi::PyList_Append(list, ptr);
                if rc == -1 {
                    let err = pyo3::PyErr::fetch(py);
                    pyo3::ffi::Py_DECREF(ptr);
                    pyo3::ffi::Py_DECREF(list);
                    return Err(err);
                }
                pyo3::ffi::Py_DECREF(ptr);
            }
            Err(err) => {
                pyo3::ffi::Py_DECREF(list);
                return Err(err);
            }
        }
    }

    Ok(pyo3::Bound::from_owned_ptr(py, list))
}
