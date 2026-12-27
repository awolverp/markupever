//! Shared node handle state, equality logic, and PyO3 conversion helpers.

use crate::internal::lock;
use crate::treedom;

/// Discriminant for the concrete DOM node variant referenced by [`NodeState`].
///
/// Caching this tag alongside the node ID allows type dispatch and checks without
/// locking the owning [`treedom::TreeDom`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::EnumIs)]
pub enum NodeType {
    /// The root document node.
    Document,
    /// A `<!DOCTYPE ...>` declaration.
    Doctype,
    /// A `<!-- ... -->` comment node.
    Comment,
    /// A text (character data) node.
    Text,
    /// An HTML, SVG, or MathML element.
    Element,
    /// A `<?target data?>` processing instruction.
    ProcessingInstruction,
}

/// Thread-safe handle referencing a node in a [`treedom::TreeDom`] arena.
#[derive(Debug, Clone)]
pub struct NodeState {
    pub(in crate::python) treedom: lock::ArcMutex<treedom::TreeDom>,
    pub(in crate::python) node_id: indextree::NodeId,
    pub(in crate::python) node_type: NodeType,
}

impl NodeType {
    /// Maps a [`treedom::NodeData`] value to its corresponding [`NodeType`].
    #[inline]
    pub fn new(data: &treedom::NodeData) -> Self {
        match data {
            treedom::NodeData::Document(..) => NodeType::Document,
            treedom::NodeData::Doctype(..) => NodeType::Doctype,
            treedom::NodeData::Comment(..) => NodeType::Comment,
            treedom::NodeData::Text(..) => NodeType::Text,
            treedom::NodeData::Element(..) => NodeType::Element,
            treedom::NodeData::ProcessingInstruction(..) => NodeType::ProcessingInstruction,
        }
    }
}

macro_rules! forward_connection {
    ($(
        #[$meta:meta]
        $from:ident => $to:ident,
    )+) => {
        $(
            #[$meta]
            pub fn $from(&self) -> Option<Self> {
                let id = {
                    let dom = self.treedom.lock();
                    self.node_id.$to(dom.arena())
                };
                id.and_then(|x| Self::new(self.treedom.clone(), x))
            }
        )+
    };
}

impl NodeState {
    /// Adds namespaces of an Element node to treedom namespaces
    ///
    /// Use this after creating an Element node
    ///
    /// # Panics
    /// Panics if the id is out of bounds, the stamp doesn’t match, or the node has been removed.
    fn push_new_namespaces(&self, id: indextree::NodeId) {
        let mut dom = self.treedom.lock();

        let (prefix, ns) = match dom.arena().get_data(id).expect(
            "the id is out of bounds, the stamp doesn’t match, or the node has been removed",
        ) {
            treedom::NodeData::Element(element) => {
                (element.name.prefix.clone(), element.name.ns.clone())
            }
            _ => return,
        };

        dom.register_element_namespace(prefix.as_ref(), &ns);
    }
}

impl NodeState {
    /// Creates a new [`NodeState`] without checking node liveness or type.
    ///
    /// # Safety
    ///
    /// `node_id` must refer to a live node in `treedom`, and `node_type` must
    /// match the actual [`treedom::NodeData`] variant stored at `node_id`.
    #[inline]
    pub unsafe fn new_unchecked(
        treedom: lock::ArcMutex<treedom::TreeDom>,
        node_id: indextree::NodeId,
        node_type: NodeType,
    ) -> Self {
        Self { treedom, node_id, node_type }
    }

    /// Creates a new [`NodeState`] by locking `treedom` to verify `node_id` liveness
    /// and resolve its [`NodeType`].
    pub fn new(
        treedom: lock::ArcMutex<treedom::TreeDom>,
        node_id: indextree::NodeId,
    ) -> Option<Self> {
        let node_type: NodeType = {
            let lock = treedom.lock();
            NodeType::new(lock.arena().get_data(node_id)?)
        };

        Some(unsafe { Self::new_unchecked(treedom, node_id, node_type) })
    }

    forward_connection!(
        /// Returns the parent node, or `None` if this node has no parent.
        parent => parent,
        /// Returns the preceding sibling node, or `None` if this node has none.
        prev_sibling => previous_sibling,
        /// Returns the following sibling node, or `None` if this node has none.
        next_sibling => next_sibling,
        /// Returns the first child node, or `None` if this node has no children.
        first_child => first_child,
        /// Returns the last child node, or `None` if this node has no children.
        last_child => last_child,
    );

    /// Returns `true` if this node has at least one child node.
    #[inline]
    pub fn has_children(&self) -> bool {
        let dom = self.treedom.lock();
        self.node_id.first_child(dom.arena()).is_some()
    }

    /// Returns `true` if this node has at least one previous or next sibling.
    #[inline]
    pub fn has_siblings(&self) -> bool {
        let dom = self.treedom.lock();
        let arena = dom.arena();
        self.node_id.previous_sibling(arena).is_some() || self.node_id.next_sibling(arena).is_some()
    }

    /// Serializes this node (and optionally its subtree) into UTF-8 bytes.
    ///
    /// Uses `document_kind` when provided, or falls back to the owning DOM's
    /// [`treedom::DocumentKind`] when `None`. Returns an empty `Vec` if the node
    /// has been removed from the arena.
    pub fn serialize_bytes<I: treedom::Indent>(
        &self,
        indent: I,
        include_self: bool,
        document_kind: Option<treedom::DocumentKind>,
    ) -> Vec<u8> {
        let dom = self.treedom.lock();
        let document_kind = document_kind.unwrap_or(dom.document_kind);

        let Some(node_data) = dom.arena().get_data(self.node_id) else {
            // id is out of bounds, its generation stamp does not match, or the node has been removed.
            // so there's nothing to serialize
            return vec![];
        };

        let traversal_scope = {
            if self.node_type.is_document()
                && let Some(context) = dom.fragment_context.clone()
            {
                // A fragment's nodes are the children of the document node, but were parsed as
                // children of the context element, so serialize them as its children: for example,
                // text parsed in a <script> context is raw text.
                html5ever::serialize::TraversalScope::ChildrenOnly(Some(context))
            } else if include_self {
                html5ever::serialize::TraversalScope::IncludeNode
            } else {
                // The serializer needs the parent's name to know whether its text
                // children are raw text (as in <script> or <style>).
                let name = node_data.try_as_element_ref().map(|e| e.name.clone());
                html5ever::serialize::TraversalScope::ChildrenOnly(name)
            }
        };

        let mut buf = Vec::with_capacity(
            // Guess
            dom.arena().live_count().saturating_mul(24).max(64),
        );
        let serializer = treedom::Serializer::with_indent(&dom, self.node_id, indent);

        // Ignore I/O error because we're writing into a Vec which never throws
        // I/O error
        let _ = match document_kind {
            treedom::DocumentKind::Html => html5ever::serialize::serialize(
                &mut buf,
                &serializer,
                html5ever::serialize::SerializeOpts { traversal_scope, ..Default::default() },
            ),
            treedom::DocumentKind::Xml | treedom::DocumentKind::Unknown => {
                xml5ever::serialize::serialize(
                    &mut buf,
                    &serializer,
                    xml5ever::serialize::SerializeOpts { traversal_scope },
                )
            }
        };

        buf
    }

    /// Create and connect a new node to this node depends on `position` value.
    pub fn create_node<D: Into<treedom::NodeData>>(
        &self,
        node_data: D,
        position: treedom::InsertPosition,
    ) -> pyo3::PyResult<NodeState> {
        let mut dom = self.treedom.lock();

        if self.node_id.is_removed(dom.arena()) {
            return Err(pyo3::exceptions::PyRuntimeError::new_err(
                "This node has been removed or is no longer present in the treedom",
            ));
        }

        let node_data: treedom::NodeData = node_data.into();
        let node_type = NodeType::new(&node_data);

        assert!(!matches!(node_type, NodeType::Document));

        let new_node_id = match position {
            treedom::InsertPosition::Append => {
                self.node_id.append_value(node_data, dom.arena_mut())
            }
            treedom::InsertPosition::Prepend => {
                self.node_id.prepend_value(node_data, dom.arena_mut())
            }
            treedom::InsertPosition::After => {
                self.node_id.insert_after_value(node_data, dom.arena_mut())
            }
            treedom::InsertPosition::Before => {
                self.node_id.insert_before_value(node_data, dom.arena_mut())
            }
        };

        drop(dom);

        if node_type.is_element() {
            self.push_new_namespaces(new_node_id);
        }

        // SAFETY: We built the new node ourselves above
        unsafe { Ok(NodeState::new_unchecked(self.treedom.clone(), new_node_id, node_type)) }
    }

    /// Drains `source` into this node's tree at `position`, rejecting same-DOM sources.
    pub fn insert(
        &self,
        source: super::from_pyobject::IntoInsertSource,
        position: treedom::InsertPosition,
    ) -> pyo3::PyResult<()> {
        let (src_dom_arc, src_node_opt) = match source {
            super::from_pyobject::IntoInsertSource::TreeDom(dom) => (dom.0, None),
            super::from_pyobject::IntoInsertSource::Node(state) => {
                (state.treedom, Some(state.node_id))
            }
        };

        if std::sync::Arc::ptr_eq(&self.treedom, &src_dom_arc) {
            return Err(pyo3::exceptions::PyValueError::new_err(
                "cannot insert from the same TreeDom",
            ));
        }

        let (mut dst, mut src) = lock::lock_ordered(&self.treedom, &src_dom_arc);
        let src_node_id = src_node_opt.unwrap_or_else(|| src.root());

        dst.drain_into(self.node_id, position, &mut src, src_node_id).map_err(|err| match err {
            treedom::DrainError::TargetRemoved => {
                pyo3::exceptions::PyRuntimeError::new_err("the target node has been removed.")
            }
            treedom::DrainError::SourceRemoved => {
                pyo3::exceptions::PyRuntimeError::new_err("the source node has been removed.")
            }
        })
    }

    /// Returns node data. Locks the treedom to access the data (which is expensive),
    /// so prefer other methods when possible.
    pub fn get_data(&self) -> pyo3::PyResult<parking_lot::MappedMutexGuard<'_, treedom::NodeData>> {
        let dom = self.treedom.lock();

        parking_lot::MutexGuard::try_map(dom, |dom| dom.arena_mut().get_data_mut(self.node_id))
            .map_err(|_| pyo3::exceptions::PyRuntimeError::new_err("the node has been removed."))
    }
}

impl PartialEq for NodeState {
    /// Compares two node handles by owning tree identity, node type, and underlying [`treedom::NodeData`].
    fn eq(&self, other: &Self) -> bool {
        if self.node_type != other.node_type
            || !std::sync::Arc::ptr_eq(&self.treedom, &other.treedom)
        {
            return false;
        }

        if self.node_id == other.node_id {
            return true;
        }

        let dom = self.treedom.lock();
        let arena = dom.arena();
        let (Some(left), Some(right)) =
            (arena.get_data(self.node_id), arena.get_data(other.node_id))
        else {
            return false;
        };

        left == right
    }
}
impl Eq for NodeState {}

impl<'py> pyo3::IntoPyObject<'py> for NodeState {
    type Error = pyo3::PyErr;
    type Target = pyo3::PyAny;
    type Output = pyo3::Bound<'py, Self::Target>;

    fn into_pyobject(self, py: pyo3::prelude::Python<'py>) -> Result<Self::Output, Self::Error> {
        match self.node_type {
            NodeType::Document => pyo3::Bound::new(
                py,
                pyo3::PyClassInitializer::from(super::PyBaseNode(self))
                    .add_subclass(super::PyDocument),
            )
            .map(pyo3::Bound::into_any),
            NodeType::Doctype => pyo3::Bound::new(
                py,
                pyo3::PyClassInitializer::from(super::PyBaseNode(self))
                    .add_subclass(super::PyDoctype),
            )
            .map(pyo3::Bound::into_any),
            NodeType::Comment => pyo3::Bound::new(
                py,
                pyo3::PyClassInitializer::from(super::PyBaseNode(self))
                    .add_subclass(super::PyComment),
            )
            .map(pyo3::Bound::into_any),
            NodeType::Text => pyo3::Bound::new(
                py,
                pyo3::PyClassInitializer::from(super::PyBaseNode(self)).add_subclass(super::PyText),
            )
            .map(pyo3::Bound::into_any),
            NodeType::Element => pyo3::Bound::new(
                py,
                pyo3::PyClassInitializer::from(super::PyBaseNode(self))
                    .add_subclass(super::PyElement),
            )
            .map(pyo3::Bound::into_any),
            NodeType::ProcessingInstruction => pyo3::Bound::new(
                py,
                pyo3::PyClassInitializer::from(super::PyBaseNode(self))
                    .add_subclass(super::PyProcessingInstruction),
            )
            .map(pyo3::Bound::into_any),
        }
    }
}
