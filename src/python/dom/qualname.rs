use crate::python::from_pyobject;

/// A fully qualified name (with a namespace), used to depict names of tags and attributes.
///
/// Namespaces can be used to differentiate between similar XML fragments.
#[pyo3::pyclass(name = "QualName", module = "markupever", immutable_type, frozen)]
#[derive(Clone)]
#[repr(transparent)]
pub struct PyQualName(pub html5ever::QualName);

#[pyo3::pymethods]
impl PyQualName {
    /// Creates a new `QualName`.
    #[new]
    #[pyo3(signature=(local, ns="", prefix=None))]
    fn __new__(local: &str, ns: &str, prefix: Option<&str>) -> Self {
        let ns = match ns {
            "html" | "xhtml" => html5ever::namespace_url!("http://www.w3.org/1999/xhtml"),
            "xml" => html5ever::namespace_url!("http://www.w3.org/XML/1998/namespace"),
            "xmlns" => html5ever::namespace_url!("http://www.w3.org/2000/xmlns/"),
            "xlink" => html5ever::namespace_url!("http://www.w3.org/1999/xlink"),
            "svg" => html5ever::namespace_url!("http://www.w3.org/2000/svg"),
            "mathml" | "math" => html5ever::namespace_url!("http://www.w3.org/1998/Math/MathML"),
            "*" => html5ever::namespace_url!("*"),
            "" => html5ever::namespace_url!(""),
            _ => html5ever::Namespace::from(ns),
        };

        Self(html5ever::QualName::new(prefix.map(Into::into), ns, local.into()))
    }

    /// The local name (e.g. `table` in `<furn:table>` above).
    #[getter]
    fn local(&self) -> &str {
        &self.0.local
    }

    /// The namespace after resolution (e.g. https://furniture.rs in example above).
    #[getter]
    fn ns(&self) -> &str {
        &self.0.ns
    }

    /// The prefix of qualified (e.g. furn in <furn:table> above).
    /// Optional (since some namespaces can be empty or inferred),
    /// and only useful for namespace resolution (since different prefix can still resolve to same namespace)
    #[getter]
    fn prefix(&self) -> Option<&str> {
        self.0.prefix.as_deref()
    }

    /// Copies the QualName (zero-allocation).
    ///
    /// Deprecated. This will be removed. Use `QualName.copy_with` method instead.
    fn copy(&self, py: pyo3::Python<'_>) -> pyo3::PyResult<Self> {
        // SAFETY: `py` holds the GIL
        let ret = unsafe {
            pyo3::ffi::PyErr_WarnEx(
                pyo3::ffi::PyExc_DeprecationWarning,
                c"QualName.copy() is deprecated; use QualName.copy_with() instead.".as_ptr(),
                1,
            )
        };
        if ret == -1 {
            return Err(pyo3::PyErr::fetch(py));
        }

        Ok(Self(self.0.clone()))
    }

    /// Copies the QualName with the new parameters.
    #[pyo3(signature=(
        *,
        local=from_pyobject::Maybe::Undefined,
        ns=from_pyobject::Maybe::Undefined,
        prefix=from_pyobject::Maybe::Undefined
    ))]
    fn copy_with(
        &self,
        local: from_pyobject::Maybe<&str>,
        ns: from_pyobject::Maybe<&str>,
        prefix: from_pyobject::Maybe<Option<&str>>,
    ) -> Self {
        let mut inner = self.0.clone();

        if let from_pyobject::Maybe::Defined(x) = local {
            inner.local = x.into();
        }
        if let from_pyobject::Maybe::Defined(x) = ns {
            inner.ns = match x {
                "html" | "xhtml" => html5ever::namespace_url!("http://www.w3.org/1999/xhtml"),
                "xml" => html5ever::namespace_url!("http://www.w3.org/XML/1998/namespace"),
                "xmlns" => html5ever::namespace_url!("http://www.w3.org/2000/xmlns/"),
                "xlink" => html5ever::namespace_url!("http://www.w3.org/1999/xlink"),
                "svg" => html5ever::namespace_url!("http://www.w3.org/2000/svg"),
                "mathml" | "math" => {
                    html5ever::namespace_url!("http://www.w3.org/1998/Math/MathML")
                }
                "*" => html5ever::namespace_url!("*"),
                "" => html5ever::namespace_url!(""),
                _ => html5ever::Namespace::from(x),
            };
        }
        if let from_pyobject::Maybe::Defined(x) = prefix {
            inner.prefix = x.map(Into::into);
        }

        Self(inner)
    }

    fn __eq__(&self, other: from_pyobject::IntoQualName) -> bool {
        self.0 == other.0
    }

    fn __ne__(&self, other: from_pyobject::IntoQualName) -> bool {
        self.0 != other.0
    }

    fn __ge__(&self, other: from_pyobject::IntoQualName) -> bool {
        self.0 >= other.0
    }

    fn __gt__(&self, other: from_pyobject::IntoQualName) -> bool {
        self.0 > other.0
    }

    fn __le__(&self, other: from_pyobject::IntoQualName) -> bool {
        self.0 <= other.0
    }

    fn __lt__(&self, other: from_pyobject::IntoQualName) -> bool {
        self.0 < other.0
    }

    fn __hash__<'py>(&self, py: pyo3::Python<'py>) -> pyo3::PyResult<isize> {
        use pyo3::types::PyAnyMethods;
        use std::hash::DefaultHasher;
        use std::hash::Hash;
        use std::hash::Hasher;

        if self.0.prefix.is_none() && self.0.ns == html5ever::ns!() {
            // `hash(QualName("div")) == hash("div")`
            return pyo3::types::PyString::new(py, &self.0.local).hash();
        }

        let mut state = DefaultHasher::new();
        self.0.hash(&mut state);
        Ok(state.finish() as isize)
    }

    fn __repr__(&self) -> String {
        use crate::python_repr::PythonRepr;
        self.0.python_repr().into_string()
    }
}
