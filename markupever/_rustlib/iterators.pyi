"""Iterators over DOM nodes and tree axes."""

import typing

from .dom import BaseNode, TreeDom

__all__ = ["Iterator"]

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
