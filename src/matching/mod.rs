//! CSS selector parsing and matching integration over [`crate::treedom::TreeDom`].

pub mod selector;

mod element;
pub use element::ElementRef;
pub use element::create_opaque_element;
pub use element::foreign_scope;
pub use selectors::OpaqueElement;
pub use selectors::context::SelectorCaches;

#[cfg(test)]
mod tests;

use crate::treedom;

/// Wrapper around [`selectors::parser::SelectorParseErrorKind`] implementing [`std::fmt::Display`].
#[derive(Debug, Clone, PartialEq)]
pub struct SelectorParseError(pub selectors::parser::SelectorParseErrorKind);

impl From<selectors::parser::SelectorParseErrorKind> for SelectorParseError {
    #[inline(always)]
    fn from(value: selectors::parser::SelectorParseErrorKind) -> Self {
        Self(value)
    }
}

impl std::fmt::Display for SelectorParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

/// [`selectors::parser::Parser`] adapter backed by an optional [`treedom::NamespaceMap`].
#[derive(Debug, Clone, PartialEq, Eq)]
struct Parser<'i>(Option<&'i treedom::NamespaceMap>);

impl<'i> selectors::parser::Parser<'i> for Parser<'i> {
    type Impl = selector::SelectorImpl;
    type Error = SelectorParseError;

    #[inline(always)]
    fn parse_is_and_where(&self) -> bool {
        true
    }

    #[inline(always)]
    fn is_is_alias(&self, name: &str) -> bool {
        name.eq_ignore_ascii_case("-webkit-any") || name.eq_ignore_ascii_case("-moz-any")
    }

    #[inline(always)]
    fn parse_has(&self) -> bool {
        true
    }

    #[inline(always)]
    fn parse_nth_child_of(&self) -> bool {
        true
    }

    #[inline(always)]
    fn allow_forgiving_selectors(&self) -> bool {
        true
    }

    fn namespace_for_prefix(
        &self,
        prefix: &<Self::Impl as selectors::SelectorImpl>::NamespacePrefix,
    ) -> Option<<Self::Impl as selectors::SelectorImpl>::NamespaceUrl> {
        if let Some(mut uris) = self.0.and_then(|map| map.get(prefix.as_prefix()))
            && let Some(first) = uris.next()
        {
            return match uris.next() {
                None => Some(first.clone()),
                Some(second) => {
                    Some(element::namespace_sentinel([first, second].into_iter().chain(uris)))
                }
            };
        }

        match prefix.as_str() {
            "xml" => Some(html5ever::namespace_url!("http://www.w3.org/XML/1998/namespace")),
            "xmlns" => Some(html5ever::namespace_url!("http://www.w3.org/2000/xmlns/")),
            "xlink" => Some(html5ever::namespace_url!("http://www.w3.org/1999/xlink")),
            "svg" => Some(html5ever::namespace_url!("http://www.w3.org/2000/svg")),
            "mathml" => Some(html5ever::namespace_url!("http://www.w3.org/1998/Math/MathML")),
            _ => None,
        }
    }
}

/// Compiled CSS selector list paired with a document quirks mode.
///
/// Stateless and [`Send`] + [`Sync`] across threads (with [`SelectorCaches`] and
/// `scope_element` passed per call).
#[derive(Debug, Clone)]
pub struct ExpressionGroup {
    /// Parsed selector list compiled from the CSS selector expression.
    selectors: selectors::SelectorList<selector::SelectorImpl>,
    /// Quirks mode used for ASCII case-sensitivity rules during matching.
    quirks: selectors::matching::QuirksMode,
}

impl ExpressionGroup {
    /// Parses `content` as a CSS selector list using optional `namespaces` for prefix resolution
    /// and configures matching with `quirks`.
    pub fn new(
        content: &str,
        namespaces: Option<&treedom::NamespaceMap>,
        quirks: html5ever::interface::QuirksMode,
    ) -> Result<Self, cssparser::ParseError<SelectorParseError>> {
        let mut parser = cssparser::Parser::new(content);
        let selectors = selectors::SelectorList::parse(
            &Parser(namespaces),
            &mut parser,
            selectors::parser::ParseRelative::No,
        )?;

        let quirks = match quirks {
            html5ever::interface::QuirksMode::Quirks => selectors::matching::QuirksMode::Quirks,
            html5ever::interface::QuirksMode::LimitedQuirks => {
                selectors::matching::QuirksMode::LimitedQuirks
            }
            html5ever::interface::QuirksMode::NoQuirks => selectors::matching::QuirksMode::NoQuirks,
        };

        Ok(Self { selectors, quirks })
    }

    /// Returns `true` if any selector in this group contains `:scope` (including inside `:is()`,
    /// `:where()`, `:not()`, `:has()`, or `:nth-child(... of ...)`).
    #[inline]
    pub fn has_scope(&self) -> bool {
        self.selectors.slice().iter().any(|s| s.has_scope_selector())
    }

    /// Returns `true` if `node` matches any selector in this group under `scope_element`,
    /// reusing `caches` across elements.
    #[inline]
    pub fn matches(
        &self,
        node: ElementRef<'_>,
        scope_element: Option<OpaqueElement>,
        caches: &mut SelectorCaches,
    ) -> bool {
        let mut ctx = selectors::matching::MatchingContext::new(
            selectors::matching::MatchingMode::Normal,
            None,
            caches,
            self.quirks,
            selectors::matching::NeedsSelectorFlags::No,
            selectors::matching::MatchingForInvalidation::No,
        );

        ctx.scope_element = scope_element;
        selectors::matching::matches_selector_list(&self.selectors, node, &mut ctx)
    }

    /// Returns `true` if `node` matches this group under `scope_element`, **and** fails to match
    /// under [`foreign_scope()`].
    ///
    /// Skips evaluation completely when [`ExpressionGroup::has_scope`] is `false`. Reuses `caches`
    /// for the `scope_element` pass and isolates the [`foreign_scope()`] pass in a fresh cache so
    /// scope-dependent `:has()` / `:nth-child(... of ...)` entries cannot alias.
    #[inline]
    pub fn matches_only_as_scope(
        &self,
        node: ElementRef<'_>,
        scope_element: OpaqueElement,
        caches: &mut SelectorCaches,
    ) -> bool {
        if !self.has_scope() || !self.matches(node, Some(scope_element), caches) {
            return false;
        }

        !self.matches(node, Some(foreign_scope()), &mut Default::default())
    }
}
