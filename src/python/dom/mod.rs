mod node_state;
pub use node_state::NodeState;
pub use node_state::NodeType;

use crate::internal::lock;
use crate::internal::pyutils;
use crate::internal::repr;
use crate::python::from_pyobject;
use crate::treedom;

/// Base class for DOM nodes, providing core tree navigation, manipulation, and serialization methods.
///
/// This class serves as the fundamental building block for DOM node interactions, offering methods to:
/// - Navigate the document tree (parent, siblings, children)
/// - Attach and detach nodes
/// - Select nodes using CSS selectors
/// - Extract text content
/// - Serialize nodes to string or bytes
#[pyo3::pyclass(name = "BaseNode", module = "markupever.dom", immutable_type, frozen, subclass)]
#[derive(Clone)]
#[repr(transparent)]
pub struct PyBaseNode(NodeState);

/// The root node of an HTML or XML document tree.
#[pyo3::pyclass(name = "Document", module = "markupever.dom", immutable_type, frozen, extends=PyBaseNode)]
#[derive(Clone)]
pub struct PyDocument;

/// The Comment interface represents textual notations within markup; although it is generally not
/// visually shown, such comments are available to be read in the source view.
///
/// Comments are represented in HTML and XML as content between <!-- and -->. In XML,
/// like inside SVG or MathML markup, the character sequence -- cannot be used within a comment.
#[pyo3::pyclass(name = "Doctype", module = "markupever.dom", immutable_type, frozen, extends=PyBaseNode)]
#[derive(Clone)]
pub struct PyDoctype;

/// A textual comment node within markup (`<!-- ... -->`).
///
/// Comments are not visually rendered, though they remain accessible in the DOM
/// and source view. In XML contexts (such as SVG or MathML), the character
/// sequence `--` is not permitted inside a comment.
#[pyo3::pyclass(name = "Comment", module = "markupever.dom", immutable_type, frozen, extends=PyBaseNode)]
#[derive(Clone)]
pub struct PyComment;

/// A character data (text) node within a document.
#[pyo3::pyclass(name = "Text", module = "markupever.dom", immutable_type, frozen, extends=PyBaseNode)]
#[derive(Clone)]
pub struct PyText;

/// An HTML, XML, SVG, or MathML element node.
#[pyo3::pyclass(name = "Element", module = "markupever.dom", immutable_type, frozen, extends=PyBaseNode)]
#[derive(Clone)]
pub struct PyElement;

/// A processing instruction node (`<?target data?>`).
///
/// Embeds an application-specific instruction that is ignored by applications
/// that do not recognize the target.
#[pyo3::pyclass(name = "ProcessingInstruction", module = "markupever.dom", immutable_type, frozen, extends=PyBaseNode)]
#[derive(Clone)]
pub struct PyProcessingInstruction;

/// A tree structure specialized for HTML and XML documents, utilizing Rust's `Vec` type as its backend.
///
/// For more information about how `TreeDom` manages nodes and memory usage, read about
/// `indextree` crate in Rust:
///
/// > It's a tree implemented as a table of rows with integer foreign keys (parent, first child,
/// next sibling), wrapped in a safe API, so you get O(1) structural edits and cache-friendly storage
/// without pointer ownership problems.
#[pyo3::pyclass(name = "TreeDom", module = "markupever.dom", immutable_type, frozen)]
#[repr(transparent)]
pub struct PyTreeDom(pub lock::ArcMutex<treedom::TreeDom>);

#[pyo3::pymethods]
impl PyTreeDom {
    /// Allocates and creates a new `TreeDom` instance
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

    /// Returns a `list[tuple[str, str], ...]` of namespace prefixes and
    /// their corresponding namespace URIs defined in the DOM.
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

    /// Returns the root node. Always is `Document` node.
    fn root(&self) -> NodeState {
        let root_id = self.0.lock().root();
        unsafe { NodeState::new_unchecked(self.0.clone(), root_id, NodeType::Document) }
    }

    /// Serialize the current node and its subtree to bytes.
    #[pyo3(signature=(
        indent=0,
        *,
        include_self=false,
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

    /// Serialize the current node and its subtree to string.
    #[pyo3(signature=(
        indent=0,
        *,
        include_self=false,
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
