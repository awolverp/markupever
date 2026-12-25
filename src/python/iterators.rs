//! PyO3 iterator types for traversing `TreeDom` arenas and DOM node axes.

use std::num::NonZeroUsize;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

use crate::internal::lock;
use crate::python::dom;
use crate::treedom;

/// Iterates over all live nodes in a `TreeDom` in arena storage order, including orphans.
///
/// Removed arena slots are skipped automatically. Because iteration tracks a 0-based slot
/// cursor rather than snapshotting node identifiers, nodes appended at slots past the cursor
/// are yielded during iteration, while newly allocated nodes reusing earlier freed slots are not.
#[pyo3::pyclass(name = "Iterator", module = "markupever.iterators", immutable_type, frozen)]
pub struct PyIterator {
    treedom: lock::ArcMutex<treedom::TreeDom>,
    index: AtomicUsize,
}

impl PyIterator {
    /// Creates a new [`PyIterator`] starting at slot `0` of `treedom`.
    #[inline]
    pub fn new(treedom: lock::ArcMutex<treedom::TreeDom>) -> Self {
        Self { treedom, index: AtomicUsize::new(0) }
    }
}

#[pyo3::pymethods]
impl PyIterator {
    /// Creates a new `Iterator` over all live nodes in `dom`.
    #[new]
    fn __new__(dom: &dom::PyTreeDom) -> Self {
        Self::new(dom.0.clone())
    }

    /// Returns `self`, satisfying the Python iterator protocol.
    fn __iter__(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyRef<'_, Self> {
        slf
    }

    /// Returns the next live node in arena storage order, or raises `StopIteration`.
    fn __next__(&self) -> Option<dom::NodeState> {
        let dom = self.treedom.lock();
        let arena = dom.arena();
        let slice = arena.as_slice();
        let mut idx = self.index.load(Ordering::Relaxed);

        while let Some(node) = slice.get(idx) {
            let slot = idx;
            idx += 1;

            if node.is_removed() {
                continue;
            }

            let Some(index1) = slot.checked_add(1).and_then(NonZeroUsize::new) else {
                break;
            };
            let Some(node_id) = arena.get_node_id_at(index1) else {
                continue;
            };

            // SAFETY: `node_id` was obtained from `arena.get_node_id_at` while holding
            // the arena lock, and `node_type` matches the live `NodeData` stored at `slot`.
            let node_state = unsafe {
                dom::NodeState::new_unchecked(
                    self.treedom.clone(),
                    node_id,
                    dom::NodeType::new(node.get()),
                )
            };

            self.index.store(idx, Ordering::Relaxed);
            return Some(node_state);
        }

        self.index.store(idx, Ordering::Relaxed);
        None
    }
}

macro_rules! define_axis_iterators {
    ($(
        #[$meta:meta]
        $structname:ident => $pyname:literal ($init_step:path, $next_step:path),
    )+) => {
        $(
            #[$meta]
            #[pyo3::pyclass(name = $pyname, module = "markupever.iterators", immutable_type, frozen)]
            pub struct $structname {
                treedom: lock::ArcMutex<treedom::TreeDom>,
                next: parking_lot::Mutex<Option<indextree::NodeId>>,
            }

            impl $structname {
                /// Creates a new iterator starting from the node identified by `state`.
                pub fn new(state: &dom::NodeState) -> Self {
                    let next = {
                        let dom = state.treedom.lock();
                        let arena = dom.arena();
                        if state.node_id.is_removed(arena) {
                            None
                        } else {
                            $init_step(state.node_id, arena)
                        }
                    };

                    Self {
                        treedom: state.treedom.clone(),
                        next: parking_lot::Mutex::new(next),
                    }
                }
            }

            #[pyo3::pymethods]
            impl $structname {
                /// Creates a new iterator over this axis starting at `node`.
                #[new]
                fn __new__(node: &dom::PyBaseNode) -> Self {
                    Self::new(&node.0)
                }

                /// Returns `self`, satisfying the Python iterator protocol.
                fn __iter__(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyRef<'_, Self> {
                    slf
                }

                /// Returns the next node along this axis, or raises `StopIteration`.
                fn __next__(&self) -> Option<dom::NodeState> {
                    let mut cursor = self.next.lock();
                    let id = (*cursor)?;

                    let dom = self.treedom.lock();
                    let arena = dom.arena();
                    let Some(data) = arena.get_data(id) else {
                        *cursor = None;
                        return None;
                    };

                    *cursor = $next_step(id, arena);

                    // SAFETY: `id` was verified live via `arena.get_data(id)` while holding
                    // the arena lock, and `node_type` matches the live `NodeData`.
                    Some(unsafe {
                        dom::NodeState::new_unchecked(
                            self.treedom.clone(),
                            id,
                            dom::NodeType::new(data),
                        )
                    })
                }
            }
        )+
    };
}

define_axis_iterators!(
    /// Iterates over the ancestors (parents) of a node, excluding the starting node.
    PyAncestors => "Ancestors" (indextree::NodeId::parent, indextree::NodeId::parent),
    /// Iterates over the preceding siblings of a node, excluding the starting node.
    PyPrevSiblings => "PrevSiblings" (indextree::NodeId::previous_sibling, indextree::NodeId::previous_sibling),
    /// Iterates over the following siblings of a node, excluding the starting node.
    PyNextSiblings => "NextSiblings" (indextree::NodeId::next_sibling, indextree::NodeId::next_sibling),
    /// Iterates by repeatedly stepping into `first_child`, excluding the starting node.
    PyFirstChildren => "FirstChildren" (indextree::NodeId::first_child, indextree::NodeId::first_child),
    /// Iterates by repeatedly stepping into `last_child`, excluding the starting node.
    PyLastChildren => "LastChildren" (indextree::NodeId::last_child, indextree::NodeId::last_child),
    /// Iterates over the direct children of a node in order.
    PyChildren => "Children" (indextree::NodeId::first_child, indextree::NodeId::next_sibling),
);

/// Open or close edge yielded by `Traverse`.
#[pyo3::pyclass(name = "EdgeTraverse", module = "markupever.iterators", immutable_type, frozen)]
pub struct PyEdgeTraverse {
    node: dom::NodeState,
    closed: bool,
}

#[pyo3::pymethods]
impl PyEdgeTraverse {
    /// The node associated with this traversal edge.
    #[getter]
    fn node(&self) -> dom::NodeState {
        self.node.clone()
    }

    /// Whether this edge closes (`True`) or opens (`False`) `node`.
    #[getter]
    fn closed(&self) -> bool {
        self.closed
    }

    /// Returns whether this edge equals `other` by `closed` flag and node equality.
    fn __eq__(&self, other: &Self) -> bool {
        self.closed == other.closed && self.node == other.node
    }

    /// Returns whether this edge differs from `other`.
    fn __ne__(&self, other: &Self) -> bool {
        !self.__eq__(other)
    }

    /// Returns a developer-facing string representation of this edge.
    fn __repr__(&self) -> String {
        use crate::python_repr::PythonRepr;

        let kind = if self.closed { "closed" } else { "opened" };
        let dom = self.node.treedom.lock();
        let node_repr = match dom.arena().get_data(self.node.node_id) {
            Some(x) => x.python_repr().into_string(),
            None => "BaseNode(<no data - freed>)".to_string(),
        };

        format!("EdgeTraverse[{kind}]({node_repr})")
    }
}

enum EdgeSign {
    Open(indextree::NodeId),
    Close(indextree::NodeId),
}

struct TraverseState {
    root: Option<indextree::NodeId>,
    edge: Option<EdgeSign>,
}

impl TraverseState {
    fn new(state: &dom::NodeState) -> Self {
        let dom = state.treedom.lock();
        let root = (!state.node_id.is_removed(dom.arena())).then_some(state.node_id);
        Self { root, edge: None }
    }
}

fn advance_traverse(
    arena: &treedom::Arena,
    state: &mut TraverseState,
) -> Option<(indextree::NodeId, dom::NodeType, bool)> {
    let (next_edge, closed) = match state.edge {
        None => {
            let root = state.root?;
            (EdgeSign::Open(root), false)
        }
        Some(EdgeSign::Open(id)) => match id.first_child(arena) {
            Some(child) => (EdgeSign::Open(child), false),
            None => (EdgeSign::Close(id), true),
        },
        Some(EdgeSign::Close(id)) => {
            if state.root == Some(id) {
                state.root = None;
                state.edge = None;
                return None;
            }
            if let Some(sibling) = id.next_sibling(arena) {
                (EdgeSign::Open(sibling), false)
            } else if let Some(parent) = id.parent(arena) {
                (EdgeSign::Close(parent), true)
            } else {
                state.root = None;
                state.edge = None;
                return None;
            }
        }
    };

    let id = match next_edge {
        EdgeSign::Open(id) | EdgeSign::Close(id) => id,
    };

    let Some(data) = arena.get_data(id) else {
        state.root = None;
        state.edge = None;
        return None;
    };

    state.edge = Some(next_edge);
    Some((id, dom::NodeType::new(data), closed))
}

/// Depth-first iterator yielding `EdgeTraverse` open/close events for a subtree.
#[pyo3::pyclass(name = "Traverse", module = "markupever.iterators", immutable_type, frozen)]
pub struct PyTraverse {
    treedom: lock::ArcMutex<treedom::TreeDom>,
    state: parking_lot::Mutex<TraverseState>,
}

impl PyTraverse {
    /// Creates a new [`PyTraverse`] iterator rooted at `state`.
    pub fn new(state: &dom::NodeState) -> Self {
        Self {
            treedom: state.treedom.clone(),
            state: parking_lot::Mutex::new(TraverseState::new(state)),
        }
    }
}

#[pyo3::pymethods]
impl PyTraverse {
    /// Creates a new `Traverse` iterator over the subtree rooted at `node`.
    #[new]
    fn __new__(node: &dom::PyBaseNode) -> Self {
        Self::new(&node.0)
    }

    /// Returns `self`, satisfying the Python iterator protocol.
    fn __iter__(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyRef<'_, Self> {
        slf
    }

    /// Returns the next `EdgeTraverse` event in the subtree, or raises `StopIteration`.
    fn __next__(&self) -> Option<PyEdgeTraverse> {
        let mut state = self.state.lock();
        let dom = self.treedom.lock();
        let (id, node_type, closed) = advance_traverse(dom.arena(), &mut state)?;

        // SAFETY: `id` was verified live via `arena.get_data(id)` while holding the
        // arena lock inside `advance_traverse`, and `node_type` matches its `NodeData`.
        let node = unsafe { dom::NodeState::new_unchecked(self.treedom.clone(), id, node_type) };
        Some(PyEdgeTraverse { node, closed })
    }
}

/// Pre-order iterator over a node and all of its descendants.
#[pyo3::pyclass(name = "Descendants", module = "markupever.iterators", immutable_type, frozen)]
pub struct PyDescendants {
    treedom: lock::ArcMutex<treedom::TreeDom>,
    state: parking_lot::Mutex<TraverseState>,
}

impl PyDescendants {
    /// Creates a new [`PyDescendants`] iterator rooted at `state` (inclusive of `state`).
    pub fn new(state: &dom::NodeState) -> Self {
        Self {
            treedom: state.treedom.clone(),
            state: parking_lot::Mutex::new(TraverseState::new(state)),
        }
    }
}

#[pyo3::pymethods]
impl PyDescendants {
    /// Creates a new `Descendants` iterator over `node` and its descendants.
    #[new]
    fn __new__(node: &dom::PyBaseNode) -> Self {
        Self::new(&node.0)
    }

    /// Returns `self`, satisfying the Python iterator protocol.
    fn __iter__(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyRef<'_, Self> {
        slf
    }

    /// Returns the next node in pre-order (starting with `self`), or raises `StopIteration`.
    fn __next__(&self) -> Option<dom::NodeState> {
        let mut state = self.state.lock();
        let dom = self.treedom.lock();
        let arena = dom.arena();

        while let Some((id, node_type, closed)) = advance_traverse(arena, &mut state) {
            if closed {
                continue;
            }

            // SAFETY: `id` was verified live via `arena.get_data(id)` while holding the
            // arena lock inside `advance_traverse`, and `node_type` matches its `NodeData`.
            return Some(unsafe {
                dom::NodeState::new_unchecked(self.treedom.clone(), id, node_type)
            });
        }

        None
    }
}

/// Matches Python's `str.strip()` whitespace definition (Unicode whitespace plus ASCII `\x1c`–`\x1f`).
#[inline(always)]
pub(super) fn is_py_whitespace(c: char) -> bool {
    c.is_whitespace() || matches!(c, '\x1c' | '\x1d' | '\x1e' | '\x1f')
}

/// Extracts and optionally strips text from a `Text` (or `Comment` when enabled) node payload.
pub(super) fn extract_node_text(
    data: &treedom::NodeData,
    strip: bool,
    include_comments: bool,
) -> Option<&str> {
    let raw: &str = match data {
        treedom::NodeData::Text(t) => &t.0,
        treedom::NodeData::Comment(c) if include_comments => &c.0,
        _ => return None,
    };

    if strip {
        let trimmed = raw.trim_matches(is_py_whitespace);
        (!trimmed.is_empty()).then_some(trimmed)
    } else {
        Some(raw)
    }
}

/// Iterates over text content (and optionally comments) within a node's subtree.
#[pyo3::pyclass(name = "Strings", module = "markupever.iterators", immutable_type, frozen)]
pub struct PyStrings {
    treedom: lock::ArcMutex<treedom::TreeDom>,
    state: parking_lot::Mutex<TraverseState>,
    strip: bool,
    include_self: bool,
    include_comments: bool,
}

impl PyStrings {
    /// Creates a new [`PyStrings`] iterator over the subtree rooted at `state`.
    pub fn new(
        state: &dom::NodeState,
        strip: bool,
        include_self: bool,
        include_comments: bool,
    ) -> Self {
        Self {
            treedom: state.treedom.clone(),
            state: parking_lot::Mutex::new(TraverseState::new(state)),
            strip,
            include_self,
            include_comments,
        }
    }
}

#[pyo3::pymethods]
impl PyStrings {
    /// Creates a new `Strings` iterator over text nodes in `node`'s subtree.
    #[new]
    #[pyo3(signature=(node, strip=false, *, include_self=true, include_comments=false))]
    fn __new__(
        node: &dom::PyBaseNode,
        strip: bool,
        include_self: bool,
        include_comments: bool,
    ) -> Self {
        Self::new(&node.0, strip, include_self, include_comments)
    }

    /// Returns `self`, satisfying the Python iterator protocol.
    fn __iter__(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyRef<'_, Self> {
        slf
    }

    /// Returns the next extracted string chunk, or raises `StopIteration`.
    fn __next__(&self) -> Option<String> {
        let mut state = self.state.lock();
        let dom = self.treedom.lock();
        let arena = dom.arena();

        while let Some((id, _, closed)) = advance_traverse(arena, &mut state) {
            if closed || (!self.include_self && state.root == Some(id)) {
                continue;
            }
            let Some(data) = arena.get_data(id) else {
                continue;
            };
            if let Some(text) = extract_node_text(data, self.strip, self.include_comments) {
                return Some(text.to_owned());
            }
        }

        None
    }
}
