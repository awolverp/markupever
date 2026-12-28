---
title: DOM & Mutation
description: Work with TreeDom, node types, QualName, ElementAttrs, and tree mutations.
---

# DOM & Mutation

## `TreeDom`

`TreeDom` is the arena-backed container that owns every node in a document:

```python
from markupever import TreeDom

dom = TreeDom(
    capacity=64,
    namespaces=[("furn", "https://furniture.example")],
    document_kind="html",  # "unknown" (default), "html", or "xml"
    quirks_mode="off",  # "off" (default), "limited", or "full"
)
```

Key properties and methods:

| Member                                            | Description                                                                   |
| ------------------------------------------------- | ----------------------------------------------------------------------------- |
| `dom.root`                                        | The root `Document` node.                                                     |
| `dom.document_kind`                               | Read/write dialect: `"html"`, `"xml"`, or `"unknown"`.                        |
| `dom.quirks_mode`                                 | Read/write HTML quirks mode: `"off"`, `"limited"`, or `"full"`.               |
| `dom.namespaces()`                                | Returns active `(prefix, namespace_uri)` bindings as `list[tuple[str, str]]`. |
| `dom.live_count()`                                | Number of live (non-removed) nodes currently in the arena.                    |
| `len(dom)`                                        | Total arena slot count, **including** removed slots waiting for reuse.        |
| `iter(dom)`                                       | Iterates all live nodes in arena storage order (including orphans).           |
| `dom.select(...)` / `dom.select_one(...)`         | Convenience wrappers for querying from `dom.root`.                            |
| `dom.serialize(...)` / `dom.serialize_bytes(...)` | Convenience wrappers for serializing `dom.root`.                              |

!!! note "Automatic `document_kind` on hand-built trees"

    `TreeDom()` starts with `document_kind="unknown"`. When creating an HTML or XML tree manually, pass `document_kind="html"` or `document_kind="xml"` so dialect-specific serialization rules (such as HTML void elements) apply automatically.

## Node Hierarchy

Every node inherits from `BaseNode`:

| Class                   | Key attributes / properties                                                                 |
| ----------------------- | ------------------------------------------------------------------------------------------- |
| `Document`              | Root node of the tree. Supports `create_*()` and `insert()` with `"append"` or `"prepend"`. |
| `Element`               | `name: QualName`, `attrs: ElementAttrs`, `id: str                                           | None`, `class_list: list[str]`, `template: bool`, `mathml_annotation_xml_integration_point: bool`. Supports `create_*()`and`insert()`with`"append"`, `"prepend"`, `"before"`, or `"after"`. |
| `Text`                  | `content: str` (read/write).                                                                |
| `Comment`               | `content: str` (read/write).                                                                |
| `Doctype`               | `name: str`, `public_id: str`, `system_id: str` (all read/write).                           |
| `ProcessingInstruction` | `target: str`, `data: str` (all read/write).                                                |

All nodes also expose `node.treedom` (the owning `TreeDom`), tree navigation properties (`parent`, `prev_sibling`, `next_sibling`, `first_child`, `last_child`, `has_children`, `has_siblings`), traversal/text/query methods, serialization methods, and `remove()` / `remove_children()`.

## `QualName`

`QualName` represents a qualified tag or attribute name consisting of a `local` name, a resolved namespace URI `ns`, and an optional `prefix`:

```python
from markupever import QualName

# Plain unnamespaced name (also accepted as a plain str)
plain = QualName("div")

# Built-in namespace shortcuts
html_p = QualName("p", "html")  # http://www.w3.org/1999/xhtml
svg_rect = QualName("rect", "svg")  # http://www.w3.org/2000/svg
math_mi = QualName("mi", "mathml")  # http://www.w3.org/1998/Math/MathML
xml_lang = QualName("lang", "xml", "xml")  # http://www.w3.org/XML/1998/namespace

# Custom namespace URI
furn_table = QualName("table", "https://furniture.example", "furn")
print(furn_table.local)  # "table"
print(furn_table.ns)  # "https://furniture.example"
print(furn_table.prefix)  # "furn"
```

Supported namespace shortcuts in `QualName(...)`: `"html"`, `"xhtml"`, `"xml"`, `"xmlns"`, `"xlink"`, `"svg"`, `"mathml"`, `"math"`, `"*"`, `""`, or any custom namespace URI string.

### Copying and Comparing `QualName`

`QualName` is immutable and hashable. Use `copy_with()` to derive a variant:

```python
from markupever import QualName

q1 = QualName("div", "html")
q2 = q1.copy_with(local="span")
print(q2)  # QualName(ns="http://www.w3.org/1999/xhtml", local="span")

# Unnamespaced QualNames compare and hash identically to str
assert QualName("id") == "id"
assert hash(QualName("id")) == hash("id")
```

Note that `copy_with(ns=...)` uses `"mathml"` (not `"math"`) for MathML.

## `ElementAttrs`

`element.attrs` returns a live, dict-like view over an element's attributes. Attributes are deduplicated by expanded name (`ns` + `local`); the `prefix` is ignored for lookups, updates, and removals.

```python
import markupever

dom = markupever.parse('<a href="https://example.com" class="btn primary">Go</a>')
link = dom.select_one("a")
assert link is not None

attrs = link.attrs
print(len(attrs))  # 2
print("href" in attrs)  # True
print(attrs["href"])  # https://example.com
print(attrs.get("title", "none"))  # none

# Mutate live
attrs["rel"] = "noopener"
attrs["target"] = "_blank"
del attrs["target"]
old = attrs.pop("rel")
print(old)  # noopener

# Copy to a regular dict (keys are QualName instances in insertion order)
print(attrs.to_dict())

# Replace all attributes at once
link.attrs = {"href": "https://example.org", "data-id": "42"}
# Also accepts a list/tuple/set of (key, value) pairs or another ElementAttrs
link.attrs = [("href", "https://example.net"), ("class", "nav")]

# Remove all attributes
attrs.clear()
```

### `id` and `class_list` Shortcuts

For reading `id` and CSS classes, `Element` provides faster, cached properties:

```python
import markupever

dom = markupever.parse('<div id="hero" class="card  featured card"></div>')
div = dom.select_one("div")
assert div is not None

print(div.id)  # "hero" (falls back to xml:id when unnamespaced id is absent)
print(div.class_list)  # ['card', 'featured', 'card'] (read-only snapshot)
```

## Creating Nodes

`Document` and `Element` expose five factory methods:

- `create_doctype(name, public_id="", system_id="", *, position="append")`
- `create_comment(content, *, position="append")`
- `create_text(content, *, position="append")`
- `create_element(name, attrs=..., template=False, mathml_annotation_xml_integration_point=False, *, position="append")`
- `create_processing_instruction(data, target, *, position="append")`

Valid `position` values:

- On `Document`: `"append"` (default), `"prepend"`
- On `Element`: `"append"` (default), `"prepend"`, `"before"`, `"after"`

```python
from markupever import QualName, TreeDom

dom = TreeDom(document_kind="html")
root = dom.root

root.create_doctype("html")
html = root.create_element(QualName("html", "html"), {"lang": "en"})
body = html.create_element(QualName("body", "html"))
p = body.create_element(QualName("p", "html"))
p.create_text("Main paragraph")

# Insert siblings relative to an element
p.create_comment("note", position="before")
p.create_element(QualName("hr", "html"), position="after")

print(dom.serialize())
# <!DOCTYPE html><html lang="en"><body><!--note--><p>Main paragraph</p><hr></body></html>
```

!!! note "Tag name casing"

    `create_element()` preserves the tag name verbatim (`QualName("P", "html")` stays `"P"`). Use lowercase tag names when building HTML documents manually. `parse()` follows HTML5 casing rules automatically.

## Inserting Nodes Across DOMs with `insert()`

Use `insert(source, *, position="append")` to move nodes from another `TreeDom` or `BaseNode` into the current DOM **without cloning**:

- When `source` is a `TreeDom` or `Document`, its root's direct children (and their subtrees) are moved; the source `Document` stays alive and empty.
- When `source` is a non-`Document` node, that node and its descendants are moved and removed from `source`'s DOM.
- `source` must belong to a **different** `TreeDom` (same-DOM `insert()` raises `ValueError`).

```python
import markupever
from markupever import HtmlOptions

page = markupever.parse("<html><body><div id='slot'></div></body></html>")
snippet = markupever.parse(
    "<p>Injected</p><span>content</span>",
    HtmlOptions(full_document=False),
)

slot = page.select_one("#slot")
assert slot is not None
slot.insert(snippet, position="append")

print(slot.serialize())  # <div id="slot"><p>Injected</p><span>content</span></div>
print(snippet.live_count())  # 1 (only the empty Document root remains)
```

## Removing Nodes

- `node.remove()` removes `node` and all of its descendants from the tree. Raises `ValueError` on the root `Document` node and `RuntimeError` if already removed.
- `node.remove_children()` removes all children and descendants while keeping `node` itself alive (safe on `Document`).

```python
import markupever

dom = markupever.parse("<div><span>a</span><b>b</b></div>", "html")
div = dom.select_one("div")
assert div is not None

before_live = dom.live_count()
before_slots = len(dom)

div.remove_children()

assert dom.live_count() < before_live
assert len(dom) == before_slots  # arena slots are kept for reuse
```

Accessing or mutating attributes/children through a handle to a removed node (or its `ElementAttrs` view) raises `RuntimeError`.
