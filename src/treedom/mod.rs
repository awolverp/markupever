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

#[allow(unused_imports)]
pub use node::into_atomic_tendril;

mod namespaces;
pub use namespaces::NamespaceMap;

mod serializer;
pub use serializer::Indent;
pub use serializer::Serializer;
pub use serializer::SpaceIndent;
pub use serializer::TreeIndent;

mod parser;
pub use parser::ParserSink;
pub use parser::create_html_document_parser;
pub use parser::create_html_fragment_parser;
pub use parser::create_xml_document_parser;

mod lossy_utf8;
pub use lossy_utf8::LossyUtf8Decoder;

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

/// Position where a new or drained node is inserted relative to a target node.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, strum::EnumString)]
#[strum(ascii_case_insensitive)]
pub enum InsertPosition {
    /// Add as the `last_child` of the target node.
    #[strum(serialize = "append")]
    #[default]
    Append,
    /// Add as the `first_child` of the target node.
    #[strum(serialize = "prepend")]
    Prepend,
    /// Add as the `next_sibling` of the target node.
    #[strum(serialize = "after")]
    After,
    /// Add as the `prev_sibling` of the target node.
    #[strum(serialize = "before")]
    Before,
}

/// Error returned when [`TreeDom::remove_subtree`] cannot proceed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoveError {
    /// Target node has already been removed or its ID is stale.
    Removed,
    /// Refused to remove the root document node.
    IsRoot,
}

/// Error returned when [`TreeDom::drain_into`] cannot proceed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrainError {
    /// Destination target node has already been removed or its ID is stale.
    TargetRemoved,
    /// Source node has already been removed or its ID is stale.
    SourceRemoved,
}

/// Shorthand for `indextree::Arena<NodeData>`
pub type Arena = indextree::Arena<NodeData>;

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
    #[inline]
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
    #[inline]
    pub fn namespaces(&self) -> &NamespaceMap {
        &self.namespaces
    }

    /// Returns a mutable reference to the DOM's [`NamespaceMap`].
    #[inline]
    pub fn namespaces_mut(&mut self) -> &mut NamespaceMap {
        &mut self.namespaces
    }

    /// Returns the [`indextree::NodeId`] of the root node within the arena.
    #[inline]
    pub fn root(&self) -> indextree::NodeId {
        self.root
    }

    /// Returns a shared reference to the DOM's [`Arena`].
    #[inline]
    pub fn arena(&self) -> &Arena {
        &self.arena
    }

    /// Returns a mutable reference to the DOM's [`Arena`].
    #[inline]
    pub fn arena_mut(&mut self) -> &mut Arena {
        &mut self.arena
    }

    /// Records an element's `(prefix, ns)` binding in `self.namespaces` and infers
    /// `self.document_kind` when it is still [`DocumentKind::Unknown`].
    pub fn register_element_namespace(
        &mut self,
        prefix: Option<&html5ever::Prefix>,
        ns: &html5ever::Namespace,
    ) {
        if let Some(prefix) = prefix {
            self.namespaces.insert(prefix, ns);
        }

        if self.namespaces.is_empty() && !ns.is_empty() {
            let prefix = html5ever::Prefix::from("");
            self.namespaces.insert(&prefix, ns);
        }

        // Try to detect `document_kind` from namespace when it is `Unknown`.
        if self.document_kind.is_unknown() {
            if *ns == html5ever::ns!(html) {
                self.document_kind = DocumentKind::Html;
            } else if *ns == html5ever::ns!(xml) || *ns == html5ever::ns!(xmlns) {
                self.document_kind = DocumentKind::Xml;
            }
        }
    }

    /// Decrements a prefixed element's `(prefix, ns)` binding in `self.namespaces`.
    ///
    /// Matches `Element.set_name`: only explicit prefixes are decremented; unprefixed
    /// default `""` bindings inserted when `namespaces` was empty are left untouched.
    #[inline]
    pub fn unregister_element_namespace(
        &mut self,
        prefix: Option<&html5ever::Prefix>,
        ns: &html5ever::Namespace,
    ) {
        if let Some(prefix) = prefix {
            self.namespaces.remove_binding(prefix, ns);
        }
    }

    /// Decrements namespace bindings for every element in `id`'s subtree (optionally skipping `id`).
    fn unregister_subtree_namespaces(&mut self, id: indextree::NodeId, skip_self: bool) {
        let arena = &self.arena;
        let namespaces = &mut self.namespaces;
        for node_id in id.descendants(arena).skip(usize::from(skip_self)) {
            if let Some(NodeData::Element(el)) = arena.get_data(node_id)
                && let Some(prefix) = &el.name.prefix
            {
                namespaces.remove_binding(prefix, &el.name.ns);
            }
        }
    }

    /// Removes `id` and all of its descendants from the arena, updating namespace refcounts.
    ///
    /// Returns [`RemoveError::IsRoot`] if `id` is `self.root()`, or [`RemoveError::Removed`]
    /// if `id` has already been removed.
    pub fn remove_subtree(&mut self, id: indextree::NodeId) -> Result<(), RemoveError> {
        if id.is_removed(&self.arena) {
            return Err(RemoveError::Removed);
        }
        if id == self.root {
            return Err(RemoveError::IsRoot);
        }
        self.unregister_subtree_namespaces(id, false);
        id.remove_subtree(&mut self.arena);
        Ok(())
    }

    /// Removes all children and descendants of `id` while keeping `id` attached in place.
    ///
    /// Safe on the root node (clears the document) and a no-op on live leaf nodes.
    /// Returns [`indextree::NodeError::Removed`] if `id` has already been removed.
    pub fn remove_children(&mut self, id: indextree::NodeId) -> Result<(), indextree::NodeError> {
        if id.is_removed(&self.arena) {
            return Err(indextree::NodeError::Removed);
        }
        self.unregister_subtree_namespaces(id, true);
        id.remove_children(&mut self.arena);
        Ok(())
    }

    /// Drains `src_node` from `src` into `self` relative to `target` at `position`.
    ///
    /// When `src_node == src.root`, drains all direct children of `src.root` (leaving the
    /// source root live and empty). Otherwise, drains `src_node` and all of its descendants
    /// (freeing them in `src`). Moves `NodeData` payloads in place with zero cloning and
    /// keeps both DOMs' [`NamespaceMap`] refcounts in sync.
    ///
    /// Callers must ensure `self` and `src` are distinct [`TreeDom`] instances.
    pub fn drain_into(
        &mut self,
        target: indextree::NodeId,
        position: InsertPosition,
        src: &mut TreeDom,
        src_node: indextree::NodeId,
    ) -> Result<(), DrainError> {
        macro_rules! take_node_data {
            ($arena:expr, $id:expr) => {{
                let slot =
                    $arena.get_data_mut($id).expect("source node must be live while draining");

                std::mem::replace(slot, NodeData::Document(Document))
            }};
        }

        if target.is_removed(&self.arena) {
            return Err(DrainError::TargetRemoved);
        }
        if src_node.is_removed(&src.arena) {
            return Err(DrainError::SourceRemoved);
        }

        let drain_children = src_node == src.root;
        let mut cur_top =
            if drain_children { src_node.first_child(&src.arena) } else { Some(src_node) };

        let mut anchor: Option<indextree::NodeId> = None;
        let mut stack: Vec<(indextree::NodeId, indextree::NodeId)> = Vec::new();

        while let Some(top_src) = cur_top {
            // Capture the next sibling before `top_src.remove_subtree` unlinks it.
            let next_top = if drain_children { top_src.next_sibling(&src.arena) } else { None };
            let top_first_child = top_src.first_child(&src.arena);

            let top_data = take_node_data!(&mut src.arena, top_src);
            // Move element namespaces
            if let NodeData::Element(el) = &top_data {
                src.unregister_element_namespace(el.name.prefix.as_ref(), &el.name.ns);
                self.register_element_namespace(el.name.prefix.as_ref(), &el.name.ns);
            }

            // Track `anchor` for `Prepend` / `After` so multiple drained siblings keep order.
            let top_dst = match (position, anchor) {
                (InsertPosition::Append, _) => target.append_value(top_data, &mut self.arena),
                (InsertPosition::Before, _) => {
                    target.insert_before_value(top_data, &mut self.arena)
                }
                (InsertPosition::Prepend, None) => {
                    let id = target.prepend_value(top_data, &mut self.arena);
                    anchor = Some(id);
                    id
                }
                (InsertPosition::After, None) => {
                    let id = target.insert_after_value(top_data, &mut self.arena);
                    anchor = Some(id);
                    id
                }
                (InsertPosition::Prepend | InsertPosition::After, Some(prev)) => {
                    let id = prev.insert_after_value(top_data, &mut self.arena);
                    anchor = Some(id);
                    id
                }
            };

            // Iteratively move descendants in pre-order using O(tree depth) stack space.
            if let Some(first_child) = top_first_child {
                stack.push((first_child, top_dst));
            }
            while let Some((cur_src, dst_parent)) = stack.pop() {
                let (next_sib, first_child) = src
                    .arena
                    .get(cur_src)
                    .map(|n| (n.next_sibling(), n.first_child()))
                    .unwrap_or((None, None));

                if let Some(sib) = next_sib {
                    stack.push((sib, dst_parent));
                }

                let data = take_node_data!(&mut src.arena, cur_src);
                // Move element namespaces
                if let NodeData::Element(el) = &data {
                    src.unregister_element_namespace(el.name.prefix.as_ref(), &el.name.ns);
                    self.register_element_namespace(el.name.prefix.as_ref(), &el.name.ns);
                }

                let cur_dst = dst_parent.append_value(data, &mut self.arena);
                if let Some(child) = first_child {
                    stack.push((child, cur_dst));
                }
            }

            // Free the emptied dummy slots in `src` (and unlink `top_src` from its parent).
            top_src.remove_subtree(&mut src.arena);
            cur_top = next_top;
        }

        Ok(())
    }
}
