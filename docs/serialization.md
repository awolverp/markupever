---
title: Serialization
description: Serialize DOM trees and subtrees to compact or pretty-printed str or bytes.
---

# Serialization

Both `TreeDom` and `BaseNode` provide `serialize()` and `serialize_bytes()`:

```python
serialize(indent=0, *, include_self=True, document_kind=None) -> str
serialize_bytes(indent=0, *, include_self=True, document_kind=None) -> bytes
```

| Parameter | Default | Description |
| --- | --- | --- |
| `indent` | `0` | Spaces per indentation level for pretty-printing. `0` disables pretty-printing (compact output). |
| `include_self` | `True` | When `True`, serializes the node itself and its descendants. When `False`, serializes only its children (like `innerHTML`). |
| `document_kind` | `None` | Output dialect override: `"html"`, `"xml"`, or `"unknown"`. When `None`, uses `dom.document_kind`. |

## Compact vs Pretty Output

```python
import markupever

dom = markupever.parse("<!DOCTYPE html><html><body><div><p>Hi</p><br></div></body></html>")

# Compact (default)
print(dom.serialize())
# <!DOCTYPE html><html><head></head><body><div><p>Hi</p><br></div></body></html>

# Pretty-printed with 2-space indent
print(dom.serialize(indent=2))
```

## Serializing to `bytes`

Use `serialize_bytes()` when writing directly to sockets, files, or HTTP responses to avoid creating an intermediate Python `str`:

```python
import markupever

dom = markupever.parse("<p>café</p>")
raw = dom.serialize_bytes()
assert isinstance(raw, bytes)
```

## Inner Markup (`include_self=False`)

```python
import markupever

dom = markupever.parse('<div id="box"><b>Hello</b> world</div>')
box = dom.select_one("#box")
assert box is not None

print(box.serialize())  # <div id="box"><b>Hello</b> world</div>
print(box.serialize(include_self=False))  # <b>Hello</b> world
```

## Dialect Overrides (`document_kind`)

Pass `document_kind` to change serialization rules without mutating `dom.document_kind`:

```python
import markupever

dom = markupever.parse("<p>One<br>Two</p>")

# Default (HTML): void element <br> has no closing tag
print(dom.serialize(document_kind="html"))

# XML: adds explicit closing tags and namespace declarations
print(dom.serialize(document_kind="xml"))
# <html xmlns="http://www.w3.org/1999/xhtml"><head></head><body><p>One<br></br>Two</p></body></html>
```

When building a tree manually with `TreeDom()`, set `document_kind="html"` or `document_kind="xml"` on construction (or assign `dom.document_kind`) so you don't need to pass it on every `serialize()` call.
