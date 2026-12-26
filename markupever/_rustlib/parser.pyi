import typing

from . import dom as dom
from . import iterators as iterators
from . import matching as matching
from .dom import QualName, TreeDom

__all__ = ["HtmlOptions", "Parser", "XmlOptions", "dom", "iterators", "matching", "parse"]

_QuirksMode: typing.TypeAlias = typing.Literal["full", "limited", "off"]
_IntoQualName: typing.TypeAlias = QualName | str
_ParserOptions: typing.TypeAlias = typing.Literal["html", "xml"] | HtmlOptions | XmlOptions

@typing.final
class HtmlOptions:
    """Immutable configuration options for HTML5 parsing.

    Controls whether input is parsed as a full document or a fragment, how errors and
    quirks mode are handled, and optional parser behaviors such as BOM stripping,
    `<noscript>` parsing, and timing instrumentation.
    """

    def __new__(
        cls,
        full_document: bool | None = None,
        exact_errors: bool = False,
        discard_bom: bool = True,
        profile: bool = False,
        iframe_srcdoc: bool = False,
        drop_doctype: bool = False,
        quirks_mode: _QuirksMode = "off",
        fragment_context: _IntoQualName | None = None,
        scripting_enabled: bool = True,
    ) -> HtmlOptions:
        """Creates a new `HtmlOptions` configuration.

        Args:
            full_document: Parse input as a complete HTML document (including synthetic
                `<html>`, `<head>`, and `<body>` wrappers when absent). When `False`, input
                is parsed as a fragment whose parsed nodes become direct children of the
                document root. Defaults to `True`, or `False` when `fragment_context` is set.
                Passing `full_document=True` together with `fragment_context` raises `ValueError`.
            exact_errors: Report every parse error defined by the HTML5 spec, including ones
                that require extra bookkeeping. Slightly slower; useful for validators/linters.
            discard_bom: Strip a leading `U+FEFF` BYTE ORDER MARK if present at the start of
                the input stream so it does not appear as stray text or affect mode detection.
            profile: Record time spent in each tokenizer state and print a summary to stdout
                when parsing finishes. Intended for parser performance debugging.
            iframe_srcdoc: Parse the input as an `<iframe srcdoc="...">` document, where the
                HTML5 spec allows omitting a doctype without triggering quirks mode.
            drop_doctype: Omit any `<!DOCTYPE ...>` declaration node from the resulting DOM
                (quirks-mode detection still uses the doctype before discarding it).
            quirks_mode: Initial HTML tree-builder quirks mode (`"off"`, `"limited"`, or `"full"`).
                Mainly useful for fragment parsing, where no doctype is present to determine
                standards vs. quirks mode automatically.
            fragment_context: Context element used when parsing an HTML fragment, such as
                `"tbody"` or `QualName("svg", "svg")`. This lets the parser apply the right
                insertion rules and namespace (e.g., keeping `<tr>` inside `"tbody"` or using
                raw text inside `"script"`/`"textarea"`). Bare names without a namespace default
                to the HTML namespace. When `None` and `full_document=False`, defaults to `<body>`.
            scripting_enabled: Controls whether `<noscript>` is treated as having scripting
                enabled. When `True` (default, matching browsers with JS on), `<noscript>`
                contents are parsed as raw text; when `False`, they are parsed as real HTML
                elements (useful for scrapers that want DOM nodes inside `<noscript>`).

        Raises:
            ValueError: If `full_document=True` is combined with `fragment_context`,
                or if `quirks_mode` is not a valid option.
            TypeError: If an argument has an invalid type.
        """

    @property
    def full_document(self) -> bool:
        """Whether input is parsed as a complete document (`True`) or as a fragment (`False`)."""

    @property
    def exact_errors(self) -> bool:
        """Whether all spec-defined parse errors are reported at a slight performance cost."""

    @property
    def discard_bom(self) -> bool:
        """Whether a leading `U+FEFF` byte order mark is discarded at stream start."""

    @property
    def profile(self) -> bool:
        """Whether tokenizer state timings are recorded and printed on finish."""

    @property
    def iframe_srcdoc(self) -> bool:
        """Whether input is parsed as an `<iframe srcdoc>` document."""

    @property
    def drop_doctype(self) -> bool:
        """Whether `<!DOCTYPE ...>` nodes are dropped from the resulting DOM."""

    @property
    def quirks_mode(self) -> _QuirksMode:
        """Initial tree-builder quirks mode (`"off"`, `"limited"`, or `"full"`)."""

    @property
    def fragment_context(self) -> QualName | None:
        """Fragment context element name, or `None` for full documents or default `<body>` context."""

    @property
    def scripting_enabled(self) -> bool:
        """Whether `<noscript>` contents are parsed as raw text (`True`) or HTML elements (`False`)."""

    def __repr__(self) -> str:
        """Returns a developer-facing string representation."""

@typing.final
class XmlOptions:
    """Immutable configuration options for XML parsing."""

    def __new__(
        cls,
        exact_errors: bool = False,
        discard_bom: bool = True,
        profile: bool = False,
    ) -> XmlOptions:
        """Creates a new `XmlOptions` configuration.

        Args:
            exact_errors: Report every parse error detected by the XML tokenizer at a slight
                performance cost. Useful for diagnostics or validation.
            discard_bom: Strip a leading `U+FEFF` byte order mark at the beginning of the
                stream so it does not affect XML parsing or leak into output.
            profile: Record time spent in each tokenizer state and print a summary when
                parsing finishes. Intended for parser performance debugging.
        """

    @property
    def exact_errors(self) -> bool:
        """Whether all tokenizer parse errors are reported at a slight performance cost."""

    @property
    def discard_bom(self) -> bool:
        """Whether a leading `U+FEFF` byte order mark is discarded at stream start."""

    @property
    def profile(self) -> bool:
        """Whether tokenizer state timings are recorded and printed on finish."""

    def __repr__(self) -> str:
        """Returns a developer-facing string representation."""

@typing.final
class Parser:
    """Streaming HTML5/XML parser that builds a `TreeDom` incrementally.

    Accepts `str` and `bytes` chunks via `.process()` or `.write()`, releasing the GIL
    while tokenizing and building the DOM. Call `.finish()` and then `.into_dom()` to
    obtain the resulting `TreeDom`.

    A `Parser` instance must only be used from the thread that created it. For concurrent
    parsing across threads, create one `Parser` per thread or use `parse()`.
    """

    def __new__(
        cls,
        options: _ParserOptions = "html",
        *,
        capacity: int = 0,
    ) -> Parser:
        """Creates a new `Parser`.

        Args:
            options: Parsing configuration — an `HtmlOptions`, `XmlOptions`, `"html"`, or `"xml"`.
                Defaults to `"html"` (equivalent to `HtmlOptions()`).
            capacity: Minimum number of DOM node slots to pre-allocate in the internal arena.
                Use this when you roughly know the document size upfront to avoid arena
                reallocations while parsing large documents. Defaults to `0` (minimal initial size).

        Raises:
            ValueError: If `options` is an unrecognized string.
            TypeError: If `options` is not `HtmlOptions`, `XmlOptions`, or `str`.
            OverflowError: If `capacity` is negative.
        """

    def process(self, content: str | bytes) -> Parser:
        """Feeds a `str` or `bytes` chunk into the parser without holding the GIL.

        Returns `self` so calls can be chained (`parser.process(chunk).finish().into_dom()`).

        Raises:
            RuntimeError: If `finish()` has already been called.
            TypeError: If `content` is neither `str` nor `bytes`.
        """

    def write(self, content: str | bytes) -> int:
        """Writes a `str` or `bytes` chunk to the parser and returns characters or bytes written.

        Provided alongside `writable()` so `Parser` implements Python's writable IO interface.
        """

    def writable(self) -> bool:
        """Returns `True` while the parser can still accept input (`not self.is_finished`)."""

    def finish(self) -> Parser:
        """Finalizes parsing without holding the GIL and flushes pending incomplete UTF-8 bytes.

        Returns `self` so calls can be chained (`parser.finish().into_dom()`).

        Raises:
            RuntimeError: If `finish()` has already been called.
        """

    def into_dom(self) -> TreeDom:
        """Consumes the finished parser and returns the built `TreeDom`.

        After this call, `is_converted` is `True` and the parser can no longer be used.

        Raises:
            RuntimeError: If the parser has not been finished yet or was already converted.
        """

    def errors(self) -> list[str]:
        """Returns parse errors recorded during parsing.

        Raises:
            RuntimeError: If the parser has not been finished yet or was already converted.
        """

    @property
    def quirks_mode(self) -> _QuirksMode:
        """Determined quirks mode (`"off"`, `"limited"`, or `"full"`; always `"off"` for XML)."""

    @property
    def lineno(self) -> int:
        """Line count of the parsed content (always `1` for XML)."""

    @property
    def is_finished(self) -> bool:
        """Whether `finish()` has been called (also `True` after `into_dom()`)."""

    @property
    def is_converted(self) -> bool:
        """Whether the parser has been consumed by `into_dom()`."""

    def __repr__(self) -> str:
        """Returns a developer-facing string representation."""

def parse(
    content: str | bytes,
    options: _ParserOptions = "html",
    *,
    capacity: int = 0,
) -> TreeDom:
    """Parses HTML or XML `content` into a `TreeDom` without holding the GIL.

    Args:
        content: Complete markup input as `str` or `bytes`.
        options: Parsing configuration. Defaults to `"html"`.
        capacity: Minimum number of DOM node slots to pre-allocate in the internal arena.
            Use this when parsing large documents of known approximate size to reduce
            reallocations. Defaults to `0`.

    Raises:
        ValueError: If `options` is an unrecognized string.
        TypeError: If `content` is not `str`/`bytes` or `options` has an invalid type.
        OverflowError: If `capacity` is negative.
    """
