//! Arena-backed DOM tree representation, node types, namespace tracking, and serialization.

mod node;

pub use node::AtomicTendril;
pub use node::Comment;
pub use node::Doctype;
pub use node::Document;
pub use node::Element;
pub use node::ElementAttrs;
pub use node::NodeData;
pub use node::ProcessingInstruction;
pub use node::Text;

mod namespaces;
pub use namespaces::NamespaceMap;

mod serializer;
pub use serializer::Serializer;

mod htmlparser;

/// The markup language mode associated with a [`TreeDom`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DocumentKind {
    /// Document kind has not been determined or was constructed manually.
    Unknown,
    /// Document parsed or treated as HTML.
    HTML,
    /// Document parsed or treated as XML.
    XML,
}

/// An arena-backed DOM tree stored in an [`indextree::Arena`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeDom {
    /// Backing arena storing all nodes in the document tree.
    arena: indextree::Arena<NodeData>,
    /// Identifier of the root node within `arena`.
    root: indextree::NodeId,
    /// Reference-counted active XML/HTML prefix-to-namespace bindings.
    namespaces: NamespaceMap,

    /// Optional context element name when parsing a document fragment.
    pub fragment_context: Option<html5ever::QualName>,
    /// Markup dialect of the document (`HTML`, `XML`, or `Unknown`).
    pub document_kind: DocumentKind,
    /// HTML parser quirks mode determined for the document.
    pub quirks_mode: html5ever::interface::QuirksMode,
}

impl TreeDom {
    /// Creates a new [`TreeDom`] initialized with a single `root` node.
    ///
    /// - `root`: Root node payload (for example, [`Document`] or a fragment [`Element`]).
    /// - `namespaces`: Initial [`NamespaceMap`] for active prefix bindings.
    /// - `fragment_context`: Context element [`html5ever::QualName`] if parsing a fragment.
    /// - `document_kind`: Markup dialect for this tree.
    /// - `quirks_mode`: HTML quirks mode associated with the document.
    pub fn new(
        root: impl Into<NodeData>,
        namespaces: NamespaceMap,
        fragment_context: Option<html5ever::QualName>,
        document_kind: DocumentKind,
        quirks_mode: html5ever::interface::QuirksMode,
    ) -> Self {
        let mut arena = indextree::Arena::with_capacity(1);
        let root = arena.new_node(root.into());

        Self { arena, root, namespaces, fragment_context, document_kind, quirks_mode }
    }

    /// Returns a shared reference to the DOM's [`NamespaceMap`].
    #[inline(always)]
    pub fn namespaces(&self) -> &NamespaceMap {
        &self.namespaces
    }

    /// Returns a mutable reference to the DOM's [`NamespaceMap`].
    #[inline(always)]
    pub fn namespaces_mut(&mut self) -> &mut NamespaceMap {
        &mut self.namespaces
    }

    /// Returns a reference to the [`NodeData`] for `id`, if present in the arena.
    ///
    /// Returns `None` if `id` is out of bounds, its generation stamp does not match,
    /// or the node has been removed.
    #[inline(always)]
    pub fn get(&self, id: indextree::NodeId) -> Option<&NodeData> {
        self.arena.get_data(id)
    }
}
