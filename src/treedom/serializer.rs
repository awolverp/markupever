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
                    if let Some(NodeData::Element(element)) = self.dom.arena.get_data(id) {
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
                indextree::NodeEdge::Start(id) => match self.dom.arena.get_data(id) {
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
