---
title: Examples
description: Practical MarkupEver recipes for scraping, streaming, XML, mutation, and concurrency.
---

# Examples

## Extract All Links from a Page

```python
import markupever

html = """
<html>
  <body>
    <nav>
      <a href="/home">Home</a>
      <a href="https://example.com/docs">Docs</a>
      <a>Placeholder without href</a>
    </nav>
  </body>
</html>
"""

dom = markupever.parse(html)
links = [(a.text(strip=True), a.attrs["href"]) for a in dom.select("a[href]")]
print(links)
# [('Home', '/home'), ('Docs', 'https://example.com/docs')]
```

## Parse an HTML Table into Rows

```python
import markupever

html = """
<table>
  <thead>
    <tr><th>Name</th><th>Role</th></tr>
  </thead>
  <tbody>
    <tr><td>Alice</td><td>Maintainer</td></tr>
    <tr><td>Bob</td><td>Contributor</td></tr>
  </tbody>
</table>
"""

dom = markupever.parse(html)
rows = [[cell.text(strip=True) for cell in tr.select("th, td")] for tr in dom.select("table tr")]
print(rows)
# [['Name', 'Role'], ['Alice', 'Maintainer'], ['Bob', 'Contributor']]
```

## Rewrite Attributes in Place

```python
import markupever

html = """
<article>
  <a href="https://example.com">External</a>
  <a href="/local">Internal</a>
</article>
"""

dom = markupever.parse(html)
for link in dom.select("a[href^='https://']"):
    link.attrs["target"] = "_blank"
    link.attrs["rel"] = "noopener noreferrer"

article = dom.select_one("article")
assert article is not None
print(article.serialize())
```

## Inject Parsed Fragments Without Cloning

```python
import markupever
from markupever import HtmlOptions

layout = markupever.parse("""
<!DOCTYPE html>
<html>
  <body>
    <main id="app"></main>
  </body>
</html>
""")

card = markupever.parse(
    '<section class="card"><h2>Loaded</h2><p>Done.</p></section>',
    HtmlOptions(full_document=False),
)

app = layout.select_one("#app")
assert app is not None
app.insert(card, position="append")

print(layout.serialize(indent=2))
```

## Stream Large Chunks Incrementally

```python
from markupever import Parser

chunks = [
    b"<!DOCTYPE html><html><body><ul>",
    b"<li>item 1</li>",
    b"<li>item 2</li>",
    b"</ul></body></html>",
]

parser = Parser("html", capacity=1024)
for chunk in chunks:
    parser.process(chunk)

dom = parser.finish().into_dom()
print([li.text() for li in dom.select("li")])
# ['item 1', 'item 2']
```

## Parse XML with Namespaces

```python
import markupever

xml = """
<feed xmlns="http://www.w3.org/2005/Atom">
  <title>Updates</title>
  <entry>
    <title>Release 1.0</title>
    <link href="https://example.com/1.0"/>
  </entry>
</feed>
"""

dom = markupever.parse(xml, "xml")
for entry in dom.select("entry"):
    title = entry.select_one("title")
    link = entry.select_one("link")
    if title is not None and link is not None:
        print(title.text(), "->", link.attrs.get("href"))
```

## Parse Concurrently Across Threads

`parse()` releases the GIL and creates a fresh parser per call, so multiple threads can parse documents in parallel; including on free-threaded Python builds (`3.14t` / `3.15t`):

```python
from concurrent.futures import ThreadPoolExecutor
import markupever

pages = [f"<html><body><h1>Page {i}</h1></body></html>" for i in range(8)]


def extract_title(html: str) -> str:
    dom = markupever.parse(html, "html")
    h1 = dom.select_one("h1")
    return h1.text() if h1 is not None else ""


with ThreadPoolExecutor(max_workers=4) as pool:
    titles = list(pool.map(extract_title, pages))

print(titles)
# ['Page 0', 'Page 1', 'Page 2', 'Page 3', 'Page 4', 'Page 5', 'Page 6', 'Page 7']
```
