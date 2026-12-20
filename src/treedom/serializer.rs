//! HTML/XML DOM serialization with optional pretty-print indentation.

use super::TreeDom;
use super::node::NodeData;

/// The kind of line an [`Indent`] prefix is rendered for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    /// The line that opens an element.
    Open,
    /// The line that closes an element whose content spans several lines.
    Close,
}

/// Strategy that decides what is written in front of every pretty-printed line.
///
/// A fresh [`Clone`] of the strategy is used for each serialization pass, so
/// implementors must be constructed in their empty/initial state.
pub trait Indent: Clone {
    /// Set to `true` if [`Indent::enter`] needs the `has_next_sibling` information.
    /// It costs a sibling lookup per element, so it is off by default.
    const NEEDS_SIBLINGS: bool = false;

    /// If `true`, closing tags that would be printed on their own line are omitted.
    /// Closing tags that stay inline (`<p>text</p>`) are still written.
    const HIDE_BLOCK_CLOSE: bool = false;

    /// Whether pretty-printing is active. When `false`, output is compact and
    /// whitespace in text nodes is preserved.
    fn enabled(&self) -> bool;

    /// Called when an element is entered, before its opening line is rendered.
    ///
    /// `has_next_sibling` is only meaningful when [`Indent::NEEDS_SIBLINGS`] is `true`.
    #[inline(always)]
    fn enter(&mut self, _has_next_sibling: bool) {}

    /// Called after the closing line of the innermost element has been rendered.
    #[inline(always)]
    fn leave(&mut self) {}

    /// Appends the prefix of a `line` of the innermost element to `out`.
    ///
    /// `depth` is the number of ancestors of that element (tracked by the
    /// serializer, so stateless strategies need no bookkeeping).
    fn prefix(&self, line: Line, depth: u32, out: &mut String);
}

/// Classic indentation: `width` spaces per nesting level (`0` = compact output).
#[derive(Clone, Debug)]
pub struct SpaceIndent {
    /// Spaces per nesting level.
    width: u16,
}

impl SpaceIndent {
    /// Creates a strategy using `width` spaces per nesting level.
    #[inline(always)]
    pub const fn new(width: u16) -> Self {
        Self { width }
    }
}

impl Indent for SpaceIndent {
    #[inline(always)]
    fn enabled(&self) -> bool {
        self.width > 0
    }

    #[inline]
    fn prefix(&self, _line: Line, depth: u32, out: &mut String) {
        let count = usize::from(self.width) * depth as usize;
        out.extend(std::iter::repeat_n(' ', count));
    }
}

/// Tree-like indentation using `│   `, `├── ` and `└── ` guides.
#[derive(Clone, Debug)]
pub struct TreeIndent {
    /// One entry per open element: `true` if a following sibling element exists.
    siblings: Vec<bool>,
    /// Do not render a guide for the outermost element (it is printed flush-left).
    ignore_root: bool,
}

impl TreeIndent {
    /// Creates a tree strategy. With `ignore_root`, outermost elements get no guide.
    #[inline(always)]
    pub const fn new(ignore_root: bool) -> Self {
        Self { siblings: Vec::new(), ignore_root }
    }
}

impl Indent for TreeIndent {
    const NEEDS_SIBLINGS: bool = true;
    const HIDE_BLOCK_CLOSE: bool = true;

    #[inline(always)]
    fn enabled(&self) -> bool {
        true
    }

    #[inline]
    fn enter(&mut self, has_next_sibling: bool) {
        self.siblings.push(has_next_sibling);
    }

    #[inline]
    fn leave(&mut self) {
        self.siblings.pop();
    }

    fn prefix(&self, line: Line, _depth: u32, out: &mut String) {
        let skip = usize::from(self.ignore_root);

        let Some((&own, ancestors)) = self.siblings.split_last() else {
            return;
        };

        // Every ancestor necessarily has children: draw a continuation guide.
        for &siblings in ancestors.iter().skip(skip) {
            out.push_str(if siblings { "│   " } else { "    " });
        }

        // The element's own column.
        if self.siblings.len() > skip {
            out.push_str(match (line, own) {
                (Line::Open, true) => "├── ",
                (Line::Open, false) => "└── ",
                (Line::Close, true) => "│   ",
                (Line::Close, false) => "    ",
            });
        }
    }
}

/// Tracks line-break state and delegates the line prefix to an [`Indent`] strategy.
struct IndentToken<I: Indent> {
    /// Strategy rendering the line prefixes.
    style: I,
    /// Current element nesting depth.
    nested: u32,
    /// Whether the next write at depth 0 should emit a separating newline.
    newline: bool,
    /// Number of upcoming indentation/newline writes to suppress (used to keep empty or text-only elements inline).
    ignore_end: u32,
    /// Scratch buffer reused for every prefix.
    buf: String,
}

impl<I: Indent> IndentToken<I> {
    /// Creates a new [`IndentToken`] driven by `style`.
    #[inline(always)]
    fn new(style: I) -> Self {
        Self { style, nested: 0, ignore_end: 0, newline: false, buf: String::new() }
    }

    /// Writes a newline and the prefix for the current depth unless suppressed.
    #[inline(never)]
    fn write<S>(&mut self, line: Line, serializer: &mut S) -> std::io::Result<()>
    where
        S: html5ever::serialize::Serializer,
    {
        if self.ignore_end > 0 {
            self.ignore_end -= 1;
            return Ok(());
        }

        if !self.style.enabled() {
            return Ok(());
        }

        self.buf.clear();
        self.style.prefix(line, self.nested, &mut self.buf);

        if self.nested == 0 {
            // Top level: only separate from whatever was written before.
            if self.newline {
                serializer.write_text("\n")?;
                self.newline = false;
            }
        } else {
            serializer.write_text("\n")?;
        }

        if self.buf.is_empty() { Ok(()) } else { serializer.write_text(&self.buf) }
    }

    /// Forces a line break at the current depth (used after top-level nodes such as doctypes).
    #[inline]
    fn break_line<S: html5ever::serialize::Serializer>(
        &mut self,
        serializer: &mut S,
    ) -> std::io::Result<()> {
        self.newline = self.style.enabled();
        self.write(Line::Open, serializer)?;
        self.newline = false;

        Ok(())
    }

    /// Emits the leading prefix before opening an element and increments nesting depth.
    #[inline]
    fn start_elem<S: html5ever::serialize::Serializer>(
        &mut self,
        has_next_sibling: bool,
        serializer: &mut S,
    ) -> std::io::Result<()> {
        if self.ignore_end > 0 {
            self.ignore_end -= 1;
        }

        self.style.enter(has_next_sibling);
        self.write(Line::Open, serializer)?;

        self.nested += 1;
        self.newline = self.style.enabled();

        Ok(())
    }

    /// Decrements nesting depth and emits the prefix before closing an element.
    #[inline]
    fn end_elem<S: html5ever::serialize::Serializer>(
        &mut self,
        serializer: &mut S,
    ) -> std::io::Result<()> {
        self.nested -= 1;
        self.write(Line::Close, serializer)?;
        self.style.leave();

        Ok(())
    }

    /// Leaves an element without emitting a line break or prefix.
    #[inline]
    fn skip_end_elem(&mut self) {
        self.nested -= 1;
        self.style.leave();
    }

    /// Marks the next closing tag write to skip emitting a leading newline/prefix.
    #[inline(always)]
    fn ignore_end(&mut self) {
        self.ignore_end += 1;
    }
}

/// Serializer adapter implementing [`html5ever::serialize::Serialize`] for a [`TreeDom`] subtree.
pub struct Serializer<'d, I: Indent = SpaceIndent> {
    /// The [`TreeDom`] containing the subtree to serialize.
    dom: &'d TreeDom,
    /// Root [`indextree::NodeId`] of the subtree to serialize.
    node_id: indextree::NodeId,
    /// Indentation strategy (cloned fresh for every serialization pass).
    indent: I,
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

impl<I: Indent> Serializer<'_, I> {
    /// Whether a later sibling of `id` is an element (i.e. will get a line of its own).
    ///
    /// The serialization root never has siblings, they are outside the subtree.
    fn has_next_element(&self, id: indextree::NodeId) -> bool {
        id != self.node_id
            && id.following_siblings(&self.dom.arena).skip(1).any(|sibling| {
                matches!(self.dom.arena.get_data(sibling), Some(NodeData::Element(_)))
            })
    }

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
        let pretty = self.indent.enabled();
        let mut indent_token = IndentToken::new(self.indent.clone());
        let mut last_opened: Option<indextree::NodeId> = None;

        for edge in iter {
            match edge {
                indextree::NodeEdge::End(id) => {
                    if let Some(NodeData::Element(element)) = self.dom.arena.get_data(id) {
                        // The element that just opened has no element children, so its
                        // closing tag stays on the same line.
                        let inline = last_opened == Some(id);

                        if I::HIDE_BLOCK_CLOSE && pretty && !inline {
                            // Closing tag would be on its own line: drop it entirely.
                            indent_token.skip_end_elem();
                            continue;
                        }

                        if inline && indent_token.ignore_end == 0 {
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
                        indent_token.break_line(serializer)?;
                    }
                    Some(NodeData::Element(element)) => {
                        use std::ops::Deref;

                        last_opened = Some(id);

                        // Compile-time `false` for strategies that don't need it.
                        let has_next_sibling = I::NEEDS_SIBLINGS && self.has_next_element(id);

                        indent_token.start_elem(has_next_sibling, serializer)?;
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
                        if !pretty {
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

impl<'d> Serializer<'d, SpaceIndent> {
    /// Creates a new [`Serializer`] targeting `node_id` in `dom`, indenting with `indent` spaces per level.
    #[inline(always)]
    pub fn new(dom: &'d TreeDom, node_id: indextree::NodeId, indent: u16) -> Self {
        Self::with_indent(dom, node_id, SpaceIndent::new(indent))
    }
}

impl<'d, I: Indent> Serializer<'d, I> {
    /// Creates a new [`Serializer`] targeting `node_id` in `dom` with a custom [`Indent`] strategy.
    #[inline(always)]
    pub fn with_indent(dom: &'d TreeDom, node_id: indextree::NodeId, indent: I) -> Self {
        Self { dom, node_id, indent }
    }
}

/// Yields every item from `iter` except the last one, using [`Iterator::scan`].
#[inline(always)]
fn skip_last<T>(mut iter: impl Iterator<Item = T>) -> impl Iterator<Item = T> {
    let last = iter.next();
    iter.scan(last, |state, item| state.replace(item))
}

impl<I: Indent> html5ever::serialize::Serialize for Serializer<'_, I> {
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
