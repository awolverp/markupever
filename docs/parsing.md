---
title: Parsing
description: Parse HTML5 and XML from strings, bytes, files, or streams.
---

# Parsing

MarkupEver provides three ways to parse markup into a `TreeDom`:

| API                     | Best for                                                                                            |
| ----------------------- | --------------------------------------------------------------------------------------------------- |
| `markupever.parse`      | Parsing an in-memory `str` or `bytes` document in one call.                                         |
| `markupever.parse_file` | Parsing a file path or open readable stream chunk by chunk.                                         |
| `markupever.Parser`     | Incremental / streaming parsing, collecting parse errors, or inspecting `quirks_mode` and `lineno`. |

All three accept `options` as `"html"`, `"xml"`, an `HtmlOptions` instance, or an `XmlOptions` instance.

## One-Shot Parsing with `parse()`

```python
import markupever

# HTML5 (default)
html_dom = markupever.parse("<h1>Hello</h1>")

# Explicit XML
xml_dom = markupever.parse("<root><item id='1'/></root>", "xml")

# Raw UTF-8 bytes (decoded lossily in Rust)
bytes_dom = markupever.parse(b"<p>caf\xc3\xa9</p>", "html")
```

Passing `bytes` skips Python-side decoding and feeds the byte stream directly into Rust's lossy UTF-8 decoder (invalid byte sequences become `U+FFFD`).

### Pre-allocating Arena Capacity

If you know roughly how many nodes a large document contains, pass `capacity` to reduce internal arena reallocations:

```python
dom = markupever.parse(large_html, "html", capacity=50_000)
```

Passing a negative `capacity` raises `OverflowError`.

!!! note "Auto-estimate"

    `markupever.parse` will auto-estimates `capacity` when is `0`.

## Parsing Files and Streams with `parse_file()`

`parse_file()` reads chunks on the Python side (so you keep full control over streams and buffering) and parses each chunk in Rust with the GIL released:

```python
from pathlib import Path
import io
import markupever

# From a path (str, bytes, or os.PathLike), opened in binary mode and closed automatically
dom = markupever.parse_file(Path("page.html"), "html")

# From an open file-like object (text or binary), left open for the caller
stream = io.BytesIO(b"<root><ok/></root>")
xml_dom = markupever.parse_file(stream, "xml", chunk_size=4096)
```

- `chunk_size` defaults to `10240` bytes/characters and must be greater than `0` (otherwise `ValueError` is raised).
- Split multi-byte UTF-8 sequences across chunk boundaries are buffered and decoded correctly.

## Streaming Parsing with `Parser`

Use `Parser` when data arrives incrementally (for example from an HTTP response) or when you need parser diagnostics:

```python
from markupever import Parser

parser = Parser("html")
parser.process("<!DOCTYPE html>")
parser.process("<html><body>")
parser.process(b"<p>Streamed content</p>")
parser.process("</body></html>")
parser.finish()

print(parser.quirks_mode)  # "off"
print(parser.lineno)  # 1
print(parser.errors())  # []

dom = parser.into_dom()
```

Methods support chaining:

```python
from markupever import Parser

dom = Parser("html").process("<div>Hi</div>").finish().into_dom()
```

### Writable File-Like Interface

`Parser` also implements `write()` (returning the number of characters or bytes written) and `writable()` (returning `not parser.is_finished`), so you can pass it to code expecting a writable sink:

```python
from markupever import Parser

parser = Parser("html")
assert parser.writable()
written = parser.write("<p>hello</p>")
assert written == 12
parser.finish()
assert not parser.writable()
dom = parser.into_dom()
```

### Parser Lifecycle

| Property / Method       | Before `finish()`     | After `finish()`                   | After `into_dom()`    |
| ----------------------- | --------------------- | ---------------------------------- | --------------------- |
| `is_finished`           | `False`               | `True`                             | `True`                |
| `is_converted`          | `False`               | `False`                            | `True`                |
| `writable()`            | `True`                | `False`                            | `False`               |
| `process()` / `write()` | Allowed               | Raises `RuntimeError`              | Raises `RuntimeError` |
| `finish()`              | Allowed               | Raises `RuntimeError`              | Raises `RuntimeError` |
| `errors()`              | Raises `RuntimeError` | Returns `list[str]`                | Raises `RuntimeError` |
| `into_dom()`            | Raises `RuntimeError` | Consumes parser, returns `TreeDom` | Raises `RuntimeError` |

Call `errors()` **after** `finish()` and **before** `into_dom()`.

!!! warning "Thread affinity"

    A `Parser` instance is bound to the thread that created it. Using it from another thread raises an error. Create one `Parser` per thread for concurrent streaming.

## `HtmlOptions`

`HtmlOptions` is an immutable configuration object for HTML5 parsing:

```python
from markupever import HtmlOptions, parse

opts = HtmlOptions(
    full_document=None,
    exact_errors=False,
    discard_bom=True,
    profile=False,
    iframe_srcdoc=False,
    drop_doctype=False,
    quirks_mode="off",
    fragment_context=None,
    scripting_enabled=True,
)
```

| Option              | Default | Description                                                                                                                                                                                                                                                         |
| ------------------- | ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `full_document`     | `None`  | Parses as a complete document (`True`) with synthetic `<html>`, `<head>`, and `<body>`, or as a fragment (`False`). Defaults to `True`, or `False` when `fragment_context` is provided. Combining `full_document=True` with `fragment_context` raises `ValueError`. |
| `exact_errors`      | `False` | Reports all spec-defined HTML5 parse errors, including ones requiring extra bookkeeping (slightly slower).                                                                                                                                                          |
| `discard_bom`       | `True`  | Strips a leading `U+FEFF` byte order mark at stream start.                                                                                                                                                                                                          |
| `profile`           | `False` | Prints tokenizer state timing diagnostics to stdout when parsing finishes.                                                                                                                                                                                          |
| `iframe_srcdoc`     | `False` | Parses input as an `<iframe srcdoc>` document (allows omitting a doctype without triggering quirks mode).                                                                                                                                                           |
| `drop_doctype`      | `False` | Omits `<!DOCTYPE ...>` nodes from the resulting DOM (quirks-mode detection still runs first).                                                                                                                                                                       |
| `quirks_mode`       | `"off"` | Initial tree-builder quirks mode: `"off"`, `"limited"`, or `"full"`. Useful for fragment parsing without a doctype.                                                                                                                                                 |
| `fragment_context`  | `None`  | Context element for fragment parsing (e.g., `"tbody"`, `"select"`, or `QualName("svg", "svg")`). Bare strings default to the HTML namespace. When `None` and `full_document=False`, defaults to `<body>`.                                                           |
| `scripting_enabled` | `True`  | When `True`, `<noscript>` contents are parsed as raw text (matching browsers with JS enabled). Set `False` to parse `<noscript>` contents as HTML elements.                                                                                                         |

### Fragment Parsing

When inserting or inspecting HTML snippets without `<html>`/`<body>` wrappers, pass `fragment_context` or `full_document=False`:

```python
from markupever import HtmlOptions, QualName, parse

# Default <body> fragment context
frag = parse("<p>One</p><p>Two</p>", HtmlOptions(full_document=False))
print(frag.serialize())  # <p>One</p><p>Two</p>

# Table row context, keeps <tr><td> intact instead of stripping them
rows = parse("<tr><td>Cell</td></tr>", HtmlOptions(fragment_context="tbody"))
print(rows.serialize())  # <tr><td>Cell</td></tr>

# SVG fragment context
svg = parse("<circle r='10'/>", HtmlOptions(fragment_context=QualName("svg", "svg")))
circle = svg.select_one("svg|circle")
assert circle is not None
print(circle.name.ns)  # http://www.w3.org/2000/svg
```

### Parsing `<noscript>` Contents

```python
from markupever import HtmlOptions, parse

html = "<body><noscript><img src='pixel.gif'></noscript></body>"

dom = parse(html, HtmlOptions(scripting_enabled=False))
assert dom.select_one("noscript img") is not None
```

### Collecting Parse Errors

```python
from markupever import HtmlOptions, Parser

parser = Parser(HtmlOptions(exact_errors=True))
parser.process("<p><b></p></b>").finish()
print(parser.errors())
```

## `XmlOptions`

`XmlOptions` is an immutable configuration object for XML parsing:

```python
from markupever import XmlOptions, Parser

opts = XmlOptions(
    exact_errors=False,
    discard_bom=True,
    profile=False,
)

parser = Parser(opts)
parser.process("<root><item/></root>").finish()
print(parser.errors())  # []
dom = parser.into_dom()
```

| Option         | Default | Description                                                                |
| -------------- | ------- | -------------------------------------------------------------------------- |
| `exact_errors` | `False` | Reports all parse errors detected by the XML tokenizer (slightly slower).  |
| `discard_bom`  | `True`  | Strips a single leading `U+FEFF` byte order mark at stream start.          |
| `profile`      | `False` | Prints tokenizer state timing diagnostics to stdout when parsing finishes. |

!!! note "XML prolog BOM behavior"

    When `discard_bom=False`, a leading `U+FEFF` is forwarded to `xml5ever`, whose tree builder drops non-whitespace character data in the document prolog (recording `"Unexpected element in start phase"` in `parser.errors()`). Setting `discard_bom=True` (the default) strips the leading BOM cleanly without emitting a parse error. Mid-document `U+FEFF` characters are preserved in both modes.

!!! note "XML parser metadata"

    For XML documents, `parser.quirks_mode` is always `"off"` and `parser.lineno` is always `1`.
