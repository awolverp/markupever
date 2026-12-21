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
