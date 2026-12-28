---
title: CSS Querying
description: Select elements from HTML and XML documents using CSS selectors.
---

# CSS Querying

MarkupEver uses Servo's [`selectors`](https://github.com/servo/stylo/tree/main/selectors) crate, the same CSS matching engine behind Firefox, so you can use standard CSS selector syntax on both HTML and XML documents.

## `select()` and `select_one()`

Both `TreeDom` and `BaseNode` provide `select()` and `select_one()`:

- `select(expr, limit=0, offset=0) -> Select`: Returns a lazy iterator yielding matching `Element` nodes (`limit=0` means no limit).
- `select_one(expr, offset=0) -> Element | None`: Returns the first matching `Element` (after skipping `offset` matches), or `None`.

Invalid selector syntax raises `ValueError`. Negative `limit` or `offset` raises `OverflowError`.

```python
import markupever

html = """
<main>
  <section class="card" data-id="1"><h2>One</h2><a href="/1">Read</a></section>
  <section class="card" data-id="2"><h2>Two</h2><a href="/2">Read</a></section>
  <section class="card" data-id="3"><h2>Three</h2><a href="/3">Read</a></section>
</main>
"""

dom = markupever.parse(html)

# Iterate all matches
for heading in dom.select("section.card > h2"):
    print(heading.text())

# First match
first = dom.select_one("section.card[data-id='2'] a")
if first is not None:
    print(first.attrs["href"])  # /2

# Pagination with offset and limit
page = list(dom.select("section.card", limit=2, offset=1))
print([el.attrs["data-id"] for el in page])  # ['2', '3']
```

### Scoping Queries to a Subtree

Call `select()` or `select_one()` on any `Element` to restrict matching to that element's subtree. The element you call it on acts as `:scope`:

```python
import markupever

dom = markupever.parse("""
<div id="sidebar"><a href="/a">A</a></div>
<div id="content">
  <a href="/b">B</a>
  <article><a href="/c">C</a></article>
</div>
""")

content = dom.select_one("#content")
assert content is not None

# Direct child link of #content only
direct = content.select_one(":scope > a")
assert direct is not None
print(direct.attrs["href"])  # /b
```

## Selector Lists and Pseudo-Classes

Comma-separated selector lists, combinators (` `, `>`, `+`, `~`), attribute selectors, and structural pseudo-classes (`:first-child`, `:nth-child()`, `:nth-of-type()`, `:empty`, `:not()`, `:is()`, `:where()`, `:has()`, `:root`) are supported:

```python
import markupever

dom = markupever.parse("""
<ul>
  <li class="active">Home</li>
  <li>Docs</li>
  <li class="disabled">Archive</li>
</ul>
""")

links = [el.text() for el in dom.select("li:not(.disabled)")]
print(links)  # ['Home', 'Docs']
```

## Namespaces in Selectors

MarkupEver resolves selector namespace prefixes against the namespaces active in the `TreeDom` (inspectable via `dom.namespaces()`):

```python
import markupever

# Inline SVG inside HTML5
html = '<div><svg viewBox="0 0 10 10"><path d="M0 0"/></svg></div>'
dom = markupever.parse(html)

path = dom.select_one("svg|path")
assert path is not None
print(path.name.ns)  # http://www.w3.org/2000/svg
```

For XML documents with custom prefixes:

```python
import markupever

xml = """
<root xmlns:a="https://a.example" xmlns:b="https://b.example">
  <a:item xml:id="first">A</a:item>
  <b:item id="second">B</b:item>
</root>
"""

dom = markupever.parse(xml, "xml")
print(dom.namespaces())

item_a = dom.select_one("a|item")
assert item_a is not None
print(item_a.id, item_a.text())  # first A

# Match unnamespaced attribute vs xml:id
print(dom.select_one("[xml|id='first']").text())  # A
print(dom.select_one("[|id='second']").text())  # B
```

## Standalone `Select` Class

You can also instantiate `Select` directly:

```python
from markupever import Select, parse

dom = parse("<p>One</p><p>Two</p>")
for p in Select(dom.root, "p"):
    print(p.text())
```
