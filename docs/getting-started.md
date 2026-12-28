---
title: Getting Started
description: Install MarkupEver and learn the core building blocks.
---

# Getting Started

## Installation

Install MarkupEver from PyPI using your preferred tool:

=== "pip"

    ```console
    pip install markupever
    ```

=== "uv"

    ```console
    uv add markupever
    ```

### Supported Python Versions

- **CPython** `3.10`, `3.11`, `3.12`, `3.13`, `3.14`, `3.15`, `3.14t`, `3.15t`
- **PyPy** `3.11`

## Core Concepts

MarkupEver is built around a small set of Rust-backed types exported directly from the top-level `markupever` package:

#### `TreeDom`:

The owning arena-backed DOM tree. It stores document metadata (`document_kind` and `quirks_mode`), active namespace bindings, and every node in a contiguous arena.

#### Nodes (`BaseNode` subclasses)

Lightweight handles referencing slots inside a `TreeDom`:

- `Document` (the tree root, accessible via `dom.root`)
- `Element` (HTML, XML, SVG, or MathML elements)
- `Text`
- `Comment`
- `Doctype`
- `ProcessingInstruction`

#### `QualName`

An immutable qualified name (`local`, `ns`, optional `prefix`) used for element tags and attributes.

#### `ElementAttrs`

A live, dict-like view over an element's attributes (`element.attrs`).

#### `Parser`

A streaming parser for incremental `str` or `bytes` input, paired with `HtmlOptions` and `XmlOptions`.

#### Iterators

Lazy Rust iterators for traversal (`Children`, `Ancestors`, `Descendants`, `Traverse`, `Strings`, etc.) and CSS queries (`Select`).

## First Walkthrough

This short script parses a markup snippet, inspects elements, edits the tree, and serializes the result:

```python
import markupever

html = """
<!DOCTYPE html>
<html>
  <body>
    <ul id="items">
      <li class="item">Alpha</li>
      <li class="item">Beta</li>
    </ul>
  </body>
</html>
"""

# 1. Parse into a TreeDom
dom = markupever.parse(html, "html")

# 2. Query with CSS selectors
items = list(dom.select("#items > li.item"))
print([item.text() for item in items])  # ['Alpha', 'Beta']

# 3. Mutate the DOM
ul = dom.select_one("#items")
if ul is not None:
    new_item = ul.create_element("li", {"class": "item new"})
    new_item.create_text("Gamma")

# 4. Serialize back to HTML
print(dom.serialize(indent=2))
```

## Thread Safety

- **`TreeDom`, nodes, `ElementAttrs`, and iterators** are safe to share across threads.
- **`Parser`** is intentionally thread-bound: use a `Parser` instance only from the thread that created it. For concurrent parsing across threads, create one `Parser` per thread or call `markupever.parse()`.
- **`parse()` and `Parser.process()` / `Parser.finish()`** release the GIL while tokenizing and building the DOM in Rust.

## Next Steps

- Learn every parsing option and streaming pattern in [Parsing](parsing.md).
- Explore building and mutating trees in [DOM & Mutation](dom.md).
- Learn tree axes and text extraction in [Traversal & Text](traversal.md).
