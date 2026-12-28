"""CSS selector matching iterators."""

import typing

from .dom import BaseNode, Element

__all__ = ["Select"]

@typing.final
class Select:
    """Iterator that yields `Element` nodes matching a CSS selector expression."""

    def __new__(cls, node: BaseNode, expr: str, limit: int = 0, offset: int = 0) -> Select:
        """Creates a new `Select` iterator matching `expr` under `node`.

        Args:
            node: Root node whose subtree will be searched.
            expr: CSS selector expression (supports comma-separated selector lists).
            limit: Maximum number of matches to yield (`0` means no limit).
            offset: Number of initial matches to skip.

        Raises:
            ValueError: If `expr` is not a valid CSS selector expression.
            OverflowError: If `limit` or `offset` is negative.
        """

    def __iter__(self) -> Select:
        """Returns `self`, satisfying the Python iterator protocol."""

    def __next__(self) -> Element:
        """Returns the next matching `Element`, or raises `StopIteration`."""
