//! HTML/XML DOM serialization with optional pretty-print indentation.

use super::TreeDom;
use super::node::NodeData;

/// Tracks indentation depth and line-break suppression while pretty-printing a DOM tree.
struct IndentToken {
    /// Configured spaces per nesting level (`0` disables pretty-printing).
    indent: u16,
    /// Current element nesting depth.
    nested: u32,
    /// Whether the next write at depth 0 should emit a separating newline.
    newline: bool,
    /// Number of upcoming indentation/newline writes to suppress (used to keep empty or text-only elements inline).
    ignore_end: u32,
}

/// Serializer adapter implementing [`html5ever::serialize::Serialize`] for a [`TreeDom`] subtree.
pub struct Serializer<'d> {
    /// The [`TreeDom`] containing the subtree to serialize.
    dom: &'d TreeDom,
    /// Root [`indextree::NodeId`] of the subtree to serialize.
    node_id: indextree::NodeId,
    /// Number of spaces per indentation level (`0` for compact output).
    indent: u16,
}

impl IndentToken {
    /// Creates a new [`IndentToken`] with `len` spaces per indentation level.
    #[inline(always)]
    fn new(len: u16) -> Self {
        Self { indent: len, nested: 0, ignore_end: 0, newline: false }
    }

    /// Writes a newline and indentation for the current depth unless suppressed.
    #[inline(never)]
    fn write<S>(&mut self, serializer: &mut S) -> std::io::Result<()>
    where
        S: html5ever::serialize::Serializer,
    {
        if self.ignore_end > 0 {
            self.ignore_end -= 1;
            return Ok(());
        }

        let count = (self.indent as u32) * self.nested;

        if count == 0 {
            if self.newline {
                serializer.write_text("\n")?;
                self.newline = false;
            }

            return Ok(());
        }

        let spaces = " ".repeat(count as usize);

        serializer.write_text("\n")?;
        serializer.write_text(&spaces)
    }

    /// Emits leading indentation before opening an element and increments nesting depth.
    #[inline]
    fn start_elem<S: html5ever::serialize::Serializer>(
        &mut self,
        serializer: &mut S,
    ) -> std::io::Result<()> {
        if self.ignore_end > 0 {
            self.ignore_end -= 1;
        }

        self.write(serializer)?;

        self.nested += 1;
        self.newline = self.indent > 0;

        Ok(())
    }

    /// Decrements nesting depth and emits indentation before closing an element.
    #[inline]
    fn end_elem<S: html5ever::serialize::Serializer>(
        &mut self,
        serializer: &mut S,
    ) -> std::io::Result<()> {
        self.nested -= 1;
        self.write(serializer)
    }

    /// Marks the next closing tag write to skip emitting a leading newline/indent.
    #[inline(always)]
    fn ignore_end(&mut self) {
        self.ignore_end += 1;
    }
}

/// Escapes markup-significant characters (`&`, `"`, `<`, `>`) inside doctype values.
#[cfg_attr(feature = "nightly", optimize(speed))]
fn escape_doctype(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '"' => escaped.push_str("&quot;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            _ => escaped.push(ch),
        }
    }
    escaped
}

impl Serializer<'_> {
    /// Drives `serializer` over an iterator of [`indextree::NodeEdge`] traversal events.
    #[cfg_attr(feature = "nightly", optimize(speed))]
    fn serialize_iterator<S>(
        &self,
        iter: impl Iterator<Item = indextree::NodeEdge>,
        serializer: &mut S,
    ) -> std::io::Result<()>
    where
        S: html5ever::serialize::Serializer,
    {
        let mut indent_token = IndentToken::new(self.indent);
        let mut last_opened: Option<indextree::NodeId> = None;

        for edge in iter {
            match edge {
                indextree::NodeEdge::End(id) => {
                    if let Some(NodeData::Element(element)) = self.dom.get(id) {
                        // Suppress the break only for the element that just
                        // opened, so an empty tag stays on one line. A
                        // same-named descendant must not eat the outer close.
                        if last_opened == Some(id) && indent_token.ignore_end == 0 {
                            indent_token.ignore_end();
                        }

                        indent_token.end_elem(serializer)?;
                        serializer.end_elem(element.name.clone())?;
                    }
                }
                indextree::NodeEdge::Start(id) => match self.dom.get(id) {
                    Some(NodeData::Comment(comment)) => {
                        serializer.write_comment(&comment.0)?;
                    }
                    Some(NodeData::Doctype(doctype)) => {
                        // A public id and a system id are `PUBLIC "pub" "sys"`
                        let mut buf = escape_doctype(&doctype.name);
                        if !doctype.public_id.is_empty() {
                            buf.push_str(" PUBLIC \"");
                            buf.push_str(&escape_doctype(&doctype.public_id));
                            buf.push('"');
                            if !doctype.system_id.is_empty() {
                                buf.push_str(" \"");
                                buf.push_str(&escape_doctype(&doctype.system_id));
                                buf.push('"');
                            }
                        } else if !doctype.system_id.is_empty() {
                            buf.push_str(" SYSTEM \"");
                            buf.push_str(&escape_doctype(&doctype.system_id));
                            buf.push('"');
                        }

                        serializer.write_doctype(&buf)?;

                        indent_token.newline = indent_token.indent > 0;
                        indent_token.write(serializer)?;
                        indent_token.newline = false;
                    }
                    Some(NodeData::Element(element)) => {
                        use std::ops::Deref;

                        last_opened = Some(id);

                        indent_token.start_elem(serializer)?;
                        serializer.start_elem(
                            element.name.clone(),
                            element.attrs.iter().map(|(key, val)| (key, val.deref())),
                        )?;
                    }
                    Some(NodeData::ProcessingInstruction(pi)) => {
                        serializer.write_processing_instruction(&pi.target, &pi.data)?;
                    }
                    Some(NodeData::Text(text)) => {
                        // Without indentation, whitespace is significant: write it unchanged.
                        if self.indent == 0 {
                            serializer.write_text(&text.0)?;
                        } else if !text.0.trim_ascii().is_empty() {
                            serializer.write_text(text.0.trim_ascii_end())?;
                        }
                    }
                    Some(NodeData::Document(_)) => (),
                    None => {
                        // maybe the node has been removed!
                    }
                },
            }
        }

        Ok(())
    }
}

impl<'d> Serializer<'d> {
    /// Creates a new [`Serializer`] targeting `node_id` in `dom` with the given `indent` width.
    #[inline(always)]
    pub fn new(dom: &'d TreeDom, node_id: indextree::NodeId, indent: u16) -> Self {
        Self { dom, node_id, indent }
    }
}

/// Yields every item from `iter` except the last one, using [`Iterator::scan`].
#[inline(always)]
fn skip_last<T>(mut iter: impl Iterator<Item = T>) -> impl Iterator<Item = T> {
    let last = iter.next();
    iter.scan(last, |state, item| state.replace(item))
}

impl html5ever::serialize::Serialize for Serializer<'_> {
    /// Serializes the configured subtree into `serializer` according to `traversal_scope`.
    #[cfg_attr(feature = "nightly", optimize(size))]
    fn serialize<S>(
        &self,
        serializer: &mut S,
        traversal_scope: html5ever::serialize::TraversalScope,
    ) -> std::io::Result<()>
    where
        S: html5ever::serialize::Serializer,
    {
        let mut traverse = self.node_id.traverse(&self.dom.arena);

        if let html5ever::serialize::TraversalScope::ChildrenOnly(_) = traversal_scope {
            traverse.next();
            self.serialize_iterator(skip_last(traverse), serializer)
        } else {
            self.serialize_iterator(traverse, serializer)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Serializer;
    use super::TreeDom;
    use crate::treedom::Comment;
    use crate::treedom::Doctype;
    use crate::treedom::Document;
    use crate::treedom::DocumentKind;
    use crate::treedom::Element;
    use crate::treedom::ElementAttrs;
    use crate::treedom::NamespaceMap;
    use crate::treedom::ProcessingInstruction;
    use crate::treedom::Text;

    fn make_dom() -> TreeDom {
        TreeDom::new(
            Document,
            NamespaceMap::default(),
            None,
            DocumentKind::HTML,
            html5ever::interface::QuirksMode::NoQuirks,
        )
    }

    fn make_element(tag: &str, attrs: Vec<(&str, &str)>) -> Element {
        Element {
            name: html5ever::QualName::new(
                None,
                html5ever::ns!(html),
                html5ever::LocalName::from(tag),
            ),
            attrs: ElementAttrs::new(attrs.into_iter().map(|(k, v)| {
                (
                    html5ever::QualName::new(None, html5ever::ns!(), html5ever::LocalName::from(k)),
                    v.into(),
                )
            })),
            template: false,
            mathml_annotation_xml_integration_point: false,
        }
    }

    fn serialize_node(
        dom: &TreeDom,
        node_id: indextree::NodeId,
        indent: u16,
        traversal_scope: html5ever::serialize::TraversalScope,
    ) -> String {
        let mut buf = Vec::new();
        html5ever::serialize::serialize(
            &mut buf,
            &Serializer::new(dom, node_id, indent),
            html5ever::serialize::SerializeOpts { traversal_scope, ..Default::default() },
        )
        .unwrap();
        String::from_utf8(buf).unwrap()
    }

    #[test]
    fn serialize_compact_preserves_text_whitespace_and_nodes() {
        let mut dom = make_dom();
        let div = dom.arena.new_node(make_element("div", vec![("id", "box")]).into());
        let text = dom.arena.new_node(Text("  hello world  ".into()).into());
        let comment = dom.arena.new_node(Comment("note".into()).into());
        let pi = dom.arena.new_node(
            ProcessingInstruction { target: "target".into(), data: "data".into() }.into(),
        );

        dom.root.append(div, &mut dom.arena);
        div.append(text, &mut dom.arena);
        div.append(comment, &mut dom.arena);
        div.append(pi, &mut dom.arena);

        let out =
            serialize_node(&dom, dom.root, 0, html5ever::serialize::TraversalScope::IncludeNode);
        assert_eq!(out, r#"<div id="box">  hello world  <!--note--><?target data></div>"#);
    }

    #[test]
    fn serialize_pretty_indents_nested_and_keeps_empty_elements_inline() {
        let mut dom = make_dom();
        let outer = dom.arena.new_node(make_element("div", vec![]).into());
        let inner_empty = dom.arena.new_node(make_element("div", vec![]).into());
        let ws_only = dom.arena.new_node(Text("   \n\t  ".into()).into());
        let p = dom.arena.new_node(make_element("p", vec![]).into());
        let text = dom.arena.new_node(Text("hi  \n ".into()).into());
        let section = dom.arena.new_node(make_element("section", vec![]).into());
        let span = dom.arena.new_node(make_element("span", vec![]).into());

        dom.root.append(outer, &mut dom.arena);
        outer.append(inner_empty, &mut dom.arena);
        outer.append(ws_only, &mut dom.arena);
        outer.append(p, &mut dom.arena);
        p.append(text, &mut dom.arena);
        outer.append(section, &mut dom.arena);
        section.append(span, &mut dom.arena);

        let out = serialize_node(&dom, outer, 2, html5ever::serialize::TraversalScope::IncludeNode);
        assert_eq!(
            out,
            "<div>\n  <div></div>\n  <p>hi</p>\n  <section>\n    <span></span>\n  </section>\n</div>"
        );
    }

    #[test]
    fn serialize_doctype_variants_and_escaping() {
        let cases = [
            (
                Doctype { name: "html".into(), public_id: "".into(), system_id: "".into() },
                0,
                "<!DOCTYPE html>",
            ),
            (
                Doctype {
                    name: "html".into(),
                    public_id: "-//W3C//DTD HTML 4.01//EN".into(),
                    system_id: "".into(),
                },
                0,
                "<!DOCTYPE html PUBLIC \"-//W3C//DTD HTML 4.01//EN\">",
            ),
            (
                Doctype {
                    name: "html".into(),
                    public_id: "-//W3C//DTD HTML 4.01//EN".into(),
                    system_id: "http://example.com/strict.dtd".into(),
                },
                0,
                "<!DOCTYPE html PUBLIC \"-//W3C//DTD HTML 4.01//EN\" \"http://example.com/strict.dtd\">",
            ),
            (
                Doctype {
                    name: "a&b\"<c>".into(),
                    public_id: "".into(),
                    system_id: "sys&\"<>".into(),
                },
                2,
                "<!DOCTYPE a&amp;b&quot;&lt;c&gt; SYSTEM \"sys&amp;&quot;&lt;&gt;\">\n",
            ),
        ];

        for (doctype, indent, expected) in cases {
            let mut dom = make_dom();
            let dt_id = dom.arena.new_node(doctype.into());
            dom.root.append(dt_id, &mut dom.arena);

            let out = serialize_node(
                &dom,
                dom.root,
                indent,
                html5ever::serialize::TraversalScope::IncludeNode,
            );
            assert_eq!(out, expected);
        }
    }

    #[test]
    fn serialize_children_only_scope_omits_outer_element() {
        let mut dom = make_dom();
        let div = dom.arena.new_node(make_element("div", vec![]).into());
        let span = dom.arena.new_node(make_element("span", vec![]).into());
        let text = dom.arena.new_node(Text("ok".into()).into());

        dom.root.append(div, &mut dom.arena);
        div.append(span, &mut dom.arena);
        span.append(text, &mut dom.arena);

        let children_out =
            serialize_node(&dom, div, 0, html5ever::serialize::TraversalScope::ChildrenOnly(None));
        assert_eq!(children_out, "<span>ok</span>");

        let leaf_children_out =
            serialize_node(&dom, text, 0, html5ever::serialize::TraversalScope::ChildrenOnly(None));
        assert_eq!(leaf_children_out, "");
    }

    #[test]
    fn serialize_skips_removed_node() {
        let mut dom = make_dom();
        let span = dom.arena.new_node(make_element("span", vec![]).into());
        span.remove(&mut dom.arena);

        let out = serialize_node(&dom, span, 0, html5ever::serialize::TraversalScope::IncludeNode);
        assert_eq!(out, "");
    }
}
