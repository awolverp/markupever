---
title: Traversal & Text
description: Navigate DOM trees with lazy Rust iterators and extract text content.
---

# Traversal & Text

All traversal methods return lazy Rust iterators so you can scan large documents with minimal memory overhead.

## Direct Navigation Properties

Every `BaseNode` exposes O(1) neighbor properties:

| Property            | Return type | Description                                      |
| ------------------- | ----------- | ------------------------------------------------ |
| `node.parent`       | BaseNode    | Parent node, or `None for the root/orphan.       |
| `node.prev_sibling` | BaseNode    | Immediately preceding sibling, or `None`.        |
| `node.next_sibling` | BaseNode    | Immediately following sibling, or `None`.        |
| `node.first_child`  | BaseNode    | First direct child, or `None`.                   |
| `node.last_child`   | BaseNode    | Last direct child, or `None`.                    |
| `node.has_children` | `bool`      | Whether the node has at least one child.         |
| `node.has_siblings` | `bool`      | Whether the node has a previous or next sibling. |

## Axis & Subtree Iterators

| Method                  | Standalone class      | Includes `self`? | Yields                                                      |
| ----------------------- | --------------------- | ---------------- | ----------------------------------------------------------- |
| `node.children()`       | `Children(node)`      | No               | Direct child nodes in order.                                |
| `node.ancestors()`      | `Ancestors(node)`     | No               | Parent, grandparent, ... up to `Document`.                  |
| `node.prev_siblings()`  | `PrevSiblings(node)`  | No               | Preceding siblings walking backward.                        |
| `node.next_siblings()`  | `NextSiblings(node)`  | No               | Following siblings walking forward.                         |
| `node.first_children()` | `FirstChildren(node)` | No               | Repeatedly steps into `first_child`.                        |
| `node.last_children()`  | `LastChildren(node)`  | No               | Repeatedly steps into `last_child`.                         |
| `node.descendants()`    | `Descendants(node)`   | Yes              | All nodes in the subtree in pre-order.                      |
| `node.traverse()`       | `Traverse(node)`      | Yes              | `EdgeTraverse` open/close events in depth-first order.      |
| `iter(dom)`             | `Iterator(dom)`       | -                | Every live node in arena storage order (including orphans). |

```python
import markupever
from markupever import Element

dom = markupever.parse("<div><p>One</p><p>Two</p><p>Three</p></div>")
div = dom.select_one("div")
assert div is not None

# Direct children
for child in div.children():
    if isinstance(child, Element):
        print(child.name.local, child.text())

# Ancestors of the first <p>
p = dom.select_one("p")
assert p is not None
print([a.name.local if isinstance(a, Element) else type(a).__name__ for a in p.ancestors()])
# ['div', 'body', 'html', 'Document']

# Following siblings
print([s.text() for s in p.next_siblings()])
# ['Two', 'Three']
```

### Depth-First Edge Traversal

`traverse()` yields `EdgeTraverse` events with `.node` and `.closed` (`False` when entering a node, `True` when leaving it). This is useful for building custom walkers, trackers, or serializers:

```python
import markupever
from markupever import Element

dom = markupever.parse("<div><p>Hello</p></div>")
div = dom.select_one("div")
assert div is not None

depth = 0
for edge in div.traverse():
    if not isinstance(edge.node, Element):
        continue
    if edge.closed:
        depth -= 1
        print(f"{'  ' * depth}</{edge.node.name.local}>")
    else:
        print(f"{'  ' * depth}<{edge.node.name.local}>")
        depth += 1
```

Output:

```text
<div>
  <p>
  </p>
</div>
```

### Arena Iteration with `iter(dom)`

`iter(dom)` (or `markupever.Iterator(dom)`) walks all live arena slots in storage order and skips removed slots automatically. It tracks a 0-based cursor rather than snapshotting IDs:

- Nodes appended at new slots past the cursor are yielded during the same pass.
- Newly allocated nodes reusing earlier freed slots behind the cursor are not yielded.

## Extracting Text with `strings()` and `text()`

Every `BaseNode` provides two text extraction helpers:

- `node.strings(strip=False, *, include_self=True, include_comments=False) -> Strings` (lazy iterator)
- `node.text(separator="", strip=False, *, include_self=True, include_comments=False) -> str` (joined string)

```python
import markupever

html = """
<article>
  <!-- draft -->
  <h1>  Title  </h1>
  <p>First <b>bold</b> sentence.</p>
</article>
"""

dom = markupever.parse(html)
article = dom.select_one("article")
assert article is not None

# Stream non-empty stripped chunks
print(list(article.strings(strip=True)))
# ['Title', 'First', 'bold', 'sentence.']

# Join chunks with a separator
print(article.text(" ", strip=True))
# Title First bold sentence.

# Include comment nodes
print(list(article.strings(strip=True, include_comments=True)))
# ['draft', 'Title', 'First', 'bold', 'sentence.']
```

When calling `text()` or `strings()` on a `Text` (or `Comment`) node directly, pass `include_self=False` to exclude that node itself.
