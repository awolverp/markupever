---
title: Migration (v0 → v1)
description: Guide for upgrading from MarkupEver v0.5.x to v1.0.0.
---

# Migration from v0 to v1

MarkupEver **v1.0.0** is a ground-up Rust-first rewrite. Classes, iterators, CSS selectors, and the parser are exposed directly from Rust via PyO3 (no Python wrapper layer), with support for free-threaded Python builds (`3.14t` / `3.15t`) and complete type stubs.

Requires **Python 3.10+**.

## Quick Checklist

- [ ] Replace `markupever.dom.*` / `markupever.iterators.*` imports with top-level `from markupever import ...`.
- [ ] Replace `QUIRKS_MODE_*` integers with `"full"`, `"limited"`, or `"off"`.
- [ ] Replace `ordering=Ordering.*` with `position="append" | "prepend" | "after" | "before"`.
- [ ] Change `dom.root()` → `dom.root` and `node.tree()` → `node.treedom`.
- [ ] Change `node.detach()` → `node.remove()` and `node.attach(...)` → `node.insert(...)`.
- [ ] Update `element.attrs` usage from list-like `AttrsList` to dict-like `ElementAttrs`.
- [ ] Replace `is_html=...` in `serialize()` / `serialize_bytes()` with keyword-only `document_kind="html" | "xml" | "unknown"`.
- [ ] Pass `capacity=...` to `TreeDom(...)`, `parse(...)`, `parse_file(...)`, or `Parser(...)` instead of `TreeDom.with_capacity(...)`.

---

## Imports & Removed Symbols

All public types and functions are exported directly from `markupever`:

| v0.5.x                                                   | v1.0.0                                                   |
| -------------------------------------------------------- | -------------------------------------------------------- |
| `from markupever.dom import Element, TreeDom, ...`       | `from markupever import Element, TreeDom, ...`           |
| `from markupever.iterators import Children, Select, ...` | `from markupever import Children, Select, ...`           |
| `markupever.QUIRKS_MODE_FULL` / `_LIMITED` / `_OFF`      | `"full"` / `"limited"` / `"off"`                         |
| `markupever.dom.Ordering`                                | `position="append" \| "prepend" \| "after" \| "before"`  |
| `markupever.dom.AttrsList`                               | `markupever.ElementAttrs`                                |
| `markupever.__version__` / `markupever.__author__`       | Removed (use `importlib.metadata.version("markupever")`) |

---

## Quirks Mode Constants → String Literals

Integer constants are replaced by string literals across `HtmlOptions`, `Parser`, and `TreeDom`:

| v0.5.x                      | v1.0.0      |
| --------------------------- | ----------- |
| `QUIRKS_MODE_FULL` (`0`)    | `"full"`    |
| `QUIRKS_MODE_LIMITED` (`1`) | `"limited"` |
| `QUIRKS_MODE_OFF` (`2`)     | `"off"`     |

=== "v0.5.x"

    ```python
    from markupever import HtmlOptions, Parser, QUIRKS_MODE_FULL

    opts = HtmlOptions(quirks_mode=QUIRKS_MODE_FULL)
    parser = Parser(opts)
    parser.process("<p>hi</p>").finish()
    assert parser.quirks_mode == QUIRKS_MODE_FULL
    ```

=== "v1.0.0"

    ```python
    from markupever import HtmlOptions, Parser

    opts = HtmlOptions(quirks_mode="full")
    parser = Parser(opts)
    parser.process("<p>hi</p>").finish()
    assert parser.quirks_mode == "full"
    ```

---

## `Ordering` Enum → `position` String

The `ordering` keyword argument and `Ordering` enum are replaced by `position: str`:

| v0.5.x                      | v1.0.0                        | Allowed on            |
| --------------------------- | ----------------------------- | --------------------- |
| `ordering=Ordering.APPEND`  | `position="append"` (default) | `Document`, `Element` |
| `ordering=Ordering.PREPEND` | `position="prepend"`          | `Document`, `Element` |
| `ordering=Ordering.AFTER`   | `position="after"`            | `Element` only        |
| `ordering=Ordering.BEFORE`  | `position="before"`           | `Element` only        |

=== "v0.5.x"

    ```python
    from markupever.dom import Ordering, TreeDom

    dom = TreeDom()
    root = dom.root()
    p = root.create_element("p", ordering=Ordering.APPEND)
    p.create_comment("note", ordering=Ordering.BEFORE)
    ```

=== "v1.0.0"

    ```python
    from markupever import TreeDom

    dom = TreeDom(document_kind="html")
    root = dom.root
    p = root.create_element("p", position="append")
    p.create_comment("note", position="before")
    ```

---

## `TreeDom`

| v0.5.x                                     | v1.0.0                                      | Notes                                                                    |
| ------------------------------------------ | ------------------------------------------- | ------------------------------------------------------------------------ |
| `dom.root()`                               | `dom.root`                                  | Now a property instead of a method.                                      |
| `TreeDom.with_capacity(n, namespaces=...)` | `TreeDom(capacity=n, namespaces=...)`       | Consolidated into `__new__`.                                             |
| `TreeDom(raw=...)`                         | Removed                                     | No Python wrapper layer in v1.                                           |
| `namespaces={"p": "uri"}`                  | `namespaces=[("p", "uri")]`                 | Accepts any `Iterable[tuple[str, str]]`.                                 |
| `dom.namespaces() -> dict[str, str]`       | `dom.namespaces() -> list[tuple[str, str]]` | Supports multiple namespaces per prefix in insertion order.              |
| _(none)_                                   | `dom.document_kind`                         | Read/write `"unknown"` (default), `"html"`, or `"xml"`.                  |
| _(none)_                                   | `dom.quirks_mode`                           | Read/write `"off"` (default), `"limited"`, or `"full"`.                  |
| _(none)_                                   | `dom.live_count()`                          | Counts only non-removed nodes (`len(dom)` still includes removed slots). |

!!! tip "Set `document_kind` on hand-built DOMs"

    `TreeDom()` defaults to `document_kind="unknown"`. Pass `document_kind="html"` or `document_kind="xml"` when creating a DOM from scratch so dialect-specific serialization rules (such as HTML void elements) apply automatically.

---

## Nodes (`BaseNode` & Subclasses)

| v0.5.x                                  | v1.0.0                                                                               | Notes                                                                                                                                    |
| --------------------------------------- | ------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------- |
| `node.tree()`                           | `node.treedom`                                                                       | Property. `node.tree` still exists as a **deprecated property**.                                                                         |
| `node.detach()`                         | `node.remove()`                                                                      | Removes `node` and its descendants. Raises `ValueError` on `Document`, `RuntimeError` if already removed.                                |
| _(none)_                                | `node.remove_children()`                                                             | Removes all descendants while keeping `node` alive (safe on `Document`).                                                                 |
| `node.attach(other, ordering=...)`      | `node.insert(source, position=...)`                                                  | Cross-DOM move without cloning. `source` may be a `TreeDom` or `BaseNode` from a **different** `TreeDom` (same-DOM raises `ValueError`). |
| `node.strings(strip=False)`             | `node.strings(strip=False, *, include_self=True, include_comments=False)`            | Returns a `Strings` iterator.                                                                                                            |
| `node.text(separator="", strip=False)`  | `node.text(separator="", strip=False, *, include_self=True, include_comments=False)` | Now supports `include_self` and `include_comments`.                                                                                      |
| `Text` / `Comment` `<`, `<=`, `>`, `>=` | Removed                                                                              | Ordering comparisons removed; `==` / `!=` check owning DOM, node type, and value.                                                        |

```python
import markupever
from markupever import HtmlOptions

page = markupever.parse("<html><body><div id='slot'></div></body></html>")
snippet = markupever.parse("<p>Moved</p>", HtmlOptions(full_document=False))

slot = page.select_one("#slot")
assert slot is not None
slot.insert(snippet, position="append")

print(slot.serialize())  # <div id="slot"><p>Moved</p></div>
print(snippet.live_count())  # 1 (empty Document root remains)
```

!!! note "Verbatim tag names in `create_element()`"

    `create_element()` keeps the tag name as given (`QualName("P", "html")` stays `"P"`). Use lowercase names when building HTML documents manually; `parse()` still follows HTML5 casing rules.

---

## Attributes: `AttrsList` → `ElementAttrs`

`element.attrs` is now a deduplicated, dict-like live view (`ElementAttrs`). Attributes are unique by expanded name (`ns` + `local`); the `prefix` is ignored for lookups, updates, and removals.

| v0.5.x (`AttrsList`)                                                                 | v1.0.0 (`ElementAttrs`)                   |
| ------------------------------------------------------------------------------------ | ----------------------------------------- |
| `attrs["href"]`                                                                      | `attrs["href"]`                           |
| `attrs[0]` (integer index)                                                           | Removed                                   |
| `attrs["k"] = "v"`                                                                   | `attrs["k"] = "v"`                        |
| `attrs[0] = ("k", "v")`                                                              | Removed                                   |
| `attrs.get(key, default=None, start=0)`                                              | `attrs.get(key, default=None)`            |
| `attrs.pop(index=-1) -> tuple[QualName, str]`                                        | `attrs.pop(key[, default]) -> str`        |
| `del attrs[key]`                                                                     | `del attrs[key]`                          |
| `attrs.remove(key)`                                                                  | `del attrs[key]` or `attrs.pop(key)`      |
| `attrs.clear()`                                                                      | `attrs.clear()`                           |
| `iter(attrs)`                                                                        | Yields `QualName` keys in insertion order |
| `dict(attrs.items())`                                                                | `attrs.to_dict()` (`dict[QualName, str]`) |
| `append`, `insert`, `dedup`, `reverse`, `extend`, `index`, `items`, `keys`, `values` | Removed                                   |

Assigning `element.attrs = ...` accepts an `ElementAttrs`, a `dict`, or a `list` / `tuple` / `set` of `(QualName | str, str)` pairs:

```python
import markupever

dom = markupever.parse('<a href="https://example.com" class="btn">Read</a>')
link = dom.select_one("a")
assert link is not None

link.attrs["rel"] = "noopener"
old_class = link.attrs.pop("class")
assert old_class == "btn"
print(link.attrs.to_dict())
```

---

## `QualName`

- `q.copy()` is deprecated. Use `q.copy_with(...)` instead.
- `QualName.__hash__` now matches `hash(str)` for unnamespaced names, so `QualName("id")` and `"id"` interoperate properly in `dict` and `set`.

```python
from markupever import QualName

q = QualName("div", "html").copy_with(local="span")
assert q == QualName("span", "html")
assert hash(QualName("id")) == hash("id")
```

---

## Serialization

`serialize()` and `serialize_bytes()` replaced `is_html` with keyword-only `document_kind`, and made `include_self` keyword-only:

| v0.5.x                                                       | v1.0.0                                                                |
| ------------------------------------------------------------ | --------------------------------------------------------------------- |
| `serialize(indent=0, is_html=None, include_self=True)`       | `serialize(indent=0, *, include_self=True, document_kind=None)`       |
| `serialize_bytes(indent=0, is_html=None, include_self=True)` | `serialize_bytes(indent=0, *, include_self=True, document_kind=None)` |
| `is_html=True`                                               | `document_kind="html"`                                                |
| `is_html=False`                                              | `document_kind="xml"`                                                 |
| `is_html=None`                                               | `document_kind=None` (uses `dom.document_kind`)                       |

```python
import markupever

dom = markupever.parse("<div><p>Hello</p><br></div>")
div = dom.select_one("div")
assert div is not None

print(div.serialize(include_self=False))
# <p>Hello</p><br>
print(div.serialize(document_kind="xml"))
# <div xmlns="http://www.w3.org/1999/xhtml"><p>Hello</p><br></br></div>
```

---

## Selectors

- `Select(node, expr, limit=0, offset=0)` accepts `limit` and `offset` positionally or by keyword (previously keyword-only on `Select.__init__`).
- Negative `limit` or `offset` raises `OverflowError`.
- Invalid selector expressions raise `ValueError`.

---

## Parser (`parse`, `parse_file`, `Parser`)

| v0.5.x                                                  | v1.0.0                                                              | Notes                                                                    |
| ------------------------------------------------------- | ------------------------------------------------------------------- | ------------------------------------------------------------------------ |
| `parse(content, options="html")`                        | `parse(content, options="html", *, capacity=0)`                     | Optional arena pre-allocation.                                           |
| `parse_file(path, options="html", *, chunk_size=10240)` | `parse_file(path, options="html", *, chunk_size=10240, capacity=0)` | Now also accepts `bytes` paths and `os.PathLike[str \| bytes]`.          |
| `Parser(options="html")`                                | `Parser(options="html", *, capacity=0)`                             | Optional arena pre-allocation.                                           |
| `parser.quirks_mode -> int`                             | `parser.quirks_mode -> "off" \| "limited" \| "full"`                | Returns string literal instead of `QUIRKS_MODE_*`.                       |
| `parser.write(content)`                                 | `parser.write(content)`                                             | Still returns `len(content)` (bytes for `bytes`, code points for `str`). |

!!! warning "Thread affinity for `Parser`"

    A `Parser` instance must only be used on the thread that created it. Create one `Parser` per thread or use `markupever.parse()` for concurrent parsing.
