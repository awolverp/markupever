//! DOM node payloads, [`AtomicTendril`] string buffers, and cached element attributes.

use html5ever::tendril;

/// A thread-safe, UTF-8–encoded string buffer backed by [`html5ever::tendril::Tendril`].
///
/// Uses atomic reference counting so DOM text and attribute values can be cheaply
/// cloned and shared across threads.
pub type AtomicTendril = tendril::Tendril<tendril::fmt::UTF8, tendril::Atomic>;

/// The root node of an HTML or XML document tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct Document;

/// A document type declaration (e.g., `<!DOCTYPE html>`).
///
/// Appears as the preamble at the top of an HTML document to prevent browsers
/// from entering "quirks mode" and ensure standards-compliant rendering.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Doctype {
    /// The declared document type name (e.g., `"html"`).
    pub name: AtomicTendril,
    /// The public identifier (e.g., `"-//W3C//DTD HTML 4.01//EN"`), or empty if omitted.
    pub public_id: AtomicTendril,
    /// The system identifier (e.g., `"http://www.w3.org/TR/html4/strict.dtd"`), or empty if omitted.
    pub system_id: AtomicTendril,
}

/// A textual comment node within markup (`<!-- ... -->`).
///
/// Comments are not visually rendered, though they remain accessible in the DOM
/// and source view. In XML contexts (such as SVG or MathML), the character
/// sequence `--` is not permitted inside a comment.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Comment(pub AtomicTendril);

/// A character data (text) node within a document.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Text(pub AtomicTendril);

/// Stores an element's attributes in a cache-friendly, inline-allocated list
/// alongside lazy caches for `id` and parsed CSS classes.
#[derive(Debug, Clone)]
pub struct ElementAttrs {
    /// Element attributes stored in insertion order.
    ///
    /// Inline capacity is kept at `3` to avoid heap allocations for common
    /// elements without bloating attribute-less nodes.
    attrs: smallvec::SmallVec<[(html5ever::QualName, AtomicTendril); 3]>,

    /// Lazy cache for the `id` (or fallback `xml:id`) attribute value,
    /// avoiding repeated linear scans during CSS selector matching.
    id_cache: std::cell::OnceCell<Option<AtomicTendril>>,

    /// Lazy cache for `"class"` attribute tokens, avoiding repeated
    /// whitespace splitting and allocations during CSS selector matching.
    classes_cache: std::cell::OnceCell<Box<[html5ever::LocalName]>>,
}

impl ElementAttrs {
    /// Creates a new `ElementAttrs` from an iterator of `(QualName, AtomicTendril)` pairs.
    pub fn new(attrs: impl IntoIterator<Item = (html5ever::QualName, AtomicTendril)>) -> Self {
        Self {
            attrs: attrs.into_iter().collect(),
            id_cache: std::cell::OnceCell::new(),
            classes_cache: std::cell::OnceCell::new(),
        }
    }

    /// Replaces all attributes, reusing the existing allocation when possible
    /// and invalidating both the `id` and `class` caches.
    pub fn replace(
        &mut self,
        attrs: impl IntoIterator<Item = (html5ever::QualName, AtomicTendril)>,
    ) {
        self.attrs.clear();
        self.attrs.extend(attrs);
        self.id_cache.take();
        self.classes_cache.take();
    }

    /// Returns the value of the first attribute matching the given `QualName`, if present.
    #[inline(always)]
    pub fn get(&self, name: &html5ever::QualName) -> Option<&str> {
        self.attrs.iter().find(|(k, _)| k == name).map(|(_, v)| &**v)
    }

    /// Returns the element's `id` attribute value, computing and caching it on first access.
    ///
    /// Prefers an unnamespaced `id` attribute and falls back to `xml:id`
    /// in a single pass over the attribute list.
    pub fn get_id(&self) -> Option<&str> {
        self.id_cache
            .get_or_init(|| {
                let mut xml_id = None;

                for (name, value) in &self.attrs {
                    if name.local == html5ever::local_name!("id") {
                        if name.ns == html5ever::ns!() {
                            return Some(value.clone());
                        } else if xml_id.is_none() && name.ns == html5ever::ns!(xml) {
                            xml_id = Some(value);
                        }
                    }
                }

                xml_id.cloned()
            })
            .as_deref()
    }

    /// Returns the element's parsed CSS class names from all unnamespaced
    /// `class` attributes, computing and caching the slice on first access.
    pub fn get_classes(&self) -> &[html5ever::LocalName] {
        self.classes_cache.get_or_init(|| {
            self.attrs
                .iter()
                .filter(|(name, _)| {
                    name.ns == html5ever::ns!() && name.local == html5ever::local_name!("class")
                })
                .flat_map(|(_, value)| {
                    value.split_ascii_whitespace().map(html5ever::LocalName::from)
                })
                .collect()
        })
    }

    /// Returns an iterator over `(QualName, AtomicTendril)` attribute pairs in insertion order.
    #[inline(always)]
    pub fn iter<'a>(&'a self) -> std::slice::Iter<'a, (html5ever::QualName, AtomicTendril)> {
        self.attrs.iter()
    }
}

impl PartialEq for ElementAttrs {
    /// Compares two `ElementAttrs` by their underlying attribute lists,
    /// ignoring the lazy `id_cache` and `classes_cache`.
    fn eq(&self, other: &Self) -> bool {
        self.attrs == other.attrs
    }
}
impl Eq for ElementAttrs {}

/// An HTML, SVG, or MathML element node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    /// The qualified tag name (namespace, optional prefix, and local name).
    pub name: html5ever::QualName,
    /// The element's attributes and lazy `id`/`class` caches.
    pub attrs: ElementAttrs,
    /// Whether this element is an HTML `<template>` element with template contents.
    pub template: bool,
    /// Whether this element is a MathML `<annotation-xml>` HTML integration point,
    /// as defined by the HTML5 parsing specification.
    pub mathml_annotation_xml_integration_point: bool,
}

/// A processing instruction node (`<?target data?>`).
///
/// Embeds an application-specific instruction that is ignored by applications
/// that do not recognize the target.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProcessingInstruction {
    /// The instruction payload following the target.
    pub data: AtomicTendril,
    /// The application target name identifying who should handle the instruction.
    pub target: AtomicTendril,
}

/// The kind and payload of a node in the DOM tree.
#[derive(Debug, Clone, PartialEq, Eq, strum::EnumTryAs, strum::EnumIs)]
pub enum NodeData {
    /// The root document node.
    Document(Document),
    /// A `<!DOCTYPE ...>` declaration.
    Doctype(Doctype),
    /// A `<!-- ... -->` comment node.
    Comment(Comment),
    /// A text (character data) node.
    Text(Text),
    /// An HTML, SVG, or MathML element.
    Element(Element),
    /// A `<?target data?>` processing instruction.
    ProcessingInstruction(ProcessingInstruction),
}

macro_rules! impl_nodedata_from_trait {
    (
        $($name:ident $from:ty)+
    ) => {
        $(
            impl From<$from> for NodeData {
                fn from(value: $from) -> Self {
                    Self::$name(value)
                }
            }
        )+
    };
}

impl_nodedata_from_trait!(
    Document Document
    Doctype Doctype
    Comment Comment
    Text Text
    Element Element
    ProcessingInstruction ProcessingInstruction
);

#[cfg(test)]
mod tests {
    use super::ElementAttrs;

    fn attr(
        ns: html5ever::Namespace,
        local: &str,
        value: &str,
    ) -> (html5ever::QualName, super::AtomicTendril) {
        (
            html5ever::QualName::new(None, ns, html5ever::LocalName::from(local)),
            super::AtomicTendril::from(value),
        )
    }

    #[test]
    fn element_attrs_get_and_iter_preserve_order() {
        let empty = ElementAttrs::new(std::iter::empty());
        assert_eq!(empty.iter().count(), 0);
        assert!(
            empty
                .get(&html5ever::QualName::new(
                    None,
                    html5ever::ns!(),
                    html5ever::local_name!("id"),
                ))
                .is_none()
        );

        let attrs = ElementAttrs::new([
            attr(html5ever::ns!(), "data-a", "1"),
            attr(html5ever::ns!(), "data-b", "2"),
            attr(html5ever::ns!(xml), "lang", "en"),
            attr(html5ever::ns!(), "data-a", "duplicate"),
            attr(html5ever::ns!(), "data-c", "4"),
        ]);

        assert_eq!(
            attrs.get(&html5ever::QualName::new(
                None,
                html5ever::ns!(),
                html5ever::LocalName::from("data-a"),
            )),
            Some("1")
        );
        assert_eq!(
            attrs.get(&html5ever::QualName::new(
                None,
                html5ever::ns!(xml),
                html5ever::local_name!("lang"),
            )),
            Some("en")
        );
        assert!(
            attrs
                .get(&html5ever::QualName::new(
                    None,
                    html5ever::ns!(),
                    html5ever::local_name!("lang"),
                ))
                .is_none()
        );

        let collected: Vec<(&str, &str)> = attrs.iter().map(|(k, v)| (&*k.local, &**v)).collect();
        assert_eq!(
            collected,
            vec![
                ("data-a", "1"),
                ("data-b", "2"),
                ("lang", "en"),
                ("data-a", "duplicate"),
                ("data-c", "4")
            ]
        );
    }

    #[test]
    fn element_attrs_get_id_prefers_unnamespaced_over_xml_id() {
        let xml_only = ElementAttrs::new([attr(html5ever::ns!(xml), "id", "xml-only")]);
        assert_eq!(xml_only.get_id(), Some("xml-only"));

        let both = ElementAttrs::new([
            attr(html5ever::ns!(xml), "id", "xml-first"),
            attr(html5ever::ns!(), "id", "html-id"),
        ]);
        assert_eq!(both.get_id(), Some("html-id"));
        assert_eq!(both.get_id(), Some("html-id"));

        let other_ns = ElementAttrs::new([attr(html5ever::ns!(svg), "id", "ignored")]);
        assert_eq!(other_ns.get_id(), None);
    }

    #[test]
    fn element_attrs_get_classes_splits_ascii_whitespace_and_ignores_namespaced() {
        let attrs = ElementAttrs::new([
            attr(html5ever::ns!(), "class", "  alpha\tbeta\n"),
            attr(html5ever::ns!(svg), "class", "ignored"),
            attr(html5ever::ns!(), "class", "gamma   delta"),
        ]);

        let classes: Vec<&str> = attrs.get_classes().iter().map(|c| &**c).collect();
        assert_eq!(classes, vec!["alpha", "beta", "gamma", "delta"]);

        let no_classes = ElementAttrs::new([attr(html5ever::ns!(), "id", "x")]);
        assert!(no_classes.get_classes().is_empty());
    }

    #[test]
    fn element_attrs_replace_invalidates_caches() {
        let mut attrs = ElementAttrs::new([
            attr(html5ever::ns!(), "id", "old-id"),
            attr(html5ever::ns!(), "class", "old-a old-b"),
        ]);

        assert_eq!(attrs.get_id(), Some("old-id"));
        assert_eq!(attrs.get_classes().len(), 2);

        attrs.replace([
            attr(html5ever::ns!(xml), "id", "new-xml-id"),
            attr(html5ever::ns!(), "class", "single"),
        ]);

        assert_eq!(attrs.get_id(), Some("new-xml-id"));
        let classes: Vec<&str> = attrs.get_classes().iter().map(|c| &**c).collect();
        assert_eq!(classes, vec!["single"]);

        attrs.replace(std::iter::empty());
        assert_eq!(attrs.get_id(), None);
        assert!(attrs.get_classes().is_empty());
    }

    #[test]
    fn element_attrs_partial_eq_ignores_caches() {
        let cached = ElementAttrs::new([
            attr(html5ever::ns!(), "id", "main"),
            attr(html5ever::ns!(), "class", "btn primary"),
        ]);
        let uncached = cached.clone();

        assert_eq!(cached.get_id(), Some("main"));
        assert_eq!(cached.get_classes().len(), 2);
        assert_eq!(cached, uncached);

        let different = ElementAttrs::new([attr(html5ever::ns!(), "id", "other")]);
        assert_ne!(cached, different);
    }
}
