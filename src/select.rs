use std::sync::Arc;

struct PySelectInner {
    tree: Arc<parking_lot::Mutex<::treedom::IDTreeDOM>>,
    root_id: ::treedom::NodeId,
    /// Precomputed opaque id for the start element. The document node has no
    /// scope, so `:scope` falls through to `:root`.
    scope: Option<::matching::OpaqueElement>,
    expr: ::matching::ExpressionGroup,
    caches: ::matching::SelectorCaches,
    /// True until the start element is checked for `:scope`-only matches.
    /// `div.select("div")` does not return that div.
    check_start: bool,
    /// Yielded node (or `root_id` initially) whose children have not yet been entered.
    pending_parent: Option<::treedom::NodeId>,
    /// Remaining sibling subtrees in DFS order.
    stack: Vec<::treedom::NodeId>,
}

impl PySelectInner {
    fn new(node: crate::nodes::NodeGuard, expr: String) -> pyo3::PyResult<Self> {
        let is_element = matches!(node.type_, crate::nodes::NodeGuardType::Element);
        let scope = is_element.then(|| ::matching::opaque_from_node_id(node.id));
        let root_id = node.id;

        let expr = {
            let tree = node.tree.lock();
            ::matching::ExpressionGroup::new(&expr, Some(tree.namespaces()))
                .map_err(|e| pyo3::PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?
        };

        Ok(Self {
            tree: node.tree,
            root_id,
            scope,
            expr,
            caches: Default::default(),
            check_start: is_element,
            pending_parent: Some(root_id),
            stack: Vec::new(),
        })
    }

    /// True when `root` matches this selector only because it is `:scope`.
    fn matches_only_as_scope(
        &self,
        root: ::treedom::NodeRef<'_>,
        html_document: bool,
        quirks: ::treedom::markup5ever::interface::QuirksMode,
    ) -> bool {
        if self.scope.is_none() {
            return false;
        }

        // Evaluate with a fresh cache so `RelativeSelectorCache` entries built
        // under `self.scope` cannot alias the `foreign_scope()` check or later matches.
        let here = self.expr.matches(
            ::matching::CssNodeRef::new_unchecked(root, html_document),
            self.scope,
            quirks,
            &mut Default::default(),
        );
        if !here {
            return false;
        }

        let elsewhere = self.expr.matches(
            ::matching::CssNodeRef::new_unchecked(root, html_document),
            Some(::matching::foreign_scope()),
            quirks,
            &mut Default::default(),
        );
        !elsewhere
    }
}

impl Iterator for PySelectInner {
    type Item = crate::nodes::NodeGuard;

    fn next(&mut self) -> Option<Self::Item> {
        if self.pending_parent.is_none() && self.stack.is_empty() {
            return None;
        }

        let tree = self.tree.lock();
        let html_document = tree.html_document();
        let quirks = tree.quirks_mode();

        if self.check_start {
            self.check_start = false;
            let root = tree.get(self.root_id).unwrap();
            if !root.has_children() {
                self.pending_parent = None;
            }
            if self.matches_only_as_scope(root, html_document, quirks) {
                return Some(crate::nodes::NodeGuard::new(
                    self.tree.clone(),
                    self.root_id,
                    crate::nodes::NodeGuardType::Element,
                ));
            }
        }

        let mut current = self
            .pending_parent
            .take()
            .and_then(|parent_id| tree.get(parent_id))
            .filter(|parent| parent.id() == self.root_id || parent.parent().is_some())
            .and_then(|parent| parent.first_child())
            .or_else(|| pop_attached(&mut self.stack, &tree));

        while let Some(node) = current {
            if node.value().is_element()
                && self.expr.matches(
                    ::matching::CssNodeRef::new_unchecked(node, html_document),
                    self.scope,
                    quirks,
                    &mut self.caches,
                )
            {
                if let Some(sibling) = node.next_sibling() {
                    self.stack.push(sibling.id());
                }
                if node.has_children() {
                    self.pending_parent = Some(node.id());
                }
                return Some(crate::nodes::NodeGuard::new(
                    self.tree.clone(),
                    node.id(),
                    crate::nodes::NodeGuardType::Element,
                ));
            }

            current = if let Some(child) = node.first_child() {
                if let Some(sibling) = node.next_sibling() {
                    self.stack.push(sibling.id());
                }
                Some(child)
            } else if let Some(sibling) = node.next_sibling() {
                Some(sibling)
            } else {
                pop_attached(&mut self.stack, &tree)
            };
        }

        None
    }
}

#[inline(always)]
fn pop_attached<'a>(
    stack: &mut Vec<::treedom::NodeId>,
    tree: &'a ::treedom::IDTreeDOM,
) -> Option<::treedom::NodeRef<'a>> {
    while let Some(id) = stack.pop() {
        if let Some(node) = tree.get(id)
            && node.parent().is_some()
        {
            return Some(node);
        }
    }
    None
}

#[pyo3::pyclass(name = "Select", module = "markupever._rustlib", unsendable)]
pub struct PySelect {
    inner: PySelectInner,
}

#[pyo3::pymethods]
impl PySelect {
    #[new]
    fn new(node: crate::nodes::PyNodeRef, expression: String) -> pyo3::PyResult<Self> {
        let node = node.as_node_guard().clone();

        Ok(Self {
            inner: PySelectInner::new(node, expression)?,
        })
    }

    fn __iter__(self_: pyo3::PyRef<'_, Self>) -> pyo3::PyRef<'_, Self> {
        self_
    }

    pub fn __next__(&mut self) -> pyo3::PyResult<crate::nodes::NodeGuard> {
        self.inner
            .next()
            .ok_or_else(|| pyo3::PyErr::new::<pyo3::exceptions::PyStopIteration, _>(()))
    }
}
