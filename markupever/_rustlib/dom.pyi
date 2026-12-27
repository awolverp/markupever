import typing

from typing_extensions import deprecated

from .iterators import (
    Ancestors,
    Children,
    Descendants,
    FirstChildren,
    Iterator,
    LastChildren,
    NextSiblings,
    PrevSiblings,
    Strings,
    Traverse,
)
from .matching import Select

__all__ = [
    "BaseNode",
    "Comment",
    "Doctype",
    "Document",
    "Element",
    "ElementAttrs",
    "ProcessingInstruction",
    "Text",
    "TreeDom",
]

_DocumentKind: typing.TypeAlias = typing.Literal["unknown", "html", "xml"]
_QuirksMode: typing.TypeAlias = typing.Literal["full", "limited", "off"]

_IntoQualName: typing.TypeAlias = QualName | str
_IntoElementAttrs: typing.TypeAlias = (
    ElementAttrs
    | list[tuple[_IntoQualName, str] | list[str]]
    | tuple[tuple[_IntoQualName, str] | list[str], ...]
    | set[tuple[_IntoQualName, str] | list[str]]
    | dict[_IntoQualName, str]
)
_T = typing.TypeVar("_T")

@typing.final
class QualName:
    """
    A fully qualified name (with a namespace), used to depict names of tags and attributes.

    Namespaces can be used to differentiate between similar XML fragments. For example:

    ```text
    // HTML
    <table>
      <tr>
        <td>Apples</td>
        <td>Bananas</td>
      </tr>
    </table>

    // Furniture XML
    <table>
      <name>African Coffee Table</name>
      <width>80</width>
      <length>120</length>
    </table>
    ```

    Without XML namespaces, we can't use those two fragments in the same document
    at the same time. However if we declare a namespace we could instead say:

    ```text
    // Furniture XML
    <furn:table xmlns:furn="https://furniture.rs">
      <furn:name>African Coffee Table</furn:name>
      <furn:width>80</furn:width>
      <furn:length>120</furn:length>
    </furn:table>
    ```

    and bind the prefix `furn` to a different namespace.

    For this reason we parse names that contain a colon in the following way:

    ```text
    <furn:table>
       |    |
       |    +- local name
       |
     prefix (when resolved gives namespace_url `https://furniture.rs`)
    ```
    """

    def __new__(
        cls,
        local: str,
        ns: str | typing.Literal["html", "xml", "xhtml", "xmlns", "xlink", "svg", "mathml", "*", ""] = "",
        prefix: str | None = None,
    ) -> QualName:
        """
        Creates a new `QualName`.

        Args:
            local: The local name.
            ns: The namespace after resolution.
            prefix: The prefix of qualified.
        """

    @property
    def local(self) -> str:
        """The local name (e.g. `table` in `<furn:table>`)."""

    @property
    def ns(self) -> str:
        """The namespace after resolution (e.g. `https://furniture.rs` in `QualName` example)."""

    @property
    def prefix(self) -> str | None:
        """The prefix of qualified (e.g. `furn` in `<furn:table>`).
        Optional (since some namespaces can be empty or inferred),
        and only useful for namespace resolution (since different prefix can still resolve to same namespace)
        """

    @deprecated("Use `QualName.copy_with` method instead. This will be removed.")
    def copy(self) -> QualName:
        """
        Copies the QualName (zero-allocation).

        Note:
            Deprecated. This will be removed. Use `QualName.copy_with` method instead.
        """

    def copy_with(
        self,
        *,
        local: str = ...,
        ns: str | typing.Literal["html", "xml", "xhtml", "xmlns", "xlink", "svg", "mathml", "*", ""] = ...,
        prefix: str | None = ...,
    ) -> QualName:
        """
        Copies the QualName with the new parameters.
        """

    def __eq__(self, other: object) -> bool: ...
    def __ne__(self, other: object) -> bool: ...
    def __gt__(self, other: _IntoQualName) -> bool: ...
    def __ge__(self, other: _IntoQualName) -> bool: ...
    def __lt__(self, other: _IntoQualName) -> bool: ...
    def __le__(self, other: _IntoQualName) -> bool: ...
    def __hash__(self) -> int: ...
    def __repr__(self) -> str:
        """Returns a developer-facing string representation."""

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

    def children(self) -> Children:
        """Returns an iterator over the direct children of this node, excluding `self`."""

    def ancestors(self) -> Ancestors:
        """Returns an iterator over the ancestors (parents) of this node, excluding `self`."""

    def prev_siblings(self) -> PrevSiblings:
        """Returns an iterator over the preceding siblings of this node, excluding `self`."""

    def next_siblings(self) -> NextSiblings:
        """Returns an iterator over the following siblings of this node, excluding `self`."""

    def first_children(self) -> FirstChildren:
        """Returns an iterator stepping down each `first_child`, excluding `self`."""

    def last_children(self) -> LastChildren:
        """Returns an iterator stepping down each `last_child`, excluding `self`."""

    def traverse(self) -> Traverse:
        """Returns a depth-first open/close edge iterator over this node's subtree, including `self`."""

    def descendants(self) -> Descendants:
        """Returns a pre-order iterator over this node and all of its descendants, including `self`."""

    def strings(
        self,
        strip: bool = False,
        *,
        include_self: bool = True,
        include_comments: bool = False,
    ) -> Strings:
        """Returns an iterator over text node contents in this node's subtree.

        Args:
            strip: Whether to strip Python whitespace from each chunk and skip empty chunks.
            include_self: Whether to include `self` when it is a `Text` (or `Comment`) node.
            include_comments: Whether to include `Comment` node contents alongside `Text` nodes.
        """

    def text(
        self,
        separator: str = "",
        strip: bool = False,
        *,
        include_self: bool = True,
        include_comments: bool = False,
    ) -> str:
        """Concatenates text node contents from this node's subtree into a single string.

        Args:
            separator: String inserted between consecutive extracted chunks.
            strip: Whether to strip Python whitespace from each chunk and skip empty chunks.
            include_self: Whether to include `self` when it is a `Text` (or `Comment`) node.
            include_comments: Whether to include `Comment` node contents alongside `Text` nodes.
        """

    def select(self, expr: str, limit: int = 0, offset: int = 0) -> Select:
        """Returns an iterator yielding `Element` nodes in this subtree matching `expr`.

        Args:
            expr: CSS selector expression (supports comma-separated selector lists).
            limit: Maximum number of matches to yield (`0` means no limit).
            offset: Number of initial matches to skip.

        Raises:
            ValueError: If `expr` is not a valid CSS selector expression.
            OverflowError: If `limit` or `offset` is negative.
        """

    def select_one(self, expr: str, offset: int = 0) -> Element | None:
        """Returns the first `Element` in this subtree matching `expr`, or `None`.

        Args:
            expr: CSS selector expression (supports comma-separated selector lists).
            offset: Number of initial matches to skip.

        Raises:
            ValueError: If `expr` is not a valid CSS selector expression.
            OverflowError: If `offset` is negative.
        """

    def remove(self) -> None:
        """Removes this node and all of its descendants from the owning `TreeDom`.

        descendant nodes are removed along with `self`. Because removed slots remain
        in the arena until reused, `dom.live_count()` decreases while `len(dom)`
        remains unchanged.

        Raises:
            ValueError: If `self` is the root `Document` node.
            RuntimeError: If `self` has already been removed.
        """

    def remove_children(self) -> None:
        """Removes all children and descendants of this node while keeping it in place.

        Safe on the root `Document` node (clears the document) and a no-op on live leaf
        nodes. Because removed slots remain in the arena until reused, `dom.live_count()`
        decreases while `len(dom)` remains unchanged.

        Raises:
            RuntimeError: If `self` has already been removed.
        """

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

    def create_doctype(
        self,
        name: str,
        public_id: str = "",
        system_id: str = "",
        *,
        position: typing.Literal["append", "prepend"] | str = "append",
    ) -> Doctype:
        """
        Creates and connects a `Doctype` to this node depends on `position` value.

        Args:
            name: The declared document type name (e.g., `"html"`).
            public_id: The public identifier (e.g., `"-//W3C//DTD HTML 4.01//EN"`), or empty to omit.
            system_id: The system identifier (e.g., `"http://www.w3.org/TR/html4/strict.dtd"`), or empty to omit.

        Returns:
            The created `Doctype` node.

        Raises:
            ValueError: If `position` is not a recognized dialect name.
            TypeError: If `position` is neither a `str` nor `None`.
            RuntimeError: If `self` has been removed or is no longer present in the treedom.
        """

    def create_comment(
        self,
        content: str,
        *,
        position: typing.Literal["append", "prepend"] | str = "append",
    ) -> Comment:
        """
        Creates and connects a `Comment` to this node depends on `position` value.

        Args:
            content: The comment content.

        Returns:
            The created `Comment` node.

        Raises:
            ValueError: If `position` is not a recognized dialect name.
            TypeError: If `position` is neither a `str` nor `None`.
            RuntimeError: If `self` has been removed or is no longer present in the treedom.
        """

    def create_text(
        self,
        content: str,
        *,
        position: typing.Literal["append", "prepend"] | str = "append",
    ) -> Text:
        """
        Creates and connects a `Text` to this node depends on `position` value.

        Args:
            content: The text content.

        Returns:
            The created `Text` node.

        Raises:
            ValueError: If `position` is not a recognized dialect name.
            TypeError: If `position` is neither a `str` nor `None`.
            RuntimeError: If `self` has been removed or is no longer present in the treedom.
        """

    def create_element(
        self,
        name: _IntoQualName,
        attrs: _IntoElementAttrs = ...,
        template: bool = False,
        mathml_annotation_xml_integration_point: bool = False,
        *,
        position: typing.Literal["append", "prepend"] | str = "append",
    ) -> Element:
        """
        Creates and connects an `Element` to this node depending on `position` value.

        Args:
            name: The qualified tag name (namespace, optional prefix, and local name).
            attrs: The element's attributes.
            template: Whether this element is an HTML `<template>` element with template contents.
            mathml_annotation_xml_integration_point:
                Whether this element is a MathML `<annotation-xml>` HTML integration point, as
                defined by the HTML5 parsing specification.
            position: Where to insert the created node relative to `self` (`"append"` or `"prepend"`).

        Returns:
            The created `Element` node.

        Raises:
            ValueError: If `position` is not a recognized insert position.
            TypeError: If `position` is not a `str`.
            RuntimeError: If `self` has been removed or is no longer present in the treedom.
        """

    def create_processing_instruction(
        self,
        data: str,
        target: str,
        *,
        position: typing.Literal["append", "prepend"] | str = "append",
    ) -> ProcessingInstruction:
        """
        Creates and connects a `ProcessingInstruction` to this node depends on `position` value.

        Args:
            data: The instruction payload following the target.
            target: The application target name identifying who should handle the instruction.

        Returns:
            The created `ProcessingInstruction` node.

        Raises:
            ValueError: If `position` is not a recognized dialect name.
            TypeError: If `position` is neither a `str` nor `None`.
            RuntimeError: If `self` has been removed or is no longer present in the treedom.
        """

    def insert(
        self,
        source: TreeDom | BaseNode,
        *,
        position: typing.Literal["append", "prepend"] | str = "append",
    ) -> None:
        """Drains nodes from another `TreeDom` or `BaseNode` into this document.

        Moves node payloads out of `source` without cloning. When `source` is a `TreeDom`
        or a `Document` node, its root's direct children (and their subtrees) are drained
        and the source `Document` remains alive and empty. When `source` is a non-`Document`
        `BaseNode`, that node and its descendants are drained and removed from `source`'s
        DOM.

        Tip:
            A full HTML document's root child is `<html>`. To insert a markup snippet,
            parse it with `HtmlOptions(fragment_context="div")` (or `XmlOptions()`).

        Args:
            source: Another `TreeDom` or `BaseNode` to drain from (must belong to a
                different `TreeDom`).
            position: Where to insert relative to `self` (`"append"` or `"prepend"`).

        Raises:
            ValueError: If `position` is invalid for `Document`, or if `source` belongs
                to the same `TreeDom` as `self`.
            TypeError: If `source` is not a `TreeDom` or `BaseNode`, or `position` is
                not a `str`.
            RuntimeError: If `self` or `source` has already been removed.
        """

@typing.final
class Doctype(BaseNode):
    """Document type declaration node (for example, `<!DOCTYPE html>`).

    Appears at the top of an HTML document to control standards vs. quirks mode
    during parsing.
    """

    name: str
    """The declared document type name (e.g., `"html"`)."""

    system_id: str
    """The public identifier (e.g., `"-//W3C//DTD HTML 4.01//EN"`). Maybe empty."""

    public_id: str
    """The system identifier (e.g., `"http://www.w3.org/TR/html4/strict.dtd"`). Maybe empty."""

@typing.final
class Comment(BaseNode):
    """Textual comment node within markup (`<!-- ... -->`)."""

    content: str
    """The content"""

@typing.final
class Text(BaseNode):
    """Character data (text) node within a document."""

    content: str
    """The content"""

@typing.final
class ElementAttrs:
    """Dict-like live view over an `Element`'s deduplicated attributes.

    Attribute names are unique by expanded name (namespace URI and local name);
    the prefix is ignored during lookups, updates, and removals.
    """

    def __new__(cls, element: Element) -> ElementAttrs:
        """Creates a live `ElementAttrs` view bound to `element`."""

    @typing.overload
    def get(self, key: _IntoQualName, default: None = None) -> str | None: ...
    @typing.overload
    def get(self, key: _IntoQualName, default: _T) -> str | _T: ...
    def get(self, key: _IntoQualName, default: typing.Any = None) -> typing.Any:
        """Returns the value for `key` if present, otherwise `default`."""

    @typing.overload
    def pop(self, key: _IntoQualName) -> str: ...
    @typing.overload
    def pop(self, key: _IntoQualName, default: _T) -> str | _T: ...
    def pop(self, key: _IntoQualName, default: typing.Any = ...) -> typing.Any:
        """Removes `key` and returns its value, or returns `default` if provided.

        Raises:
            KeyError: If `key` is absent and no `default` was given.
            RuntimeError: If the owning element has been removed.
        """

    def clear(self) -> None:
        """Removes all attributes from the element.

        Raises:
            RuntimeError: If the owning element has been removed.
        """

    def to_dict(self) -> dict[QualName, str]:
        """Returns a shallow copy of the attributes as a `dict[QualName, str]` in insertion order."""

    def __len__(self) -> int:
        """Returns the number of attributes on the element."""

    def __getitem__(self, key: _IntoQualName) -> str:
        """Returns the value of attribute `key`, raising `KeyError` if absent."""

    def __setitem__(self, key: _IntoQualName, value: str) -> None:
        """Sets attribute `key` to `value`, replacing any existing entry with the same expanded name."""

    def __delitem__(self, key: _IntoQualName) -> None:
        """Deletes attribute `key`, raising `KeyError` if absent."""

    def __contains__(self, key: _IntoQualName) -> bool:
        """Returns whether an attribute with the same expanded name as `key` exists."""

    def __iter__(self) -> typing.Iterator[QualName]:
        """Returns an iterator over the attribute `QualName` keys in insertion order."""

    def __repr__(self) -> str:
        """Returns a developer-facing string representation."""

@typing.final
class Element(BaseNode):
    """HTML, XML, SVG, or MathML element node."""

    @property
    def name(self) -> QualName:
        """The qualified tag name (namespace, optional prefix, and local name)."""

    @name.setter
    def name(self, value: _IntoQualName) -> None: ...
    @property
    def attrs(self) -> ElementAttrs:
        """Live dict-like view over this element's attributes.
        You can control and mutate element attributes using this property.

        Note:
            Use `id` property if you want to get the element's `"id"` attribute value.
            Use `class_list` property if you want to get the element's `"class"` attribute value.
        """

    @attrs.setter
    def attrs(self, value: _IntoElementAttrs) -> None: ...

    template: bool
    """Whether this element is an HTML `<template>` element with template contents."""

    mathml_annotation_xml_integration_point: bool
    """Whether this element is a MathML `<annotation-xml>` HTML integration point."""

    @property
    def id(self) -> str | None:
        """The element's `id` attribute value (falling back to `xml:id`), or `None`.
        More accurate and faster than `element.attrs.get("id")` solution.

        Note:
            This property is read-only.
        """

    @property
    def class_list(self) -> list[str]:
        """Parsed CSS class tokens from the element's unnamespaced `class` attribute.
        More accurate and faster than `element.attrs.get("class")` solution.

        Note:
            This property returns a read-only snapshot as a `list[str]`.
        """

    def create_doctype(
        self,
        name: str,
        public_id: str = "",
        system_id: str = "",
        *,
        position: typing.Literal["append", "prepend", "after", "before"] | str = "append",
    ) -> Doctype:
        """
        Creates and connects a `Doctype` to this node depending on `position` value.

        Args:
            name: The declared document type name (e.g., `"html"`).
            public_id: The public identifier (e.g., `"-//W3C//DTD HTML 4.01//EN"`), or empty to omit.
            system_id: The system identifier (e.g., `"http://www.w3.org/TR/html4/strict.dtd"`), or empty to omit.
            position: Where to insert the created node relative to `self`
                (`"append"`, `"prepend"`, `"after"`, or `"before"`).

        Returns:
            The created `Doctype` node.

        Raises:
            ValueError: If `position` is not a recognized insert position.
            TypeError: If `position` is not a `str`.
            RuntimeError: If `self` has been removed or is no longer present in the treedom.
        """

    def create_comment(
        self,
        content: str,
        *,
        position: typing.Literal["append", "prepend", "after", "before"] | str = "append",
    ) -> Comment:
        """
        Creates and connects a `Comment` to this node depending on `position` value.

        Args:
            content: The comment content.
            position: Where to insert the created node relative to `self`
                (`"append"`, `"prepend"`, `"after"`, or `"before"`).

        Returns:
            The created `Comment` node.

        Raises:
            ValueError: If `position` is not a recognized insert position.
            TypeError: If `position` is not a `str`.
            RuntimeError: If `self` has been removed or is no longer present in the treedom.
        """

    def create_text(
        self,
        content: str,
        *,
        position: typing.Literal["append", "prepend", "after", "before"] | str = "append",
    ) -> Text:
        """
        Creates and connects a `Text` to this node depending on `position` value.

        Args:
            content: The text content.
            position: Where to insert the created node relative to `self`
                (`"append"`, `"prepend"`, `"after"`, or `"before"`).

        Returns:
            The created `Text` node.

        Raises:
            ValueError: If `position` is not a recognized insert position.
            TypeError: If `position` is not a `str`.
            RuntimeError: If `self` has been removed or is no longer present in the treedom.
        """

    def create_element(
        self,
        name: _IntoQualName,
        attrs: _IntoElementAttrs = ...,
        template: bool = False,
        mathml_annotation_xml_integration_point: bool = False,
        *,
        position: typing.Literal["append", "prepend", "after", "before"] | str = "append",
    ) -> Element:
        """
        Creates and connects an `Element` to this node depending on `position` value.

        Args:
            name: The qualified tag name (namespace, optional prefix, and local name).
            attrs: The element's attributes.
            template: Whether this element is an HTML `<template>` element with template contents.
            mathml_annotation_xml_integration_point:
                Whether this element is a MathML `<annotation-xml>` HTML integration point, as
                defined by the HTML5 parsing specification.
            position: Where to insert the created node relative to `self`
                (`"append"`, `"prepend"`, `"after"`, or `"before"`).

        Returns:
            The created `Element` node.

        Raises:
            ValueError: If `position` is not a recognized insert position.
            TypeError: If `position` is not a `str`.
            RuntimeError: If `self` has been removed or is no longer present in the treedom.
        """

    def create_processing_instruction(
        self,
        data: str,
        target: str,
        *,
        position: typing.Literal["append", "prepend", "after", "before"] | str = "append",
    ) -> ProcessingInstruction:
        """
        Creates and connects a `ProcessingInstruction` to this node depending on `position` value.

        Args:
            data: The instruction payload following the target.
            target: The application target name identifying who should handle the instruction.
            position: Where to insert the created node relative to `self`
                (`"append"`, `"prepend"`, `"after"`, or `"before"`).

        Returns:
            The created `ProcessingInstruction` node.

        Raises:
            ValueError: If `position` is not a recognized insert position.
            TypeError: If `position` is not a `str`.
            RuntimeError: If `self` has been removed or is no longer present in the treedom.
        """

    def insert(
        self,
        source: TreeDom | BaseNode,
        *,
        position: typing.Literal["append", "prepend", "after", "before"] | str = "append",
    ) -> None:
        """Drains nodes from another `TreeDom` or `BaseNode` relative to this element.

        Moves node payloads out of `source` without cloning. When `source` is a `TreeDom`
        or a `Document` node, its root's direct children (and their subtrees) are drained
        and the source `Document` remains alive and empty. When `source` is a non-`Document`
        `BaseNode`, that node and its descendants are drained and removed from `source`'s
        DOM.

        Tip:
            A full HTML document's root child is `<html>`. To insert a markup snippet,
            parse it with `HtmlOptions(fragment_context="div")` (or `XmlOptions()`).

        Args:
            source: Another `TreeDom` or `BaseNode` to drain from (must belong to a
                different `TreeDom`).
            position: Where to insert relative to `self`
                (`"append"`, `"prepend"`, `"after"`, or `"before"`).

        Raises:
            ValueError: If `position` is not a recognized insert position, or if `source`
                belongs to the same `TreeDom` as `self`.
            TypeError: If `source` is not a `TreeDom` or `BaseNode`, or `position` is
                not a `str`.
            RuntimeError: If `self` or `source` has already been removed.
        """

@typing.final
class ProcessingInstruction(BaseNode):
    """Processing instruction node (`<?target data?>`)."""

    data: str
    """The instruction payload following the target."""

    target: str
    """The application target name identifying who should handle the instruction."""

@typing.final
class TreeDom:
    """Arena-backed DOM tree for HTML and XML documents.

    Stores all nodes in a contiguous arena (`indextree`) with integer node
    identifiers for cache-friendly traversal and O(1) structural edits.
    """

    document_kind: _DocumentKind
    """Document dialect (`"html"`, `"xml"`, or `"unknown"`)."""

    quirks_mode: _QuirksMode
    """HTML quirks mode (`"full"`, `"limited"`, or `"off"`)."""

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
        """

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

    def select(self, expr: str, limit: int = 0, offset: int = 0) -> Select:
        """Returns an iterator yielding `Element` nodes in this document matching `expr`.

        Args:
            expr: CSS selector expression (supports comma-separated selector lists).
            limit: Maximum number of matches to yield (`0` means no limit).
            offset: Number of initial matches to skip.

        Raises:
            ValueError: If `expr` is not a valid CSS selector expression.
            OverflowError: If `limit` or `offset` is negative.
        """

    def select_one(self, expr: str, offset: int = 0) -> Element | None:
        """Returns the first `Element` in this document matching `expr`, or `None`.

        Args:
            expr: CSS selector expression (supports comma-separated selector lists).
            offset: Number of initial matches to skip.

        Raises:
            ValueError: If `expr` is not a valid CSS selector expression.
            OverflowError: If `offset` is negative.
        """

    def __eq__(self, other: object) -> bool:
        """Returns whether this `TreeDom` equals `other` in arena contents and metadata."""

    def __ne__(self, other: object) -> bool:
        """Returns whether this `TreeDom` differs from `other`."""

    def __str__(self) -> str:
        """Returns a formatted, tree-indented serialization of the document."""

    def __repr__(self) -> str:
        """Returns a developer-facing string representation."""
