import os
import typing

from ._rustlib.dom import (
    BaseNode,
    Comment,
    Doctype,
    Document,
    Element,
    ElementAttrs,
    ProcessingInstruction,
    QualName,
    Text,
    TreeDom,
)
from ._rustlib.iterators import (
    Ancestors,
    Children,
    Descendants,
    EdgeTraverse,
    FirstChildren,
    Iterator,
    LastChildren,
    NextSiblings,
    PrevSiblings,
    Strings,
    Traverse,
)
from ._rustlib.matching import Select
from ._rustlib.parser import (
    HtmlOptions,
    Parser,
    XmlOptions,
    parse,
)

__all__ = [
    "Ancestors",
    "BaseNode",
    "Children",
    "Comment",
    "Descendants",
    "Doctype",
    "Document",
    "EdgeTraverse",
    "Element",
    "ElementAttrs",
    "FirstChildren",
    "HtmlOptions",
    "Iterator",
    "LastChildren",
    "NextSiblings",
    "Parser",
    "PrevSiblings",
    "ProcessingInstruction",
    "QualName",
    "Select",
    "Strings",
    "Text",
    "Traverse",
    "TreeDom",
    "XmlOptions",
    "parse",
    "parse_file",
]


def parse_file(
    path: str | bytes | os.PathLike[str] | os.PathLike[bytes] | typing.TextIO | typing.BinaryIO,
    options: typing.Literal["html", "xml"] | HtmlOptions | XmlOptions = "html",
    *,
    chunk_size: int = 10240,
    capacity: int = 0,
) -> TreeDom:
    """Parses an HTML or XML file or readable stream into a `TreeDom`.

    File I/O runs on the Python side so callers retain full control over streams,
    buffering, and error handling while each chunk is parsed in Rust with the GIL released.

    Args:
        path: A file path (`str`, `bytes`, or `os.PathLike`) or an open readable file-like
            object returning `str` or `bytes` chunks. File paths are opened in binary mode
            and closed automatically; caller-provided file-like objects are left open.
        options: Parsing configuration — an `HtmlOptions`, `XmlOptions`, `"html"`, or `"xml"`.
            Defaults to `"html"`.
        chunk_size: Maximum number of bytes or characters read per iteration (default `10240`).
            Must be greater than `0`.
        capacity: Minimum number of DOM node slots to pre-allocate in the internal arena.
            Use this when you roughly know the document size upfront to avoid arena
            reallocations while parsing large files. Defaults to `0`.

    Returns:
        The parsed `TreeDom`.

    Raises:
        ValueError: If `chunk_size <= 0` or `options` is an unrecognized string.
        TypeError: If `options` has an invalid type.
        OverflowError: If `capacity` is negative.
    """
    if chunk_size <= 0:
        raise ValueError("chunk_size must be greater than 0")

    close = False
    if isinstance(path, (str, bytes, os.PathLike)):
        stream: typing.TextIO | typing.BinaryIO = open(os.fspath(path), "rb")  # noqa: SIM115
        close = True
    else:
        stream = path

    try:
        parser = Parser(options, capacity=capacity)

        while chunk := stream.read(chunk_size):
            parser.process(chunk)

        return parser.finish().into_dom()
    finally:
        if close:
            stream.close()
