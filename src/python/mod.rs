mod dom;
mod from_pyobject;

#[pyo3::pymodule(name = "dom", gil_used = false)]
pub mod dom_module {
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
    use super::dom::PyProcessingInstruction;

    #[pymodule_export]
    use super::dom::PyText;
}
