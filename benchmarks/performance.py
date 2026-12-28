"""
Benchmark suite for MarkupEver (v1.0+) against optional Python HTML parsers.

No external dataset is required: by default it generates a
deterministic synthetic corpus of realistic HTML5 documents. You can also pass
your own HTML files via `--html-dir` or `--files`.

Suites covered (`--suite`):
  - parse              Parse HTML strings (and UTF-8 bytes / exact_errors for markupever)
  - serialize_compact  Serialize an already-parsed DOM without pretty-printing
  - serialize_pretty   Serialize an already-parsed DOM with indentation / pretty-printing
  - build              Build a realistic DOM tree from scratch
  - select             Run CSS selectors against an already-parsed DOM

Useful command:
```
make build-prod
uv run --no-sync \
    --with selectolax \
    --with lxml \
    --with cssselect \
    --with beautifulsoup4 \
    --with justhtml \
    --with html5lib \
    --with html5-parser \
    --with turbohtml \
    --with parsel \
    python benchmarks/performance.py
```
"""

import argparse
import gc
import importlib
import json
import pathlib
import sys
import time
from collections.abc import Callable
from typing import Any

# Preset sizes: (doc_count, sections_per_doc, items_per_section)
SIZE_PRESETS: dict[str, tuple[int, int, int]] = {
    "small": (10, 4, 4),
    "medium": (20, 12, 8),
    "large": (20, 40, 15),
}

SELECTORS: tuple[str, ...] = (
    "a[href]",
    "div.card > p",
    "section#section-0 li.item",
    "table tbody tr:nth-child(even) td",
    "article h2, article p.summary",
    "li:not(.disabled)",
    "nav a[href^='/']",
)

ALL_SUITES: tuple[str, ...] = (
    "parse",
    "serialize_compact",
    "serialize_pretty",
    "build",
    "select",
)

ALL_PARSERS: tuple[str, ...] = (
    "markupever",
    "markupever_bytes",
    "markupever_exact",
    "selectolax",
    "lxml",
    "bs4",
    "justhtml",
    "html5lib",
    "gumbo",
    "turbohtml",
    "parsel",
    "html.parser",
    "stdlib.etree",
)


def _generate_document(doc_index: int, sections: int, items: int) -> str:
    """Generate a realistic, deterministic HTML5 document."""
    parts: list[str] = [
        "<!DOCTYPE html>",
        '<html lang="en">',
        "<head>",
        '<meta charset="utf-8">',
        f"<title>Sample Document {doc_index}</title>",
        '<meta name="description" content="Synthetic benchmark page for HTML parsing and DOM operations.">',
        "</head>",
        "<body>",
        '<header class="site-header">',
        '<nav aria-label="Primary">',
        '<a href="/">Home</a>',
        '<a href="/docs">Docs</a>',
        '<a href="https://example.com/external" rel="noopener">External</a>',
        "</nav>",
        "</header>",
        '<main id="content">',
    ]

    for s in range(sections):
        parts.append(f'<section id="section-{s}" class="section" data-index="{s}">')
        parts.append(f"<!-- Section {s} start -->")
        parts.append(f'<article class="post"><h2>Section Heading {s}</h2>')
        parts.append(
            f'<p class="summary">Overview text for document {doc_index}, section {s} '
            f'with <a href="/doc/{doc_index}/sec/{s}">a link</a> and <strong>emphasis</strong>.</p>'
        )
        parts.append('<ul class="items">')
        for i in range(items):
            cls = "item disabled" if i % 5 == 0 else "item active"
            parts.append(f'<li class="{cls}" data-item="{i}">Item {s}-{i}</li>')
        parts.append("</ul>")
        parts.append('<div class="card"><p>Card body content.</p><br></div>')
        parts.append("<table><thead><tr><th>Name</th><th>Value</th></tr></thead><tbody>")
        for i in range(max(2, items // 2)):
            parts.append(f"<tr><td>Key {s}-{i}</td><td>{s * 100 + i}</td></tr>")
        parts.append("</tbody></table></article></section>")

    parts.extend(["</main>", '<footer><p class="copyright">Benchmark fixture</p></footer>', "</body>", "</html>"])
    return "\n".join(parts)


def load_corpus(args: argparse.Namespace) -> list[tuple[str, str]]:
    """Load HTML documents from --files, --html-dir, or the synthetic preset."""
    docs: list[tuple[str, str]] = []
    if args.files:
        for path in args.files:
            docs.append((path.name, path.read_text(encoding="utf-8", errors="replace")))
    elif args.html_dir:
        if not args.html_dir.is_dir():
            print(f"ERROR: --html-dir does not exist or is not a directory: {args.html_dir}")
            sys.exit(1)
        files = sorted(args.html_dir.glob("*.html")) + sorted(args.html_dir.glob("*.htm"))
        if not files:
            print(f"ERROR: No .html/.htm files found in {args.html_dir}")
            sys.exit(1)
        for path in files:
            docs.append((path.name, path.read_text(encoding="utf-8", errors="replace")))
    else:
        doc_count, sections, items = SIZE_PRESETS[args.size]
        for idx in range(doc_count):
            docs.append((f"synthetic-{idx}.html", _generate_document(idx, sections, items)))
    return docs


def _summarize(times: list[float], total_bytes: int, doc_count: int, errors: int) -> dict[str, Any]:
    total = sum(times)
    mean = total / len(times) if times else 0.0
    # Throughput accounts for total bytes processed across all timed iterations
    iterations = len(times)
    mb_per_sec = ((total_bytes * iterations) / (1024 * 1024)) / total if total > 0 and total_bytes > 0 else 0.0
    return {
        "total_time": total,
        "mean_time": mean,
        "min_time": min(times) if times else 0.0,
        "max_time": max(times) if times else 0.0,
        "mb_per_sec": mb_per_sec,
        "iterations": iterations,
        "doc_count": doc_count,
        "total_bytes": total_bytes,
        "errors": errors,
    }


def _run_timed(
    fn: Callable[[], int],
    warmup: int,
    iterations: int,
    total_bytes: int,
    doc_count: int,
) -> dict[str, Any]:
    """Run warmup + timed iterations, returning summary stats."""
    for _ in range(warmup):
        fn()

    times: list[float] = []
    errors = 0
    for _ in range(iterations):
        gc.collect()
        start = time.perf_counter()
        try:
            _ = fn()
        except Exception:
            errors += 1
            continue
        times.append(time.perf_counter() - start)

    return _summarize(times, total_bytes, doc_count, errors)


# ---------------------------------------------------------------------------
# Parse suite
# ---------------------------------------------------------------------------


def _import_optional(module_name: str) -> Any:
    """Import an optional third-party module dynamically so type checkers don't require it."""
    return importlib.import_module(module_name)


def _bench_parse(name: str, docs: list[tuple[str, str]], warmup: int, iterations: int) -> dict[str, Any]:
    html_strs = [h for _, h in docs]
    total_bytes = sum(len(h.encode("utf-8")) for h in html_strs)

    try:
        if name == "markupever":
            from markupever import parse

            def run() -> int:
                n = 0
                for html in html_strs:
                    dom = parse(html, "html")
                    n += len(dom)
                return n

        elif name == "markupever_bytes":
            from markupever import parse

            html_bytes = [h.encode("utf-8") for h in html_strs]

            def run() -> int:
                n = 0
                for raw in html_bytes:
                    dom = parse(raw, "html")
                    n += len(dom)
                return n

        elif name == "markupever_exact":
            from markupever import HtmlOptions, parse

            opts = HtmlOptions(exact_errors=True)

            def run() -> int:
                n = 0
                for html in html_strs:
                    dom = parse(html, opts)
                    n += len(dom)
                return n

        elif name == "selectolax":
            selectolax_html = _import_optional("selectolax.parser").HTMLParser

            def run() -> int:
                n = 0
                for html in html_strs:
                    tree = selectolax_html(html)
                    n += 1 if tree.root is not None else 0
                return n

        elif name == "lxml":
            lxml_html = _import_optional("lxml.html")

            def run() -> int:
                n = 0
                for html in html_strs:
                    tree = lxml_html.fromstring(html)
                    n += 1 if tree is not None else 0
                return n

        elif name == "bs4":
            beautiful_soup = _import_optional("bs4").BeautifulSoup

            def run() -> int:
                n = 0
                for html in html_strs:
                    soup = beautiful_soup(html, "html.parser")
                    n += 1 if soup.name else 0
                return n

        elif name == "justhtml":
            just_html = _import_optional("justhtml").JustHTML

            def run() -> int:
                n = 0
                for html in html_strs:
                    doc = just_html(html)
                    n += 1 if doc.root is not None else 0
                return n

        elif name == "html5lib":
            html5lib = _import_optional("html5lib")

            def run() -> int:
                n = 0
                for html in html_strs:
                    tree = html5lib.parse(html)
                    n += 1 if tree is not None else 0
                return n

        elif name == "gumbo":
            html5_parser = _import_optional("html5_parser")

            def run() -> int:
                n = 0
                for html in html_strs:
                    tree = html5_parser.parse(html)
                    n += 1 if tree.tag else 0
                return n

        elif name == "turbohtml":
            turbo_parse = _import_optional("turbohtml").parse

            def run() -> int:
                n = 0
                for html in html_strs:
                    doc = turbo_parse(html)
                    n += 1 if doc.root is not None else 0
                return n

        elif name == "parsel":
            parsel_selector = _import_optional("parsel").Selector

            def run() -> int:
                n = 0
                for html in html_strs:
                    sel = parsel_selector(text=html)
                    n += 1 if sel.root is not None else 0
                return n

        elif name == "html.parser":
            from html.parser import HTMLParser as StdlibHTMLParser

            class SimpleHTMLParser(StdlibHTMLParser):
                def __init__(self) -> None:
                    super().__init__()
                    self.count = 0

                def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
                    self.count += 1

                def handle_endtag(self, tag: str) -> None:
                    self.count += 1

                def handle_data(self, data: str) -> None:
                    self.count += 1

            def run() -> int:
                n = 0
                for html in html_strs:
                    p = SimpleHTMLParser()
                    p.feed(html)
                    n += p.count
                return n

        else:
            return {"error": "not supported in parse suite"}
    except ImportError as exc:
        return {"error": f"not installed ({exc.name})"}
    except RuntimeError as exc:
        return {"error": f"unavailable ({exc})"}

    return _run_timed(run, warmup, iterations, total_bytes, len(docs))


# ---------------------------------------------------------------------------
# Serialize suite (pre-parsed DOMs)
# ---------------------------------------------------------------------------


def _bench_serialize(
    name: str,
    docs: list[tuple[str, str]],
    pretty: bool,
    warmup: int,
    iterations: int,
) -> dict[str, Any]:
    html_strs = [h for _, h in docs]
    total_bytes = sum(len(h.encode("utf-8")) for h in html_strs)
    indent = 2 if pretty else 0

    try:
        if name == "markupever":
            from markupever import parse

            parsed = [parse(h, "html") for h in html_strs]

            def run() -> int:
                return sum(len(dom.serialize(indent=indent)) for dom in parsed)

        elif name == "markupever_bytes":
            from markupever import parse

            parsed = [parse(h, "html") for h in html_strs]

            def run() -> int:
                return sum(len(dom.serialize_bytes(indent=indent)) for dom in parsed)

        elif name == "selectolax":
            if pretty:
                return {"error": "pretty serialization not supported"}
            selectolax_html = _import_optional("selectolax.parser").HTMLParser

            parsed = [selectolax_html(h) for h in html_strs]

            def run() -> int:
                return sum(len(t.html or "") for t in parsed)

        elif name == "lxml":
            lxml_html = _import_optional("lxml.html")

            parsed = [lxml_html.fromstring(h) for h in html_strs]

            def run() -> int:
                return sum(len(lxml_html.tostring(t, encoding="unicode", pretty_print=pretty)) for t in parsed)

        elif name == "bs4":
            beautiful_soup = _import_optional("bs4").BeautifulSoup

            parsed = [beautiful_soup(h, "html.parser") for h in html_strs]
            if pretty:

                def run() -> int:
                    return sum(len(s.prettify()) for s in parsed)
            else:

                def run() -> int:
                    return sum(len(str(s)) for s in parsed)

        elif name == "justhtml":
            just_html = _import_optional("justhtml").JustHTML

            parsed = [just_html(h) for h in html_strs]

            def run() -> int:
                return sum(len(d.to_html(pretty=pretty)) for d in parsed)

        elif name == "html5lib":
            if pretty:
                return {"error": "pretty serialization not supported"}
            html5lib = _import_optional("html5lib")
            html_serializer = _import_optional("html5lib.serializer").HTMLSerializer

            walker = html5lib.getTreeWalker("etree")
            serializer = html_serializer()
            parsed = [html5lib.parse(h) for h in html_strs]

            def run() -> int:
                return sum(len(serializer.render(walker(t))) for t in parsed)

        elif name == "parsel":
            if pretty:
                return {"error": "pretty serialization not supported"}
            parsel_selector = _import_optional("parsel").Selector

            parsed = [parsel_selector(text=h) for h in html_strs]

            def run() -> int:
                return sum(len(s.get()) for s in parsed)

        else:
            return {"error": "not supported in serialize suite"}
    except ImportError as exc:
        return {"error": f"not installed ({exc.name})"}

    return _run_timed(run, warmup, iterations, total_bytes, len(docs))


# ---------------------------------------------------------------------------
# Build suite (construct DOM trees from scratch)
# ---------------------------------------------------------------------------


def _bench_build(name: str, sections: int, items: int, warmup: int, iterations: int) -> dict[str, Any]:
    try:
        if name == "markupever":
            from markupever import TreeDom

            def run() -> int:
                dom = TreeDom(document_kind="html")
                root = dom.root
                root.create_doctype("html")
                html = root.create_element("html", {"lang": "en"})
                head = html.create_element("head")
                head.create_element("meta", {"charset": "utf-8"})
                title = head.create_element("title")
                title.create_text("Built Document")
                body = html.create_element("body")
                main = body.create_element("main", {"id": "content"})
                for s in range(sections):
                    sec = main.create_element("section", {"id": f"section-{s}", "class": "section"})
                    sec.create_comment(f"Section {s}")
                    article = sec.create_element("article", {"class": "post"})
                    h2 = article.create_element("h2")
                    h2.create_text(f"Heading {s}")
                    p = article.create_element("p", {"class": "summary"})
                    p.create_text(f"Summary text for section {s}.")
                    ul = article.create_element("ul", {"class": "items"})
                    for i in range(items):
                        li = ul.create_element("li", {"class": "item", "data-item": str(i)})
                        li.create_text(f"Item {s}-{i}")
                return dom.live_count()

        elif name == "lxml":
            etree = _import_optional("lxml.etree")

            def run() -> int:
                html = etree.Element("html", lang="en")
                head = etree.SubElement(html, "head")
                etree.SubElement(head, "meta", charset="utf-8")
                title = etree.SubElement(head, "title")
                title.text = "Built Document"
                body = etree.SubElement(html, "body")
                main = etree.SubElement(body, "main", id="content")
                for s in range(sections):
                    sec = etree.SubElement(main, "section", {"id": f"section-{s}", "class": "section"})
                    sec.append(etree.Comment(f"Section {s}"))
                    article = etree.SubElement(sec, "article", {"class": "post"})
                    h2 = etree.SubElement(article, "h2")
                    h2.text = f"Heading {s}"
                    p = etree.SubElement(article, "p", {"class": "summary"})
                    p.text = f"Summary text for section {s}."
                    ul = etree.SubElement(article, "ul", {"class": "items"})
                    for i in range(items):
                        li = etree.SubElement(ul, "li", {"class": "item", "data-item": str(i)})
                        li.text = f"Item {s}-{i}"
                return len(main)

        elif name == "bs4":
            bs4 = _import_optional("bs4")
            beautiful_soup = bs4.BeautifulSoup
            comment_cls = bs4.Comment

            def run() -> int:
                soup = beautiful_soup("", "html.parser")
                html = soup.new_tag("html", lang="en")
                soup.append(html)
                head = soup.new_tag("head")
                html.append(head)
                head.append(soup.new_tag("meta", charset="utf-8"))
                title = soup.new_tag("title")
                title.string = "Built Document"
                head.append(title)
                body = soup.new_tag("body")
                html.append(body)
                main = soup.new_tag("main", id="content")
                body.append(main)
                for s in range(sections):
                    sec = soup.new_tag("section", id=f"section-{s}", **{"class": "section"})
                    main.append(sec)
                    sec.append(comment_cls(f"Section {s}"))
                    article = soup.new_tag("article", **{"class": "post"})
                    sec.append(article)
                    h2 = soup.new_tag("h2")
                    h2.string = f"Heading {s}"
                    article.append(h2)
                    p = soup.new_tag("p", **{"class": "summary"})
                    p.string = f"Summary text for section {s}."
                    article.append(p)
                    ul = soup.new_tag("ul", **{"class": "items"})
                    article.append(ul)
                    for i in range(items):
                        li = soup.new_tag("li", **{"class": "item", "data-item": str(i)})
                        li.string = f"Item {s}-{i}"
                        ul.append(li)
                return len(main)

        elif name == "stdlib.etree":
            import xml.etree.ElementTree as ET

            def run() -> int:
                html = ET.Element("html", {"lang": "en"})
                head = ET.SubElement(html, "head")
                ET.SubElement(head, "meta", {"charset": "utf-8"})
                title = ET.SubElement(head, "title")
                title.text = "Built Document"
                body = ET.SubElement(html, "body")
                main = ET.SubElement(body, "main", {"id": "content"})
                for s in range(sections):
                    sec = ET.SubElement(main, "section", {"id": f"section-{s}", "class": "section"})
                    sec.append(ET.Comment(f"Section {s}"))
                    article = ET.SubElement(sec, "article", {"class": "post"})
                    h2 = ET.SubElement(article, "h2")
                    h2.text = f"Heading {s}"
                    p = ET.SubElement(article, "p", {"class": "summary"})
                    p.text = f"Summary text for section {s}."
                    ul = ET.SubElement(article, "ul", {"class": "items"})
                    for i in range(items):
                        li = ET.SubElement(ul, "li", {"class": "item", "data-item": str(i)})
                        li.text = f"Item {s}-{i}"
                return len(main)

        else:
            return {"error": "not supported in build suite"}
    except ImportError as exc:
        return {"error": f"not installed ({exc.name})"}

    return _run_timed(run, warmup, iterations, 0, 1)


# ---------------------------------------------------------------------------
# Select suite (CSS selector queries on pre-parsed DOMs)
# ---------------------------------------------------------------------------


def _bench_select(name: str, docs: list[tuple[str, str]], warmup: int, iterations: int) -> dict[str, Any]:
    html_strs = [h for _, h in docs]

    try:
        if name == "markupever":
            from markupever import parse

            parsed = [parse(h, "html") for h in html_strs]

            def run() -> int:
                count = 0
                for dom in parsed:
                    for sel in SELECTORS:
                        count += sum(1 for _ in dom.select(sel))
                return count

        elif name == "selectolax":
            selectolax_html = _import_optional("selectolax.parser").HTMLParser

            parsed = [selectolax_html(h) for h in html_strs]

            def run() -> int:
                count = 0
                for tree in parsed:
                    for sel in SELECTORS:
                        count += len(tree.css(sel))
                return count

        elif name == "lxml":
            lxml_html = _import_optional("lxml.html")
            _import_optional("cssselect")

            parsed = [lxml_html.fromstring(h) for h in html_strs]

            def run() -> int:
                count = 0
                for tree in parsed:
                    for sel in SELECTORS:
                        count += len(tree.cssselect(sel))
                return count

        elif name == "bs4":
            beautiful_soup = _import_optional("bs4").BeautifulSoup

            parsed = [beautiful_soup(h, "html.parser") for h in html_strs]

            def run() -> int:
                count = 0
                for soup in parsed:
                    for sel in SELECTORS:
                        count += len(soup.select(sel))
                return count

        elif name == "justhtml":
            just_html = _import_optional("justhtml").JustHTML

            parsed = [just_html(h) for h in html_strs]

            def run() -> int:
                count = 0
                for doc in parsed:
                    for sel in SELECTORS:
                        count += len(doc.query(sel))
                return count

        elif name == "parsel":
            parsel_selector = _import_optional("parsel").Selector

            parsed = [parsel_selector(text=h) for h in html_strs]

            def run() -> int:
                count = 0
                for s in parsed:
                    for query in SELECTORS:
                        count += len(s.css(query))
                return count

        else:
            return {"error": "not supported in select suite"}
    except ImportError as exc:
        return {"error": f"not installed ({exc.name})"}

    return _run_timed(run, warmup, iterations, 0, len(docs))


# ---------------------------------------------------------------------------
# Output & CLI
# ---------------------------------------------------------------------------


def _suite_parsers(suite: str, requested: list[str] | None) -> list[str]:
    defaults: dict[str, tuple[str, ...]] = {
        "parse": (
            "markupever",
            "markupever_bytes",
            "markupever_exact",
            "selectolax",
            "lxml",
            "bs4",
            "justhtml",
            "html5lib",
            "gumbo",
            "turbohtml",
            "parsel",
            "html.parser",
        ),
        "serialize_compact": (
            "markupever",
            "markupever_bytes",
            "selectolax",
            "lxml",
            "bs4",
            "justhtml",
            "html5lib",
            "parsel",
        ),
        "serialize_pretty": (
            "markupever",
            "markupever_bytes",
            "lxml",
            "bs4",
            "justhtml",
        ),
        "build": (
            "markupever",
            "lxml",
            "bs4",
            "stdlib.etree",
        ),
        "select": (
            "markupever",
            "selectolax",
            "lxml",
            "bs4",
            "justhtml",
            "parsel",
        ),
    }
    candidates = defaults[suite]
    if not requested:
        return list(candidates)
    wanted = set(requested)
    return [p for p in candidates if p in wanted]


def print_suite_results(suite: str, results: dict[str, dict[str, Any]]) -> None:
    print(f"\n=== {suite.upper()} ===")
    show_throughput = suite in {"parse", "serialize_compact", "serialize_pretty"}
    header = f"{'Target':<20} {'Mean (ms)':>10} {'Min (ms)':>10} {'Max (ms)':>10}"
    if show_throughput:
        header += f" {'MB/s':>10}"
    header += "  vs markupever"
    print(header)
    print("-" * len(header))

    baseline = results.get("markupever", {}).get("mean_time", 0.0)
    for name, res in results.items():
        if "error" in res:
            print(f"{name:<20} SKIPPED ({res['error']})")
            continue
        mean_ms = res["mean_time"] * 1000
        min_ms = res["min_time"] * 1000
        max_ms = res["max_time"] * 1000
        line = f"{name:<20} {mean_ms:>10.3f} {min_ms:>10.3f} {max_ms:>10.3f}"
        if show_throughput:
            line += f" {res['mb_per_sec']:>10.1f}"
        if name != "markupever" and baseline > 0 and res["mean_time"] > 0:
            ratio = res["mean_time"] / baseline
            if ratio >= 1:
                line += f"  {ratio:.2f}x slower"
            else:
                line += f"  {1 / ratio:.2f}x faster"
        if res["errors"]:
            line += f"  [errors={res['errors']}]"
        print(line)


def main() -> None:
    parser = argparse.ArgumentParser(description="Benchmark MarkupEver against optional Python HTML parsers.")
    parser.add_argument(
        "--suite",
        nargs="+",
        choices=[*ALL_SUITES, "all"],
        default=["all"],
        help="Benchmark suite(s) to run (default: all).",
    )
    parser.add_argument(
        "--size",
        choices=list(SIZE_PRESETS),
        default="medium",
        help="Synthetic corpus preset when --html-dir/--files are not given (default: medium).",
    )
    parser.add_argument("--html-dir", type=pathlib.Path, help="Directory of local .html/.htm files to benchmark.")
    parser.add_argument("--files", nargs="+", type=pathlib.Path, help="Explicit HTML file paths to benchmark.")
    parser.add_argument(
        "--parsers",
        nargs="+",
        choices=ALL_PARSERS,
        help="Filter which parser/target names to run.",
    )
    parser.add_argument("--warmup", type=int, default=2, help="Warmup iterations per target (default: 2).")
    parser.add_argument("--iterations", type=int, default=10, help="Timed iterations per target (default: 10).")
    parser.add_argument("--json", type=pathlib.Path, help="Optional path to write raw benchmark results as JSON.")
    args = parser.parse_args()

    if args.warmup < 0 or args.iterations <= 0:
        parser.error("--warmup must be >= 0 and --iterations must be > 0")

    suites = list(ALL_SUITES) if "all" in args.suite else args.suite
    docs = load_corpus(args)
    total_bytes = sum(len(h.encode("utf-8")) for _, h in docs)
    _, build_sections, build_items = SIZE_PRESETS[args.size]

    print(
        f"Corpus: {len(docs)} HTML document(s), {total_bytes / 1024:.1f} KiB UTF-8 "
        f"| warmup={args.warmup}, iterations={args.iterations}"
    )

    all_results: dict[str, dict[str, dict[str, Any]]] = {}
    for suite in suites:
        suite_results: dict[str, dict[str, Any]] = {}
        for target in _suite_parsers(suite, args.parsers):
            if suite == "parse":
                res = _bench_parse(target, docs, args.warmup, args.iterations)

            elif suite == "serialize_compact":
                res = _bench_serialize(target, docs, False, args.warmup, args.iterations)

            elif suite == "serialize_pretty":
                res = _bench_serialize(target, docs, True, args.warmup, args.iterations)

            elif suite == "build":
                res = _bench_build(target, build_sections, build_items, args.warmup, args.iterations)

            else:
                res = _bench_select(target, docs, args.warmup, args.iterations)

            suite_results[target] = res

        all_results[suite] = suite_results
        print_suite_results(suite, suite_results)

    if args.json:
        args.json.write_text(json.dumps(all_results, indent=2), encoding="utf-8")
        print(f"\nSaved JSON results to {args.json}")


if __name__ == "__main__":
    main()
