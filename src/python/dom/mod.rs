mod node_state;
pub use node_state::NodeState;
pub use node_state::NodeType;

mod qualname;
pub use qualname::PyQualName;

mod element_attrs;
pub use element_attrs::PyElementAttrs;

use crate::internal::lock;
use crate::internal::pyutils;
use crate::python::from_pyobject;
use crate::python::iterators;
use crate::python::matching;
use crate::treedom;

/// Base class for DOM nodes, providing tree navigation and serialization methods.
///
/// Offers shared operations for traversing parent, sibling, and child relationships,
/// inspecting owning DOM metadata, and serializing subtrees.
#[pyo3::pyclass(name = "BaseNode", module = "markupever", immutable_type, frozen, subclass)]
#[derive(Clone)]
#[repr(transparent)]
pub struct PyBaseNode(pub(in crate::python) NodeState);

macro_rules! define_node_children {
    ($(#[$meta:meta] $structname:ident => $pyname:literal,)+) => {
        $(
            #[$meta]
            #[pyo3::pyclass(name=$pyname, module="markupever", immutable_type, frozen, extends=PyBaseNode)]
            #[derive(Clone, Copy)]
            pub struct $structname;

            impl $structname {
                #[inline(always)]
                #[allow(dead_code)]
                fn to_inner<'a>(slf: &'a pyo3::PyRef<'a, Self>) -> &'a NodeState { &slf.as_super().0 }
            }
        )+
    };
}

define_node_children!(
    /// Root document node of an HTML or XML DOM tree.
    PyDocument => "Document",
    /// Document type declaration node (for example, `<!DOCTYPE html>`).
    PyDoctype => "Doctype",
    /// Textual comment node within markup (`<!-- ... -->`).
    PyComment => "Comment",
    /// Character data (text) node within a document.
    PyText => "Text",
    /// HTML, XML, SVG, or MathML element node.
    PyElement => "Element",
    /// Processing instruction node (`<?target data?>`).
    PyProcessingInstruction => "ProcessingInstruction",
);

/// Arena-backed DOM tree for HTML and XML documents.
///
/// Stores all nodes in a contiguous arena (`indextree`) with integer node
/// identifiers for cache-friendly traversal and O(1) structural edits.
#[pyo3::pyclass(name = "TreeDom", module = "markupever", immutable_type, frozen)]
#[repr(transparent)]
#[derive(Clone)]
pub struct PyTreeDom(pub lock::ArcMutex<treedom::TreeDom>);

#[pyo3::pymethods]
impl PyBaseNode {
    /// Owning `TreeDom` instance for this node.
    #[getter]
    #[inline(always)]
    fn tree(&self, py: pyo3::Python<'_>) -> pyo3::PyResult<PyTreeDom> {
        // SAFETY: `py` holds the GIL.
        let ret = unsafe {
            pyo3::ffi::PyErr_WarnEx(
                pyo3::ffi::PyExc_DeprecationWarning,
                c"BaseNode.tree is deprecated; use BaseNode.treedom instead.".as_ptr(),
                1,
            )
        };
        if ret == -1 {
            return Err(pyo3::PyErr::fetch(py));
        }

        Ok(self.treedom())
    }

    /// Owning `TreeDom` instance for this node.
    #[getter]
    #[inline(always)]
    fn treedom(&self) -> PyTreeDom {
        PyTreeDom(self.0.treedom.clone())
    }

    /// Parent node, or `None` if this node has no parent.
    #[getter]
    #[inline(always)]
    fn parent(&self) -> Option<NodeState> {
        self.0.parent()
    }

    /// Previous sibling node, or `None` if this node is the first child.
    #[getter]
    #[inline(always)]
    fn prev_sibling(&self) -> Option<NodeState> {
        self.0.prev_sibling()
    }

    /// Next sibling node, or `None` if this node is the last child.
    #[getter]
    #[inline(always)]
    fn next_sibling(&self) -> Option<NodeState> {
        self.0.next_sibling()
    }

    /// First child node, or `None` if this node has no children.
    #[getter]
    #[inline(always)]
    fn first_child(&self) -> Option<NodeState> {
        self.0.first_child()
    }

    /// Last child node, or `None` if this node has no children.
    #[getter]
    #[inline(always)]
    fn last_child(&self) -> Option<NodeState> {
        self.0.last_child()
    }

    /// Whether this node has at least one child node.
    #[getter]
    #[inline(always)]
    fn has_children(&self) -> bool {
        self.0.has_children()
    }

    /// Whether this node has at least one previous or next sibling.
    #[getter]
    #[inline(always)]
    fn has_siblings(&self) -> bool {
        self.0.has_siblings()
    }

    /// Returns an iterator over the direct children of this node.
    #[inline(always)]
    fn children(&self) -> iterators::PyChildren {
        iterators::PyChildren::new(&self.0)
    }

    /// Returns an iterator over the ancestors (parents) of this node, excluding `self`.
    #[inline(always)]
    fn ancestors(&self) -> iterators::PyAncestors {
        iterators::PyAncestors::new(&self.0)
    }

    /// Returns an iterator over the preceding siblings of this node, excluding `self`.
    #[inline(always)]
    fn prev_siblings(&self) -> iterators::PyPrevSiblings {
        iterators::PyPrevSiblings::new(&self.0)
    }

    /// Returns an iterator over the following siblings of this node, excluding `self`.
    #[inline(always)]
    fn next_siblings(&self) -> iterators::PyNextSiblings {
        iterators::PyNextSiblings::new(&self.0)
    }

    /// Returns an iterator stepping down each `first_child`, excluding `self`.
    #[inline(always)]
    fn first_children(&self) -> iterators::PyFirstChildren {
        iterators::PyFirstChildren::new(&self.0)
    }

    /// Returns an iterator stepping down each `last_child`, excluding `self`.
    #[inline(always)]
    fn last_children(&self) -> iterators::PyLastChildren {
        iterators::PyLastChildren::new(&self.0)
    }

    /// Returns a depth-first open/close edge iterator over this node's subtree.
    #[inline(always)]
    fn traverse(&self) -> iterators::PyTraverse {
        iterators::PyTraverse::new(&self.0)
    }

    /// Returns a pre-order iterator over this node and all of its descendants.
    #[inline(always)]
    fn descendants(&self) -> iterators::PyDescendants {
        iterators::PyDescendants::new(&self.0)
    }

    /// Returns an iterator over text node contents in this node's subtree.
    #[inline(always)]
    #[pyo3(signature=(strip=false, *, include_self=true, include_comments=false))]
    fn strings(
        &self,
        strip: bool,
        include_self: bool,
        include_comments: bool,
    ) -> iterators::PyStrings {
        iterators::PyStrings::new(&self.0, strip, include_self, include_comments)
    }

    /// Concatenates text node contents from this node's subtree into a single string.
    #[pyo3(signature=(separator="", strip=false, *, include_self=true, include_comments=false))]
    fn text(
        &self,
        separator: &str,
        strip: bool,
        include_self: bool,
        include_comments: bool,
    ) -> String {
        let dom = self.0.treedom.lock();
        let arena = dom.arena();

        if self.0.node_id.is_removed(arena) {
            return String::new();
        }

        let mut out = String::new();
        let mut first = true;

        for id in self.0.node_id.descendants(arena).skip(usize::from(!include_self)) {
            let Some(data) = arena.get_data(id) else {
                continue;
            };
            let Some(chunk) = iterators::extract_node_text(data, strip, include_comments) else {
                continue;
            };

            if !first && !separator.is_empty() {
                out.push_str(separator);
            }
            first = false;
            out.push_str(chunk);
        }

        out
    }

    /// Returns an iterator yielding `Element` nodes in this subtree matching `expr`.
    #[pyo3(signature=(expr, limit=0, offset=0))]
    fn select(
        &self,
        expr: &str,
        limit: usize,
        offset: usize,
    ) -> pyo3::PyResult<matching::PySelect> {
        matching::PySelect::new(&self.0, expr, limit, offset)
    }

    /// Returns the first `Element` in this subtree matching `expr`, or `None`.
    #[pyo3(signature=(expr, offset=0))]
    fn select_one(&self, expr: &str, offset: usize) -> pyo3::PyResult<Option<NodeState>> {
        matching::select_one(&self.0, expr, offset)
    }

    /// Removes this node and all of its descendants from the owning `TreeDom`.
    fn remove(&self) -> pyo3::PyResult<()> {
        let mut dom = self.0.treedom.lock();
        dom.remove_subtree(self.0.node_id).map_err(|err| match err {
            treedom::RemoveError::Removed => {
                pyo3::exceptions::PyRuntimeError::new_err("the node has been removed.")
            }
            treedom::RemoveError::IsRoot => {
                pyo3::exceptions::PyValueError::new_err("cannot remove the root document node")
            }
        })
    }

    /// Removes all children and descendants of this node while keeping it in place.
    fn remove_children(&self) -> pyo3::PyResult<()> {
        let mut dom = self.0.treedom.lock();
        dom.remove_children(self.0.node_id)
            .map_err(|_| pyo3::exceptions::PyRuntimeError::new_err("the node has been removed."))
    }

    /// Serializes this node and its subtree to UTF-8 bytes.
    #[pyo3(signature=(indent=0, *, include_self=true, document_kind=None))]
    fn serialize_bytes(
        &self,
        indent: u16,
        include_self: bool,
        document_kind: Option<from_pyobject::IntoFromStr<treedom::DocumentKind>>,
    ) -> Vec<u8> {
        self.0.serialize_bytes(
            treedom::SpaceIndent::new(indent),
            include_self,
            document_kind.map(|x| x.0),
        )
    }

    /// Serializes this node and its subtree to a string.
    #[pyo3(signature=(indent=0, *, include_self=true, document_kind=None))]
    fn serialize(
        &self,
        indent: u16,
        include_self: bool,
        document_kind: Option<from_pyobject::IntoFromStr<treedom::DocumentKind>>,
    ) -> String {
        let bytes = self.0.serialize_bytes(
            treedom::SpaceIndent::new(indent),
            include_self,
            document_kind.map(|x| x.0),
        );
        // SAFETY: `serialize_bytes` emits UTF-8 bytes.
        unsafe { String::from_utf8_unchecked(bytes) }
    }

    /// Returns whether this node equals `other` by owning DOM, node type, and value.
    fn __eq__(&self, other: &Self) -> bool {
        self.0 == other.0
    }

    /// Returns whether this node differs from `other`.
    fn __ne__(&self, other: &Self) -> bool {
        self.0 != other.0
    }

    /// Returns a developer-facing string representation of this `BaseNode`.
    fn __repr__(&self) -> String {
        use crate::python_repr::PythonRepr;

        let dom = self.0.treedom.lock();

        match dom.arena().get_data(self.0.node_id) {
            Some(x) => x.python_repr().into_string(),
            None => "BaseNode(<no data - freed>)".to_string(),
        }
    }
}

macro_rules! validate_position {
    ($position:expr, $valid:pat) => {
        if !matches!($position, $valid) {
            return Err(pyo3::exceptions::PyValueError::new_err(
                "This ordering value is not acceptable for this type.",
            ));
        } else {
            $position
        }
    };
}

#[pyo3::pymethods]
impl PyDocument {
    /// Create and connect a `Doctype` to this node depends on `position` value.
    #[pyo3(signature=(
        name,
        public_id="",
        system_id="",
        *,
        position=from_pyobject::IntoFromStr(treedom::InsertPosition::Append)
    ))]
    fn create_doctype(
        slf: pyo3::PyRef<'_, Self>,
        name: &str,
        public_id: &str,
        system_id: &str,
        position: from_pyobject::IntoFromStr<treedom::InsertPosition>,
    ) -> pyo3::PyResult<NodeState> {
        let state = Self::to_inner(&slf);

        state.create_node(
            treedom::Doctype {
                name: name.into(),
                public_id: public_id.into(),
                system_id: system_id.into(),
            },
            validate_position!(
                position.0,
                treedom::InsertPosition::Append | treedom::InsertPosition::Prepend
            ),
        )
    }

    /// Create and connect a `Comment` to this node depends on `position` value.
    #[pyo3(signature=(
        content,
        *,
        position=from_pyobject::IntoFromStr(treedom::InsertPosition::Append)
    ))]
    fn create_comment(
        slf: pyo3::PyRef<'_, Self>,
        content: &str,
        position: from_pyobject::IntoFromStr<treedom::InsertPosition>,
    ) -> pyo3::PyResult<NodeState> {
        let state = Self::to_inner(&slf);

        state.create_node(
            treedom::Comment(content.into()),
            validate_position!(
                position.0,
                treedom::InsertPosition::Append | treedom::InsertPosition::Prepend
            ),
        )
    }

    /// Create and connect a `Text` to this node depends on `position` value.
    #[pyo3(signature=(
        content,
        *,
        position=from_pyobject::IntoFromStr(treedom::InsertPosition::Append)
    ))]
    fn create_text(
        slf: pyo3::PyRef<'_, Self>,
        content: &str,
        position: from_pyobject::IntoFromStr<treedom::InsertPosition>,
    ) -> pyo3::PyResult<NodeState> {
        let state = Self::to_inner(&slf);

        state.create_node(
            treedom::Text(content.into()),
            validate_position!(
                position.0,
                treedom::InsertPosition::Append | treedom::InsertPosition::Prepend
            ),
        )
    }

    /// Create and connect a `Element` to this node depends on `position` value.
    #[pyo3(signature=(
        name,
        attrs=from_pyobject::IntoElementAttrs(treedom::ElementAttrs::default()),
        template=false,
        mathml_annotation_xml_integration_point=false,
        *,
        position=from_pyobject::IntoFromStr(treedom::InsertPosition::Append)
    ))]
    fn create_element(
        slf: pyo3::PyRef<'_, Self>,
        name: from_pyobject::IntoQualName,
        attrs: from_pyobject::IntoElementAttrs,
        template: bool,
        mathml_annotation_xml_integration_point: bool,
        position: from_pyobject::IntoFromStr<treedom::InsertPosition>,
    ) -> pyo3::PyResult<NodeState> {
        let state = Self::to_inner(&slf);

        state.create_node(
            treedom::Element {
                name: name.0,
                attrs: attrs.0,
                template,
                mathml_annotation_xml_integration_point,
            },
            validate_position!(
                position.0,
                treedom::InsertPosition::Append | treedom::InsertPosition::Prepend
            ),
        )
    }

    /// Create and connect a `ProcessingInstruction` to this node depends on `position` value.
    #[pyo3(signature=(
        data,
        target,
        *,
        position=from_pyobject::IntoFromStr(treedom::InsertPosition::Append)
    ))]
    fn create_processing_instruction(
        slf: pyo3::PyRef<'_, Self>,
        data: &str,
        target: &str,
        position: from_pyobject::IntoFromStr<treedom::InsertPosition>,
    ) -> pyo3::PyResult<NodeState> {
        let state = Self::to_inner(&slf);

        state.create_node(
            treedom::ProcessingInstruction { data: data.into(), target: target.into() },
            validate_position!(
                position.0,
                treedom::InsertPosition::Append | treedom::InsertPosition::Prepend
            ),
        )
    }

    /// Drains nodes from another `TreeDom` or `BaseNode` into this document.
    #[pyo3(signature=(source, *, position=from_pyobject::IntoFromStr(treedom::InsertPosition::Append)))]
    fn insert(
        slf: pyo3::PyRef<'_, Self>,
        source: from_pyobject::IntoInsertSource,
        position: from_pyobject::IntoFromStr<treedom::InsertPosition>,
    ) -> pyo3::PyResult<()> {
        let state = Self::to_inner(&slf);
        let pos = validate_position!(
            position.0,
            treedom::InsertPosition::Append | treedom::InsertPosition::Prepend
        );
        state.insert(source, pos)
    }
}

#[pyo3::pymethods]
impl PyDoctype {
    /// Property (getter) for doctype name
    #[getter]
    fn get_name(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyResult<String> {
        let state = Self::to_inner(&slf);
        let node_data = state.get_data()?;

        match &*node_data {
            treedom::NodeData::Doctype(x) => Ok(x.name.to_string()),
            _ => unreachable!(),
        }
    }

    /// Property (setter) for doctype name
    #[setter]
    fn set_name(slf: pyo3::PyRef<'_, Self>, val: &str) -> pyo3::PyResult<()> {
        let state = Self::to_inner(&slf);
        let mut node_data = state.get_data()?;

        match &mut *node_data {
            treedom::NodeData::Doctype(x) => {
                x.name = val.into();
            }
            _ => unreachable!(),
        }

        Ok(())
    }

    /// Property (getter) for doctype system_id
    #[getter]
    fn get_system_id(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyResult<String> {
        let state = Self::to_inner(&slf);
        let node_data = state.get_data()?;

        match &*node_data {
            treedom::NodeData::Doctype(x) => Ok(x.system_id.to_string()),
            _ => unreachable!(),
        }
    }

    /// Property (setter) for doctype system_id
    #[setter]
    fn set_system_id(slf: pyo3::PyRef<'_, Self>, val: &str) -> pyo3::PyResult<()> {
        let state = Self::to_inner(&slf);
        let mut node_data = state.get_data()?;

        match &mut *node_data {
            treedom::NodeData::Doctype(x) => {
                x.system_id = val.into();
            }
            _ => unreachable!(),
        }

        Ok(())
    }

    /// Property (getter) for doctype public_id
    #[getter]
    fn get_public_id(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyResult<String> {
        let state = Self::to_inner(&slf);
        let node_data = state.get_data()?;

        match &*node_data {
            treedom::NodeData::Doctype(x) => Ok(x.public_id.to_string()),
            _ => unreachable!(),
        }
    }

    /// Property (setter) for doctype public_id
    #[setter]
    fn set_public_id(slf: pyo3::PyRef<'_, Self>, val: &str) -> pyo3::PyResult<()> {
        let state = Self::to_inner(&slf);
        let mut node_data = state.get_data()?;

        match &mut *node_data {
            treedom::NodeData::Doctype(x) => {
                x.public_id = val.into();
            }
            _ => unreachable!(),
        }

        Ok(())
    }
}

#[pyo3::pymethods]
impl PyComment {
    /// Property (getter) for comment content
    #[getter]
    fn get_content(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyResult<String> {
        let state = Self::to_inner(&slf);
        let node_data = state.get_data()?;

        match &*node_data {
            treedom::NodeData::Comment(x) => Ok(x.0.to_string()),
            _ => unreachable!(),
        }
    }

    /// Property (setter) for comment content
    #[setter]
    fn set_content(slf: pyo3::PyRef<'_, Self>, val: &str) -> pyo3::PyResult<()> {
        let state = Self::to_inner(&slf);
        let mut node_data = state.get_data()?;

        match &mut *node_data {
            treedom::NodeData::Comment(x) => {
                x.0 = val.into();
            }
            _ => unreachable!(),
        }

        Ok(())
    }
}

#[pyo3::pymethods]
impl PyText {
    /// Property (getter) for text content
    #[getter]
    fn get_content(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyResult<String> {
        let state = Self::to_inner(&slf);
        let node_data = state.get_data()?;

        match &*node_data {
            treedom::NodeData::Text(x) => Ok(x.0.to_string()),
            _ => unreachable!(),
        }
    }

    /// Property (setter) for text content
    #[setter]
    fn set_content(slf: pyo3::PyRef<'_, Self>, val: &str) -> pyo3::PyResult<()> {
        let state = Self::to_inner(&slf);
        let mut node_data = state.get_data()?;

        match &mut *node_data {
            treedom::NodeData::Text(x) => {
                x.0 = val.into();
            }
            _ => unreachable!(),
        }

        Ok(())
    }
}

#[pyo3::pymethods]
impl PyElement {
    /// Property (getter) for element qualified tag name
    #[getter]
    fn get_name(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyResult<PyQualName> {
        let state = Self::to_inner(&slf);
        let node_data = state.get_data()?;

        match &*node_data {
            treedom::NodeData::Element(x) => Ok(PyQualName(x.name.clone())),
            _ => unreachable!(),
        }
    }

    /// Property (setter) for element qualified tag name
    #[setter]
    fn set_name(
        slf: pyo3::PyRef<'_, Self>,
        val: from_pyobject::IntoQualName,
    ) -> pyo3::PyResult<()> {
        let state = Self::to_inner(&slf);
        let mut dom = state.treedom.lock();
        let new_name = val.0;

        let changed = match dom.arena_mut().get_data_mut(state.node_id) {
            Some(treedom::NodeData::Element(el)) => {
                // Only touch the DOM's reference-counted namespace map when the
                // prefix or namespace URI actually changes; renaming just `local`
                // leaves bindings intact and preserves first-insertion order.
                let ns_changed = el.name.prefix != new_name.prefix || el.name.ns != new_name.ns;
                if ns_changed {
                    let old_prefix = el.name.prefix.clone();
                    let old_ns = el.name.ns.clone();
                    let new_prefix = new_name.prefix.clone();
                    let new_ns = new_name.ns.clone();
                    el.name = new_name;
                    Some((old_prefix, old_ns, new_prefix, new_ns))
                } else {
                    el.name = new_name;
                    None
                }
            }
            Some(_) => unreachable!(),
            None => {
                return Err(pyo3::exceptions::PyRuntimeError::new_err(
                    "the node has been removed.",
                ));
            }
        };

        // Keep `TreeDom`'s reference-counted `NamespaceMap` in sync with the renamed
        // element so selector namespace lookups and `treedom.namespaces()` remain
        // accurate (decrementing the old prefix binding, registering the new one,
        // and inferring `document_kind` if it is still `Unknown`).
        if let Some((old_prefix, old_ns, new_prefix, new_ns)) = changed {
            dom.unregister_element_namespace(old_prefix.as_ref(), &old_ns);
            dom.register_element_namespace(new_prefix.as_ref(), &new_ns);
        }

        Ok(())
    }

    /// Property (getter) returning a live dict-like view over this element's attributes.
    #[getter]
    fn get_attrs(slf: pyo3::PyRef<'_, Self>) -> PyElementAttrs {
        PyElementAttrs(Self::to_inner(&slf).clone())
    }

    /// Property (setter) replacing all attributes on this element.
    #[setter]
    fn set_attrs(
        slf: pyo3::PyRef<'_, Self>,
        val: from_pyobject::IntoElementAttrs,
    ) -> pyo3::PyResult<()> {
        let state = Self::to_inner(&slf);
        let mut node_data = state.get_data()?;

        match &mut *node_data {
            treedom::NodeData::Element(x) => {
                x.attrs = val.0;
            }
            _ => unreachable!(),
        }

        Ok(())
    }

    /// Property (getter) for whether this element is an HTML `<template>` element
    #[getter]
    fn get_template(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyResult<bool> {
        let state = Self::to_inner(&slf);
        let node_data = state.get_data()?;

        match &*node_data {
            treedom::NodeData::Element(x) => Ok(x.template),
            _ => unreachable!(),
        }
    }

    /// Property (setter) for whether this element is an HTML `<template>` element
    #[setter]
    fn set_template(slf: pyo3::PyRef<'_, Self>, val: bool) -> pyo3::PyResult<()> {
        let state = Self::to_inner(&slf);
        let mut node_data = state.get_data()?;

        match &mut *node_data {
            treedom::NodeData::Element(x) => {
                x.template = val;
            }
            _ => unreachable!(),
        }

        Ok(())
    }

    /// Property (getter) for whether this element is a MathML `<annotation-xml>` HTML integration point
    #[getter]
    fn get_mathml_annotation_xml_integration_point(
        slf: pyo3::PyRef<'_, Self>,
    ) -> pyo3::PyResult<bool> {
        let state = Self::to_inner(&slf);
        let node_data = state.get_data()?;

        match &*node_data {
            treedom::NodeData::Element(x) => Ok(x.mathml_annotation_xml_integration_point),
            _ => unreachable!(),
        }
    }

    /// Property (setter) for whether this element is a MathML `<annotation-xml>` HTML integration point
    #[setter]
    fn set_mathml_annotation_xml_integration_point(
        slf: pyo3::PyRef<'_, Self>,
        val: bool,
    ) -> pyo3::PyResult<()> {
        let state = Self::to_inner(&slf);
        let mut node_data = state.get_data()?;

        match &mut *node_data {
            treedom::NodeData::Element(x) => {
                x.mathml_annotation_xml_integration_point = val;
            }
            _ => unreachable!(),
        }

        Ok(())
    }

    /// Read-only property returning the element's `id` (or fallback `xml:id`) attribute value
    #[getter]
    fn id(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyResult<Option<String>> {
        let state = Self::to_inner(&slf);
        let node_data = state.get_data()?;

        match &*node_data {
            treedom::NodeData::Element(x) => Ok(x.attrs.get_id().map(str::to_owned)),
            _ => unreachable!(),
        }
    }

    /// Read-only property returning the element's CSS class tokens from its unnamespaced `class` attribute
    #[getter]
    fn class_list(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyResult<Vec<String>> {
        let state = Self::to_inner(&slf);
        let node_data = state.get_data()?;

        match &*node_data {
            treedom::NodeData::Element(x) => {
                Ok(x.attrs.get_classes().iter().map(|c| c.to_string()).collect())
            }
            _ => unreachable!(),
        }
    }

    /// Create and connect a `Doctype` to this node depending on `position` value.
    #[pyo3(signature=(
        name,
        public_id="",
        system_id="",
        *,
        position=from_pyobject::IntoFromStr(treedom::InsertPosition::Append)
    ))]
    fn create_doctype(
        slf: pyo3::PyRef<'_, Self>,
        name: &str,
        public_id: &str,
        system_id: &str,
        position: from_pyobject::IntoFromStr<treedom::InsertPosition>,
    ) -> pyo3::PyResult<NodeState> {
        let state = Self::to_inner(&slf);

        state.create_node(
            treedom::Doctype {
                name: name.into(),
                public_id: public_id.into(),
                system_id: system_id.into(),
            },
            position.0,
        )
    }

    /// Create and connect a `Comment` to this node depending on `position` value.
    #[pyo3(signature=(
        content,
        *,
        position=from_pyobject::IntoFromStr(treedom::InsertPosition::Append)
    ))]
    fn create_comment(
        slf: pyo3::PyRef<'_, Self>,
        content: &str,
        position: from_pyobject::IntoFromStr<treedom::InsertPosition>,
    ) -> pyo3::PyResult<NodeState> {
        let state = Self::to_inner(&slf);

        state.create_node(treedom::Comment(content.into()), position.0)
    }

    /// Create and connect a `Text` to this node depending on `position` value.
    #[pyo3(signature=(
        content,
        *,
        position=from_pyobject::IntoFromStr(treedom::InsertPosition::Append)
    ))]
    fn create_text(
        slf: pyo3::PyRef<'_, Self>,
        content: &str,
        position: from_pyobject::IntoFromStr<treedom::InsertPosition>,
    ) -> pyo3::PyResult<NodeState> {
        let state = Self::to_inner(&slf);

        state.create_node(treedom::Text(content.into()), position.0)
    }

    /// Create and connect an `Element` to this node depending on `position` value.
    #[pyo3(signature=(
        name,
        attrs=from_pyobject::IntoElementAttrs(treedom::ElementAttrs::default()),
        template=false,
        mathml_annotation_xml_integration_point=false,
        *,
        position=from_pyobject::IntoFromStr(treedom::InsertPosition::Append)
    ))]
    fn create_element(
        slf: pyo3::PyRef<'_, Self>,
        name: from_pyobject::IntoQualName,
        attrs: from_pyobject::IntoElementAttrs,
        template: bool,
        mathml_annotation_xml_integration_point: bool,
        position: from_pyobject::IntoFromStr<treedom::InsertPosition>,
    ) -> pyo3::PyResult<NodeState> {
        let state = Self::to_inner(&slf);

        state.create_node(
            treedom::Element {
                name: name.0,
                attrs: attrs.0,
                template,
                mathml_annotation_xml_integration_point,
            },
            position.0,
        )
    }

    /// Create and connect a `ProcessingInstruction` to this node depending on `position` value.
    #[pyo3(signature=(
        data,
        target,
        *,
        position=from_pyobject::IntoFromStr(treedom::InsertPosition::Append)
    ))]
    fn create_processing_instruction(
        slf: pyo3::PyRef<'_, Self>,
        data: &str,
        target: &str,
        position: from_pyobject::IntoFromStr<treedom::InsertPosition>,
    ) -> pyo3::PyResult<NodeState> {
        let state = Self::to_inner(&slf);

        state.create_node(
            treedom::ProcessingInstruction { data: data.into(), target: target.into() },
            position.0,
        )
    }

    /// Drains nodes from another `TreeDom` or `BaseNode` relative to this element.
    #[pyo3(signature=(source, *, position=from_pyobject::IntoFromStr(treedom::InsertPosition::Append)))]
    fn insert(
        slf: pyo3::PyRef<'_, Self>,
        source: from_pyobject::IntoInsertSource,
        position: from_pyobject::IntoFromStr<treedom::InsertPosition>,
    ) -> pyo3::PyResult<()> {
        Self::to_inner(&slf).insert(source, position.0)
    }
}

#[pyo3::pymethods]
impl PyProcessingInstruction {
    /// Property (getter) for processing instruction data
    #[getter]
    fn get_data(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyResult<String> {
        let state = Self::to_inner(&slf);
        let node_data = state.get_data()?;

        match &*node_data {
            treedom::NodeData::ProcessingInstruction(x) => Ok(x.data.to_string()),
            _ => unreachable!(),
        }
    }

    /// Property (setter) for processing instruction data
    #[setter]
    fn set_data(slf: pyo3::PyRef<'_, Self>, val: &str) -> pyo3::PyResult<()> {
        let state = Self::to_inner(&slf);
        let mut node_data = state.get_data()?;

        match &mut *node_data {
            treedom::NodeData::ProcessingInstruction(x) => {
                x.data = val.into();
            }
            _ => unreachable!(),
        }

        Ok(())
    }

    /// Property (getter) for processing instruction target
    #[getter]
    fn get_target(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyResult<String> {
        let state = Self::to_inner(&slf);
        let node_data = state.get_data()?;

        match &*node_data {
            treedom::NodeData::ProcessingInstruction(x) => Ok(x.target.to_string()),
            _ => unreachable!(),
        }
    }

    /// Property (setter) for processing instruction target
    #[setter]
    fn set_target(slf: pyo3::PyRef<'_, Self>, val: &str) -> pyo3::PyResult<()> {
        let state = Self::to_inner(&slf);
        let mut node_data = state.get_data()?;

        match &mut *node_data {
            treedom::NodeData::ProcessingInstruction(x) => {
                x.target = val.into();
            }
            _ => unreachable!(),
        }

        Ok(())
    }
}

#[pyo3::pymethods]
impl PyTreeDom {
    /// Creates an empty `TreeDom` initialized with a single `Document` root node.
    #[new]
    #[pyo3(signature=(
        *,
        capacity=0,
        namespaces=vec![],
        document_kind=from_pyobject::IntoFromStr(treedom::DocumentKind::Unknown),
        quirks_mode=from_pyobject::IntoFromStr(treedom::QuirksMode::Off),
    ))]
    fn __new__(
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

    /// Returns all active namespace prefix-to-URI bindings in the DOM.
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

    /// Root `Document` node of this DOM tree.
    #[getter]
    fn root(&self) -> NodeState {
        let root_id = self.0.lock().root();
        unsafe { NodeState::new_unchecked(self.0.clone(), root_id, NodeType::Document) }
    }

    /// Serializes the root node and its subtree to UTF-8 bytes.
    #[pyo3(signature=(indent=0, *, include_self=true, document_kind=None))]
    fn serialize_bytes(
        &self,
        indent: u16,
        include_self: bool,
        document_kind: Option<from_pyobject::IntoFromStr<treedom::DocumentKind>>,
    ) -> Vec<u8> {
        self.root().serialize_bytes(
            treedom::SpaceIndent::new(indent),
            include_self,
            document_kind.map(|x| x.0),
        )
    }

    /// Serializes the root node and its subtree to a string.
    #[pyo3(signature=(indent=0, *, include_self=true, document_kind=None))]
    fn serialize(
        &self,
        indent: u16,
        include_self: bool,
        document_kind: Option<from_pyobject::IntoFromStr<treedom::DocumentKind>>,
    ) -> String {
        let bytes = self.root().serialize_bytes(
            treedom::SpaceIndent::new(indent),
            include_self,
            document_kind.map(|x| x.0),
        );
        // SAFETY: `serialize_bytes` emits UTF-8 bytes.
        unsafe { String::from_utf8_unchecked(bytes) }
    }

    /// Returns the number of live (non-removed) nodes in the arena.
    ///
    /// For the total slot count (including removed nodes), use `len(self)`.
    fn live_count(&self) -> usize {
        let dom = self.0.lock();
        dom.arena().live_count()
    }

    /// Property (getter) for document_kind
    #[getter]
    fn get_document_kind(&self) -> &'static str {
        let dom = self.0.lock();
        dom.document_kind.into()
    }

    /// Property (setter) for document_kind
    #[setter]
    fn set_document_kind(&self, val: from_pyobject::IntoFromStr<treedom::DocumentKind>) {
        let mut dom = self.0.lock();
        dom.document_kind = val.0;
    }

    /// Property (getter) for quirks_mode
    #[getter]
    fn get_quirks_mode(&self) -> &'static str {
        let dom = self.0.lock();
        dom.quirks_mode.into()
    }

    /// Property (setter) for quirks_mode
    #[setter]
    fn set_quirks_mode(&self, val: from_pyobject::IntoFromStr<treedom::QuirksMode>) {
        let mut dom = self.0.lock();
        dom.quirks_mode = val.0;
    }

    /// Returns the number of slots in the arena, including removed nodes.
    ///
    /// Removed nodes are still counted because they remain in the internal storage.
    /// Use `live_count()` to count only live nodes.
    fn __len__(&self) -> usize {
        let dom = self.0.lock();
        dom.arena().len()
    }

    /// Returns an iterator over all live nodes in arena storage order, including orphans.
    fn __iter__(&self) -> iterators::PyIterator {
        iterators::PyIterator::new(self.0.clone())
    }

    /// Returns an iterator yielding `Element` nodes in this document matching `expr`.
    #[pyo3(signature=(expr, limit=0, offset=0))]
    fn select(
        &self,
        expr: &str,
        limit: usize,
        offset: usize,
    ) -> pyo3::PyResult<matching::PySelect> {
        matching::PySelect::new(&self.root(), expr, limit, offset)
    }

    /// Returns the first `Element` in this document matching `expr`, or `None`.
    #[pyo3(signature=(expr, offset=0))]
    fn select_one(&self, expr: &str, offset: usize) -> pyo3::PyResult<Option<NodeState>> {
        matching::select_one(&self.root(), expr, offset)
    }

    /// Returns whether this `TreeDom` equals `other` in arena contents and metadata.
    fn __eq__(&self, other: &Self) -> bool {
        if std::sync::Arc::ptr_eq(&self.0, &other.0) {
            return true;
        }

        let (left, right) = lock::lock_ordered(&self.0, &other.0);
        *left == *right
    }

    /// Returns whether this `TreeDom` differs from `other`.
    fn __ne__(&self, other: &Self) -> bool {
        !self.__eq__(other)
    }

    /// Returns a formatted, tree-indented serialization of the document.
    fn __str__(&self) -> String {
        let bytes = self.root().serialize_bytes(treedom::TreeIndent::new(true), true, None);
        String::from_utf8_lossy_owned(bytes)
    }

    /// Returns a developer-facing string representation of this `TreeDom`.
    fn __repr__(&self) -> String {
        use crate::python_repr::PythonRepr;
        self.0.lock().python_repr().into_string()
    }
}
