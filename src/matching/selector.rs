//! [`selectors::parser::SelectorImpl`] types and string/atom wrappers for CSS selector matching.

use crate::treedom;

/// Computes the 32-bit bloom-filter hash for `value`, matching [`html5ever::tendril::Tendril`]'s hashing.
pub(super) fn hash_str(value: &str) -> u32 {
    use std::hash::Hash;
    use std::hash::Hasher;

    let mut state = std::hash::DefaultHasher::new();
    // Match `Tendril::hash`, which hashes `as_byte_slice()`.
    value.as_bytes().hash(&mut state);
    let state = state.finish();
    (state >> 32) as u32 ^ state as u32
}

/// A thread-safe, hash-cached string atom wrapping `Arc<str>` with:
/// - [`precomputed_hash::PrecomputedHash`]
/// - [`cssparser::ToCss`]
///
/// Use [`SelectorTendril::from`] to create a new one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectorTendril(std::sync::Arc<str>, u32);

impl SelectorTendril {
    /// Returns the underlying string slice.
    #[inline(always)]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns the underlying UTF-8 byte slice.
    #[inline(always)]
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

impl From<&str> for SelectorTendril {
    #[inline(always)]
    fn from(value: &str) -> Self {
        Self(std::sync::Arc::from(value), hash_str(value))
    }
}

impl From<treedom::AtomicTendril> for SelectorTendril {
    #[inline(always)]
    fn from(value: treedom::AtomicTendril) -> Self {
        let hash = hash_str(&value);
        Self(std::sync::Arc::from(&*value), hash)
    }
}

impl AsRef<str> for SelectorTendril {
    #[inline(always)]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl cssparser::ToCss for SelectorTendril {
    #[inline(always)]
    fn to_css<W>(&self, dest: &mut W) -> std::fmt::Result
    where
        W: std::fmt::Write,
    {
        write!(dest, "{}", self.0)
    }
}

impl precomputed_hash::PrecomputedHash for SelectorTendril {
    #[inline(always)]
    fn precomputed_hash(&self) -> u32 {
        self.1
    }
}

/// A wrapper around [`html5ever::LocalName`] includes:
/// - [precomputed_hash::PrecomputedHash]
/// - [cssparser::ToCss]
/// - [std::borrow::Borrow<html5ever::LocalName>]
///
/// Use [`SelectorLocalName::from`] to create a new one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectorLocalName(html5ever::LocalName, u32);

impl SelectorLocalName {
    /// Returns the local name as a string slice.
    #[inline(always)]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns a reference to the wrapped [`html5ever::LocalName`].
    #[inline(always)]
    pub fn as_localname(&self) -> &html5ever::LocalName {
        &self.0
    }
}

impl From<&str> for SelectorLocalName {
    fn from(value: &str) -> Self {
        use precomputed_hash::PrecomputedHash;

        let value = html5ever::LocalName::from(value);
        // `html5ever::LocalName` is already implemented `precomputed_hash`
        // but it's not actually a *precomputed* hash. It calculates hash everytime.
        let hash = value.precomputed_hash();

        Self(value, hash)
    }
}

impl From<html5ever::LocalName> for SelectorLocalName {
    fn from(value: html5ever::LocalName) -> Self {
        use precomputed_hash::PrecomputedHash;

        let hash = value.precomputed_hash();
        Self(value, hash)
    }
}

impl cssparser::ToCss for SelectorLocalName {
    #[inline(always)]
    fn to_css<W>(&self, dest: &mut W) -> std::fmt::Result
    where
        W: std::fmt::Write,
    {
        write!(dest, "{}", self.0)
    }
}

impl precomputed_hash::PrecomputedHash for SelectorLocalName {
    #[inline(always)]
    fn precomputed_hash(&self) -> u32 {
        self.1
    }
}

impl std::borrow::Borrow<html5ever::LocalName> for SelectorLocalName {
    #[inline(always)]
    fn borrow(&self) -> &html5ever::LocalName {
        &self.0
    }
}

/// A wrapper around [`html5ever::Prefix`] includes:
/// - [cssparser::ToCss]
///
/// Use [`SelectorPrefix::from`] to create a new one.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SelectorPrefix(html5ever::Prefix);

impl SelectorPrefix {
    /// Returns the namespace prefix as a string slice.
    #[inline(always)]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns a reference to the wrapped [`html5ever::Prefix`].
    #[inline(always)]
    pub fn as_prefix(&self) -> &html5ever::Prefix {
        &self.0
    }
}

impl cssparser::ToCss for SelectorPrefix {
    #[inline(always)]
    fn to_css<W>(&self, dest: &mut W) -> std::fmt::Result
    where
        W: std::fmt::Write,
    {
        write!(dest, "{}", self.0)
    }
}

impl From<&str> for SelectorPrefix {
    #[inline(always)]
    fn from(value: &str) -> Self {
        Self(html5ever::Prefix::from(value))
    }
}

impl From<html5ever::Prefix> for SelectorPrefix {
    #[inline(always)]
    fn from(value: html5ever::Prefix) -> Self {
        Self(value)
    }
}

/// Placeholder non-tree-structural pseudo-class type (none are supported).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonTSPseudoClass;

impl cssparser::ToCss for NonTSPseudoClass {
    fn to_css<W>(&self, dest: &mut W) -> std::fmt::Result
    where
        W: std::fmt::Write,
    {
        dest.write_str("")
    }
}

impl selectors::parser::NonTSPseudoClass for NonTSPseudoClass {
    fn is_active_or_hover(&self) -> bool {
        false
    }

    fn is_user_action_state(&self) -> bool {
        false
    }
}

/// Placeholder pseudo-element type (none are supported).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PseudoElement;

impl selectors::parser::PseudoElement for PseudoElement {}

impl cssparser::ToCss for PseudoElement {
    fn to_css<W>(&self, dest: &mut W) -> std::fmt::Result
    where
        W: std::fmt::Write,
    {
        dest.write_str("")
    }
}

/// [`selectors::parser::SelectorImpl`] configuration for `markupever` DOM matching.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectorImpl;

impl selectors::parser::SelectorImpl for SelectorImpl {
    type ExtraMatchingData<'a> = ();
    type AttrValue = SelectorTendril;
    type BorrowedLocalName = html5ever::LocalName;
    type BorrowedNamespaceUrl = html5ever::Namespace;
    type Identifier = SelectorTendril;
    type LocalName = SelectorLocalName;
    type NamespacePrefix = SelectorPrefix;
    type NamespaceUrl = html5ever::Namespace;
    type NonTSPseudoClass = NonTSPseudoClass;
    type PseudoElement = PseudoElement;
}

#[cfg(test)]
mod tests {
    use precomputed_hash::PrecomputedHash;

    use super::*;

    #[test]
    fn hash_str_matches_selector_tendril() {
        for sample in ["", "id", "my-class", "café"] {
            assert_eq!(hash_str(sample), SelectorTendril::from(sample).precomputed_hash());
        }
    }
}
