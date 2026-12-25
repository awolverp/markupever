"""Iterators over DOM nodes and tree axes."""

import typing

from .dom import BaseNode, TreeDom

__all__ = [
    "Ancestors",
    "Children",
    "Descendants",
    "EdgeTraverse",
    "FirstChildren",
    "Iterator",
    "LastChildren",
    "NextSiblings",
    "PrevSiblings",
    "Strings",
    "Traverse",
]

@typing.final
class Iterator:
    """Iterates over all live nodes in a `TreeDom` in arena storage order, including orphans.

    Removed arena slots are skipped automatically. Because iteration tracks a 0-based slot
    cursor rather than snapshotting node identifiers, nodes appended at slots past the cursor
    are yielded during iteration, while newly allocated nodes reusing earlier freed slots are not.
    """

    def __new__(cls, dom: TreeDom) -> Iterator:
        """Creates a new `Iterator` over all live nodes in `dom`.

        Args:
            dom: The `TreeDom` instance to iterate over.

        Returns:
            Newly created `Iterator` positioned at the start of the arena.
        """

    def __iter__(self) -> Iterator:
        """Returns `self`, satisfying the Python iterator protocol.

        Returns:
            This `Iterator` instance.
        """

    def __next__(self) -> BaseNode:
        """Returns the next live node in arena storage order.

        Returns:
            The next live node as its concrete `BaseNode` subclass (`Document`, `Element`,
            `Text`, `Comment`, `Doctype`, or `ProcessingInstruction`).

        Raises:
            StopIteration: When no more live nodes remain past the current cursor position.
        """

@typing.final
class Ancestors:
    """Iterates over the ancestors (parents) of a node, excluding the starting node."""

    def __new__(cls, node: BaseNode) -> Ancestors:
        """Creates a new `Ancestors` iterator starting at `node`'s parent."""

    def __iter__(self) -> Ancestors:
        """Returns `self`, satisfying the Python iterator protocol."""

    def __next__(self) -> BaseNode:
        """Returns the next ancestor node, or raises `StopIteration`."""

@typing.final
class PrevSiblings:
    """Iterates over the preceding siblings of a node, excluding the starting node."""

    def __new__(cls, node: BaseNode) -> PrevSiblings:
        """Creates a new `PrevSiblings` iterator starting at `node`'s previous sibling."""

    def __iter__(self) -> PrevSiblings:
        """Returns `self`, satisfying the Python iterator protocol."""

    def __next__(self) -> BaseNode:
        """Returns the next preceding sibling node, or raises `StopIteration`."""

@typing.final
class NextSiblings:
    """Iterates over the following siblings of a node, excluding the starting node."""

    def __new__(cls, node: BaseNode) -> NextSiblings:
        """Creates a new `NextSiblings` iterator starting at `node`'s next sibling."""

    def __iter__(self) -> NextSiblings:
        """Returns `self`, satisfying the Python iterator protocol."""

    def __next__(self) -> BaseNode:
        """Returns the next following sibling node, or raises `StopIteration`."""

@typing.final
class FirstChildren:
    """Iterates by repeatedly stepping into `first_child`, excluding the starting node."""

    def __new__(cls, node: BaseNode) -> FirstChildren:
        """Creates a new `FirstChildren` iterator starting at `node`'s first child."""

    def __iter__(self) -> FirstChildren:
        """Returns `self`, satisfying the Python iterator protocol."""

    def __next__(self) -> BaseNode:
        """Returns the next `first_child` node, or raises `StopIteration`."""

@typing.final
class LastChildren:
    """Iterates by repeatedly stepping into `last_child`, excluding the starting node."""

    def __new__(cls, node: BaseNode) -> LastChildren:
        """Creates a new `LastChildren` iterator starting at `node`'s last child."""

    def __iter__(self) -> LastChildren:
        """Returns `self`, satisfying the Python iterator protocol."""

    def __next__(self) -> BaseNode:
        """Returns the next `last_child` node, or raises `StopIteration`."""

@typing.final
class Children:
    """Iterates over the direct children of a node in order."""

    def __new__(cls, node: BaseNode) -> Children:
        """Creates a new `Children` iterator over `node`'s direct children."""

    def __iter__(self) -> Children:
        """Returns `self`, satisfying the Python iterator protocol."""

    def __next__(self) -> BaseNode:
        """Returns the next direct child node, or raises `StopIteration`."""

@typing.final
class EdgeTraverse:
    """Open or close edge yielded by `Traverse`."""

    @property
    def node(self) -> BaseNode:
        """The node associated with this traversal edge."""

    @property
    def closed(self) -> bool:
        """Whether this edge closes (`True`) or opens (`False`) `node`."""

    def __eq__(self, other: object) -> bool:
        """Returns whether this edge equals `other` by `closed` flag and node equality."""

    def __ne__(self, other: object) -> bool:
        """Returns whether this edge differs from `other`."""

    def __repr__(self) -> str:
        """Returns a developer-facing string representation."""

@typing.final
class Traverse:
    """Depth-first iterator yielding `EdgeTraverse` open/close events for a subtree."""

    def __new__(cls, node: BaseNode) -> Traverse:
        """Creates a new `Traverse` iterator over the subtree rooted at `node`."""

    def __iter__(self) -> Traverse:
        """Returns `self`, satisfying the Python iterator protocol."""

    def __next__(self) -> EdgeTraverse:
        """Returns the next `EdgeTraverse` event in the subtree, or raises `StopIteration`."""

@typing.final
class Descendants:
    """Pre-order iterator over a node and all of its descendants."""

    def __new__(cls, node: BaseNode) -> Descendants:
        """Creates a new `Descendants` iterator over `node` and its descendants."""

    def __iter__(self) -> Descendants:
        """Returns `self`, satisfying the Python iterator protocol."""

    def __next__(self) -> BaseNode:
        """Returns the next node in pre-order (starting with `node`), or raises `StopIteration`."""

@typing.final
class Strings:
    """Iterates over text content (and optionally comments) within a node's subtree."""

    def __new__(
        cls,
        node: BaseNode,
        strip: bool = False,
        *,
        include_self: bool = True,
        include_comments: bool = False,
    ) -> Strings:
        """Creates a new `Strings` iterator over text nodes in `node`'s subtree.

        Args:
            node: The root node whose subtree will be scanned.
            strip: Whether to strip Python whitespace from each chunk and skip empty chunks.
            include_self: Whether to include `node` itself when it is a `Text` (or `Comment`).
            include_comments: Whether to include `Comment` node contents alongside `Text` nodes.
        """

    def __iter__(self) -> Strings:
        """Returns `self`, satisfying the Python iterator protocol."""

    def __next__(self) -> str:
        """Returns the next extracted string chunk, or raises `StopIteration`."""
