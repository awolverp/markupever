//! DOM node payloads, [`AtomicTendril`] string buffers, and cached element attributes.

use std::cell;

use html5ever::tendril;

/// A thread-safe, UTF-8–encoded string buffer backed by [`html5ever::tendril::Tendril`].
///
/// Uses atomic reference counting so DOM text and attribute values can be cheaply
/// cloned and shared across threads.
pub type AtomicTendril = tendril::Tendril<tendril::fmt::UTF8, tendril::Atomic>;

/// Converts a non-atomic `StrTendril` into [`AtomicTendril`].
/// Zero-copy for inline or uniquely owned tendrils.
#[inline]
pub fn into_atomic_tendril(t: html5ever::tendril::StrTendril) -> AtomicTendril {
    t.into_send().into()
}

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

#[derive(Clone, Copy, PartialEq, Eq)]
enum IdCacheState {
    Uninit,
    None,
    Index(usize),
}

/// Compact 4-byte lazy cache storing the index of the `id` (or `xml:id`)
/// attribute inside `ElementAttrs::attrs`.
///
/// Encoding: `0` = uninitialized, `1` = absent, `idx + 2` = attribute index.
#[derive(Clone, Default)]
struct IdCache(cell::Cell<u32>);

impl IdCache {
    const UNINIT: u32 = 0;
    const NONE: u32 = 1;
    const INDEX_OFFSET: u32 = 2;

    #[inline]
    fn get(&self) -> IdCacheState {
        match self.0.get() {
            Self::UNINIT => IdCacheState::Uninit,
            Self::NONE => IdCacheState::None,
            encoded => IdCacheState::Index((encoded - Self::INDEX_OFFSET) as usize),
        }
    }

    #[inline]
    fn set_none(&self) {
        self.0.set(Self::NONE);
    }

    #[inline]
    fn set_index(&self, idx: usize) {
        if let Some(encoded) =
            u32::try_from(idx).ok().and_then(|i| i.checked_add(Self::INDEX_OFFSET))
        {
            self.0.set(encoded);
        }
    }

    #[inline]
    fn invalidate(&self) {
        self.0.set(Self::UNINIT);
    }
}

impl std::fmt::Debug for IdCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.get() {
            IdCacheState::Uninit => f.write_str("Uninit"),
            IdCacheState::None => f.write_str("None"),
            IdCacheState::Index(i) => f.debug_tuple("Index").field(&i).finish(),
        }
    }
}

/// An element's attributes, plus lazy caches for its `id` and parsed CSS classes.
///
/// Attribute names are unique by expanded name (namespace and local name);
/// the prefix is not part of an attribute's identity.
#[derive(Debug, Clone, Default)]
pub struct ElementAttrs {
    /// Attributes in insertion order.
    ///
    /// 1 covers ~40%+ of real-world HTML elements
    attrs: smallvec::SmallVec<(html5ever::QualName, AtomicTendril), 1>,

    /// Lazy 4-byte index cache for the `id` (or fallback `xml:id`) attribute,
    /// avoiding repeated linear scans and atomic refcount operations.
    id_cache: IdCache,

    /// Lazy cache for `class` tokens, avoiding repeated splitting and
    /// interning during CSS selector matching.
    classes_cache: cell::OnceCell<Box<[html5ever::LocalName]>>,
}

#[inline]
fn is_id_attr(name: &html5ever::QualName) -> bool {
    name.local == html5ever::local_name!("id")
        && (name.ns == html5ever::ns!() || name.ns == html5ever::ns!(xml))
}

#[inline]
fn is_class_attr(name: &html5ever::QualName) -> bool {
    name.local == html5ever::local_name!("class") && name.ns == html5ever::ns!()
}

impl ElementAttrs {
    /// Creates a new `ElementAttrs`.
    ///
    /// If several attributes have the same expanded name, the first one wins.
    #[inline]
    pub fn new(attrs: impl IntoIterator<Item = (html5ever::QualName, AtomicTendril)>) -> Self {
        let mut this = Self::default();
        this.extend_if_missing(attrs);
        this
    }

    /// Returns the number of attributes.
    #[inline]
    pub fn len(&self) -> usize {
        self.attrs.len()
    }

    /// Returns true if there are no attributes.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.attrs.is_empty()
    }

    #[inline]
    pub fn contains(&self, name: &html5ever::QualName) -> bool {
        // Compare `local` before `ns`: nearly all HTML attributes share `ns!()`,
        // so checking `local` first rejects mismatches on the first comparison.
        self.attrs.iter().any(|(k, _)| k.local == name.local && k.ns == name.ns)
    }

    /// Appends each `(name, value)` if no attribute with `name` is already present.
    pub fn extend_if_missing(
        &mut self,
        attrs: impl IntoIterator<Item = (html5ever::QualName, AtomicTendril)>,
    ) {
        let attrs = attrs.into_iter();
        if self.attrs.is_empty() {
            self.attrs.reserve(attrs.size_hint().0);
        }

        let mut id_dirty = false;
        let mut classes_dirty = false;

        for (name, value) in attrs {
            if !self.contains(&name) {
                if is_id_attr(&name) {
                    id_dirty = true;
                } else if is_class_attr(&name) {
                    classes_dirty = true;
                }

                self.attrs.push((name, value));
            }
        }

        if id_dirty {
            self.id_cache.invalidate();
        }
        if classes_dirty {
            self.classes_cache.take();
        }
    }

    /// Sets `name` to `value`, replacing the existing `(name, value)` entry
    /// (including prefix) if an attribute with the same expanded name exists.
    ///
    /// Returns the previous attribute value, if any.
    pub fn insert(
        &mut self,
        name: html5ever::QualName,
        value: AtomicTendril,
    ) -> Option<AtomicTendril> {
        if let Some(existing) =
            self.attrs.iter_mut().find(|(k, _)| k.local == name.local && k.ns == name.ns)
        {
            if is_class_attr(&name) {
                self.classes_cache.take();
            }
            let (_, old_val) = std::mem::replace(existing, (name, value));
            return Some(old_val);
        }

        if is_id_attr(&name) {
            self.id_cache.invalidate();
        } else if is_class_attr(&name) {
            self.classes_cache.take();
        }

        self.attrs.push((name, value));
        None
    }

    /// Removes the attribute with the same expanded name as `name`, returning
    /// its value if it was present.
    pub fn remove(&mut self, name: &html5ever::QualName) -> Option<AtomicTendril> {
        let idx = self.attrs.iter().position(|(k, _)| k.local == name.local && k.ns == name.ns)?;
        let (removed_name, removed_val) = self.attrs.remove(idx);

        // Removing any entry can shift the slot index cached in `id_cache`.
        self.id_cache.invalidate();
        if is_class_attr(&removed_name) {
            self.classes_cache.take();
        }

        Some(removed_val)
    }

    /// Removes all attributes and invalidates cached `id` and `class` entries.
    #[inline]
    pub fn clear(&mut self) {
        self.attrs.clear();
        self.id_cache.invalidate();
        self.classes_cache.take();
    }

    /// Replaces all attributes, reusing the existing allocation when possible.
    ///
    /// Duplicates are handled as in [`ElementAttrs::new`].
    pub fn replace(
        &mut self,
        attrs: impl IntoIterator<Item = (html5ever::QualName, AtomicTendril)>,
    ) {
        self.clear();
        self.extend_if_missing(attrs);
    }

    /// Returns the value of the attribute with the same expanded name as `name`.
    #[inline]
    pub fn get(&self, name: &html5ever::QualName) -> Option<&str> {
        self.attrs.iter().find(|(k, _)| k.local == name.local && k.ns == name.ns).map(|(_, v)| &**v)
    }

    /// Returns the element's `id` attribute value, computing and caching its
    /// index on first access.
    ///
    /// Prefers an unnamespaced `id` attribute and falls back to `xml:id`
    /// in a single pass over the attribute list.
    pub fn get_id(&self) -> Option<&str> {
        if self.attrs.is_empty() {
            return None;
        }

        match self.id_cache.get() {
            IdCacheState::Index(idx) => self.attrs.get(idx).map(|(_, v)| &**v),
            IdCacheState::None => None,
            IdCacheState::Uninit => {
                let mut xml_id = None;

                for (i, (name, value)) in self.attrs.iter().enumerate() {
                    if name.local == html5ever::local_name!("id") {
                        if name.ns == html5ever::ns!() {
                            self.id_cache.set_index(i);
                            return Some(&**value);
                        } else if xml_id.is_none() && name.ns == html5ever::ns!(xml) {
                            xml_id = Some((i, value));
                        }
                    }
                }

                match xml_id {
                    Some((i, value)) => {
                        self.id_cache.set_index(i);
                        Some(&**value)
                    }
                    None => {
                        self.id_cache.set_none();
                        None
                    }
                }
            }
        }
    }

    /// Returns the element's parsed CSS class names from its unnamespaced
    /// `class` attribute, computing and caching the slice on first access.
    pub fn get_classes(&self) -> &[html5ever::LocalName] {
        if self.attrs.is_empty() {
            return &[];
        }

        self.classes_cache.get_or_init(|| {
            let Some((_, value)) = self.attrs.iter().find(|(name, _)| is_class_attr(name)) else {
                return Box::default();
            };

            // Stage up to 8 class names on the stack so `into_boxed_slice()`
            // performs a single exact-sized allocation with no `realloc` shrink.
            let mut buf = smallvec::SmallVec::<html5ever::LocalName, 8>::new();
            buf.extend(value.split_ascii_whitespace().map(html5ever::LocalName::from));
            if buf.is_empty() { Box::default() } else { buf.into_vec().into_boxed_slice() }
        })
    }

    /// Returns an iterator over `(QualName, AtomicTendril)` attribute pairs in insertion order.
    #[inline]
    pub fn iter<'a>(&'a self) -> std::slice::Iter<'a, (html5ever::QualName, AtomicTendril)> {
        self.attrs.iter()
    }
}

impl PartialEq for ElementAttrs {
    /// Compares attributes without regard to order or prefix.
    fn eq(&self, other: &Self) -> bool {
        if self.attrs.len() != other.attrs.len() {
            return false;
        }

        // Fast path: attributes are in the same order — O(N).
        let mismatch =
            self.attrs.iter().zip(&other.attrs).position(|((k1, v1), (k2, v2))| {
                k1.local != k2.local || k1.ns != k2.ns || v1 != v2
            });

        let Some(start) = mismatch else {
            return true;
        };

        // Fallback: order-independent match on the remaining suffix.
        let other_tail = &other.attrs[start..];
        self.attrs[start..].iter().all(|(k1, v1)| {
            other_tail
                .iter()
                .find(|(k2, _)| k2.local == k1.local && k2.ns == k1.ns)
                .is_some_and(|(_, v2)| v1 == v2)
        })
    }
}
impl Eq for ElementAttrs {}

/// An HTML, XML, SVG, or MathML element node.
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
    Doctype(Box<Doctype>),
    /// A `<!-- ... -->` comment node.
    Comment(Comment),
    /// A text (character data) node.
    Text(Text),
    /// An HTML, SVG, or MathML element.
    Element(Box<Element>),
    /// A `<?target data?>` processing instruction.
    ProcessingInstruction(Box<ProcessingInstruction>),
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

    (
        boxed,
        $($name:ident $from:ty)+
    ) => {
        $(
            impl From<$from> for NodeData {
                fn from(value: $from) -> Self {
                    Self::$name(Box::new(value))
                }
            }
        )+
    };
}

impl_nodedata_from_trait!(
    Document Document
    Comment Comment
    Text Text
);
impl_nodedata_from_trait!(
    boxed,
    Doctype Doctype
    Element Element
    ProcessingInstruction ProcessingInstruction
);
