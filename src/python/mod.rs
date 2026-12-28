//! Python extension bindings for `markupever` implemented directly in Rust via PyO3.

mod dom;
mod from_pyobject;
mod iterators;
mod matching;
mod parser;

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

#[pyo3::pymodule(name = "iterators", gil_used = false)]
pub mod iterators_module {
    #[pymodule_export]
    use super::iterators::PyIterator;

    #[pymodule_export]
    use super::iterators::PyAncestors;

    #[pymodule_export]
    use super::iterators::PyPrevSiblings;

    #[pymodule_export]
    use super::iterators::PyNextSiblings;

    #[pymodule_export]
    use super::iterators::PyFirstChildren;

    #[pymodule_export]
    use super::iterators::PyLastChildren;

    #[pymodule_export]
    use super::iterators::PyChildren;

    #[pymodule_export]
    use super::iterators::PyEdgeTraverse;

    #[pymodule_export]
    use super::iterators::PyTraverse;

    #[pymodule_export]
    use super::iterators::PyDescendants;

    #[pymodule_export]
    use super::iterators::PyStrings;
}

#[pyo3::pymodule(name = "matching", gil_used = false)]
pub mod matching_module {
    #[pymodule_export]
    use super::matching::PySelect;
}

#[pyo3::pymodule(name = "parser", gil_used = false)]
pub mod parser_module {
    #[pymodule_export]
    use super::parser::PyHtmlOptions;

    #[pymodule_export]
    use super::parser::PyXmlOptions;

    #[pymodule_export]
    use super::parser::PyParser;

    #[pymodule_export]
    use super::parser::parse;
}
