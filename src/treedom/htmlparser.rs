//! HTML5 tree sink and parser integration for [`super::TreeDom`].

use std::borrow;
use std::cell;

use super::DocumentKind;
use super::NamespaceMap;
use super::TreeDom;
use super::node;

/// html5ever parser integration for [`TreeDom`].
///
/// Use this to build a [`TreeDom`] from HTML using [`html5ever::Parser`]
#[derive(Debug)]
pub struct HtmlParser {
    dom: cell::RefCell<TreeDom>,
    errors: cell::RefCell<Vec<borrow::Cow<'static, str>>>,
    lineno: cell::Cell<u64>,
    fragment_context_node: Option<indextree::NodeId>,
}

impl HtmlParser {
    fn with_capacity(
        capacity: usize,
        fragment_context: Option<html5ever::QualName>,
        quirks_mode: html5ever::interface::QuirksMode,
    ) -> Self {
        let dom = TreeDom::with_capacity(
            capacity,
            node::Document,
            NamespaceMap::default(),
            fragment_context,
            DocumentKind::Html,
            quirks_mode,
        );
        Self {
            dom: cell::RefCell::new(dom),
            errors: cell::RefCell::new(Vec::new()),
            lineno: cell::Cell::new(1),
            fragment_context_node: None,
        }
    }
}

impl HtmlParser {
    pub fn into_dom(self) -> TreeDom {
        let mut dom = self.dom.into_inner();

        // The fragment parsing algorithm returns the children of the <html> root element.
        // html5ever also leaves the context element and that <html> in the arena.
        if let Some(context_id) = self.fragment_context_node {
            if let Some(html_id) = dom.root.first_child(&dom.arena) {
                while let Some(child) = html_id.first_child(&dom.arena) {
                    dom.root.append(child, &mut dom.arena);
                }
                html_id.remove_subtree(&mut dom.arena);
            }

            context_id.remove_subtree(&mut dom.arena);
        }

        dom
    }

    pub fn errors(&self) -> cell::Ref<'_, Vec<borrow::Cow<'static, str>>> {
        self.errors.borrow()
    }

    pub fn lineno(&self) -> u64 {
        self.lineno.get()
    }

    pub fn parse_document(
        capacity_hint: usize,
        tokenizer: html5ever::tokenizer::TokenizerOpts,
        tree_builder: html5ever::tree_builder::TreeBuilderOpts,
    ) -> html5ever::driver::Parser<Self> {
        let sink = Self::with_capacity(capacity_hint, None, tree_builder.quirks_mode);
        let opts = html5ever::driver::ParseOpts { tokenizer, tree_builder };
        html5ever::driver::parse_document(sink, opts)
    }

    pub fn parse_fragment(
        capacity_hint: usize,
        context: html5ever::QualName,
        tokenizer: html5ever::tokenizer::TokenizerOpts,
        tree_builder: html5ever::tree_builder::TreeBuilderOpts,
    ) -> html5ever::driver::Parser<Self> {
        let quirks_mode = tree_builder.quirks_mode;
        let scripting_enabled = tree_builder.scripting_enabled;

        let mut sink = Self::with_capacity(capacity_hint, Some(context.clone()), quirks_mode);
        // Create the context element explicitly so `into_dom` can free it without cloning the tree.
        let context_elem = html5ever::interface::create_element(&sink, context, Vec::new());
        sink.fragment_context_node = Some(context_elem);

        let opts = html5ever::driver::ParseOpts { tokenizer, tree_builder };
        html5ever::driver::parse_fragment_for_element(
            sink,
            opts,
            context_elem,
            scripting_enabled,
            None,
        )
    }
}

impl html5ever::interface::TreeSink for HtmlParser {
    type Output = Self;
    type Handle = indextree::NodeId;
    type ElemName<'a> = cell::Ref<'a, html5ever::QualName>;

    #[inline(always)]
    fn finish(self) -> Self::Output {
        self
    }

    #[inline(always)]
    fn parse_error(&self, msg: borrow::Cow<'static, str>) {
        self.errors.borrow_mut().push(msg);
    }

    #[inline(always)]
    fn set_current_line(&self, n: u64) {
        self.lineno.set(n);
    }

    #[inline(always)]
    fn set_quirks_mode(&self, mode: html5ever::interface::QuirksMode) {
        self.dom.borrow_mut().quirks_mode = mode;
    }

    #[inline(always)]
    fn get_document(&self) -> Self::Handle {
        self.dom.borrow().root
    }

    #[inline(always)]
    fn same_node(&self, x: &Self::Handle, y: &Self::Handle) -> bool {
        x == y
    }

    #[inline(always)]
    fn elem_name<'a>(&'a self, target: &'a Self::Handle) -> Self::ElemName<'a> {
        cell::Ref::map(self.dom.borrow(), |dom| match dom.get(*target) {
            Some(node::NodeData::Element(el)) => &el.name,
            _ => unreachable!("target is not an element"),
        })
    }

    #[inline(always)]
    fn get_template_contents(&self, target: &Self::Handle) -> Self::Handle {
        match self.dom.borrow().get(*target) {
            Some(node::NodeData::Element(el)) if el.template => *target,
            _ => unreachable!("target is not a template element"),
        }
    }

    #[inline(always)]
    fn is_mathml_annotation_xml_integration_point(&self, target: &Self::Handle) -> bool {
        match self.dom.borrow().get(*target) {
            Some(node::NodeData::Element(el)) => el.mathml_annotation_xml_integration_point,
            _ => unreachable!("target is not an element"),
        }
    }

    fn create_element(
        &self,
        name: html5ever::QualName,
        attrs: Vec<html5ever::Attribute>,
        flags: html5ever::interface::ElementFlags,
    ) -> Self::Handle {
        let mut dom = self.dom.borrow_mut();

        if let Some(ref prefix) = name.prefix {
            dom.namespaces.insert(prefix, &name.ns);
        } else if dom.namespaces.is_empty() {
            dom.namespaces.insert(&html5ever::Prefix::from(""), &name.ns);
        }

        let element = node::Element {
            name,
            attrs: node::ElementAttrs::new(
                attrs.into_iter().map(|a| (a.name, node::into_atomic_tendril(a.value))),
            ),
            template: flags.template,
            mathml_annotation_xml_integration_point: flags.mathml_annotation_xml_integration_point,
        };

        dom.arena.new_node(element.into())
    }

    #[inline]
    fn create_comment(&self, text: html5ever::tendril::StrTendril) -> Self::Handle {
        self.dom.borrow_mut().arena.new_node(node::Comment(node::into_atomic_tendril(text)).into())
    }

    #[inline]
    fn create_pi(
        &self,
        target: html5ever::tendril::StrTendril,
        data: html5ever::tendril::StrTendril,
    ) -> Self::Handle {
        self.dom.borrow_mut().arena.new_node(
            node::ProcessingInstruction {
                target: node::into_atomic_tendril(target),
                data: node::into_atomic_tendril(data),
            }
            .into(),
        )
    }

    fn append_doctype_to_document(
        &self,
        name: html5ever::tendril::StrTendril,
        public_id: html5ever::tendril::StrTendril,
        system_id: html5ever::tendril::StrTendril,
    ) {
        let mut dom = self.dom.borrow_mut();
        let doctype = node::Doctype {
            name: node::into_atomic_tendril(name),
            public_id: node::into_atomic_tendril(public_id),
            system_id: node::into_atomic_tendril(system_id),
        };
        dom.root.append_value(doctype.into(), &mut dom.arena);
    }

    #[inline]
    fn append(&self, parent: &Self::Handle, child: html5ever::interface::NodeOrText<Self::Handle>) {
        let mut dom = self.dom.borrow_mut();
        append_node(&mut dom, *parent, child);
    }

    #[inline]
    fn append_before_sibling(
        &self,
        sibling: &Self::Handle,
        new_node: html5ever::interface::NodeOrText<Self::Handle>,
    ) {
        let mut dom = self.dom.borrow_mut();
        append_before_sibling_node(&mut dom, *sibling, new_node);
    }

    #[inline]
    fn append_based_on_parent_node(
        &self,
        element: &Self::Handle,
        prev_element: &Self::Handle,
        child: html5ever::interface::NodeOrText<Self::Handle>,
    ) {
        let mut dom = self.dom.borrow_mut();
        if element.parent(&dom.arena).is_some() {
            append_before_sibling_node(&mut dom, *element, child);
        } else {
            append_node(&mut dom, *prev_element, child);
        }
    }

    fn add_attrs_if_missing(&self, target: &Self::Handle, attrs: Vec<html5ever::Attribute>) {
        let mut dom = self.dom.borrow_mut();

        let Some(node::NodeData::Element(el)) = dom.arena.get_data_mut(*target) else {
            unreachable!("add_attrs_if_missing called on a non-element node");
        };

        el.attrs.extend_if_missing(
            attrs.into_iter().map(|a| (a.name, node::into_atomic_tendril(a.value))),
        );
    }

    #[inline]
    fn remove_from_parent(&self, target: &Self::Handle) {
        let mut dom = self.dom.borrow_mut();
        target.detach(&mut dom.arena);
    }

    #[inline]
    fn reparent_children(&self, node: &Self::Handle, new_parent: &Self::Handle) {
        let mut dom = self.dom.borrow_mut();
        while let Some(child) = node.first_child(&dom.arena) {
            new_parent.append(child, &mut dom.arena);
        }
    }

    fn maybe_clone_an_option_into_selectedcontent(&self, option: &Self::Handle) {
        let mut dom = self.dom.borrow_mut();

        let Some(node::NodeData::Element(opt_el)) = dom.get(*option) else {
            return;
        };

        let selected = opt_el.attrs.iter().any(|(name, _)| {
            name.ns == html5ever::ns!() && name.local == html5ever::local_name!("selected")
        });

        let Some(select_id) = option.ancestors(&dom.arena).skip(1).find(|&id| {
            matches!(
                dom.get(id),
                Some(node::NodeData::Element(el))
                    if is_html_tag(el, html5ever::local_name!("select"))
            )
        }) else {
            return;
        };

        let Some(content_id) = find_selectedcontent(select_id, &dom) else {
            return;
        };
        if !selected && content_id.has_children(&dom.arena) {
            return;
        }

        content_id.remove_children(&mut dom.arena);
        clone_children(*option, content_id, &mut dom.arena);
    }
}

fn append_node(
    dom: &mut TreeDom,
    parent: indextree::NodeId,
    child: html5ever::interface::NodeOrText<indextree::NodeId>,
) {
    match child {
        html5ever::interface::NodeOrText::AppendNode(handle) => {
            parent.append(handle, &mut dom.arena);
        }
        html5ever::interface::NodeOrText::AppendText(text) => {
            if let Some(last_id) = parent.last_child(&dom.arena)
                && let Some(node::NodeData::Text(existing)) = dom.arena.get_data_mut(last_id)
            {
                existing.0.push_slice(&text);
                return;
            }

            parent.append_value(node::Text(node::into_atomic_tendril(text)).into(), &mut dom.arena);
        }
    }
}

fn append_before_sibling_node(
    dom: &mut TreeDom,
    sibling: indextree::NodeId,
    new_node: html5ever::interface::NodeOrText<indextree::NodeId>,
) {
    match new_node {
        html5ever::interface::NodeOrText::AppendNode(handle) => {
            sibling.insert_before(handle, &mut dom.arena);
        }
        html5ever::interface::NodeOrText::AppendText(text) => {
            if let Some(prev_id) = sibling.previous_sibling(&dom.arena)
                && let Some(node::NodeData::Text(existing)) = dom.arena.get_data_mut(prev_id)
            {
                existing.0.push_slice(&text);
                return;
            }

            sibling.insert_before_value(
                node::Text(node::into_atomic_tendril(text)).into(),
                &mut dom.arena,
            );
        }
    }
}

#[inline(always)]
fn is_html_tag(element: &node::Element, local: html5ever::LocalName) -> bool {
    element.name.ns == html5ever::ns!(html) && element.name.local == local
}

fn find_selectedcontent(select_id: indextree::NodeId, dom: &TreeDom) -> Option<indextree::NodeId> {
    let mut child_opt = select_id.first_child(&dom.arena);

    while let Some(child_id) = child_opt {
        if let Some(node::NodeData::Element(el)) = dom.get(child_id) {
            if is_html_tag(el, html5ever::local_name!("selectedcontent")) {
                return Some(child_id);
            }

            if !is_html_tag(el, html5ever::local_name!("select"))
                && let Some(found) = find_selectedcontent(child_id, dom)
            {
                return Some(found);
            }
        }

        child_opt = child_id.next_sibling(&dom.arena);
    }
    None
}

#[cfg_attr(feature = "nightly", optimize(speed))]
fn clone_children(
    src_parent: indextree::NodeId,
    dst_parent: indextree::NodeId,
    arena: &mut indextree::Arena<node::NodeData>,
) {
    let mut child_opt = src_parent.first_child(arena);

    while let Some(child_id) = child_opt {
        let next = child_id.next_sibling(arena);
        if let Some(data) = arena.get_data(child_id).cloned() {
            let cloned_id = dst_parent.append_value(data, arena);
            clone_children(child_id, cloned_id, arena);
        }

        child_opt = next;
    }
}
