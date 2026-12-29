"""
Benchmark suite for MarkupEver (v1.0+) against optional Python HTML parsers.

Uses a real-world HTML corpus downloaded into `benchmarks/corpus/` (via
`--fetch-corpus`), local HTML files (`--html-dir` / `--files`), or an explicit
synthetic fallback (`--synthetic`).

Suites covered (`--suite`):
  - parse              Parse HTML strings (plus UTF-8 bytes / exact_errors for MarkupEver)
  - serialize_compact  Serialize an already-parsed DOM without pretty-printing
  - serialize_pretty   Serialize an already-parsed DOM with indentation / pretty-printing
  - build              Build a DOM tree programmatically from scratch
  - select             Run realistic CSS selectors against an already-parsed DOM

Quick start:
```
make build-prod
uv run --no-sync python benchmarks/performance.py --fetch-corpus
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
    python benchmarks/performance.py --json benchmarks/results.json
```

Render human-readable Zensical Markdown from saved results:
```
uv run --no-sync python benchmarks/performance.py \
    --markdown-from benchmarks/results.json \
    --markdown-out docs/benchmarks.md
```
"""

import argparse
import datetime
import gc
import html as html_lib
import importlib
import importlib.metadata
import json
import math
import pathlib
import platform
import statistics
import sys
import time
import urllib.error
import urllib.request
from collections.abc import Callable
from typing import Any

BENCH_DIR = pathlib.Path(__file__).resolve().parent
CORPUS_DIR = BENCH_DIR / "corpus"
MANIFEST_PATH = CORPUS_DIR / "manifest.json"

# Curated list of diverse real-world public HTML pages for `--fetch-corpus`.
REAL_CORPUS_URLS: tuple[tuple[str, str], ...] = (
    ("wikipedia_html.html", "https://en.wikipedia.org/wiki/HTML"),
    ("wikipedia_python.html", "https://en.wikipedia.org/wiki/Python_(programming_language)"),
    ("wikipedia_rust.html", "https://en.wikipedia.org/wiki/Rust_(programming_language)"),
    ("wikipedia_web_browser.html", "https://en.wikipedia.org/wiki/Web_browser"),
    ("python_docs_index.html", "https://docs.python.org/3/"),
    ("python_docs_html_parser.html", "https://docs.python.org/3/library/html.parser.html"),
    ("python_docs_etree.html", "https://docs.python.org/3/library/xml.etree.elementtree.html"),
    ("pep_8.html", "https://peps.python.org/pep-0008/"),
    ("mdn_html.html", "https://developer.mozilla.org/en-US/docs/Web/HTML"),
    ("mdn_css_selectors.html", "https://developer.mozilla.org/en-US/docs/Web/CSS/CSS_selectors"),
    ("rust_book_intro.html", "https://doc.rust-lang.org/book/ch01-00-getting-started.html"),
    ("hacker_news.html", "https://news.ycombinator.com/"),
    ("pypi_requests.html", "https://pypi.org/project/requests/"),
    ("github_html5ever.html", "https://github.com/servo/html5ever"),
    ("w3c_home.html", "https://www.w3.org/"),
    ("example_rfc9110.html", "https://www.rfc-editor.org/rfc/rfc9110.html"),
)

# Synthetic fallback presets: (doc_count, sections_per_doc, items_per_section)
SIZE_PRESETS: dict[str, tuple[int, int, int]] = {
    "small": (10, 4, 4),
    "medium": (20, 12, 8),
    "large": (20, 40, 15),
}

# Universal CSS selectors that match real-world web pages (and synthetic pages).
SELECTORS: tuple[str, ...] = (
    "a[href]",
    "img[src]",
    "meta[content]",
    "div p",
    "ul > li",
    "h1, h2, h3",
    "a[href^='http']",
    "div[class]",
    "li:not(:first-child)",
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
    "parsel",
    "turbohtml",
    "bs4_lxml",
    "bs4_html_parser",
    "bs4",
    "justhtml",
    "html5lib",
    "gumbo",
    "html.parser",
    "stdlib.etree",
)

DISPLAY_NAMES: dict[str, str] = {
    "markupever": "MarkupEver",
    "markupever_bytes": "MarkupEver (bytes)",
    "markupever_exact": "MarkupEver (exact_errors)",
    "selectolax": "Selectolax (Lexbor)",
    "lxml": "lxml",
    "parsel": "Parsel",
    "turbohtml": "turbohtml",
    "bs4_lxml": "BeautifulSoup (lxml)",
    "bs4_html_parser": "BeautifulSoup (html.parser)",
    "bs4": "BeautifulSoup",
    "justhtml": "JustHTML",
    "html5lib": "html5lib",
    "gumbo": "html5-parser (Gumbo)",
    "html.parser": "html.parser (stdlib)",
    "stdlib.etree": "ElementTree (stdlib)",
}

# Secondary MarkupEver variants kept out of primary visual bar charts so charts stay scannable.
SECONDARY_VARIANTS: frozenset[str] = frozenset({"markupever_bytes", "markupever_exact"})

SUITE_META: dict[str, tuple[str, str, bool]] = {
    # suite_id: (human title, short description, higher_is_better_throughput)
    "parse": ("Parsing", "Parses every HTML document in the corpus into a DOM tree.", True),
    "serialize_compact": ("Serialization (Compact)", "Writes pre-parsed DOMs back to HTML with no indentation.", True),
    "serialize_pretty": ("Serialization (Pretty)", "Writes pre-parsed DOMs back to indented, readable HTML.", True),
    "select": ("CSS Selectors", "Runs 9 common CSS selectors against every pre-parsed document.", False),
    "build": ("DOM Building", "Constructs a DOM tree programmatically from scratch.", False),
}

DIST_NAMES: tuple[str, ...] = (
    "markupever",
    "selectolax",
    "lxml",
    "cssselect",
    "parsel",
    "turbohtml",
    "beautifulsoup4",
    "justhtml",
    "html5lib",
    "html5-parser",
)


# ---------------------------------------------------------------------------
# Corpus loading & fetching
# ---------------------------------------------------------------------------


def _generate_document(doc_index: int, sections: int, items: int) -> str:
    """Generate a deterministic synthetic HTML5 document (for --synthetic smoke tests)."""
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
        parts.append(f'<div class="card"><p>Card body content.</p><img src="/img/{s}.png" alt="s{s}"><br></div>')
        parts.append("<table><thead><tr><th>Name</th><th>Value</th></tr></thead><tbody>")
        for i in range(max(2, items // 2)):
            parts.append(f"<tr><td>Key {s}-{i}</td><td>{s * 100 + i}</td></tr>")
        parts.append("</tbody></table></article></section>")

    parts.extend(["</main>", '<footer><p class="copyright">Benchmark fixture</p></footer>', "</body>", "</html>"])
    return "\n".join(parts)


def fetch_corpus(corpus_dir: pathlib.Path = CORPUS_DIR, force: bool = False) -> None:
    """Download curated real-world HTML pages into `corpus_dir`."""
    corpus_dir.mkdir(parents=True, exist_ok=True)
    manifest: list[dict[str, Any]] = []
    downloaded = 0
    skipped = 0

    for filename, url in REAL_CORPUS_URLS:
        dest = corpus_dir / filename
        if dest.exists() and not force:
            size = dest.stat().st_size
            manifest.append({"file": filename, "url": url, "bytes": size})
            skipped += 1
            print(f"SKIP  {filename} ({size / 1024:.1f} KiB, already exists)")
            continue

        req = urllib.request.Request(
            url,
            headers={
                "User-Agent": "markupever-benchmark/1.0 (+https://github.com/awolverp/markupever)",
                "Accept": "text/html,application/xhtml+xml",
            },
        )
        try:
            with urllib.request.urlopen(req, timeout=20) as resp:
                raw = resp.read()
        except (urllib.error.URLError, TimeoutError, OSError) as exc:
            print(f"FAIL  {filename} ({url}): {exc}")
            continue

        dest.write_bytes(raw)
        manifest.append({"file": filename, "url": url, "bytes": len(raw)})
        downloaded += 1
        print(f"OK    {filename} ({len(raw) / 1024:.1f} KiB)")

    if not manifest:
        print("ERROR: No corpus files downloaded.", file=sys.stderr)
        sys.exit(1)

    (corpus_dir / "manifest.json").write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    total_kib = sum(item["bytes"] for item in manifest) / 1024
    print(
        f"\nCorpus ready in {corpus_dir}: {len(manifest)} pages ({total_kib:.1f} KiB) | downloaded={downloaded}, skipped={skipped}"
    )


def load_corpus(args: argparse.Namespace) -> tuple[list[tuple[str, str]], dict[str, Any]]:
    """Load HTML documents from --files, --html-dir, benchmarks/corpus/, or --synthetic."""
    docs: list[tuple[str, str]] = []
    info: dict[str, Any] = {}

    if args.files:
        for path in args.files:
            docs.append((path.name, path.read_text(encoding="utf-8", errors="replace")))
        info["source"] = "files"
    elif args.html_dir:
        if not args.html_dir.is_dir():
            print(f"ERROR: --html-dir does not exist or is not a directory: {args.html_dir}", file=sys.stderr)
            sys.exit(1)
        files = sorted(args.html_dir.glob("*.html")) + sorted(args.html_dir.glob("*.htm"))
        if not files:
            print(f"ERROR: No .html/.htm files found in {args.html_dir}", file=sys.stderr)
            sys.exit(1)
        for path in files:
            docs.append((path.name, path.read_text(encoding="utf-8", errors="replace")))
        info["source"] = str(args.html_dir)
    elif args.synthetic:
        doc_count, sections, items = SIZE_PRESETS[args.size]
        for idx in range(doc_count):
            docs.append((f"synthetic-{idx}.html", _generate_document(idx, sections, items)))
        info["source"] = f"synthetic ({args.size})"
    else:
        files = sorted(CORPUS_DIR.glob("*.html")) + sorted(CORPUS_DIR.glob("*.htm")) if CORPUS_DIR.is_dir() else []
        if not files:
            print(
                f"ERROR: No real-world corpus found in {CORPUS_DIR}.\n"
                "Run `python benchmarks/performance.py --fetch-corpus` to download one,\n"
                "pass `--html-dir` / `--files`, or use `--synthetic` for a quick offline smoke test.",
                file=sys.stderr,
            )
            sys.exit(1)
        for path in files:
            docs.append((path.name, path.read_text(encoding="utf-8", errors="replace")))
        info["source"] = "real-world corpus (benchmarks/corpus)"
        if MANIFEST_PATH.exists():
            try:
                manifest = json.loads(MANIFEST_PATH.read_text(encoding="utf-8"))
                info["urls"] = {m["file"]: m["url"] for m in manifest if "file" in m and "url" in m}
            except json.JSONDecodeError:
                pass

    info["doc_count"] = len(docs)
    info["total_bytes"] = sum(len(h.encode("utf-8")) for _, h in docs)
    info["files"] = [name for name, _ in docs]
    return docs, info


# ---------------------------------------------------------------------------
# Timing & environment metadata
# ---------------------------------------------------------------------------


def _percentile(sorted_vals: list[float], pct: float) -> float:
    if not sorted_vals:
        return 0.0
    if len(sorted_vals) == 1:
        return sorted_vals[0]
    pos = (len(sorted_vals) - 1) * pct
    low = math.floor(pos)
    high = math.ceil(pos)
    if low == high:
        return sorted_vals[low]
    return sorted_vals[low] + (sorted_vals[high] - sorted_vals[low]) * (pos - low)


def _summarize(
    times: list[float],
    total_bytes: int,
    doc_count: int,
    errors: int,
    matches: int | None = None,
) -> dict[str, Any]:
    ordered = sorted(times)
    total = sum(ordered)
    mean = total / len(ordered) if ordered else 0.0
    median = statistics.median(ordered) if ordered else 0.0
    std_dev = statistics.stdev(ordered) if len(ordered) > 1 else 0.0
    mb_per_sec = ((total_bytes) / (1024 * 1024)) / median if median > 0 and total_bytes > 0 else 0.0
    summary: dict[str, Any] = {
        "total_time": total,
        "median_time": median,
        "mean_time": mean,
        "min_time": ordered[0] if ordered else 0.0,
        "max_time": ordered[-1] if ordered else 0.0,
        "p95_time": _percentile(ordered, 0.95),
        "std_dev": std_dev,
        "mb_per_sec": mb_per_sec,
        "iterations": len(ordered),
        "doc_count": doc_count,
        "total_bytes": total_bytes,
        "errors": errors,
    }
    if matches is not None:
        summary["matches"] = matches
    return summary


def _run_timed(
    fn: Callable[[], int],
    warmup: int,
    iterations: int,
    total_bytes: int,
    doc_count: int,
    record_matches: bool = False,
) -> dict[str, Any]:
    """Run fixed warmup + timed iterations, returning summary stats."""
    last_result = 0
    for _ in range(warmup):
        last_result = fn()

    times: list[float] = []
    errors = 0
    for _ in range(iterations):
        gc.collect()
        start = time.perf_counter()
        try:
            last_result = fn()
        except Exception:
            errors += 1
            continue
        times.append(time.perf_counter() - start)

    return _summarize(times, total_bytes, doc_count, errors, matches=last_result if record_matches else None)


def _cpu_model() -> str:
    cpuinfo = pathlib.Path("/proc/cpuinfo")
    if cpuinfo.exists():
        for line in cpuinfo.read_text(encoding="utf-8", errors="ignore").splitlines():
            if line.lower().startswith("model name"):
                _, _, value = line.partition(":")
                return value.strip()
    return platform.processor() or "unknown"


def _collect_metadata(
    args: argparse.Namespace,
    corpus_info: dict[str, Any],
    build_sections: int,
    build_items: int,
) -> dict[str, Any]:
    versions: dict[str, str] = {}
    for dist in DIST_NAMES:
        try:
            versions[dist] = importlib.metadata.version(dist)
        except importlib.metadata.PackageNotFoundError:
            continue
    return {
        "timestamp": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
        "python": platform.python_version(),
        "python_impl": platform.python_implementation(),
        "platform": platform.platform(),
        "cpu": _cpu_model(),
        "warmup": args.warmup,
        "iterations": args.iterations,
        "build_shape": {"sections": build_sections, "items_per_section": build_items},
        "selectors": list(SELECTORS),
        "corpus": corpus_info,
        "versions": versions,
    }


def _import_optional(module_name: str) -> Any:
    """Import an optional third-party module dynamically so type checkers don't require it."""
    return importlib.import_module(module_name)


def _make_turbo_serializer(pretty: bool) -> tuple[Callable[[Any], str] | None, str | None]:
    """Detect the installed turbohtml serialization API (handles version differences cleanly)."""
    try:
        turbo = _import_optional("turbohtml")
    except ImportError as exc:
        return None, f"not installed ({exc.name})"

    sample = turbo.parse("<p><span>ok</span></p>")
    indent = 2 if pretty else None

    if pretty:
        # API variant 1: node.serialize(indent=2)
        if hasattr(sample, "serialize"):
            try:
                _ = sample.serialize(indent=indent)
                return (lambda doc: doc.serialize(indent=2)), None
            except TypeError:
                pass
            # API variant 2: node.serialize(Html(indent=2))
            if hasattr(turbo, "Html"):
                try:
                    cfg = turbo.Html(indent=2)
                    _ = sample.serialize(cfg)
                    return (lambda doc, c=cfg: doc.serialize(c)), None
                except TypeError:
                    pass
        return None, "pretty serialization not supported by installed turbohtml version"

    if hasattr(sample, "html"):
        return (lambda doc: doc.html), None
    if hasattr(sample, "serialize"):
        try:
            _ = sample.serialize()
            return (lambda doc: doc.serialize()), None
        except TypeError:
            pass
    return None, "compact serialization not supported by installed turbohtml version"


# ---------------------------------------------------------------------------
# Parse suite
# ---------------------------------------------------------------------------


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
            selectolax_html = _import_optional("selectolax.lexbor").LexborHTMLParser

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

        elif name == "bs4_lxml":
            beautiful_soup = _import_optional("bs4").BeautifulSoup
            _import_optional("lxml")

            def run() -> int:
                n = 0
                for html in html_strs:
                    soup = beautiful_soup(html, "lxml")
                    n += 1 if soup.name else 0
                return n

        elif name == "bs4_html_parser":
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
                    n += 1 if doc is not None else 0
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
            selectolax_html = _import_optional("selectolax.lexbor").LexborHTMLParser

            parsed = [selectolax_html(h) for h in html_strs]

            def run() -> int:
                return sum(len(t.html or "") for t in parsed)

        elif name == "lxml":
            lxml_html = _import_optional("lxml.html")

            parsed = [lxml_html.fromstring(h) for h in html_strs]

            def run() -> int:
                return sum(len(lxml_html.tostring(t, encoding="unicode", pretty_print=pretty)) for t in parsed)

        elif name == "turbohtml":
            serializer_fn, err = _make_turbo_serializer(pretty)
            if serializer_fn is None:
                return {"error": err or "not supported"}
            turbo_serialize = serializer_fn
            turbo_parse = _import_optional("turbohtml").parse
            parsed = [turbo_parse(h) for h in html_strs]

            def run() -> int:
                return sum(len(turbo_serialize(doc)) for doc in parsed)

        elif name in {"bs4_lxml", "bs4_html_parser"}:
            beautiful_soup = _import_optional("bs4").BeautifulSoup
            backend = "lxml" if name == "bs4_lxml" else "html.parser"
            if backend == "lxml":
                _import_optional("lxml")

            parsed = [beautiful_soup(h, backend) for h in html_strs]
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
            selectolax_html = _import_optional("selectolax.lexbor").LexborHTMLParser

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

        elif name == "turbohtml":
            turbo_parse = _import_optional("turbohtml").parse
            parsed = [turbo_parse(h) for h in html_strs]
            if not parsed or not hasattr(parsed[0], "select"):
                return {"error": "select() not supported by installed turbohtml version"}

            def run() -> int:
                count = 0
                for doc in parsed:
                    for sel in SELECTORS:
                        count += len(doc.select(sel))
                return count

        elif name in {"bs4_lxml", "bs4_html_parser"}:
            beautiful_soup = _import_optional("bs4").BeautifulSoup
            backend = "lxml" if name == "bs4_lxml" else "html.parser"
            if backend == "lxml":
                _import_optional("lxml")

            parsed = [beautiful_soup(h, backend) for h in html_strs]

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

    return _run_timed(run, warmup, iterations, 0, len(docs), record_matches=True)


# ---------------------------------------------------------------------------
# Output: console tables + human-readable Zensical Markdown
# ---------------------------------------------------------------------------


def _suite_parsers(suite: str, requested: list[str] | None) -> list[str]:
    defaults: dict[str, tuple[str, ...]] = {
        "parse": (
            "markupever",
            "markupever_bytes",
            "markupever_exact",
            "selectolax",
            "turbohtml",
            "lxml",
            "parsel",
            "bs4_lxml",
            "bs4_html_parser",
            "justhtml",
            "html5lib",
            "gumbo",
            "html.parser",
        ),
        "serialize_compact": (
            "markupever",
            "markupever_bytes",
            "selectolax",
            "turbohtml",
            "lxml",
            "parsel",
            "bs4_lxml",
            "bs4_html_parser",
            "justhtml",
            "html5lib",
        ),
        "serialize_pretty": (
            "markupever",
            "markupever_bytes",
            "turbohtml",
            "lxml",
            "bs4_lxml",
            "bs4_html_parser",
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
            "turbohtml",
            "lxml",
            "parsel",
            "bs4_lxml",
            "bs4_html_parser",
            "justhtml",
        ),
    }
    candidates = defaults[suite]
    if not requested:
        return list(candidates)
    wanted = set(requested)
    return [p for p in candidates if p in wanted]


def _ratio_text(time_s: float, baseline_s: float) -> str:
    if baseline_s <= 0 or time_s <= 0:
        return ""
    ratio = time_s / baseline_s
    if abs(ratio - 1.0) < 0.01:
        return "~same"
    if ratio > 1.0:
        return f"{ratio:.2f}x slower"
    return f"{1.0 / ratio:.2f}x faster"


def _sorted_ok_entries(results: dict[str, dict[str, Any]]) -> list[tuple[str, dict[str, Any]]]:
    ok = [(name, res) for name, res in results.items() if "error" not in res and res.get("iterations", 0) > 0]
    ok.sort(key=lambda item: item[1].get("median_time", item[1].get("mean_time", 0.0)))
    return ok


def print_suite_results(suite: str, results: dict[str, dict[str, Any]]) -> None:
    title, _, show_throughput = SUITE_META.get(suite, (suite.upper(), "", False))
    print(f"\n=== {title.upper()} ===")
    header = f"{'Library':<28} {'Median (ms)':>11} {'p95 (ms)':>10}"
    if show_throughput:
        header += f" {'MB/s':>8}"
    if suite == "select":
        header += f" {'Matches':>8}"
    header += "  vs MarkupEver"
    print(header)
    print("-" * len(header))

    baseline = results.get("markupever", {}).get("median_time", 0.0)
    for name, res in _sorted_ok_entries(results):
        label = DISPLAY_NAMES.get(name, name)
        med_ms = res["median_time"] * 1000
        p95_ms = res["p95_time"] * 1000
        line = f"{label:<28} {med_ms:>11.3f} {p95_ms:>10.3f}"
        if show_throughput:
            line += f" {res['mb_per_sec']:>8.1f}"
        if suite == "select":
            line += f" {res.get('matches', 0):>8d}"
        if name == "markupever":
            line += "  baseline"
        else:
            line += f"  {_ratio_text(res['median_time'], baseline)}"
        if res["errors"]:
            line += f"  [errors={res['errors']}]"
        print(line)

    for name, res in results.items():
        if "error" in res:
            label = DISPLAY_NAMES.get(name, name)
            print(f"{label:<28} SKIPPED ({res['error']})")


def _render_bar_chart(suite: str, results: dict[str, dict[str, Any]]) -> list[str]:
    _, _, is_throughput = SUITE_META[suite]
    entries = [(n, r) for n, r in _sorted_ok_entries(results) if n not in SECONDARY_VARIANTS]
    if not entries:
        return ["_No results recorded._"]

    if is_throughput:
        max_val = max(r["mb_per_sec"] for _, r in entries) or 1.0
        caption = "Longer bar = faster (higher throughput, median of timed runs)."
    else:
        fastest = entries[0][1]["median_time"] or 1.0
        caption = "Longer bar = faster (scaled relative to fastest median time)."

    lines = [f"*{caption}*", "", '<div class="bench-chart">']
    for name, res in entries:
        label = html_lib.escape(DISPLAY_NAMES.get(name, name))
        row_cls = "bench-row bench-row--highlight" if name == "markupever" else "bench-row"
        if is_throughput:
            pct = max(1.0, (res["mb_per_sec"] / max_val) * 100.0)
            metric = f"{res['mb_per_sec']:.1f} MB/s"
        else:
            pct = max(1.0, (fastest / res["median_time"]) * 100.0) if res["median_time"] > 0 else 0.0
            metric = f"{res['median_time'] * 1000:.2f} ms"
        lines.append(
            f'  <div class="{row_cls}">'
            f'<span class="bench-label">{label}</span>'
            f'<span class="bench-track"><span class="bench-fill" style="width: {pct:.1f}%"></span></span>'
            f'<span class="bench-value">{metric}</span>'
            f"</div>"
        )
    lines.append("</div>")
    return lines


def _render_details_table(suite: str, results: dict[str, dict[str, Any]]) -> list[str]:
    _, _, show_throughput = SUITE_META[suite]
    entries = _sorted_ok_entries(results)
    baseline = results.get("markupever", {}).get("median_time", 0.0)

    cols = ["Library", "Median (ms)", "Mean (ms)", "p95 (ms)", "Min–Max (ms)"]
    align = ["---", "---:", "---:", "---:", "---:"]
    if show_throughput:
        cols.append("MB/s")
        align.append("---:")
    if suite == "select":
        cols.append("Matches")
        align.append("---:")
    cols.append("vs MarkupEver")
    align.append("---")

    lines = [
        '??? info "Detailed numbers"',
        "",
        "    | " + " | ".join(cols) + " |",
        "    | " + " | ".join(align) + " |",
    ]

    for name, res in entries:
        label = DISPLAY_NAMES.get(name, name)
        if name == "markupever":
            label = f"**{label}**"
            vs = "**baseline**"
        else:
            vs = _ratio_text(res["median_time"], baseline)
        row = [
            label,
            f"{res['median_time'] * 1000:.3f}",
            f"{res['mean_time'] * 1000:.3f}",
            f"{res['p95_time'] * 1000:.3f}",
            f"{res['min_time'] * 1000:.3f}–{res['max_time'] * 1000:.3f}",
        ]
        if show_throughput:
            row.append(f"{res['mb_per_sec']:.1f}")
        if suite == "select":
            row.append(f"{res.get('matches', 0):,}")
        row.append(vs)
        lines.append("    | " + " | ".join(row) + " |")

    skipped = [(DISPLAY_NAMES.get(n, n), r["error"]) for n, r in results.items() if "error" in r]
    if skipped:
        lines.append("")
        lines.append("    _Skipped:_ " + "; ".join(f"{name} ({reason})" for name, reason in skipped) + ".")

    return lines


def _render_tldr(suites: dict[str, dict[str, dict[str, Any]]]) -> list[str]:
    bullets: list[str] = []

    for suite_id, label in (
        ("parse", "Parsing"),
        ("serialize_compact", "Compact serialization"),
        ("serialize_pretty", "Pretty serialization"),
        ("select", "CSS selectors"),
        ("build", "DOM building"),
    ):
        results = suites.get(suite_id)
        if not results:
            continue
        entries = [(n, r) for n, r in _sorted_ok_entries(results) if n not in SECONDARY_VARIANTS]
        me = results.get("markupever")
        if not entries or not me or "error" in me:
            continue
        rank = next((i + 1 for i, (n, _) in enumerate(entries) if n == "markupever"), None)
        if rank is None:
            continue
        if SUITE_META[suite_id][2]:
            metric = f"{me['mb_per_sec']:.1f} MB/s"
        else:
            metric = f"{me['median_time'] * 1000:.2f} ms"
        if rank == 1:
            bullets.append(f"- **{label}:** MarkupEver finishes **#1** ({metric}).")
        else:
            leader_name, leader_res = entries[0]
            leader_label = DISPLAY_NAMES.get(leader_name, leader_name)
            ratio = me["median_time"] / leader_res["median_time"] if leader_res["median_time"] > 0 else 1.0
            bullets.append(
                f"- **{label}:** MarkupEver ranks **#{rank} of {len(entries)}** ({metric}); {leader_label} leads ({ratio:.2f}× faster)."
            )

    return bullets


def render_markdown(payload: dict[str, Any]) -> str:
    metadata = payload.get("metadata", {})
    suites = payload.get("results", payload)
    corpus = metadata.get("corpus", {})
    versions = metadata.get("versions", {})

    lines: list[str] = [
        "---",
        "title: Benchmarks",
        "description: Real-world performance benchmarks and library comparison for MarkupEver.",
        "---",
        "",
        "# Benchmarks",
        "",
        "How fast is **MarkupEver** compared to other Python HTML libraries? Below are visual comparisons across five common workloads: **parsing**, **compact serialization**, **pretty serialization**, **CSS selector queries**, and **DOM building**.",
        "",
        "## At a Glance",
        "",
    ]

    lines.extend(_render_tldr(suites))
    lines.extend(["", "---", ""])

    for suite_id in ("parse", "serialize_compact", "serialize_pretty", "select", "build"):
        if suite_id not in suites:
            continue
        title, desc, _ = SUITE_META[suite_id]
        lines.extend([f"## {title}", "", desc, ""])
        lines.extend(_render_bar_chart(suite_id, suites[suite_id]))
        lines.append("")
        lines.extend(_render_details_table(suite_id, suites[suite_id]))
        lines.extend(["", "---", ""])

    lines.extend(
        [
            "## Which Library Should I Pick?",
            "",
            "| If you need… | Good choice |",
            "| --- | --- |",
            "| Fast, **spec-compliant HTML5 + XML**, CSS selectors, DOM mutation, streaming, and **free-threaded Python** | **MarkupEver** |",
            "| Maximum raw **HTML parsing speed** or built-in Markdown extraction (no XML) | **Selectolax (Lexbor)** or **turbohtml** |",
            "| **XPath**, **XSLT**, DTD/XML Schema validation, or Scrapy-style pipelines | **lxml** or **Parsel** |",
            "| Zero-dependency **pure-Python HTML5** (e.g. Pyodide) or built-in sanitization | **JustHTML** |",
            "| Familiar, forgiving API for quick scripts (pair with `lxml` for speed) | **BeautifulSoup (lxml)** |",
            "| Zero third-party dependencies for simple event scanning or small XML trees | **`html.parser`** / **`ElementTree`** |",
            "",
            "### Feature Comparison",
            "",
            "| Library | Engine | HTML5 Spec | XML | CSS Selectors | XPath | Streaming | Free-Threading |",
            "| --- | --- | :---: | :---: | :---: | :---: | :---: | :---: |",
            "| **MarkupEver** | Rust (`html5ever` / `xml5ever` / `selectors`) | Yes | Yes | Yes | No | Yes | Yes |",
            "| **Selectolax (Lexbor)** | C (Lexbor) | Yes | No | Yes | No | No | Yes |",
            "| **turbohtml** | C | Yes (WHATWG) | No | Yes | No | Tokenizer | Yes |",
            "| **lxml** | C (`libxml2`) | Partial | Yes | Via `cssselect` | Yes | `iterparse` | No |",
            "| **Parsel** | Python + `lxml` | Partial | Via `lxml` | Via `cssselect` | Yes | No | No |",
            "| **JustHTML** | Pure Python | Yes | No | Yes | No | No | Yes |",
            "| **BeautifulSoup** | Python (pluggable backend) | Backend | Via `lxml` | `soupsieve` | No | No | Backend |",
            "| **html5lib** | Pure Python | Yes | No | No | No | No | Yes |",
            "| **`html.parser`** | Python stdlib | Partial | No | No | No | Event-based | Yes |",
            "| **`ElementTree`** | C / Python stdlib | No | Yes | Minimal | Limited | `iterparse` | Yes |",
            "",
            "---",
            "",
            "## Methodology & Environment",
            "",
        ]
    )

    if corpus:
        total_kib = corpus.get("total_bytes", 0) / 1024
        lines.append(
            f"- **Corpus:** {corpus.get('doc_count', '?')} HTML documents ({total_kib:.1f} KiB UTF-8) from `{corpus.get('source', 'unknown')}`."
        )
    if metadata:
        lines.append(
            f"- **Timing:** {metadata.get('warmup', '?')} warmup runs, {metadata.get('iterations', '?')} timed runs per target (median reported)."
        )
        build_shape = metadata.get("build_shape", {})
        if build_shape:
            lines.append(
                f"- **Build tree:** {build_shape.get('sections')} sections × {build_shape.get('items_per_section')} list items."
            )
        lines.append(
            f"- **Runtime:** {metadata.get('python_impl', 'Python')} {metadata.get('python', '')} on `{metadata.get('platform', '')}` (`{metadata.get('cpu', 'unknown')}`)."
        )

    if versions:
        lines.extend(["", '??? info "Installed library versions"', ""])
        for pkg, ver in sorted(versions.items()):
            lines.append(f"    - `{pkg}` `{ver}`")

    selectors = metadata.get("selectors", list(SELECTORS))
    if selectors:
        lines.extend(["", '??? info "CSS selectors tested"', "", "    ```text"])
        lines.extend(f"    {s}" for s in selectors)
        lines.append("    ```")

    lines.extend(
        [
            "",
            "## Reproducing Locally",
            "",
            "```console",
            "make build-prod",
            "uv run --no-sync python benchmarks/performance.py --fetch-corpus",
            "uv run --no-sync \\",
            "    --with selectolax \\",
            "    --with lxml \\",
            "    --with cssselect \\",
            "    --with beautifulsoup4 \\",
            "    --with justhtml \\",
            "    --with html5lib \\",
            "    --with turbohtml \\",
            "    --with parsel \\",
            "    python benchmarks/performance.py --json benchmarks/results.json",
            "```",
            "",
            "To regenerate this page from a saved JSON run:",
            "",
            "```console",
            "uv run --no-sync python benchmarks/performance.py \\",
            "    --markdown-from benchmarks/results.json \\",
            "    --markdown-out docs/benchmarks.md",
            "```",
            "",
        ]
    )

    return "\n".join(lines)


def main() -> None:
    parser = argparse.ArgumentParser(description="Benchmark MarkupEver against optional Python HTML parsers.")
    parser.add_argument(
        "--fetch-corpus", action="store_true", help="Download real-world HTML pages into benchmarks/corpus/ and exit."
    )
    parser.add_argument(
        "--force", action="store_true", help="Re-download existing files when used with --fetch-corpus."
    )
    parser.add_argument(
        "--suite",
        nargs="+",
        choices=[*ALL_SUITES, "all"],
        default=["all"],
        help="Benchmark suite(s) to run (default: all).",
    )
    parser.add_argument(
        "--synthetic",
        action="store_true",
        help="Use the synthetic HTML generator instead of the real-world corpus.",
    )
    parser.add_argument(
        "--size",
        choices=list(SIZE_PRESETS),
        default="medium",
        help="Synthetic corpus preset when --synthetic is set (and build tree size, default: medium).",
    )
    parser.add_argument("--html-dir", type=pathlib.Path, help="Directory of local .html/.htm files to benchmark.")
    parser.add_argument("--files", nargs="+", type=pathlib.Path, help="Explicit HTML file paths to benchmark.")
    parser.add_argument(
        "--parsers",
        nargs="+",
        choices=ALL_PARSERS,
        help="Filter which parser/target names to run.",
    )
    parser.add_argument("--warmup", type=int, default=5, help="Warmup iterations per target (default: 5).")
    parser.add_argument("--iterations", type=int, default=50, help="Timed iterations per target (default: 50).")
    parser.add_argument(
        "--json", type=pathlib.Path, help="Optional path to write raw benchmark results + metadata as JSON."
    )
    parser.add_argument(
        "--markdown-from",
        type=pathlib.Path,
        help="Render human-readable Markdown from an existing JSON results file and exit.",
    )
    parser.add_argument(
        "--markdown-out",
        type=pathlib.Path,
        help="Optional file path to write rendered Markdown (otherwise prints to stdout).",
    )
    args = parser.parse_args()

    if args.markdown_from:
        payload = json.loads(args.markdown_from.read_text(encoding="utf-8"))
        md = render_markdown(payload)
        if args.markdown_out:
            args.markdown_out.write_text(md, encoding="utf-8")
            print(f"Wrote Markdown report to {args.markdown_out}")
        else:
            print(md)
        return

    if args.fetch_corpus:
        fetch_corpus(CORPUS_DIR, force=args.force)
        return

    if args.warmup < 0 or args.iterations <= 0:
        parser.error("--warmup must be >= 0 and --iterations must be > 0")

    suites = list(ALL_SUITES) if "all" in args.suite else args.suite
    docs, corpus_info = load_corpus(args)
    _, build_sections, build_items = SIZE_PRESETS[args.size]
    metadata = _collect_metadata(args, corpus_info, build_sections, build_items)

    print(
        f"Corpus: {corpus_info['doc_count']} HTML document(s), {corpus_info['total_bytes'] / 1024:.1f} KiB UTF-8 "
        f"({corpus_info['source']}) | warmup={args.warmup}, iterations={args.iterations}"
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

    payload = {"metadata": metadata, "results": all_results}
    if args.json:
        args.json.write_text(json.dumps(payload, indent=2), encoding="utf-8")
        print(f"\nSaved JSON results to {args.json}")

    if args.markdown_out:
        args.markdown_out.write_text(render_markdown(payload), encoding="utf-8")
        print(f"Wrote Markdown report to {args.markdown_out}")


if __name__ == "__main__":
    main()
