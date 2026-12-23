//! Python extension bindings for `markupever` implemented directly in Rust via PyO3.

mod dom;
mod from_pyobject;
mod iterators;

#[pyo3::pymodule(name = "dom", gil_used = false)]
pub mod dom_module {
    #[pymodule_export]
    use super::dom::PyQualName;

    #[pymodule_export]
    use super::dom::PyTreeDom;

    #[pymodule_export]
    use super::dom::PyBaseNode;

    #[pymodule_export]
    use super::dom::PyComment;

    #[pymodule_export]
    use super::dom::PyDoctype;

    #[pymodule_export]
    use super::dom::PyDocument;

    #[pymodule_export]
    use super::dom::PyElement;

    #[pymodule_export]
    use super::dom::PyElementAttrs;

    #[pymodule_export]
    use super::dom::PyProcessingInstruction;

    #[pymodule_export]
    use super::dom::PyText;
}

/// Native `markupever.iterators` submodule exposing DOM iterator types.
#[pyo3::pymodule(name = "iterators", gil_used = false)]
pub mod iterators_module {
    #[pymodule_export]
    use super::iterators::PyIterator;
}
