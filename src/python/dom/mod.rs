//! PyO3 bindings for `markupever.dom` (`TreeDom`, `BaseNode`, and concrete node subclasses).

mod node_state;
pub use node_state::NodeState;
pub use node_state::NodeType;

use crate::internal::lock;
use crate::internal::pyutils;
use crate::internal::repr;
use crate::python::from_pyobject;
use crate::treedom;

/// Base class for DOM nodes, providing tree navigation and serialization methods.
///
/// Offers shared operations for traversing parent, sibling, and child relationships,
/// inspecting owning DOM metadata, and serializing subtrees.
#[pyo3::pyclass(name = "BaseNode", module = "markupever.dom", immutable_type, frozen, subclass)]
#[derive(Clone)]
#[repr(transparent)]
pub struct PyBaseNode(NodeState);

/// Root document node of an HTML or XML DOM tree.
#[pyo3::pyclass(name = "Document", module = "markupever.dom", immutable_type, frozen, extends=PyBaseNode)]
#[derive(Clone)]
pub struct PyDocument;

/// Document type declaration node (for example, `<!DOCTYPE html>`).
///
/// Appears at the top of an HTML document to control standards vs. quirks mode
/// during parsing.
#[pyo3::pyclass(name = "Doctype", module = "markupever.dom", immutable_type, frozen, extends=PyBaseNode)]
#[derive(Clone)]
pub struct PyDoctype;

/// Textual comment node within markup (`<!-- ... -->`).
#[pyo3::pyclass(name = "Comment", module = "markupever.dom", immutable_type, frozen, extends=PyBaseNode)]
#[derive(Clone)]
pub struct PyComment;

/// Character data (text) node within a document.
#[pyo3::pyclass(name = "Text", module = "markupever.dom", immutable_type, frozen, extends=PyBaseNode)]
#[derive(Clone)]
pub struct PyText;

/// HTML, XML, SVG, or MathML element node.
#[pyo3::pyclass(name = "Element", module = "markupever.dom", immutable_type, frozen, extends=PyBaseNode)]
#[derive(Clone)]
pub struct PyElement;

/// Processing instruction node (`<?target data?>`).
#[pyo3::pyclass(name = "ProcessingInstruction", module = "markupever.dom", immutable_type, frozen, extends=PyBaseNode)]
#[derive(Clone)]
pub struct PyProcessingInstruction;

/// Arena-backed DOM tree for HTML and XML documents.
///
/// Stores all nodes in a contiguous arena (`indextree`) with integer node
/// identifiers for cache-friendly traversal and O(1) structural edits.
#[pyo3::pyclass(name = "TreeDom", module = "markupever.dom", immutable_type, frozen)]
#[repr(transparent)]
pub struct PyTreeDom(pub lock::ArcMutex<treedom::TreeDom>);

#[pyo3::pymethods]
impl PyBaseNode {
    /// Owning `TreeDom` instance for this node.
    ///
    /// Note:
    ///     Deprecated. Use the `treedom` property instead.
    #[getter]
    #[inline(always)]
    fn tree(&self) -> PyTreeDom {
        self.treedom()
    }

    /// Owning `TreeDom` instance for this node.
    #[getter]
    #[inline(always)]
    fn treedom(&self) -> PyTreeDom {
        PyTreeDom(self.0.treedom.clone())
    }

    /// Parent node, or `None` if this node has no parent.
    #[getter]
    #[inline(always)]
    fn parent(&self) -> Option<NodeState> {
        self.0.parent()
    }

    /// Previous sibling node, or `None` if this node is the first child.
    #[getter]
    #[inline(always)]
    fn prev_sibling(&self) -> Option<NodeState> {
        self.0.prev_sibling()
    }

    /// Next sibling node, or `None` if this node is the last child.
    #[getter]
    #[inline(always)]
    fn next_sibling(&self) -> Option<NodeState> {
        self.0.next_sibling()
    }

    /// First child node, or `None` if this node has no children.
    #[getter]
    #[inline(always)]
    fn first_child(&self) -> Option<NodeState> {
        self.0.first_child()
    }

    /// Last child node, or `None` if this node has no children.
    #[getter]
    #[inline(always)]
    fn last_child(&self) -> Option<NodeState> {
        self.0.last_child()
    }

    /// Whether this node has at least one child node.
    #[getter]
    #[inline(always)]
    fn has_children(&self) -> bool {
        self.0.has_children()
    }

    /// Whether this node has at least one previous or next sibling.
    #[getter]
    #[inline(always)]
    fn has_siblings(&self) -> bool {
        self.0.has_siblings()
    }

    /// Serializes this node and its subtree to UTF-8 bytes.
    #[pyo3(signature=(
        indent=0,
        *,
        include_self=true,
        document_kind=None,
    ))]
    fn serialize_bytes(
        &self,
        indent: u16,
        include_self: bool,
        document_kind: Option<from_pyobject::IntoFromStr<treedom::DocumentKind>>,
    ) -> Vec<u8> {
        self.0.serialize_bytes(indent, include_self, document_kind.map(|x| x.0))
    }

    /// Serializes this node and its subtree to a string.
    #[pyo3(signature=(
        indent=0,
        *,
        include_self=true,
        document_kind=None,
    ))]
    fn serialize(
        &self,
        indent: u16,
        include_self: bool,
        document_kind: Option<from_pyobject::IntoFromStr<treedom::DocumentKind>>,
    ) -> String {
        let bytes = self.0.serialize_bytes(indent, include_self, document_kind.map(|x| x.0));
        String::from_utf8_lossy_owned(bytes)
    }

    /// Returns whether this node equals `other` by owning DOM, node type, and value.
    fn __eq__(&self, other: &Self) -> bool {
        self.0 == other.0
    }

    /// Returns whether this node differs from `other`.
    fn __ne__(&self, other: &Self) -> bool {
        self.0 != other.0
    }
}

#[pyo3::pymethods]
impl PyTreeDom {
    /// Creates an empty `TreeDom` initialized with a single `Document` root node.
    #[new]
    #[pyo3(signature=(
        *,
        capacity=0,
        namespaces=vec![],
        document_kind=from_pyobject::IntoFromStr(treedom::DocumentKind::Unknown),
        quirks_mode=from_pyobject::IntoFromStr(treedom::QuirksMode::Off),
    ))]
    fn new(
        capacity: usize,
        namespaces: Vec<(pyo3::pybacked::PyBackedStr, pyo3::pybacked::PyBackedStr)>,
        document_kind: from_pyobject::IntoFromStr<treedom::DocumentKind>,
        quirks_mode: from_pyobject::IntoFromStr<treedom::QuirksMode>,
    ) -> Self {
        let mut ns = treedom::NamespaceMap::default();

        for (key, val) in namespaces {
            let key = html5ever::Prefix::from(key.as_str());
            let val = html5ever::Namespace::from(val.as_str());
            ns.insert(&key, &val);
        }

        let tree = treedom::TreeDom::with_capacity(
            capacity,
            treedom::Document,
            ns,
            None,
            document_kind.0,
            quirks_mode.0,
        );

        Self(lock::new_arc_mutex(tree))
    }

    /// Returns all active namespace prefix-to-URI bindings in the DOM.
    fn namespaces<'py>(slf: pyo3::PyRef<'py, Self>) -> pyo3::PyResult<pyutils::BoundObject<'py>> {
        let py = slf.py();
        let dom = slf.0.lock();

        unsafe {
            pyutils::iterator_to_list(
                py,
                dom.namespaces().prefix_namespace_pairs().map(|(prefix, ns)| {
                    pyo3::types::PyTuple::new(py, [&*prefix, &*ns]).map(pyo3::Bound::into_ptr)
                }),
            )
        }
    }

    /// Root `Document` node of this DOM tree.
    #[getter]
    fn root(&self) -> NodeState {
        let root_id = self.0.lock().root();
        unsafe { NodeState::new_unchecked(self.0.clone(), root_id, NodeType::Document) }
    }

    /// Serializes the root node and its subtree to UTF-8 bytes.
    #[pyo3(signature=(
        indent=0,
        *,
        include_self=true,
        document_kind=None,
    ))]
    fn serialize_bytes(
        &self,
        indent: u16,
        include_self: bool,
        document_kind: Option<from_pyobject::IntoFromStr<treedom::DocumentKind>>,
    ) -> Vec<u8> {
        self.root().serialize_bytes(indent, include_self, document_kind.map(|x| x.0))
    }

    /// Serializes the root node and its subtree to a string.
    #[pyo3(signature=(
        indent=0,
        *,
        include_self=true,
        document_kind=None,
    ))]
    fn serialize(
        &self,
        indent: u16,
        include_self: bool,
        document_kind: Option<from_pyobject::IntoFromStr<treedom::DocumentKind>>,
    ) -> String {
        let bytes = self.root().serialize_bytes(indent, include_self, document_kind.map(|x| x.0));
        String::from_utf8_lossy_owned(bytes)
    }

    /// Returns whether this `TreeDom` equals `other` in arena contents and metadata.
    fn __eq__(&self, other: &Self) -> bool {
        if std::sync::Arc::ptr_eq(&self.0, &other.0) {
            return true;
        }

        let (left, right) = lock::lock_ordered(&self.0, &other.0);
        *left == *right
    }

    /// Returns whether this `TreeDom` differs from `other`.
    fn __ne__(&self, other: &Self) -> bool {
        !self.__eq__(other)
    }

    /// Returns a developer-facing string representation of this `TreeDom`.
    fn __repr__(&self) -> String {
        let dom = self.0.lock();
        let arena = dom.arena();

        let mut fmt = repr::ReprFormatter::new_call("TreeDom");
        fmt.keyword("capacity", arena.capacity());

        {
            let mut list = fmt.keyword_list("namespaces");

            for ns in dom.namespaces().prefix_namespace_pairs() {
                list.positional_tuple().positional(ns.0.as_str()).positional(ns.1.as_str());
            }
        }

        fmt.keyword("document_kind", Into::<&'static str>::into(dom.document_kind))
            .keyword("quirks_mode", Into::<&'static str>::into(dom.quirks_mode))
            .keyword("len", arena.len())
            .keyword("live_count", arena.live_count());

        fmt.into_string()
    }
}
