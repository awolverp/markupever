import typing

from typing_extensions import deprecated

from .iterators import Iterator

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
    """Base class for DOM nodes, providing tree navigation and serialization methods.

    Offers shared operations for traversing parent, sibling, and child relationships,
    inspecting owning DOM metadata, and serializing subtrees.
    """

    @property
    @deprecated("Use `treedom` property instead. This will be removed.")
    def tree(self) -> TreeDom:
        """Owning `TreeDom` instance for this node.

        Note:
            Deprecated. Use the `treedom` property instead.
            This will be removed.
        """

    @property
    def treedom(self) -> TreeDom:
        """Owning `TreeDom` instance for this node."""

    @property
    def parent(self) -> BaseNode | None:
        """Parent node, or `None` if this node has no parent."""

    @property
    def prev_sibling(self) -> BaseNode | None:
        """Previous sibling node, or `None` if this node is the first child."""

    @property
    def next_sibling(self) -> BaseNode | None:
        """Next sibling node, or `None` if this node is the last child."""

    @property
    def first_child(self) -> BaseNode | None:
        """First child node, or `None` if this node has no children."""

    @property
    def last_child(self) -> BaseNode | None:
        """Last child node, or `None` if this node has no children."""

    @property
    def has_children(self) -> bool:
        """Whether this node has at least one child node."""

    @property
    def has_siblings(self) -> bool:
        """Whether this node has at least one previous or next sibling."""

    def serialize_bytes(
        self,
        indent: int = ...,
        *,
        include_self: bool = ...,
        document_kind: _DocumentKind | None = ...,
    ) -> bytes:
        """Serializes this node and its subtree to UTF-8 bytes.

        Args:
            indent: Spaces per indentation level for pretty-printing (`0` disables
                pretty-printing).
            include_self: Whether to serialize this node itself (`True`) or only
                its children (`False`).
            document_kind: Output dialect (`"html"`, `"xml"`, or `"unknown"`).
                When `None`, defaults to the owning DOM's `document_kind`.

        Returns:
            Serialized markup encoded as UTF-8 `bytes`.

        Raises:
            ValueError: If `document_kind` is not a recognized dialect name.
            TypeError: If `document_kind` is neither a `str` nor `None`.
        """

    def serialize(
        self,
        indent: int = ...,
        *,
        include_self: bool = ...,
        document_kind: _DocumentKind | None = ...,
    ) -> str:
        """Serializes this node and its subtree to a string.

        Args:
            indent: Spaces per indentation level for pretty-printing (`0` disables
                pretty-printing).
            include_self: Whether to serialize this node itself (`True`) or only
                its children (`False`).
            document_kind: Output dialect (`"html"`, `"xml"`, or `"unknown"`).
                When `None`, defaults to the owning DOM's `document_kind`.

        Returns:
            Serialized markup string.

        Raises:
            ValueError: If `document_kind` is not a recognized dialect name.
            TypeError: If `document_kind` is neither a `str` nor `None`.
        """

    def __eq__(self, other: object) -> bool:
        """Returns whether this node equals `other` by owning DOM, node type, and value."""

    def __ne__(self, other: object) -> bool:
        """Returns whether this node differs from `other`."""

    def __repr__(self) -> str:
        """Returns a developer-facing string representation."""

@typing.final
class Document(BaseNode):
    """Root document node of an HTML or XML DOM tree."""

@typing.final
class Doctype(BaseNode):
    """Document type declaration node (for example, `<!DOCTYPE html>`).

    Appears at the top of an HTML document to control standards vs. quirks mode
    during parsing.
    """

@typing.final
class Comment(BaseNode):
    """Textual comment node within markup (`<!-- ... -->`)."""

@typing.final
class Text(BaseNode):
    """Character data (text) node within a document."""

@typing.final
class Element(BaseNode):
    """HTML, XML, SVG, or MathML element node."""

@typing.final
class ProcessingInstruction(BaseNode):
    """Processing instruction node (`<?target data?>`)."""

@typing.final
class TreeDom:
    """Arena-backed DOM tree for HTML and XML documents.

    Stores all nodes in a contiguous arena (`indextree`) with integer node
    identifiers for cache-friendly traversal and O(1) structural edits.
    """

    def __new__(
        cls,
        *,
        capacity: int = ...,
        namespaces: typing.Iterable[tuple[str, str]] = ...,
        document_kind: _DocumentKind = ...,
        quirks_mode: _QuirksMode = ...,
    ) -> TreeDom:
        """Creates an empty `TreeDom` initialized with a single `Document` root node.

        Args:
            capacity: Minimum node capacity to pre-allocate in the arena.
            namespaces: Initial `(prefix, namespace_uri)` bindings to register.
            document_kind: Document dialect (`"html"`, `"xml"`, or `"unknown"`).
            quirks_mode: HTML quirks mode (`"full"`, `"limited"`, or `"off"`).

        Returns:
            Newly allocated `TreeDom` instance.

        Raises:
            ValueError: If `document_kind` or `quirks_mode` is not a valid option.
            TypeError: If an enum option is not a `str`.
        """

    def namespaces(self) -> list[tuple[str, str]]:
        """Returns all active namespace prefix-to-URI bindings in the DOM.

        Returns:
            List of `(prefix, namespace_uri)` pairs registered on this DOM.
        """

    @property
    def root(self) -> Document:
        """Root `Document` node of this DOM tree."""

    @deprecated("Use `self.root.serialize_bytes()` directly instead. This will be removed.")
    def serialize_bytes(
        self,
        indent: int = ...,
        *,
        include_self: bool = ...,
        document_kind: _DocumentKind | None = ...,
    ) -> bytes:
        """Serializes the root node and its subtree to UTF-8 bytes.

        Args:
            indent: Spaces per indentation level for pretty-printing (`0` disables
                pretty-printing).
            include_self: Whether to include the root node itself (`True`) or
                only its children (`False`).
            document_kind: Output dialect (`"html"`, `"xml"`, or `"unknown"`).
                When `None`, defaults to this DOM's `document_kind`.

        Returns:
            Serialized markup encoded as UTF-8 `bytes`.

        Raises:
            ValueError: If `document_kind` is not a recognized dialect name.
            TypeError: If `document_kind` is neither a `str` nor `None`.

        Note:
            Deprecated. Use `self.root.serialize_bytes()` directly instead.
            This will be removed.
        """

    @deprecated("Use `self.root.serialize()` directly instead. This will be removed.")
    def serialize(
        self,
        indent: int = ...,
        *,
        include_self: bool = ...,
        document_kind: _DocumentKind | None = ...,
    ) -> str:
        """Serializes the root node and its subtree to a string.

        Args:
            indent: Spaces per indentation level for pretty-printing (`0` disables
                pretty-printing).
            include_self: Whether to include the root node itself (`True`) or
                only its children (`False`).
            document_kind: Output dialect (`"html"`, `"xml"`, or `"unknown"`).
                When `None`, defaults to this DOM's `document_kind`.

        Returns:
            Serialized markup string.

        Raises:
            ValueError: If `document_kind` is not a recognized dialect name.
            TypeError: If `document_kind` is neither a `str` nor `None`.

        Note:
            Deprecated. Use `self.root.serialize()` directly instead.
            This will be removed.
        """

    def live_count(self) -> int:
        """Returns the number of live (non-removed) nodes in the arena.

        For the total slot count (including removed nodes), use `len(self)`.
        """

    def __len__(self) -> int:
        """Returns the number of slots in the arena, including removed nodes.

        Removed nodes are still counted because they remain in the internal storage.
        Use `live_count()` to count only live nodes.
        """

    def __iter__(self) -> Iterator:
        """Returns an iterator over all live nodes in arena storage order, including orphans.

        Returns:
            An `Iterator` yielding each live node as its concrete `BaseNode` subclass.
        """

    def __eq__(self, other: object) -> bool:
        """Returns whether this `TreeDom` equals `other` in arena contents and metadata."""

    def __ne__(self, other: object) -> bool:
        """Returns whether this `TreeDom` differs from `other`."""

    def __str__(self) -> str:
        """Returns a formatted, tree-indented serialization of the document."""

    def __repr__(self) -> str:
        """Returns a developer-facing string representation."""
