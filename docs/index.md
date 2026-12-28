---
title: Home
description: Fast, memory-efficient, thread-safe HTML5 & XML parsing library for Python, written in Rust.
---

<p align="center">
  <img src="assets/logo.png" alt="MarkupEver">
</p>
<p align="center">
  <em>Fast, memory-efficient, thread-safe HTML5 &amp; XML parsing for Python powered by Rust.</em>
</p>

MarkupEver parses HTML5 and XML documents, lets you build and mutate an arena-backed DOM, traverse trees, extract text, query elements with CSS selectors, and serialize back to `str` or `bytes`.

It is built on [html5ever](https://github.com/servo/html5ever), [xml5ever](https://github.com/servo/html5ever/tree/main/xml5ever), and [selectors](https://github.com/servo/stylo/tree/main/selectors), with support for free-threaded Python builds.

<div class="grid cards" markdown>

- :lucide-zap:{ .lg } **Fast**:
  Native Rust parsing, arena-backed DOM storage, and CSS matching powered by `html5ever` and `selectors`. Heavy parsing work runs with the GIL released.
  [Benchmarks :lucide-arrow-up-right:](benchmarks.md)

- :lucide-code-2:{ .lg } **Simple & Typed**:
  Ergonomic Pythonic API with complete type stub-files for autocompletion and static type checking.
  [Getting Started :lucide-arrow-up-right:](getting-started.md)

- :lucide-cpu:{ .lg } **Low Memory**:
  Contiguous arena storage with integer node IDs and optional `capacity` pre-allocation avoids per-node Python object overhead.
  [DOM & Mutation :lucide-arrow-up-right:](dom.md)

- :lucide-target:{ .lg } **CSS Selectors**:
  Query HTML and XML documents using modern CSS selector syntax, including namespaces, combinators, `:scope`, `limit`, and `offset`.
  [CSS Querying :lucide-arrow-up-right:](querying.md)

- :lucide-waves:{ .lg } **Streaming**:
  Feed `str` or `bytes` incrementally via `Parser` or `parse_file()` which is ideal for large documents and network streams.
  [Parsing :lucide-arrow-up-right:](parsing.md)

- :lucide-shield-check:{ .lg } **Thread-safe**:
  `TreeDom`, nodes, and iterators are safe to share across threads and support free-threaded Python (`3.14t` / `3.15t`).
  [Examples :lucide-arrow-up-right:](examples.md)

</div>

## Installation

With **uv**:

```console
uv add markupever
```

Or with **pip**:

```console
pip install markupever
```

Requires **Python 3.10+**.

## Quick Example

### Parse and query

```python
import markupever

html = """
<!DOCTYPE html>
<html lang="en">
  <body>
    <article class="post">
      <h1>Hello, MarkupEver</h1>
      <p>Fast HTML5 parsing from Rust.</p>
    </article>
  </body>
</html>
"""

dom = markupever.parse(html, "html")
title = dom.select_one("article.post > h1")
if title is not None:
    print(title.text())  # Hello, MarkupEver
```

### Build a DOM

```python
from markupever import TreeDom

dom = TreeDom(document_kind="html")
root = dom.root

root.create_doctype("html")
html = root.create_element("html", {"lang": "en"})
body = html.create_element("body")
body.create_text("Hello, world!")

print(dom.serialize())
# <!DOCTYPE html><html lang="en"><body>Hello, world!</body></html>
```

## Where to Go Next

- [Getting Started](getting-started.md): installation options and core concepts.
- [Parsing](parsing.md): `parse()`, `parse_file()`, streaming `Parser`, `HtmlOptions`, and `XmlOptions`.
- [DOM & Mutation](dom.md): working with `TreeDom`, nodes, `QualName`, and `ElementAttrs`.
- [Traversal & Text](traversal.md): tree axes, depth-first traversal, and text extraction.
- [CSS Querying](querying.md): `select()`, `select_one()`, namespaces, and pagination.
- [Serialization](serialization.md): compact/pretty output, `bytes`, and dialect overrides.
- [Examples](examples.md): practical recipes for scraping, streaming, XML, and concurrency.
- [Migration (v0 → v1)](migration.md): upgrading from MarkupEver v0.5.x to v1.0.0.
