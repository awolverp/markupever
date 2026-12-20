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
pub use node::into_atomic_tendril;

mod namespaces;
pub use namespaces::NamespaceMap;

mod serializer;
pub use serializer::Serializer;

mod parser;
pub use parser::ParserSink;
pub use parser::create_html_document_parser;
pub use parser::create_html_fragment_parser;
pub use parser::create_xml_document_parser;

#[cfg(test)]
mod tests;

/// The markup language mode associated with a [`TreeDom`].
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, strum::EnumIs, strum::EnumString, strum::IntoStaticStr,
)]
#[strum(ascii_case_insensitive)]
pub enum DocumentKind {
    /// Document kind has not been determined or was constructed manually.
    #[strum(serialize = "unknown")]
    Unknown,
    /// Document parsed or treated as HTML.
    #[strum(serialize = "html")]
    Html,
    /// Document parsed or treated as XML.
    #[strum(serialize = "xml")]
    Xml,
}

/// A document's quirks mode. Custom version of `html5ever::interface::QuirksMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::EnumString, strum::IntoStaticStr)]
#[strum(ascii_case_insensitive)]
pub enum QuirksMode {
    /// `html5ever::interface::QuirksMode::Quirks`
    #[strum(serialize = "full")]
    Full,
    /// `html5ever::interface::QuirksMode::LimitedQuirks`
    #[strum(serialize = "limited")]
    Limited,
    /// `html5ever::interface::QuirksMode::NoQuirks`
    #[strum(serialize = "off")]
    Off,
}

impl From<QuirksMode> for html5ever::interface::QuirksMode {
    fn from(value: QuirksMode) -> Self {
        match value {
            QuirksMode::Full => html5ever::interface::QuirksMode::Quirks,
            QuirksMode::Limited => html5ever::interface::QuirksMode::LimitedQuirks,
            QuirksMode::Off => html5ever::interface::QuirksMode::NoQuirks,
        }
    }
}

impl From<html5ever::interface::QuirksMode> for QuirksMode {
    fn from(value: html5ever::interface::QuirksMode) -> Self {
        match value {
            html5ever::interface::QuirksMode::Quirks => QuirksMode::Full,
            html5ever::interface::QuirksMode::LimitedQuirks => QuirksMode::Limited,
            html5ever::interface::QuirksMode::NoQuirks => QuirksMode::Off,
        }
    }
}

/// Shorthand for `indextree::Arena<NodeData>`
pub type Arena = indextree::Arena<NodeData>;

/// Shorthand for `indextree::Node<NodeData>`
pub type Node = indextree::Node<NodeData>;

/// An arena-backed DOM tree stored in an [`indextree::Arena`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeDom {
    /// Backing arena storing all nodes in the document tree.
    arena: Arena,
    /// Identifier of the root node within `arena`.
    root: indextree::NodeId,
    /// Reference-counted active XML/HTML prefix-to-namespace bindings.
    namespaces: NamespaceMap,

    /// Optional context element name when parsing a document fragment.
    pub fragment_context: Option<html5ever::QualName>,
    /// Markup dialect of the document (`HTML`, `XML`, or `Unknown`).
    pub document_kind: DocumentKind,
    /// HTML parser quirks mode determined for the document.
    pub quirks_mode: QuirksMode,
}

impl TreeDom {
    /// Creates a new [`TreeDom`] initialized with a single `root` node.
    #[inline(always)]
    pub fn new(
        root: impl Into<NodeData>,
        namespaces: NamespaceMap,
        fragment_context: Option<html5ever::QualName>,
        document_kind: DocumentKind,
        quirks_mode: QuirksMode,
    ) -> Self {
        Self::with_capacity(1, root, namespaces, fragment_context, document_kind, quirks_mode)
    }

    /// Creates a new [`TreeDom`] with `arena` pre-allocated for at least `capacity` nodes.
    pub fn with_capacity(
        capacity: usize,
        root: impl Into<NodeData>,
        namespaces: NamespaceMap,
        fragment_context: Option<html5ever::QualName>,
        document_kind: DocumentKind,
        quirks_mode: QuirksMode,
    ) -> Self {
        let mut arena = Arena::with_capacity(capacity.max(1));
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

    /// Returns the [`indextree::NodeId`] of the root node within the arena.
    #[inline(always)]
    pub fn root(&self) -> indextree::NodeId {
        self.root
    }

    /// Returns a reference to the [`NodeData`] for `id`, if present in the arena.
    ///
    /// Returns `None` if `id` is out of bounds, its generation stamp does not match,
    /// or the node has been removed.
    #[inline(always)]
    pub fn get(&self, id: indextree::NodeId) -> Option<&NodeData> {
        self.arena.get_data(id)
    }

    /// Returns a shared reference to the DOM's [`Arena`].
    #[inline(always)]
    pub fn arena(&self) -> &Arena {
        &self.arena
    }

    /// Returns a mutable reference to the DOM's [`Arena`].
    #[inline(always)]
    pub fn arena_mut(&mut self) -> &mut Arena {
        &mut self.arena
    }
}
