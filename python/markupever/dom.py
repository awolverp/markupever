import itertools
import typing

from . import _rustlib, iterators
from ._rustlib import QualName as QualName  # ruff: ignore[PLC0414]

if typing.TYPE_CHECKING:  # pragma: no cover
    from ._rustlib import _Node

_R_co = typing.TypeVar("_R_co", bound="_Node", covariant=True)


class TreeDom:
    __slots__ = ("_raw",)

    def __init__(self, *, raw: _rustlib.TreeDom | None = None):
        """
        A tree structure specialized for HTML and XML documents, utilizing Rust's `Vec` type as its backend.

        The memory consumption of `TreeDom` is dynamically scaled based on the number of tokens in the tree.
        Memory allocation is persistent and only freed when the object is dropped.
        """
        if raw is None:
            self._raw = _rustlib.TreeDom()
        else:
            assert isinstance(raw, _rustlib.TreeDom)
            self._raw = raw

    def namespaces(self) -> dict[str, str]:
        """
        Returns a dictionary of namespace prefixes and their corresponding namespace URIs defined in the DOM.
        """
        return self._raw.namespaces()

    def root(self) -> "Document":
        """Returns the root node."""
        return Document(self._raw.root())

    def select(self, expr: str, limit: int = 0, offset: int = 0) -> iterators.Select:
        """Shorthand for `self.root().select(expr, limit, offset)`"""
        return self.root().select(expr, limit, offset)

    def select_one(self, expr: str, offset: int = 0) -> typing.Optional["Element"]:
        """Shorthand for `self.root().select_one(expr, offset)`"""
        return self.root().select_one(expr, offset)

    def serialize_bytes(
        self,
        indent: int = 0,
        is_html: bool | None = None,
        include_self: bool = True,
    ) -> bytes:
        """Shorthand for `self.root().serialize_bytes(is_html)`"""
        return self.root().serialize_bytes(
            indent=indent, is_html=is_html, include_self=include_self
        )  # pragma: no cover

    def serialize(
        self,
        indent: int = 0,
        is_html: bool | None = None,
        include_self: bool = True,
    ) -> str:
        """Shorthand for `self.root().serialize(is_html)`"""
        return self.root().serialize(
            indent=indent, is_html=is_html, include_self=include_self
        )  # pragma: no cover

    def __iter__(self) -> typing.Iterator["Node"]:
        """Iterates the nodes in insert order - don't matter which are orphan which not."""
        for rn in _rustlib.iter.Iterator(self._raw):
            yield BaseNode._wrap(rn)

    def __eq__(self, val: object) -> bool:
        if not isinstance(val, TreeDom):
            return False

        return self._raw == val._raw

    def __len__(self) -> int:
        """Returns the number of nodes in tree."""
        return len(self._raw)

    def __str__(self) -> str:
        from ._display import _Indentation

        res = ""

        indent = _Indentation(True)

        for edge in self.root().traverse():
            if edge.closed:
                if edge.node.has_children:
                    indent.deindent()

                continue

            if edge.node.has_children:
                indent.indent(edge.node.next_sibling is not None)
                res += str(indent) + str(edge.node) + "\n"

            else:  # pragma: no cover
                indent.indent(edge.node.next_sibling is not None)
                res += str(indent) + str(edge.node) + "\n"
                indent.deindent()

        return res[:-1]  # remove the last '\n'

    def __repr__(self) -> str:
        return f"TreeDom(len={len(self)}, namespaces={self.namespaces()})"


class _ConfigNode:
    __slots__ = ("basetype", "invalid_ordering")

    def __init__(self, basetype: type | None, invalid_ordering: tuple[int, ...]):
        self.basetype = basetype
        self.invalid_ordering = invalid_ordering


class Ordering:
    """Enum for `create_*` methods of a node."""

    APPEND = 0
    """Means create and append the node as the `last_child`."""
    PREPEND = 1
    """Means create and append the node as the `first_child`."""
    AFTER = 2
    """Means create and insert the node as the `next_sibling`."""
    BEFORE = 3
    """Means create and insert the node as the `prev_sibling`."""


class BaseNode(typing.Generic[_R_co]):
    """
    Base class for DOM nodes, providing core tree navigation, manipulation, and serialization methods.

    This class serves as the fundamental building block for DOM node interactions, offering methods to:
    - Navigate the document tree (parent, siblings, children)
    - Attach and detach nodes
    - Select nodes using CSS selectors
    - Extract text content
    - Serialize nodes to string or bytes

    Subclasses should define their specific node type configuration via _CONFIG.
    """

    __slots__ = ("__raw",)

    _CONFIG: _ConfigNode = _ConfigNode(None, ())

    def __init__(self, node: _R_co):
        if self._CONFIG.basetype is not None and not isinstance(node, self._CONFIG.basetype):
            raise TypeError(
                f"expected {self._CONFIG.basetype.__name__} for node, got {type(node).__name__} - It's recommended to use nodes `create_*` methods for creating nodes and don't call directly markupever.nodes classes."
            )

        if not _rustlib._is_node_impl(node):
            raise TypeError(
                f"expected one of _rustlib nodes implementations (such as _rustlib.Element, _rustlib.Comment, ...), got {type(node).__name__}"
            )

        self.__raw = node

    @property
    def _raw(self) -> _R_co:
        # A read-only property, so that BaseNode can be covariant in _R_co.
        return self.__raw

    @classmethod
    def _wrap(cls, node: "_Node") -> "Node":
        if isinstance(node, _rustlib.Element):
            return Element(node)
        if isinstance(node, _rustlib.Text):
            return Text(node)
        if isinstance(node, _rustlib.Comment):
            return Comment(node)
        if isinstance(node, _rustlib.Doctype):
            return Doctype(node)
        if isinstance(node, _rustlib.ProcessingInstruction):
            return ProcessingInstruction(node)
        # Checked last, because mypy doesn't narrow isinstance() with a class whose
        # __new__ returns NoReturn.
        if not isinstance(node, _rustlib.Document):
            raise TypeError(f"the type of node is not acceptable ({type(node).__name__}).")
        return Document(node)

    def _connect_node(self, ordering: int, dom: _rustlib.TreeDom, child: "_Node") -> None:
        if ordering in self._CONFIG.invalid_ordering:
            raise ValueError("This ordering value is not acceptable for this type.")

        if ordering == Ordering.APPEND:
            dom.append(self._raw, child)

        elif ordering == Ordering.PREPEND:
            dom.prepend(self._raw, child)

        elif ordering == Ordering.AFTER:
            dom.insert_after(self._raw, child)

        elif ordering == Ordering.BEFORE:
            dom.insert_before(self._raw, child)

        else:
            raise ValueError(
                "ordering must be one of Ordering variables like Ordering.APPEND, Ordering.PREPEND, ..."
            )

    @property
    def parent(self) -> typing.Optional["Node"]:
        """Returns the parent of this node."""
        parent = self._raw.parent()
        return BaseNode._wrap(parent) if parent is not None else None

    @property
    def prev_sibling(self) -> typing.Optional["Node"]:
        """Returns the previous sibling of this node."""
        prev_sibling = self._raw.prev_sibling()
        return BaseNode._wrap(prev_sibling) if prev_sibling is not None else None

    @property
    def next_sibling(self) -> typing.Optional["Node"]:
        """Returns the next sibling of this node."""
        next_sibling = self._raw.next_sibling()
        return BaseNode._wrap(next_sibling) if next_sibling is not None else None

    @property
    def first_child(self) -> typing.Optional["Node"]:
        """Returns the first child of this node."""
        first_child = self._raw.first_child()
        return BaseNode._wrap(first_child) if first_child is not None else None

    @property
    def last_child(self) -> typing.Optional["Node"]:
        """Returns the last child of this node."""
        last_child = self._raw.last_child()
        return BaseNode._wrap(last_child) if last_child is not None else None

    @property
    def has_siblings(self) -> bool:
        """Returns `True` if the node has sibling."""
        return self._raw.has_siblings()

    @property
    def has_children(self) -> bool:
        """Returns `True` if the node has children."""
        return self._raw.has_children()

    def tree(self) -> "TreeDom":
        """Returns the TreeDom instance representing the tree to which this node is connected."""
        return TreeDom(raw=self._raw.tree())

    def children(self) -> iterators.Children:
        """Returns an iterator which iterates over children of this node."""
        return iterators.Children(self)

    def ancestors(self) -> iterators.Ancestors:
        """Returns an iterator which iterates over ancestors (parents) of this node."""
        return iterators.Ancestors(self)

    def prev_siblings(self) -> iterators.PrevSiblings:
        """Returns an iterator which iterates over previous siblings of this node."""
        return iterators.PrevSiblings(self)

    def next_siblings(self) -> iterators.NextSiblings:
        """Returns an iterator which iterates over next siblings of this node."""
        return iterators.NextSiblings(self)

    def first_children(self) -> iterators.FirstChildren:
        """Returns an iterator which iterates over first children."""
        return iterators.FirstChildren(self)  # pragma: no cover

    def last_children(self) -> iterators.LastChildren:
        """Returns an iterator which iterates over last children."""
        return iterators.LastChildren(self)  # pragma: no cover

    def traverse(self) -> iterators.Traverse:
        """Returns a traverse iterator."""
        return iterators.Traverse(self)

    def descendants(self) -> iterators.Descendants:
        """Returns an iterator which iterates over this node and its descendants."""
        return iterators.Descendants(self)

    def attach(self, node: "BaseNode[_Node]", *, ordering: int = Ordering.APPEND) -> None:
        """
        Attaches a node to the current node with a specified ordering.

        - node (BaseNode): The node to attach to the current node.
        - ordering (int, optional): Determines how the node is attached. Defaults to Ordering.APPEND.

        Raises `ValueError` If attempting to attach a Document node to another node.

        Note: The node's previous attachment status is irrelevant to this operation.
        """
        if isinstance(node._raw, _rustlib.Document):
            raise ValueError("you cannot attach a Document node to another node.")  # ruff: ignore[TRY004]

        self._connect_node(ordering, self._raw.tree(), node._raw)

    def detach(self) -> None:
        """
        Detaches this node from its parent, making it an orphan node.
        Raises `ValueError` If attempting to detach a Document node.

        Note: This method cannot be used to move a node to another tree.
        """
        if isinstance(self._raw, _rustlib.Document):
            raise ValueError("you cannot detach Document node.")  # ruff: ignore[TRY004]

        self._raw.tree().detach(self._raw)

    def select(self, expr: str, limit: int = 0, offset: int = 0) -> iterators.Select:
        """
        Returns an iterator that uses CSS selectors to match and find nodes.

        - expr (str): CSS selector(s) expression to match nodes.
        - limit (int, optional): Maximum number of nodes to return. Defaults to 0 (no limit).
        - offset (int, optional): Number of initial matches to skip. Defaults to 0.

        Note: Supports multiple CSS selectors separated by comma.
        """
        return iterators.Select(self, expr, limit=limit, offset=offset)

    def select_one(self, expr: str, offset: int = 0) -> typing.Optional["Element"]:
        """
        Returns the first node matching the given CSS selector expression.

        - expr (str): CSS selector(s) expression to match nodes.
        - offset (int, optional): Number of initial matches to skip. Defaults to 0.

        Note: Supports multiple CSS selectors separated by comma.
        """
        selector = iterators.Select(self, expr, limit=1, offset=offset)

        try:
            node = next(selector)
        except StopIteration:
            return None
        else:
            return node

    def strings(self, strip: bool = False) -> typing.Iterator[str]:
        """
        Retrieve text content from descendant text nodes.

        - strip (bool, optional): Whether to remove leading and trailing whitespace from text nodes. Defaults to False.
        """
        for descendant in self.descendants():
            if not isinstance(descendant, Text):
                continue

            if strip:
                text = descendant.content.strip()
                if text:
                    yield text
            else:
                yield descendant.content

    def text(self, separator: str = "", strip: bool = False) -> str:
        """
        Concatenates text from all descendant text nodes into a single string.

        - separator (str, optional): String used to join text nodes. Defaults to an empty string.
        - strip (bool, optional): Whether to strip whitespace from text nodes. Defaults to False.
        """
        return _rustlib._node_text(self._raw, separator, strip)

    def serialize_bytes(
        self,
        indent: int = 0,
        is_html: bool | None = None,
        include_self: bool = True,
    ) -> bytes:
        """
        Serialize the current node and its subtree to bytes.

        - indent (int, optional): If nonzero, pretty-print the output, indenting each level of elements by this
          many spaces. Pretty-printing adds and removes whitespace, which can change the meaning of the document:
          for example, it changes the rendering of whitespace between inline elements, and the contents of
          `<pre>`, `<textarea>`, and `<script>` elements. Defaults to 0, which serializes the document exactly.
        - is_html (bool, optional): Whether to serialize as HTML. Defaults to None.
        - include_self (bool, optional): Whether to include the current node in serialization. Defaults to True.
        """
        return _rustlib.serialize(self._raw, indent, include_self, is_html)

    def serialize(
        self,
        indent: int = 0,
        is_html: bool | None = None,
        include_self: bool = True,
    ) -> str:
        """
        Serialize the current node and its subtree to string.

        - indent (int, optional): If nonzero, pretty-print the output, indenting each level of elements by this
          many spaces. Pretty-printing adds and removes whitespace, which can change the meaning of the document:
          for example, it changes the rendering of whitespace between inline elements, and the contents of
          `<pre>`, `<textarea>`, and `<script>` elements. Defaults to 0, which serializes the document exactly.
        - is_html (bool, optional): Whether to serialize as HTML. Defaults to None.
        - include_self (bool, optional): Whether to include the current node in serialization. Defaults to True.
        """
        return self.serialize_bytes(indent, is_html=is_html, include_self=include_self).decode(
            "utf-8"
        )

    def __eq__(self, value: object) -> bool:
        if isinstance(value, BaseNode):
            value = value._raw

        return self._raw == value

    def __ne__(self, value: object) -> bool:  # pragma: no cover
        if isinstance(value, BaseNode):
            value = value._raw

        return self._raw != value

    def __repr__(self) -> str:  # pragma: no cover
        return repr(self._raw)


class Document(BaseNode[_rustlib.Document]):
    """The root of a document."""

    _CONFIG = _ConfigNode(_rustlib.Document, (Ordering.AFTER, Ordering.BEFORE))

    def create_doctype(
        self,
        name: str,
        public_id: str = "",
        system_id: str = "",
        *,
        ordering: int = Ordering.APPEND,
    ) -> "Doctype":
        """
        Create and connect a `Doctype` to this node depends on `ordering` value.
        """
        dom = self._raw.tree()
        node = _rustlib.Doctype(dom, name, public_id, system_id)
        self._connect_node(ordering, dom, node)
        return Doctype(node)

    def create_comment(self, content: str, *, ordering: int = Ordering.APPEND) -> "Comment":
        """
        Create and connect a `Comment` to this node depends on `ordering` value.
        """
        dom = self._raw.tree()
        node = _rustlib.Comment(dom, content)
        self._connect_node(ordering, dom, node)
        return Comment(node)

    def create_text(self, content: str, *, ordering: int = Ordering.APPEND) -> "Text":
        """
        Create and connect a `Text` to this node depends on `ordering` value.
        """
        dom = self._raw.tree()
        node = _rustlib.Text(dom, content)
        self._connect_node(ordering, dom, node)
        return Text(node)

    def create_element(
        self,
        name: str | _rustlib.QualName,
        attrs: (
            typing.Sequence[tuple[_rustlib.QualName | str, str]]
            | dict[_rustlib.QualName | str, str]
        ) = (),
        template: bool = False,
        mathml_annotation_xml_integration_point: bool = False,
        *,
        ordering: int = Ordering.APPEND,
    ) -> "Element":
        """
        Create and connect a `Element` to this node depends on `ordering` value.
        """
        dom = self._raw.tree()

        if isinstance(attrs, dict):
            attrs = list(attrs.items())

        node = _rustlib.Element(dom, name, attrs, template, mathml_annotation_xml_integration_point)
        self._connect_node(ordering, dom, node)
        return Element(node)

    def create_processing_instruction(
        self, data: str, target: str, *, ordering: int = Ordering.APPEND
    ) -> "ProcessingInstruction":
        """
        Create and connect a `ProcessingInstruction` to this node depends on `ordering` value.
        """
        dom = self._raw.tree()
        node = _rustlib.ProcessingInstruction(dom, data, target)
        self._connect_node(ordering, dom, node)
        return ProcessingInstruction(node)


class Doctype(BaseNode[_rustlib.Doctype]):
    """
    the doctype is the required <!doctype html> preamble found at the top of all documents.
    Its sole purpose is to prevent a browser from switching into so-called "quirks mode"
    when rendering a document; that is, the <!doctype html> doctype ensures that the browser makes
    a best-effort attempt at following the relevant specifications, rather than using a different
    rendering mode that is incompatible with some specifications.
    """

    _CONFIG = _ConfigNode(_rustlib.Doctype, (Ordering.APPEND, Ordering.PREPEND))

    @property
    def name(self) -> str:
        return self._raw.name

    @name.setter
    def name(self, value: str) -> None:
        self._raw.name = value

    @property
    def system_id(self) -> str:
        return self._raw.system_id

    @system_id.setter
    def system_id(self, value: str) -> None:
        self._raw.system_id = value

    @property
    def public_id(self) -> str:
        return self._raw.public_id

    @public_id.setter
    def public_id(self, value: str) -> None:
        self._raw.public_id = value


class Comment(BaseNode[_rustlib.Comment]):
    """
    The Comment interface represents textual notations within markup; although it is generally not
    visually shown, such comments are available to be read in the source view.

    Comments are represented in HTML and XML as content between <!-- and -->. In XML,
    like inside SVG or MathML markup, the character sequence -- cannot be used within a comment.
    """

    _CONFIG = _ConfigNode(_rustlib.Comment, (Ordering.APPEND, Ordering.PREPEND))

    @property
    def content(self) -> str:
        return self._raw.content

    @content.setter
    def content(self, value: str) -> None:
        self._raw.content = value

    def __eq__(self, value: object) -> bool:
        if isinstance(value, str):
            return self._raw.content == value

        return super().__eq__(value)

    def __ne__(self, value: object) -> bool:  # pragma: no cover
        if isinstance(value, str):
            return self._raw.content != value

        return super().__ne__(value)

    def __le__(self, value: object) -> bool:  # pragma: no cover
        if isinstance(value, str):
            return self._raw.content <= value

        return NotImplemented

    def __lt__(self, value: object) -> bool:  # pragma: no cover
        if isinstance(value, str):
            return self._raw.content < value

        return NotImplemented

    def __ge__(self, value: object) -> bool:  # pragma: no cover
        if isinstance(value, str):
            return self._raw.content >= value

        return NotImplemented

    def __gt__(self, value: object) -> bool:  # pragma: no cover
        if isinstance(value, str):
            return self._raw.content > value

        return NotImplemented


class Text(BaseNode[_rustlib.Text]):
    """A text node."""

    _CONFIG = _ConfigNode(_rustlib.Text, (Ordering.APPEND, Ordering.PREPEND))

    @property
    def content(self) -> str:
        return self._raw.content

    @content.setter
    def content(self, value: str) -> None:
        self._raw.content = value

    def __eq__(self, value: object) -> bool:
        if isinstance(value, str):
            return self._raw.content == value

        return super().__eq__(value)

    def __ne__(self, value: object) -> bool:  # pragma: no cover
        if isinstance(value, str):
            return self._raw.content != value

        return super().__ne__(value)

    def __le__(self, value: object) -> bool:  # pragma: no cover
        if isinstance(value, str):
            return self._raw.content <= value

        return NotImplemented

    def __lt__(self, value: object) -> bool:  # pragma: no cover
        if isinstance(value, str):
            return self._raw.content < value

        return NotImplemented

    def __ge__(self, value: object) -> bool:  # pragma: no cover
        if isinstance(value, str):
            return self._raw.content >= value

        return NotImplemented

    def __gt__(self, value: object) -> bool:  # pragma: no cover
        if isinstance(value, str):
            return self._raw.content > value

        return NotImplemented


_D = typing.TypeVar("_D")


class AttrsList:
    """
    A list-like container for managing element attributes with dictionary-like behavior.

    Provides an interface for manipulating attributes with methods for adding, removing,
    finding, and modifying key-value pairs while maintaining the underlying attribute list.
    Supports both list-style and dictionary-style access and modification of attributes.

    Note: This type is only designed for communicating with element attributes.
    """

    __slots__ = ("__raw",)

    def __init__(self, attrs: _rustlib.AttrsList):
        self.__raw = attrs

    def append(self, key: _rustlib.QualName | str, value: str) -> None:
        """
        Appends a key-value pair into attributes list.
        """
        self.__raw.push(key, value)

    def insert(self, index: int, key: _rustlib.QualName | str, value: str) -> None:
        """
        Inserts a key-value pair at position `index` within the list, shifting all elements after it to the right.
        """
        self.__raw.insert(index, key, value)

    def _find_by_key(
        self,
        key: _rustlib.QualName | str,
        start: int = 0,
    ) -> tuple[str | None, int]:
        for index, item in itertools.islice(enumerate(self.__raw.items()), start, None):
            k, v = item

            if k == key:
                return v, index

        return None, -1

    def _find_by_item(
        self,
        key: _rustlib.QualName | str,
        value: str,
        start: int = 0,
    ) -> int:
        for index, item in itertools.islice(enumerate(self.__raw.items()), start, None):
            k, v = item

            if k == key and value == v:
                return index

        return -1

    def index(
        self,
        key: _rustlib.QualName | str | tuple[_rustlib.QualName | str, str],
        start: int = 0,
    ) -> int:
        """
        Find the index of a key or key-value pair in the attributes list.

        - key: A key to search for, or a tuple of (key, value) to find a specific key-value pair.
        - start: Optional starting index for the search (default is 0).

        Raises `ValueError` if no matching key or key-value pair is found.
        """
        if isinstance(key, tuple):
            index = self._find_by_item(key[0], key[1], start=start)
        else:
            _, index = self._find_by_key(key, start=start)

        if index == -1:
            raise ValueError(key)

        return index

    @typing.overload
    def get(
        self, key: _rustlib.QualName | str, default: None = None, start: int = 0
    ) -> str | None: ...

    @typing.overload
    def get(self, key: _rustlib.QualName | str, default: _D, start: int = 0) -> str | _D: ...

    def get(
        self,
        key: _rustlib.QualName | str,
        default: _D | None = None,
        start: int = 0,
    ) -> str | _D | None:
        """
        Retrieve the value associated with a given key in the attributes list. Returns the value
        associated with the key if found, otherwise the default value.

        - key: The key to search for, which can be a QualName or string.
        - default: The value to return if the key is not found (defaults to None).
        - start: Optional starting index for the search (defaults to 0).
        """
        val, index = self._find_by_key(key, start=start)
        if index == -1:
            return default

        return val

    def dedup(self) -> None:
        """
        Removes consecutive repeated elements in the attributes list.
        """
        self.__raw.dedup()  # pragma: no cover

    def _normalize_index(self, index: int) -> int:
        length = len(self.__raw)
        if index < 0:
            index += length
        if index < 0 or index >= length:
            raise IndexError("attrs index out of range")
        return index

    def pop(self, index: int = -1) -> tuple[_rustlib.QualName, str]:
        """
        Remove and return item at index (default last).

        Raises `IndexError` if list is empty or index is out of range.
        """
        return self.__raw.remove(self._normalize_index(index))

    def remove(
        self,
        key: _rustlib.QualName | str | tuple[_rustlib.QualName | str, str],
        start: int = 0,
    ) -> None:
        """
        Remove the first occurrence of a key or key-value pair from the attributes list.

        - key: A key to remove, which can be a QualName, string, or a (key, value) tuple.
        - start: Optional starting index for the search (defaults to 0).

        Raises `ValueError` if the specified key or key-value pair is not found in the list.
        """
        index = self.index(key, start=start)
        self.__raw.remove(index)

    def reverse(self) -> None:
        """Reverses the order of elements in the list."""
        self.__raw.reverse()

    def extend(
        self,
        m: dict[_rustlib.QualName | str, str]
        | typing.Iterable[tuple[_rustlib.QualName | str, str]],
    ) -> None:
        """
        Extend the attributes list by appending key-value pairs from the iterable or dictionary.
        """
        items: typing.Iterable[tuple[_rustlib.QualName | str, str]]
        if isinstance(m, dict):
            # A dict is also an iterable of its keys, so type checkers can't tell from
            # isinstance() which of the two types m has.
            items = typing.cast("dict[_rustlib.QualName | str, str]", m).items()
        else:
            items = m

        for key, val in items:
            self.__raw.push(key, val)

    def clear(self) -> None:
        """Clears the attributes list, removing all values."""
        self.__raw.clear()

    def items(self) -> typing.Iterator[tuple[QualName, str]]:
        """Returns a generator of attribute key-value pairs."""
        return self.__raw.items()

    def keys(self) -> typing.Generator[QualName, None, None]:
        """Returns a generator of attribute keys."""
        return (i for i, _ in self.__raw.items())

    def values(self) -> typing.Generator[str, None, None]:
        """Returns a generator of attribute values."""
        return (i for _, i in self.__raw.items())

    def __len__(self) -> int:
        """Returns `len(self)`."""
        return len(self.__raw)

    def __iter__(self) -> typing.Iterator[QualName]:
        """Returns a generator of attribute keys."""
        return self.keys()

    def __contains__(
        self, key: _rustlib.QualName | str | tuple[_rustlib.QualName | str, str]
    ) -> bool:
        """
        Returns `True` if the list has the specified key, else `False`.
        """
        if isinstance(key, tuple):
            index = self._find_by_item(key[0], key[1])
        else:
            _, index = self._find_by_key(key)

        return index > -1

    def __delitem__(self, index: int | str | _rustlib.QualName) -> None:
        """
        Remove an item from the list by its index or key.

        - index: An integer index or a string/QualName key to remove from the list.

        Raises `KeyError` if the specified key is not found in the list.
        """
        if not isinstance(index, int):
            key = index
            _, index = self._find_by_key(key)
            if index == -1:
                raise KeyError(key)
        else:
            index = self._normalize_index(index)

        self.__raw.remove(index)

    @typing.overload
    def __setitem__(self, index: int, val: tuple[_rustlib.QualName | str, str]) -> None: ...

    @typing.overload
    def __setitem__(
        self,
        index: str | _rustlib.QualName,
        val: str | tuple[_rustlib.QualName | str, str],
    ) -> None: ...

    def __setitem__(
        self,
        index: int | str | _rustlib.QualName,
        val: str | tuple[_rustlib.QualName | str, str],
    ) -> None:
        """
        Set an attribute by index or key.

        If the index is not an integer, the method allows setting an attribute by its key.
        If the value is a string, it is paired with the key. If the key does not exist,
        a new attribute is pushed. If the key exists, the attribute is updated.

        - index: An integer index or a string/QualName key to set.
        - val: A value to set, either as a string or a (key, value) tuple. With an integer
          index, it must be a (key, value) tuple.

        Raises `TypeError` if the index is an integer and the value is a string.
        """
        if not isinstance(index, int):
            key, value = (index, val) if isinstance(val, str) else val

            _, index = self._find_by_key(index)
            if index == -1:
                self.__raw.push(key, value)
                return

            val = (key, value)

        if isinstance(val, str):
            raise TypeError("an attribute index must be assigned a (key, value) tuple, not a str")

        self.__raw.update_item(self._normalize_index(index), val[0], val[1])

    @typing.overload
    def __getitem__(self, index: str | _rustlib.QualName) -> str: ...

    @typing.overload
    def __getitem__(self, index: int) -> tuple[_rustlib.QualName, str]: ...

    def __getitem__(
        self, index: int | str | _rustlib.QualName
    ) -> str | tuple[_rustlib.QualName, str]:
        if not isinstance(index, int):
            _, index_i = self._find_by_key(index)
            if index_i == -1:
                raise KeyError(index)

            _, val = self.__raw.get_by_index(index_i)
            return val

        return self.__raw.get_by_index(self._normalize_index(index))

    def __repr__(self) -> str:
        return repr(self.__raw)


class Element(BaseNode[_rustlib.Element]):
    """An element node."""

    _CONFIG = _ConfigNode(_rustlib.Element, ())

    @property
    def name(self) -> _rustlib.QualName:
        return self._raw.name

    @name.setter
    def name(self, value: str | _rustlib.QualName) -> None:
        self._raw.name = value

    @property
    def attrs(self) -> AttrsList:
        return AttrsList(self._raw.attrs)

    @attrs.setter
    def attrs(
        self,
        value: typing.Sequence[tuple[_rustlib.QualName | str, str]]
        | dict[_rustlib.QualName | str, str],
    ) -> None:
        if isinstance(value, dict):
            value = list(value.items())

        self._raw.attrs = value

    @property
    def template(self) -> bool:
        return self._raw.template

    @template.setter
    def template(self, value: bool) -> None:
        self._raw.template = value

    @property
    def mathml_annotation_xml_integration_point(self) -> bool:
        return self._raw.mathml_annotation_xml_integration_point

    @mathml_annotation_xml_integration_point.setter
    def mathml_annotation_xml_integration_point(self, value: bool) -> None:
        self._raw.mathml_annotation_xml_integration_point = value

    @property
    def id(self) -> str | None:
        """
        Returns the `id` attribute of the element as `str`.

        Important note: this property is read-only. use self.attrs to modify it if you want.
        """
        # TODO: make this property writable.
        return self._raw.id()

    @property
    def class_list(self) -> list[str]:
        """
        Returns the `class` attribute of the element as `list[str]`.

        Important note: this property is read-only. use self.attrs to modify it if you want.
        """
        # TODO: Return a ElementClassList type instead of list[str] to have better control.
        return self._raw.class_list()

    def create_doctype(
        self,
        name: str,
        public_id: str = "",
        system_id: str = "",
        *,
        ordering: int = Ordering.APPEND,
    ) -> "Doctype":  # pragma: no cover # it is a copy of Document.create_doctype
        """
        Create and connect a `Doctype` to this node depends on `ordering` value.
        """
        dom = self._raw.tree()
        node = _rustlib.Doctype(dom, name, public_id, system_id)
        self._connect_node(ordering, dom, node)
        return Doctype(node)

    def create_comment(
        self, content: str, *, ordering: int = Ordering.APPEND
    ) -> "Comment":  # pragma: no cover # it is a copy of Document.create_comment
        """
        Create and connect a `Comment` to this node depends on `ordering` value.
        """
        dom = self._raw.tree()
        node = _rustlib.Comment(dom, content)
        self._connect_node(ordering, dom, node)
        return Comment(node)

    def create_text(
        self, content: str, *, ordering: int = Ordering.APPEND
    ) -> "Text":  # pragma: no cover # it is a copy of Document.create_text
        """
        Create and connect a `Text` to this node depends on `ordering` value.
        """
        dom = self._raw.tree()
        node = _rustlib.Text(dom, content)
        self._connect_node(ordering, dom, node)
        return Text(node)

    def create_element(
        self,
        name: str | _rustlib.QualName,
        attrs: (
            typing.Sequence[tuple[_rustlib.QualName | str, str]]
            | dict[_rustlib.QualName | str, str]
        ) = (),
        template: bool = False,
        mathml_annotation_xml_integration_point: bool = False,
        *,
        ordering: int = Ordering.APPEND,
    ) -> "Element":  # pragma: no cover # it is a copy of Document.create_element
        """
        Create and connect a `Element` to this node depends on `ordering` value.
        """
        dom = self._raw.tree()

        if isinstance(attrs, dict):
            attrs = list(attrs.items())

        node = _rustlib.Element(dom, name, attrs, template, mathml_annotation_xml_integration_point)
        self._connect_node(ordering, dom, node)
        return Element(node)

    def create_processing_instruction(
        self, data: str, target: str, *, ordering: int = Ordering.APPEND
    ) -> (
        "ProcessingInstruction"
    ):  # pragma: no cover # it is a copy of Document.create_processing_instruction
        """
        Create and connect a `ProcessingInstruction` to this node depends on `ordering` value.
        """
        dom = self._raw.tree()
        node = _rustlib.ProcessingInstruction(dom, data, target)
        self._connect_node(ordering, dom, node)
        return ProcessingInstruction(node)


class ProcessingInstruction(BaseNode[_rustlib.ProcessingInstruction]):
    """
    The ProcessingInstruction interface represents a processing instruction; that is,
    a Node which embeds an instruction targeting a specific application but that can
    be ignored by any other applications which don't recognize the instruction.
    """

    _CONFIG = _ConfigNode(_rustlib.ProcessingInstruction, (Ordering.APPEND, Ordering.PREPEND))

    @property
    def target(self) -> str:
        return self._raw.target

    @target.setter
    def target(self, value: str) -> None:
        self._raw.target = value

    @property
    def data(self) -> str:
        return self._raw.data

    @data.setter
    def data(self, value: str) -> None:
        self._raw.data = value


Node: typing.TypeAlias = Document | Doctype | Comment | Text | Element | ProcessingInstruction
"""Any node."""
