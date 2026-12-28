<div align="center">

<img src="https://github.com/user-attachments/assets/75ca729c-1eb0-405e-be03-f8a7cea5cba2" alt="MarkupEver">

_Fast, memory-efficient, thread-safe HTML5 & XML parsing/building for Python written in Rust_

[![Documentation](https://shieldcn.dev/badge/Documentation-ff6e42.svg?logo=materialformkdocs)](https://awolverp.github.io/markupever/)
[![Benchmarks](https://shieldcn.dev/badge/Benchmarks-ff6e42.svg?logo=ri%3ATbBrandSpeedtest)](https://awolverp.github.io/markupever/benchmarks/)

[![PyPI](https://shieldcn.dev/pypi/markupever.svg?variant=branded&font=geist-mono&size=xs)](https://pypi.org/project/markupever)
[![Monthly Downloads](https://shieldcn.dev/pypi/dm/markupever.svg?variant=branded&font=geist-mono&size=xs)](https://pypi.org/project/markupever)
[![Python Version](https://shieldcn.dev/pypi/python/markupever.svg?variant=branded&font=geist-mono&size=xs)](https://pypi.org/project/markupever)

</div>

---

MarkupEver is a fast, memory-efficient, and thread-safe HTML5 and XML parser/builder library for Python built on [html5ever](https://github.com/servo/html5ever), [xml5ever](https://github.com/servo/html5ever/tree/main/xml5ever), and [selectors](https://github.com/servo/stylo/tree/main/selectors).

It offers you a small dependency which helps you to:

- Parse and repair HTML and XML
- Query and select using your knowledge of CSS
- Build and manipulate HTML/XMLs

## Why MarkupEver?

- 🚀 **Very Fast**: Native Rust parsing, arena-backed DOM, and CSS matching. Parsing runs with the GIL released.
- 🚧 **Typed & Ergonomic**: Clean Python API and complete stub-files for autocompletion and static type checking.
- 📊 **Minimal Memory Forrprint**: Contiguous arena storage with optional `capacity` pre-allocation avoids per-node Python object overhead.
- 💎 **CSS Selectors**: Query HTML and XML with standard CSS selectors, namespaces, `:scope`, `limit`, and `offset`.
- 🔥 **Streaming**: Incrementally parse `str` or `bytes` chunks via `Parser` or `parse_file()`.
- 🧶 **Thread-safe**: Safe to share DOM trees across threads, with free-threaded Python support.
- 🔧 **Tested and correct**: Is tested against the web platform html5 treebuilder fixtures, and fuzzing.

## Installation

Requires **Python 3.10+**.

```console
pip install markupever
```

Or with [uv](https://docs.astral.sh/uv/):

```console
uv add markupever
```

## Quick Start

### Parse and Query

```python
import markupever

html = """
<!DOCTYPE html>
<html lang="en">
  <body>
    <div class="section">
      <p>First paragraph</p>
      <p>Second paragraph</p>
    </div>
  </body>
</html>
"""

dom = markupever.parse(html, "html")
for element in dom.select("div.section > p:first-child"):
    print(element.text())
# First paragraph
```

You can also parse files or readable streams incrementally with `parse_file()`:

```python
import markupever

dom = markupever.parse_file("page.html", "html")
```

### Streaming Parser

```python
from markupever import Parser

parser = Parser("html")
parser.process(b"<!DOCTYPE html><html><body>")
parser.process(b"<p>Streamed from bytes</p>")
parser.process(b"</body></html>")

dom = parser.finish().into_dom()
print(dom.select_one("p").text())
# Streamed from bytes
```

### Build and Serialize a DOM

```python
from markupever import TreeDom

dom = TreeDom(document_kind="html")
root = dom.root

root.create_doctype("html")
html = root.create_element("html", {"lang": "en"})
body = html.create_element("body")
body.create_text("Hello, MarkupEver!")

print(dom.serialize())
# <!DOCTYPE html><html lang="en"><body>Hello, MarkupEver!</body></html>
```

## Documentation

Full guides and examples are available in the [documentation](https://awolverp.github.io/markupever/):

- [Getting Started](https://awolverp.github.io/markupever/getting-started/)
- [Parsing](https://awolverp.github.io/markupever/parsing/)
- [DOM & Mutation](https://awolverp.github.io/markupever/dom/)
- [Traversal & Text](https://awolverp.github.io/markupever/traversal/)
- [CSS Querying](https://awolverp.github.io/markupever/querying/)
- [Serialization](https://awolverp.github.io/markupever/serialization/)
- [Examples](https://awolverp.github.io/markupever/examples/)
- [Migration (v0 → v1)](https://awolverp.github.io/markupever/migration/)
- [Benchmarks](https://awolverp.github.io/markupever/benchmarks/)

## License

MarkupEver is licensed under the [MIT License](LICENSE).
