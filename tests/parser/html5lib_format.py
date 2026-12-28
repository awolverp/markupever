from dataclasses import dataclass
from pathlib import Path

from markupever import BaseNode, Comment, Doctype, Element, QualName, Text, TreeDom

_HEADERS = frozenset(
    {
        "#data",
        "#description",
        "#errors",
        "#new-errors",
        "#document-fragment",
        "#script-on",
        "#script-off",
        "#document",
    }
)


@dataclass(frozen=True)
class TreeTestCase:
    filename: str
    index: int
    data: str
    expected: str
    fragment_context: str | None
    scripting: bool | None

    @property
    def test_id(self) -> str:
        return f"{self.filename}#{self.index}"


def parse_dat_file(path: Path) -> list[TreeTestCase]:
    """Parses a single html5lib/WPT `.dat` tree-construction fixture file."""
    text = path.read_bytes().decode("utf-8")
    lines = text.split("\n")
    cases: list[TreeTestCase] = []

    section: str | None = None
    buffers: dict[str, list[str]] = {}
    scripting: bool | None = None
    index = 0

    def flush() -> None:
        nonlocal index, buffers, scripting

        if "#data" not in buffers or "#document" not in buffers:
            buffers = {}
            scripting = None
            return

        data = "\n".join(buffers["#data"])
        doc_lines = list(buffers["#document"])
        while doc_lines and doc_lines[-1] == "":
            doc_lines.pop()

        expected = "\n".join(doc_lines)
        frag_lines = buffers.get("#document-fragment")
        fragment_context = frag_lines[0].strip() if frag_lines else None

        cases.append(
            TreeTestCase(
                filename=path.name,
                index=index,
                data=data,
                expected=expected,
                fragment_context=fragment_context,
                scripting=scripting,
            )
        )
        index += 1
        buffers = {}
        scripting = None

    for line in lines:
        if line in _HEADERS:
            if line == "#data" and "#document" in buffers:
                flush()

            if line == "#script-on":
                scripting = True
                section = None

            elif line == "#script-off":
                scripting = False
                section = None

            else:
                section = line
                buffers[section] = []

        elif section is not None:
            buffers[section].append(line)

    if buffers:
        flush()

    return cases


def parse_fragment_context(spec: str) -> QualName:
    """Converts an html5lib `#document-fragment` context string to a `QualName`."""
    parts = spec.split()

    if len(parts) == 2:
        ns, local = parts
        return QualName(local, ns)

    return QualName(spec, "html")


def _attr_display_name(key: QualName) -> str:
    if key.ns == "http://www.w3.org/1999/xlink":
        return f"xlink {key.local}"

    if key.ns == "http://www.w3.org/XML/1998/namespace":
        return f"xml {key.local}"

    if key.ns == "http://www.w3.org/2000/xmlns/":
        return "xmlns" if key.local == "xmlns" else f"xmlns {key.local}"

    return key.local


def _format_node(node: BaseNode, depth: int, out: list[str]) -> None:
    indent = "  " * depth
    if isinstance(node, Doctype):
        if node.public_id or node.system_id:
            out.append(f'| {indent}<!DOCTYPE {node.name} "{node.public_id}" "{node.system_id}">')
        else:
            out.append(f"| {indent}<!DOCTYPE {node.name}>")

    elif isinstance(node, Comment):
        out.append(f"| {indent}<!-- {node.content} -->")

    elif isinstance(node, Text):
        out.append(f'| {indent}"{node.content}"')

    elif isinstance(node, Element):
        if node.name.ns == "http://www.w3.org/2000/svg":
            tag = f"svg {node.name.local}"

        elif node.name.ns == "http://www.w3.org/1998/Math/MathML":
            tag = f"math {node.name.local}"

        else:
            tag = node.name.local

        out.append(f"| {indent}<{tag}>")

        attr_indent = "  " * (depth + 1)
        attrs = [(_attr_display_name(k), v) for k, v in node.attrs.to_dict().items()]
        attrs.sort(key=lambda item: item[0])

        for name, value in attrs:
            out.append(f'| {attr_indent}{name}="{value}"')

        if node.template:
            out.append(f"| {attr_indent}content")
            child_depth = depth + 2
        else:
            child_depth = depth + 1

        for child in node.children():
            _format_node(child, child_depth, out)


def format_dom_as_html5lib(dom: TreeDom) -> str:
    """Formats a `TreeDom` in the exact html5lib/WPT tree-construction format."""
    out: list[str] = []
    for child in dom.root.children():
        _format_node(child, 0, out)

    return "\n".join(out)
