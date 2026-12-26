//! Helpers for building Python `__repr__` strings directly into a single buffer
//! without allocating intermediate argument lists.
#![allow(dead_code)]

use std::borrow::Cow;
use std::fmt;
use std::fmt::Write;

/// A value that can be written directly into a [`ReprFormatter`] buffer.
///
/// Values that return `true` from [`WriteRepr::omit`] write nothing and do not
/// emit a comma separator. For example, [`Option::None`], [`IfTrue(false)`],
/// and [`IfFalse(true)`] are omitted.
pub trait WriteRepr {
    /// Returns `true` if this value should be skipped along with its separator
    /// (and any associated keyword or dictionary key).
    fn omit(&self) -> bool {
        false
    }

    /// Appends the Python representation of `self` to `buf`.
    fn write_repr(self, buf: &mut String);
}

macro_rules! impl_debug_write_repr {
    ($($ty:ty),+ $(,)?) => {
        $(
            impl WriteRepr for $ty {
                fn write_repr(self, buf: &mut String) {
                    let _ = write!(buf, "{self:?}");
                }
            }
        )+
    };
}

impl_debug_write_repr!(&str, String, Cow<'_, str>, char);

impl WriteRepr for bool {
    fn write_repr(self, buf: &mut String) {
        buf.push_str(if self { "True" } else { "False" });
    }
}

impl WriteRepr for usize {
    fn write_repr(self, buf: &mut String) {
        let _ = write!(buf, "{self}");
    }
}

/// Pre-formatted text inserted verbatim with no quoting or escaping.
pub struct Raw<'a>(pub &'a str);

impl WriteRepr for Raw<'_> {
    fn write_repr(self, buf: &mut String) {
        buf.push_str(self.0);
    }
}

/// Renders Python `True` when the inner flag is `true`, and is omitted otherwise.
pub struct IfTrue(pub bool);

impl WriteRepr for IfTrue {
    fn omit(&self) -> bool {
        !self.0
    }

    fn write_repr(self, buf: &mut String) {
        buf.push_str("True");
    }
}

/// Renders Python `False` when the inner flag is `false`, and is omitted otherwise.
pub struct IfFalse(pub bool);

impl WriteRepr for IfFalse {
    fn omit(&self) -> bool {
        self.0
    }

    fn write_repr(self, buf: &mut String) {
        buf.push_str("False");
    }
}

impl WriteRepr for ReprFormatter {
    fn write_repr(mut self, buf: &mut String) {
        self.close();
        buf.push_str(&self.buf);
    }
}

impl<T: WriteRepr> WriteRepr for Option<T> {
    fn omit(&self) -> bool {
        self.as_ref().is_none_or(WriteRepr::omit)
    }

    fn write_repr(self, buf: &mut String) {
        if let Some(value) = self {
            value.write_repr(buf);
        }
    }
}

/// Internal adapter that formats any [`fmt::Debug`] value via [`WriteRepr`].
struct DebugRepr<'a, T: fmt::Debug>(&'a T);

impl<T: fmt::Debug> WriteRepr for DebugRepr<'_, T> {
    fn write_repr(self, buf: &mut String) {
        let _ = write!(buf, "{:?}", self.0);
    }
}

/// Incremental builder for Python `__repr__` strings such as `Name(...)` or `[...]`.
///
/// Arguments are written in place into a single [`String`] buffer. Nested
/// bracketed groups (`[...]`, `(...)`, `{...}`) are opened as a [`ReprGroup`]
/// borrowing this buffer; dropping or closing the group writes its closing
/// delimiter automatically.
pub struct ReprFormatter {
    buf: String,
    close_token: char,
    is_separated: bool,
    is_closed: bool,
}

impl ReprFormatter {
    /// Starts a call-style representation: `name(...)`.
    pub fn new_call(name: &str) -> Self {
        let mut buf = String::with_capacity(name.len() + 32);
        buf.push_str(name);
        buf.push('(');

        Self { buf, close_token: ')', is_separated: false, is_closed: false }
    }

    /// Starts a list-style representation: `[...]`.
    #[inline]
    pub fn new_list() -> Self {
        Self { buf: String::from("["), close_token: ']', is_separated: false, is_closed: false }
    }

    /// Writes a positional argument, or does nothing if `value` is omitted.
    pub fn positional(&mut self, value: impl WriteRepr) -> &mut Self {
        if !value.omit() {
            self.separate();
            value.write_repr(&mut self.buf);
        }
        self
    }

    /// Writes a positional argument formatted with [`fmt::Debug`].
    pub fn positional_debug(&mut self, value: &impl fmt::Debug) -> &mut Self {
        self.positional(DebugRepr(value))
    }

    /// Writes a positional argument as raw, unescaped text.
    pub fn positional_raw(&mut self, value: &str) -> &mut Self {
        self.positional(Raw(value))
    }

    /// Opens a positional `[...]` list group.
    pub fn positional_list(&mut self) -> ReprGroup<'_> {
        self.open_group(None, '[', ']')
    }

    /// Opens a positional `(...)` tuple group.
    pub fn positional_tuple(&mut self) -> ReprGroup<'_> {
        self.open_group(None, '(', ')')
    }

    /// Opens a positional `{...}` dict group.
    pub fn positional_dict(&mut self) -> ReprGroup<'_> {
        self.open_group(None, '{', '}')
    }

    /// Writes a `key: value` dictionary entry, skipping it if either `key` or
    /// `value` is omitted.
    pub fn entry(&mut self, key: impl WriteRepr, value: impl WriteRepr) -> &mut Self {
        if !key.omit() && !value.omit() {
            self.separate();
            key.write_repr(&mut self.buf);
            self.buf.push_str(": ");
            value.write_repr(&mut self.buf);
        }
        self
    }

    /// Writes a `key=value` keyword argument, or does nothing if `value` is omitted.
    pub fn keyword(&mut self, key: &str, value: impl WriteRepr) -> &mut Self {
        if !value.omit() {
            self.separate();
            self.push_key(key);
            value.write_repr(&mut self.buf);
        }
        self
    }

    /// Writes a `key=value` keyword argument formatted with [`fmt::Debug`].
    pub fn keyword_debug(&mut self, key: &str, value: &impl fmt::Debug) -> &mut Self {
        self.keyword(key, DebugRepr(value))
    }

    /// Writes a `key=value` keyword argument as raw, unescaped text.
    pub fn keyword_raw(&mut self, key: &str, value: &str) -> &mut Self {
        self.keyword(key, Raw(value))
    }

    /// Writes `key=True` only when `value` is `true`.
    pub fn keyword_true(&mut self, key: &str, value: bool) -> &mut Self {
        self.keyword(key, IfTrue(value))
    }

    /// Writes `key=False` only when `value` is `false`.
    pub fn keyword_false(&mut self, key: &str, value: bool) -> &mut Self {
        self.keyword(key, IfFalse(value))
    }

    /// Opens a `key=[...]` keyword list group.
    pub fn keyword_list(&mut self, key: &str) -> ReprGroup<'_> {
        self.open_group(Some(key), '[', ']')
    }

    /// Opens a `key=(...)` keyword tuple group.
    pub fn keyword_tuple(&mut self, key: &str) -> ReprGroup<'_> {
        self.open_group(Some(key), '(', ')')
    }

    /// Opens a `key={...}` keyword dict group.
    pub fn keyword_dict(&mut self, key: &str) -> ReprGroup<'_> {
        self.open_group(Some(key), '{', '}')
    }

    /// Writes the closing delimiter if still open. Subsequent calls are no-ops.
    pub fn close(&mut self) -> &mut Self {
        if !self.is_closed {
            self.buf.push(self.close_token);
            self.is_closed = true;
        }
        self
    }

    /// Closes the formatter if needed and appends `suffix` after the delimiter.
    pub fn append_suffix(&mut self, suffix: &str) -> &mut Self {
        self.close();
        self.buf.push_str(suffix);
        self
    }

    /// Closes the current call/list, appends `.method(`, and reopens for chained
    /// method arguments.
    pub fn append_call(&mut self, method: &str) -> &mut Self {
        self.close();
        self.buf.push('.');
        self.buf.push_str(method);
        self.buf.push('(');
        self.close_token = ')';
        self.is_closed = false;
        self.is_separated = false;
        self
    }

    /// Returns the formatted buffer contents as a string slice.
    pub fn as_str(&self) -> &str {
        &self.buf
    }

    /// Closes the formatter if needed and returns the underlying [`String`].
    pub fn into_string(mut self) -> String {
        self.close();
        self.buf
    }

    #[inline]
    fn separate(&mut self) {
        debug_assert!(!self.is_closed);

        if self.is_separated {
            self.buf.push_str(", ");
        } else {
            self.is_separated = true;
        }
    }

    #[inline]
    fn push_key(&mut self, key: &str) {
        self.buf.push_str(key);
        self.buf.push('=');
    }

    fn open_group(&mut self, key: Option<&str>, open: char, close: char) -> ReprGroup<'_> {
        self.separate();
        if let Some(key) = key {
            self.push_key(key);
        }
        self.buf.push(open);
        self.is_separated = false;

        ReprGroup { fmt: self, close_token: close }
    }
}

/// A nested `[...]`, `(...)`, or `{...}` group opened inside a [`ReprFormatter`].
///
/// Elements are written directly into the parent formatter's buffer. Dropping
/// the group (or calling [`ReprGroup::close`]) writes its closing delimiter and
/// marks the parent as separated so any following sibling receives a comma.
pub struct ReprGroup<'a> {
    fmt: &'a mut ReprFormatter,
    close_token: char,
}

macro_rules! forward_chain {
    ($(
        $(#[$meta:meta])*
        $name:ident($($arg:ident: $ty:ty),*)
    );* $(;)?) => {
        $(
            $(#[$meta])*
            pub fn $name(&mut self, $($arg: $ty),*) -> &mut Self {
                self.fmt.$name($($arg),*);
                self
            }
        )*
    };
}

macro_rules! forward_group {
    ($(
        $(#[$meta:meta])*
        $name:ident($($arg:ident: $ty:ty),*)
    );* $(;)?) => {
        $(
            $(#[$meta])*
            pub fn $name(&mut self, $($arg: $ty),*) -> ReprGroup<'_> {
                self.fmt.$name($($arg),*)
            }
        )*
    };
}

impl ReprGroup<'_> {
    forward_chain! {
        /// Writes a positional element into this group.
        positional(value: impl WriteRepr);
        /// Writes a [`fmt::Debug`]-formatted positional element into this group.
        positional_debug(value: &impl fmt::Debug);
        /// Writes a raw, unescaped positional element into this group.
        positional_raw(value: &str);
        /// Writes a `key: value` dictionary entry into this group.
        entry(key: impl WriteRepr, value: impl WriteRepr);
        /// Writes a `key=value` keyword element into this group.
        keyword(key: &str, value: impl WriteRepr);
        /// Writes a [`fmt::Debug`]-formatted `key=value` element into this group.
        keyword_debug(key: &str, value: &impl fmt::Debug);
        /// Writes a raw, unescaped `key=value` element into this group.
        keyword_raw(key: &str, value: &str);
        /// Writes `key=True` only when `value` is `true`.
        keyword_true(key: &str, value: bool);
        /// Writes `key=False` only when `value` is `false`.
        keyword_false(key: &str, value: bool);
    }

    forward_group! {
        /// Opens a nested positional `[...]` list group.
        positional_list();
        /// Opens a nested positional `(...)` tuple group.
        positional_tuple();
        /// Opens a nested positional `{...}` dict group.
        positional_dict();
        /// Opens a nested `key=[...]` keyword list group.
        keyword_list(key: &str);
        /// Opens a nested `key=(...)` keyword tuple group.
        keyword_tuple(key: &str);
        /// Opens a nested `key={...}` keyword dict group.
        keyword_dict(key: &str);
    }

    /// Consumes the group and writes its closing delimiter immediately.
    #[inline]
    pub fn close(self) {}
}

impl Drop for ReprGroup<'_> {
    fn drop(&mut self) {
        self.fmt.buf.push(self.close_token);
        self.fmt.is_separated = true;
    }
}
