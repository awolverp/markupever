//! Reference-counted XML/HTML prefix-to-namespace mapping.

use std::num::NonZeroUsize;

/// Per-prefix namespace bindings ordered by first insertion, with refcounts.
///
/// Almost every prefix binds to a single URI, so inline capacity 1 avoids
/// heap allocation in the common case while keeping first-seen order for `get`.
type PrefixBindings = smallvec::SmallVec<[(html5ever::Namespace, NonZeroUsize); 1]>;

/// Active `prefix -> namespace` bindings for a DOM tree, with reference counts.
/// Use [`NamespaceMap::default()`] to create a new one.
///
/// One prefix can be bound to multiple namespaces; insertion order is preserved
/// so [`NamespaceMap::get`] yields bindings in first-seen order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct NamespaceMap(std::collections::HashMap<html5ever::Prefix, PrefixBindings>);

impl NamespaceMap {
    /// Returns `true` if the map contains no prefix bindings.
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Returns `true` if the map contains at least one active binding for `prefix`.
    #[inline(always)]
    pub fn contains(&self, prefix: &html5ever::Prefix) -> bool {
        self.0.contains_key(prefix)
    }

    /// Returns an iterator over all active namespaces currently bound to `prefix`,
    /// in first-insertion order without allocating.
    #[inline(always)]
    pub fn get(
        &self,
        prefix: &html5ever::Prefix,
    ) -> Option<impl Iterator<Item = &html5ever::Namespace>> {
        self.0.get(prefix).map(|x| x.iter().map(|x| &x.0))
    }

    /// Records one more usage of the `(prefix, namespace)` binding,
    /// incrementing its reference count (saturating on overflow) or appending it.
    pub fn insert(&mut self, prefix: &html5ever::Prefix, namespace: &html5ever::Namespace) {
        if let Some(namespaces) = self.0.get_mut(prefix) {
            // Increase the frequency counter if the `namespace` exists,
            // push it otherwise.
            if let Some((_, count)) = namespaces.iter_mut().find(|(ns, _)| ns == namespace) {
                *count = count.saturating_add(1);
            } else {
                // SAFETY: `1` is non-zero.
                let freq_count = unsafe { NonZeroUsize::new_unchecked(1) };
                namespaces.push((namespace.clone(), freq_count));
            }
        } else {
            // SAFETY: `1` is non-zero.
            let freq_count = unsafe { NonZeroUsize::new_unchecked(1) };
            self.0.insert(prefix.clone(), smallvec::smallvec![(namespace.clone(), freq_count)]);
        }
    }

    /// Decrements the reference count for `(prefix, namespace)`, removing the
    /// binding when the count reaches zero and pruning empty prefix entries.
    ///
    /// Does nothing if either `prefix` or `namespace` is not currently bound.
    pub fn remove_binding(&mut self, prefix: &html5ever::Prefix, namespace: &html5ever::Namespace) {
        let Some(uris) = self.0.get_mut(prefix) else {
            // `prefix` doesn't exist
            return;
        };

        let Some(idx) = uris.iter().position(|(ns, _)| ns == namespace) else {
            // `namespace` doesn't exist
            return;
        };

        if uris[idx].1.get() == 1 {
            // Keep `remove` (not `swap_remove`) so `first()` preserves insertion order.
            uris.remove(idx);

            // Remove the `prefix` from `HashMap` if `uris` became empty
            if uris.is_empty() {
                self.0.remove(prefix);
            }
            return;
        }

        // SAFETY: `uris[idx].1.get() > 1`, so `get() - 1` is at least `1`.
        uris[idx].1 = unsafe { NonZeroUsize::new_unchecked(uris[idx].1.get() - 1) };
    }

    pub fn prefix_namespace_pairs<'a>(
        &'a self,
    ) -> impl Iterator<Item = (html5ever::Prefix, html5ever::Namespace)> + 'a {
        self.0.iter().flat_map(|(prefix, namespaces)| {
            namespaces.iter().map(move |(ns, _)| (prefix.clone(), ns.clone()))
        })
    }
}
