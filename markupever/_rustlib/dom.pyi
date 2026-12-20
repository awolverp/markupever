import typing

__all__ = [
    "BaseNode",
    "Comment",
    "Doctype",
    "Document",
    "Element",
    "ProcessingInstruction",
    "Text",
    "TreeDom",
]

_DocumentKind: typing.TypeAlias = typing.Literal["unknown", "html", "xml"]
_QuirksMode: typing.TypeAlias = typing.Literal["full", "limited", "off"]

class BaseNode:
    """Base class for DOM nodes, providing core tree navigation, manipulation, and serialization methods.

    This class serves as the fundamental building block for DOM node interactions, offering methods to:
    - Navigate the document tree (parent, siblings, children)
    - Attach and detach nodes
    - Select nodes using CSS selectors
    - Extract text content
    - Serialize nodes to string or bytes
    """

@typing.final
class Document(BaseNode):
    """The root node of an HTML or XML document tree."""

@typing.final
class Doctype(BaseNode):
    """A document type declaration (e.g., `<!DOCTYPE html>`).

    Appears as the preamble at the top of an HTML document to prevent browsers
    from entering "quirks mode" and ensure standards-compliant rendering.
    """

@typing.final
class Comment(BaseNode):
    """A textual comment node within markup (`<!-- ... -->`).

    Comments are not visually rendered, though they remain accessible in the DOM
    and source view. In XML contexts (such as SVG or MathML), the character
    sequence `--` is not permitted inside a comment.
    """

@typing.final
class Text(BaseNode):
    """A character data (text) node within a document."""

@typing.final
class Element(BaseNode):
    """An HTML, XML, SVG, or MathML element node."""

@typing.final
class ProcessingInstruction(BaseNode):
    """A processing instruction node (`<?target data?>`).

    Embeds an application-specific instruction that is ignored by applications
    that do not recognize the target.
    """

@typing.final
class TreeDom:
    """A tree structure specialized for HTML and XML documents, utilizing Rust's `Vec` type as its backend.

    For more information about how `TreeDom` manages nodes and memory usage, read about
    `indextree` crate in Rust:

    > It's a tree implemented as a table of rows with integer foreign keys (parent, first child,
    next sibling), wrapped in a safe API, so you get O(1) structural edits and cache-friendly storage
    without pointer ownership problems.
    """

    def __new__(
        cls,
        *,
        capacity: int = ...,
        namespaces: typing.Iterable[tuple[str, str]] = ...,
        document_kind: _DocumentKind = ...,
        quirks_mode: _QuirksMode = ...,
    ) -> TreeDom:
        """Allocates and creates a new `TreeDom` instance."""

    def namespaces(self) -> list[tuple[str, str]]:
        """
        Returns a `list[tuple[str, str]]` of namespace prefixes and their
        corresponding namespace URIs defined in the DOM.
        """

    def root(self) -> Document:
        """Returns the root node. Always is `Document` node."""

    def serialize_bytes(
        self,
        indent: int = ...,
        *,
        include_self: bool = ...,
        document_kind: _DocumentKind | None = ...,
    ) -> bytes:
        """Serialize the root node and its subtree to bytes."""

    def serialize(
        self,
        indent: int = ...,
        *,
        include_self: bool = ...,
        document_kind: _DocumentKind | None = ...,
    ) -> str:
        """Serialize the root node and its subtree to string."""

    def __repr__(self) -> str: ...
