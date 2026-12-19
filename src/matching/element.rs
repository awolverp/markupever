//! [`selectors::Element`] wrapper for arena-backed DOM elements and selector helper utilities.

use crate::treedom;

/// Prefix marking a synthetic namespace URI that encodes multiple URIs separated by `'\0'`.
const NAMESPACE_SENTINEL: &str = "\0markupever-namespaces\0";

/// One selector namespace that means “any of these URIs”.
/// The selectors crate can store only one namespace per prefix.
pub(super) fn namespace_sentinel<'a>(
    uris: impl IntoIterator<Item = &'a html5ever::Namespace>,
) -> html5ever::Namespace {
    let mut raw = String::from("\0markupever-namespaces");
    for uri in uris {
        raw.push('\0');
        raw.push_str(uri);
    }
    html5ever::Namespace::from(raw)
}

/// Extracts the individual namespace URIs encoded by [`namespace_sentinel`], if `ns` is a sentinel.
#[inline]
fn namespace_sentinel_uris(ns: &html5ever::Namespace) -> Option<impl Iterator<Item = &str>> {
    ns.strip_prefix(NAMESPACE_SENTINEL).map(|rest| rest.split('\0'))
}

/// Converts a numeric node identifier (e.g., [`indextree::NodeId`]) into a stable [`selectors::OpaqueElement`].
///
/// # Panics
///
/// Panics if `id.into()` is `0`.
#[inline]
pub fn create_opaque_element(id: impl Into<usize>) -> selectors::OpaqueElement {
    selectors::OpaqueElement::from_ptr(std::ptr::NonNull::new(id.into() as *mut ()).unwrap())
}

/// Returns a sentinel [`selectors::OpaqueElement`] that cannot match any real DOM node.
///
/// Used when checking whether an element matches a selector solely because it is `:scope`.
#[inline(always)]
pub fn foreign_scope() -> selectors::OpaqueElement {
    create_opaque_element(usize::MAX)
}

/// Lightweight [`selectors::Element`] view over an element node in a [`treedom::TreeDom`].
#[derive(Debug, Clone, Copy)]
pub struct ElementRef<'a> {
    /// Owning DOM tree used for ancestor, sibling, child, and document-kind lookups.
    dom: &'a treedom::TreeDom,
    /// Arena identifier of the referenced element node.
    node_id: indextree::NodeId,
    /// Borrowed element payload for fast access to name and attributes without re-indexing the arena.
    element: &'a treedom::Element,
}

impl<'a> ElementRef<'a> {
    /// Constructs an [`ElementRef`] for `id` in `dom` if the node exists and is a [`treedom::NodeData::Element`].
    #[inline]
    pub fn new(dom: &'a treedom::TreeDom, id: indextree::NodeId) -> Option<Self> {
        let node = dom.arena().get(id)?;
        match node.get() {
            treedom::NodeData::Element(element) => Some(Self { dom, node_id: id, element }),
            _ => None,
        }
    }

    /// Returns a reference to the owning [`treedom::TreeDom`].
    #[inline(always)]
    pub fn dom(&self) -> &'a treedom::TreeDom {
        self.dom
    }

    /// Returns the arena identifier of the referenced element node.
    #[inline(always)]
    pub fn node_id(&self) -> indextree::NodeId {
        self.node_id
    }

    /// Returns a reference to the underlying [`treedom::Element`].
    #[inline(always)]
    pub fn element(&self) -> &'a treedom::Element {
        self.element
    }

    /// Resolves `id` in `self.dom` and wraps it as an [`ElementRef`] if it exists and is an element.
    #[inline]
    fn wrap(&self, id: indextree::NodeId) -> Option<Self> {
        Self::new(self.dom, id)
    }
}

impl selectors::Element for ElementRef<'_> {
    type Impl = super::selector::SelectorImpl;

    #[inline(always)]
    fn opaque(&self) -> selectors::OpaqueElement {
        create_opaque_element(self.node_id)
    }

    #[inline(always)]
    fn parent_node_is_shadow_root(&self) -> bool {
        false
    }

    #[inline(always)]
    fn containing_shadow_host(&self) -> Option<Self> {
        None
    }

    #[inline(always)]
    fn is_pseudo_element(&self) -> bool {
        false
    }

    #[inline(always)]
    fn is_part(&self, _name: &<Self::Impl as selectors::SelectorImpl>::Identifier) -> bool {
        false
    }

    #[inline]
    fn is_same_type(&self, other: &Self) -> bool {
        let left = &self.element.name;
        let right = &other.element.name;
        left.ns == right.ns && left.local == right.local
    }

    #[inline(always)]
    fn imported_part(
        &self,
        _name: &<Self::Impl as selectors::SelectorImpl>::Identifier,
    ) -> Option<<Self::Impl as selectors::SelectorImpl>::Identifier> {
        None
    }

    #[inline]
    #[cfg_attr(feature = "nightly", optimize(speed))]
    fn parent_element(&self) -> Option<Self> {
        self.node_id.parent(self.dom.arena()).and_then(|id| self.wrap(id))
    }

    #[inline]
    #[cfg_attr(feature = "nightly", optimize(speed))]
    fn prev_sibling_element(&self) -> Option<Self> {
        self.node_id.preceding_siblings(self.dom.arena()).skip(1).find_map(|id| self.wrap(id))
    }

    #[inline]
    #[cfg_attr(feature = "nightly", optimize(speed))]
    fn next_sibling_element(&self) -> Option<Self> {
        self.node_id.following_siblings(self.dom.arena()).skip(1).find_map(|id| self.wrap(id))
    }

    #[inline]
    #[cfg_attr(feature = "nightly", optimize(speed))]
    fn first_element_child(&self) -> Option<Self> {
        self.node_id.children(self.dom.arena()).find_map(|id| self.wrap(id))
    }

    #[inline]
    fn is_html_element_in_html_document(&self) -> bool {
        self.dom.document_kind.is_html() && self.element.name.ns == html5ever::ns!(html)
    }

    #[inline(always)]
    fn has_local_name(
        &self,
        local_name: &<Self::Impl as selectors::SelectorImpl>::BorrowedLocalName,
    ) -> bool {
        self.element.name.local == *local_name
    }

    fn has_namespace(
        &self,
        ns: &<Self::Impl as selectors::SelectorImpl>::BorrowedNamespaceUrl,
    ) -> bool {
        let element_ns = &self.element.name.ns;

        if let Some(mut choices) = namespace_sentinel_uris(ns) {
            return choices.any(|x| x == element_ns.as_str());
        }

        element_ns == ns
    }

    #[cfg_attr(feature = "nightly", optimize(speed))]
    fn attr_matches(
        &self,
        ns: &selectors::attr::NamespaceConstraint<
            &<Self::Impl as selectors::SelectorImpl>::NamespaceUrl,
        >,
        local_name: &<Self::Impl as selectors::SelectorImpl>::LocalName,
        operation: &selectors::attr::AttrSelectorOperation<
            &<Self::Impl as selectors::SelectorImpl>::AttrValue,
        >,
    ) -> bool {
        self.element.attrs.iter().any(|(key, val)| {
            !matches!(*ns, selectors::attr::NamespaceConstraint::Specific(url) if *url != key.ns)
                && *local_name.as_localname() == key.local
                && operation.eval_str(val)
        })
    }

    #[inline]
    #[cfg_attr(feature = "nightly", optimize(speed))]
    fn has_attr_in_no_namespace(
        &self,
        local_name: &<Self::Impl as selectors::SelectorImpl>::LocalName,
    ) -> bool {
        let target = local_name.as_localname();
        self.element.attrs.iter().any(|(key, _)| key.ns == html5ever::ns!() && key.local == *target)
    }

    #[inline(always)]
    fn match_non_ts_pseudo_class(
        &self,
        _pc: &<Self::Impl as selectors::SelectorImpl>::NonTSPseudoClass,
        _context: &mut selectors::context::MatchingContext<Self::Impl>,
    ) -> bool {
        false
    }

    #[inline(always)]
    fn match_pseudo_element(
        &self,
        _pe: &<Self::Impl as selectors::SelectorImpl>::PseudoElement,
        _context: &mut selectors::context::MatchingContext<Self::Impl>,
    ) -> bool {
        false
    }

    #[inline]
    fn is_link(&self) -> bool {
        self.element.name.ns == html5ever::ns!(html)
            && matches!(
                self.element.name.local,
                html5ever::local_name!("a")
                    | html5ever::local_name!("area")
                    | html5ever::local_name!("link")
            )
            && self.element.attrs.iter().any(|(key, _)| {
                key.ns == html5ever::ns!() && key.local == html5ever::local_name!("href")
            })
    }

    #[inline]
    fn is_html_slot_element(&self) -> bool {
        self.is_html_element_in_html_document()
            && self.element.name.local == html5ever::local_name!("slot")
    }

    #[inline]
    #[cfg_attr(feature = "nightly", optimize(speed))]
    fn has_id(
        &self,
        id: &<Self::Impl as selectors::SelectorImpl>::Identifier,
        case_sensitivity: selectors::attr::CaseSensitivity,
    ) -> bool {
        self.element
            .attrs
            .get_id()
            .map(|val| case_sensitivity.eq(val.as_bytes(), id.as_bytes()))
            .unwrap_or(false)
    }

    #[inline]
    #[cfg_attr(feature = "nightly", optimize(speed))]
    fn has_class(
        &self,
        name: &<Self::Impl as selectors::SelectorImpl>::Identifier,
        case_sensitivity: selectors::attr::CaseSensitivity,
    ) -> bool {
        self.element
            .attrs
            .get_classes()
            .iter()
            .any(|c| case_sensitivity.eq(c.as_bytes(), name.as_bytes()))
    }

    #[inline(always)]
    fn has_custom_state(
        &self,
        _name: &<Self::Impl as selectors::SelectorImpl>::Identifier,
    ) -> bool {
        false
    }

    fn is_empty(&self) -> bool {
        !self.node_id.children(self.dom.arena()).any(|child_id| {
            match self.dom.arena().get_data(child_id) {
                Some(treedom::NodeData::Element(_)) => true,
                Some(treedom::NodeData::Text(text)) => !text.0.is_empty(),
                _ => false,
            }
        })
    }

    #[inline]
    fn is_root(&self) -> bool {
        // In CSS Selectors, `:root` matches an element whose parent is a `Document` node
        // (e.g., `<html>` under `NodeData::Document`). Checking `parent_element().is_none()`
        // or `parent().is_none()` would be wrong because detached elements have no parent
        // while `<html>` has the `Document` node as its parent.
        let Some(parent_id) = self.node_id.parent(self.dom.arena()) else {
            return false;
        };

        matches!(self.dom.arena().get_data(parent_id), Some(treedom::NodeData::Document(..)))
    }

    #[inline(always)]
    fn apply_selector_flags(&self, _flags: selectors::matching::ElementSelectorFlags) {}

    fn add_element_unique_hashes(&self, filter: &mut selectors::bloom::BloomFilter) -> bool {
        use precomputed_hash::PrecomputedHash;

        // Same hashes the selector atoms store. A different function makes
        // the bloom filter reject elements that do match.
        filter.insert_hash(self.element.name.ns.precomputed_hash());
        filter.insert_hash(self.element.name.local.precomputed_hash());

        if let Some(id) = self.element.attrs.get_id() {
            filter.insert_hash(super::selector::hash_str(id));
        }

        for class in self.element.attrs.get_classes() {
            filter.insert_hash(super::selector::hash_str(class.as_ref()));
        }

        true
    }
}
