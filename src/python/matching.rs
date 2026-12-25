//! PyO3 CSS selector matching bindings (`markupever.matching`).
//!
//! # Key design invariants
//!
//! - **DFS order without recursion:** Subtrees are walked in document (pre-order
//!   depth-first) order using `pending_parent` (the most recently entered node whose
//!   children have not been visited yet) plus `stack` (deferred `next_sibling` subtrees).
//! - **Safe mid-iteration mutation:** Callers may detach or remove a yielded element
//!   in Python while iterating `for el in node.select(...)`. Because `next_sibling`
//!   is pushed onto `stack` *before* returning a match, and because `pending_parent`
//!   and popped stack entries are re-validated for liveness and attachment on the next
//!   call, detached/removed nodes are skipped instead of breaking traversal or panicking.
//! - **CSS `:scope` semantics:**
//!   - When selecting from a non-element node (for example, `Document`), `scope` is
//!     `None`, so the `selectors` crate resolves `:scope` to `:root`.
//!   - When selecting from an `Element`, descendants are checked normally with
//!     `scope = Some(opaque(root_id))`. The starting element itself is *not* matched
//!     by ordinary selectors like `div.select("div")`; it is only yielded if it
//!     matches *solely* because it is `:scope` (checked via
//!     [`matching::ExpressionGroup::matches_only_as_scope`]).
//! - **Lock ordering (`gil_used = false`):** [`PySelect`] is `frozen` and `Send + Sync`.
//!   Whenever both locks are needed, `PySelect::state` is always acquired *before*
//!   `PySelect::treedom` to avoid AB/BA deadlocks across threads.

use crate::internal::lock;
use crate::matching;
use crate::python::dom;
use crate::treedom;

/// Internal cursor, pagination, and cache state shared between [`PySelect`] and [`select_one`].
///
/// Keeping both APIs on the same state machine ensures identical behavior for `:scope`
/// handling, DFS ordering, `offset`, `limit`, and selector caching.
struct SelectState {
    /// Arena identifier of the node where `select()` / `select_one()` was called.
    root_id: indextree::NodeId,
    /// Precomputed opaque identity of `root_id` when it is an `Element`.
    ///
    /// Non-element nodes (such as `Document`, `Text`, or `Comment`) cannot match
    /// `:scope`, so this is `None` for them (making `selectors` treat `:scope` as `:root`).
    scope: Option<matching::OpaqueElement>,
    /// Compiled CSS selector list paired with the DOM's quirks mode at creation time.
    expr: matching::ExpressionGroup,
    /// Per-query caches (`:nth-child`, `:nth-of-type`, `:has()`, bloom filters) reused
    /// across all elements visited during this single selection pass.
    caches: matching::SelectorCaches,
    /// Whether `root_id` still needs its one-time `:scope`-only check before walking
    /// its descendants.
    ///
    /// Only `true` when `root_id` is an `Element` *and* `expr` actually references
    /// `:scope` (otherwise `matches_only_as_scope` could never return `true`).
    check_start: bool,
    /// Node whose `first_child` should be entered on the next step, if any.
    ///
    /// Initialized to `Some(root_id)` so traversal begins with `root_id`'s children.
    /// After a matching element with children is yielded, this stores that yielded
    /// element so the next call descends into its subtree—unless the caller detached
    /// or removed it in the meantime.
    pending_parent: Option<indextree::NodeId>,
    /// Deferred sibling nodes waiting to be explored after the current branch finishes,
    /// stored in LIFO order so the leftmost pending sibling is popped first (pre-order DFS).
    stack: Vec<indextree::NodeId>,
    /// Remaining number of matches allowed to be yielded.
    ///
    /// `None` means unlimited (`limit == 0` in Python). `Some(0)` means the iterator
    /// is exhausted (either because `limit` was reached or the traversal finished).
    /// Using `Option<usize>` avoids confusing the input `limit = 0` ("no limit") with
    /// having zero matches left to emit.
    remaining: Option<usize>,
    /// Number of initial matches that still need to be skipped before yielding.
    offset: usize,
}

impl SelectState {
    /// Compiles `expr` against `state`'s current DOM metadata and initializes traversal state.
    ///
    /// Selector compilation happens eagerly (even if `state` is a leaf or removed node) so
    /// invalid CSS syntax always raises `ValueError` immediately at call time.
    ///
    /// Passing `limit == 0` configures unlimited results (`remaining = None`).
    fn new(
        state: &dom::NodeState,
        expr: &str,
        limit: usize,
        offset: usize,
    ) -> pyo3::PyResult<Self> {
        let is_element = state.node_type.is_element();
        // `NodeId` is 1-based in `indextree`, so `create_opaque_element` never receives 0.
        let scope = is_element.then(|| matching::create_opaque_element(state.node_id));
        let root_id = state.node_id;

        // Snapshot the DOM's namespace bindings and quirks mode once while compiling
        // the selector list, then drop the lock immediately.
        let expr = {
            let dom = state.treedom.lock();
            matching::ExpressionGroup::new(expr, Some(dom.namespaces()), dom.quirks_mode)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?
        };

        Ok(Self {
            root_id,
            scope,
            // Skip the upfront start-element check altogether for non-elements or
            // selectors that do not contain `:scope`.
            check_start: is_element && expr.has_scope(),
            expr,
            caches: matching::SelectorCaches::default(),
            pending_parent: Some(root_id),
            stack: Vec::new(),
            remaining: (limit > 0).then_some(limit),
            offset,
        })
    }
}

/// Pops the next deferred sibling subtree that is still live and attached to a parent.
///
/// Nodes pushed onto `stack` earlier may have been removed or detached by Python code
/// between `__next__` calls. Checking `arena.get_data(id)` also guards against arena
/// slot reuse via `indextree`'s generation stamp.
#[inline(always)]
fn pop_attached(
    stack: &mut Vec<indextree::NodeId>,
    arena: &treedom::Arena,
) -> Option<indextree::NodeId> {
    while let Some(id) = stack.pop() {
        if arena.get_data(id).is_some() && id.parent(arena).is_some() {
            return Some(id);
        }
    }
    None
}

/// Advances the DFS cursor until the next matching `Element` is found, ignoring `offset`/`limit`.
///
/// Before returning a matched element, this function saves its continuation point:
/// - its `next_sibling` (if any) is pushed onto `stack`, and
/// - the element itself is stored in `pending_parent` (if it has children).
///
/// Saving the sibling *before* returning ensures that if the caller detaches or removes
/// the yielded element before the next iteration step, the rest of the tree is still
/// visited in order.
fn raw_next_match(dom: &treedom::TreeDom, state: &mut SelectState) -> Option<indextree::NodeId> {
    let arena = dom.arena();

    // Step 1: One-time check of the starting element for `:scope`-only matches.
    // For example, on `<div class="box"><div class="box"></div></div>`:
    // - `outer.select("div")` excludes `outer`
    // - `outer.select(":scope")` and `outer.select(":scope.box")` include `outer`
    // - `outer.select(":is(:scope, .box)")` excludes `outer` (matches even without `:scope`)
    if state.check_start {
        state.check_start = false;
        let Some(root_el) = matching::ElementRef::new(dom, state.root_id) else {
            // The starting element was removed before the first `__next__` call.
            state.pending_parent = None;
            state.stack.clear();
            return None;
        };
        if state.root_id.first_child(arena).is_none() {
            state.pending_parent = None;
        }
        if let Some(scope) = state.scope
            && state.expr.matches_only_as_scope(root_el, scope, &mut state.caches)
        {
            return Some(state.root_id);
        }
    }

    // Step 2: Pick where to resume the DFS walk.
    // Prefer descending into `pending_parent`'s first child—provided that parent is still
    // live and still attached (except `root_id` itself, which may be `Document` or an orphan
    // element). Otherwise, backtrack to the next live, attached sibling on `stack`.
    let mut current = state
        .pending_parent
        .take()
        .filter(|&pid| {
            arena.get_data(pid).is_some() && (pid == state.root_id || pid.parent(arena).is_some())
        })
        .and_then(|pid| pid.first_child(arena))
        .or_else(|| pop_attached(&mut state.stack, arena));

    // Step 3: Walk nodes in pre-order DFS until an `Element` matches `state.expr`.
    // Non-element nodes (text, comments, doctypes, PIs) cannot match CSS selectors, but
    // we still traverse past their siblings/children so the walk stays complete.
    while let Some(id) = current {
        if let Some(el) = matching::ElementRef::new(dom, id)
            && state.expr.matches(el, state.scope, &mut state.caches)
        {
            // Save continuation state *before* yielding `id` so mutating `id` in Python
            // cannot disconnect its following siblings from the traversal.
            if let Some(sibling) = id.next_sibling(arena) {
                state.stack.push(sibling);
            }
            if id.first_child(arena).is_some() {
                state.pending_parent = Some(id);
            }
            return Some(id);
        }

        // Not a match: move to `first_child` first (pushing `next_sibling` for later
        // backtracking), else `next_sibling`, else backtrack via `stack`.
        current = if let Some(child) = id.first_child(arena) {
            if let Some(sibling) = id.next_sibling(arena) {
                state.stack.push(sibling);
            }
            Some(child)
        } else if let Some(sibling) = id.next_sibling(arena) {
            Some(sibling)
        } else {
            pop_attached(&mut state.stack, arena)
        };
    }

    None
}

/// Applies `offset` skipping and `remaining` (limit) tracking on top of [`raw_next_match`].
///
/// Marks `state.remaining = Some(0)` once the underlying traversal is exhausted so
/// subsequent `__next__` calls short-circuit without re-locking the `TreeDom`.
fn next_match(dom: &treedom::TreeDom, state: &mut SelectState) -> Option<indextree::NodeId> {
    if state.remaining == Some(0) {
        return None;
    }

    loop {
        let Some(id) = raw_next_match(dom, state) else {
            state.remaining = Some(0);
            return None;
        };

        if state.offset > 0 {
            state.offset -= 1;
            continue;
        }

        if let Some(rem) = &mut state.remaining {
            *rem -= 1;
        }

        return Some(id);
    }
}

/// Iterator that yields `Element` nodes matching a CSS selector expression.
///
/// Exposed to Python as `markupever.matching.Select` (and re-exported from `markupever`).
/// Because `state` is protected by its own mutex and the class is `frozen`, concurrent
/// calls to `next()` from multiple threads under free-threaded Python (`gil_used = false`)
/// are safe and serialized in `state` → `treedom` lock order.
#[pyo3::pyclass(name = "Select", module = "markupever", immutable_type, frozen)]
pub struct PySelect {
    /// Shared handle to the owning `TreeDom` arena.
    treedom: lock::ArcMutex<treedom::TreeDom>,
    /// Mutable cursor, caches, and pagination state for this iterator instance.
    state: parking_lot::Mutex<SelectState>,
}

impl PySelect {
    /// Creates a new [`PySelect`] iterator rooted at `state`.
    ///
    /// Returns `Err(ValueError)` if `expr` fails to parse as a CSS selector list.
    /// Passing `limit == 0` disables the match limit.
    pub fn new(
        state: &dom::NodeState,
        expr: &str,
        limit: usize,
        offset: usize,
    ) -> pyo3::PyResult<Self> {
        let select_state = SelectState::new(state, expr, limit, offset)?;
        Ok(Self { treedom: state.treedom.clone(), state: parking_lot::Mutex::new(select_state) })
    }
}

#[pyo3::pymethods]
impl PySelect {
    /// Creates a new `Select` iterator matching `expr` under `node`.
    #[new]
    #[pyo3(signature=(node, expr, limit=0, offset=0))]
    fn __new__(
        node: &dom::PyBaseNode,
        expr: &str,
        limit: usize,
        offset: usize,
    ) -> pyo3::PyResult<Self> {
        Self::new(&node.0, expr, limit, offset)
    }

    /// Returns `self`, satisfying the Python iterator protocol.
    fn __iter__(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyRef<'_, Self> {
        slf
    }

    /// Returns the next matching `Element`, or raises `StopIteration`.
    fn __next__(&self) -> Option<dom::NodeState> {
        // Lock `state` before `treedom` everywhere to preserve a single lock order.
        let mut state = self.state.lock();
        // Fast path once exhausted or `limit` has been reached: avoid touching the DOM lock.
        if state.remaining == Some(0) {
            return None;
        }

        let dom = self.treedom.lock();
        let id = next_match(&dom, &mut state)?;

        // SAFETY: `raw_next_match` only returns ids obtained from `ElementRef::new`,
        // which verified that `id` is live and stores `NodeData::Element` while `dom`
        // is still locked here.
        let ret = unsafe {
            dom::NodeState::new_unchecked(self.treedom.clone(), id, dom::NodeType::Element)
        };
        Some(ret)
    }
}

/// Returns the first `Element` matching `expr` under `state` after skipping `offset` matches.
///
/// Reuses [`SelectState`] directly with `limit = 1` under a single arena lock, avoiding
/// the allocation and mutex overhead of constructing a [`PySelect`] object for one-shot
/// queries.
pub fn select_one(
    state: &dom::NodeState,
    expr: &str,
    offset: usize,
) -> pyo3::PyResult<Option<dom::NodeState>> {
    let mut select_state = SelectState::new(state, expr, 1, offset)?;
    let dom = state.treedom.lock();
    let Some(id) = next_match(&dom, &mut select_state) else {
        return Ok(None);
    };

    // SAFETY: `raw_next_match` only returns ids obtained from `ElementRef::new`,
    // which verified that `id` is live and stores `NodeData::Element` while `dom`
    // is still locked here.
    let ret =
        unsafe { dom::NodeState::new_unchecked(state.treedom.clone(), id, dom::NodeType::Element) };

    Ok(Some(ret))
}
