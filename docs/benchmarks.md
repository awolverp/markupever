---
title: Benchmarks
description: Performance benchmarks and library comparison for MarkupEver.
---

# Benchmarks

This page compares **MarkupEver** against popular Python HTML/XML libraries across five workloads: **parsing**, **compact serialization**, **pretty serialization**, **DOM building**, and **CSS selector querying**.

All results were collected with [`benchmarks/performance.py`](https://github.com/awolverp/markupever/blob/master/benchmarks/performance.py) using a release build of MarkupEver.

## Key Takeaways

- **Fastest serialization:** `markupever_bytes` reaches **287.9 MB/s** compact.
- **Fastest CSS querying:** Running 7 selectors across 20 documents takes **2.506 ms**; **3.16×** faster than `parsel`, **4.96×** faster than `lxml`, **23.4×** faster than `bs4`, and **50.4×** faster than `justhtml`.
- **Fastest HTML DOM building:** Constructing a tree from scratch takes **0.262 ms**. Only `xml.etree.ElementTree` is faster (**0.126 ms**), as it builds a minimal XML tree without HTML5 semantics.
- **Fast, spec-compliant HTML5 parsing:** MarkupEver parses at **31.6 MB/s**, the fastest after `parsel`.

## Methodology

The benchmark uses the `medium` synthetic corpus so anyone can reproduce it without downloading external datasets:

- **Corpus (`parse`, `serialize_*`, `select`):** 20 deterministic HTML5 documents totaling **249.0 KiB** UTF-8 (each with 12 `<section>` blocks containing headings, links, lists, comments, cards, and tables).
- **Build tree (`build`):** 1 document with 12 sections × 8 list items per section.
- **Skipped targets:** `selectolax` was not installed, and `html5-parser` (`gumbo`) could not run due to a `libxml2` version mismatch with `lxml` (`2.15.4` vs `2.14.6`). `turbohtml` is currently wired into the `parse` suite only.
- **`bs4` backend:** BeautifulSoup was benchmarked with the stdlib `html.parser` backend.

??? note "CSS selectors used in the `select` suite"

    ```text
    a[href]
    div.card > p
    section#section-0 li.item
    table tbody tr:nth-child(even) td
    article h2, article p.summary
    li:not(.disabled)
    nav a[href^='/']
    ```

!!! note "About throughput and ratios"
Tables are sorted by **Mean (ms)** ascending (fastest first). Throughput (`MB/s`) is calculated from the UTF-8 input size processed per second. Ratios compare each target against `markupever` (`str` API, default options).

---

## Results

### Parse

Parses all 20 HTML5 documents into a DOM (or runs the event callbacks for `html.parser`).

| Target                 |  Mean (ms) |   Min (ms) |   Max (ms) |     MB/s | vs `markupever`  |
| ---------------------- | ---------: | ---------: | ---------: | -------: | ---------------- |
| `turbohtml`            |      1.891 |      1.677 |      1.974 |    128.6 | 4.07× faster     |
| `lxml`                 |      5.116 |      5.034 |      5.222 |     47.5 | 1.51× faster     |
| `parsel`               |      6.106 |      5.974 |      6.392 |     39.8 | 1.26× faster     |
| **`markupever`**       |  **7.699** |  **7.550** |  **7.935** | **31.6** | **baseline**     |
| **`markupever_bytes`** |  **7.865** |  **7.486** | **10.694** | **30.9** | **1.02× slower** |
| **`markupever_exact`** | **11.334** | **11.244** | **11.408** | **21.5** | **1.47× slower** |
| `html.parser`          |     42.077 |     41.809 |     42.400 |      5.8 | 5.46× slower     |
| `justhtml`             |     71.647 |     71.330 |     72.050 |      3.4 | 9.31× slower     |
| `html5lib`             |    160.211 |    159.634 |    160.506 |      1.5 | 20.81× slower    |
| `bs4`                  |    169.054 |    168.645 |    169.620 |      1.4 | 21.96× slower    |

_`markupever_exact` enables `HtmlOptions(exact_errors=True)` for exact HTML5 parse-error reporting, adding ~1.47× overhead compared to default parsing._

### Serialize (Compact)

Serializes pre-parsed DOMs back to HTML without indentation.

| Target                 | Mean (ms) |  Min (ms) |  Max (ms) |      MB/s | vs `markupever`  |
| ---------------------- | --------: | --------: | --------: | --------: | ---------------- |
| **`markupever_bytes`** | **0.845** | **0.814** | **0.878** | **287.9** | **1.01× faster** |
| **`markupever`**       | **0.856** | **0.817** | **0.955** | **284.2** | **baseline**     |
| `parsel`               |     2.430 |     2.384 |     2.525 |     100.1 | 2.84× slower     |
| `lxml`                 |     2.600 |     2.541 |     2.770 |      93.5 | 3.04× slower     |
| `justhtml`             |    13.791 |    13.670 |    13.974 |      17.6 | 16.12× slower    |
| `bs4`                  |    60.014 |    59.810 |    60.284 |       4.1 | 70.14× slower    |
| `html5lib`             |    80.705 |    80.178 |    81.170 |       3.0 | 94.33× slower    |

### Serialize (Pretty)

Serializes pre-parsed DOMs with indentation / pretty-printing enabled (`indent=2` for MarkupEver).

| Target                 | Mean (ms) |  Min (ms) |  Max (ms) |      MB/s | vs `markupever`  |
| ---------------------- | --------: | --------: | --------: | --------: | ---------------- |
| **`markupever_bytes`** | **1.307** | **1.248** | **1.372** | **186.1** | **1.08× faster** |
| **`markupever`**       | **1.412** | **1.292** | **1.580** | **172.2** | **baseline**     |
| `lxml`                 |     2.750 |     2.655 |     2.950 |      88.4 | 1.95× slower     |
| `justhtml`             |    38.721 |    38.489 |    38.799 |       6.3 | 27.42× slower    |
| `bs4`                  |    72.427 |    71.128 |    73.872 |       3.4 | 51.29× slower    |

_`html5lib` and `parsel` do not expose built-in pretty HTML serialization in this suite._

### Build

Constructs a DOM tree programmatically from scratch (12 sections × 8 list items, plus comments and text nodes).

| Target           | Mean (ms) |  Min (ms) |  Max (ms) | vs `markupever` |
| ---------------- | --------: | --------: | --------: | --------------- |
| `stdlib.etree`   |     0.126 |     0.120 |     0.132 | 2.08× faster    |
| **`markupever`** | **0.262** | **0.215** | **0.326** | **baseline**    |
| `lxml`           |     0.558 |     0.522 |     0.619 | 2.13× slower    |
| `bs4`            |     1.409 |     1.346 |     1.592 | 5.38× slower    |

### CSS Select

Runs all 7 CSS selectors against each of the 20 pre-parsed documents and counts matching elements.

| Target           | Mean (ms) |  Min (ms) |  Max (ms) | vs `markupever` |
| ---------------- | --------: | --------: | --------: | --------------- |
| **`markupever`** | **2.506** | **2.481** | **2.548** | **baseline**    |
| `parsel`         |     7.919 |     7.773 |     7.978 | 3.16× slower    |
| `lxml`           |    12.438 |    11.796 |    14.429 | 4.96× slower    |
| `bs4`            |    58.750 |    57.236 |    61.309 | 23.44× slower   |
| `justhtml`       |   126.251 |   125.810 |   127.287 | 50.37× slower   |

---

## Library Comparison

Speed is only one axis. The table below summarizes the key architectural and feature differences across the libraries tested.

| Library                     | Core                                          |       HTML5 Spec       |     XML Support      |     CSS Selectors     |  XPath  |     Streaming     |      Free-Threading      | Dependencies                             |
| --------------------------- | --------------------------------------------- | :--------------------: | :------------------: | :-------------------: | :-----: | :---------------: | :----------------------: | ---------------------------------------- |
| **MarkupEver**              | Rust (`html5ever` / `xml5ever` / `selectors`) |          Yes           |         Yes          |          Yes          |   No    |        Yes        | Yes (`gil_used = false`) | None (prebuilt wheel)                    |
| **lxml**                    | C (`libxml2`)                                 | Partial (HTML4-style)  | Yes (full, XSLT/DTD) |    Via `cssselect`    |   Yes   | Yes (`iterparse`) |            No            | `libxml2` / `libxslt`                    |
| **parsel**                  | Python + `lxml`                               |  Partial (via `lxml`)  |   Yes (via `lxml`)   | Yes (via `cssselect`) |   Yes   |        No         |            No            | `lxml`, `cssselect`, `jmespath`, `w3lib` |
| **turbohtml**               | C                                             | Yes (WHATWG tokenizer) |          No          |          Yes          |   No    |     Tokenizer     |           Yes            | None (prebuilt wheel)                    |
| **justhtml**                | Pure Python                                   |       Yes (full)       |          No          |          Yes          |   No    |        No         |    Yes (pure Python)     | None                                     |
| **BeautifulSoup (`bs4`)**   | Pure Python (pluggable backend)               |   Backend-dependent    |      Via `lxml`      |   Yes (`soupsieve`)   |   No    |        No         |    Backend-dependent     | `soupsieve` (+ optional backend)         |
| **html5lib**                | Pure Python                                   |       Yes (full)       |          No          |  No (adapter needed)  |   No    |        No         |    Yes (pure Python)     | `six`, `webencodings`                    |
| **`html.parser`**           | Python stdlib                                 |        Partial         |          No          |          No           |   No    | Yes (event-based) |           Yes            | Stdlib                                   |
| **`xml.etree.ElementTree`** | C / Python stdlib                             |           No           |         Yes          |    Minimal subset     | Limited | Yes (`iterparse`) |           Yes            | Stdlib                                   |

---

## Choosing the Right Library

Pick the tool that matches your workload and constraints:

- **Choose MarkupEver** when you want an all-around fast, **spec-compliant HTML5 and XML** toolkit with **CSS selectors**, **DOM building/mutation**, **very fast compact & pretty serialization**, **streaming parsing**, **full type stubs**, and **thread safety / free-threaded Python** support; without juggling multiple C libraries.
- **Choose `lxml` or `parsel`** when you need **XPath**, **XSLT**, **DTD/XML Schema validation**, **Scrapy-style extraction pipelines** (regex/JMESPath in `parsel`), or **raw HTML parsing speed** on documents where `libxml2`'s HTML4-style parser is acceptable.
- **Choose `turbohtml`** when you specifically prioritize **maximum HTML parsing speed** or built-in main-content/Markdown extraction, and do not need XML or `html5ever`-backed parsing.
- **Choose `justhtml`** when you need a **zero-dependency, pure-Python, spec-compliant HTML5 parser** (e.g. Pyodide, restricted environments, or where compiled wheels cannot be used) or want **built-in HTML sanitization by default**.
- **Choose `BeautifulSoup` (`bs4`)** when you prefer its **forgiving, familiar API** for quick scripts and small documents, or need to swap parser backends (`html.parser`, `lxml`, `html5lib`). Note that pairing `bs4` with `lxml` is noticeably faster than the `html.parser` backend shown here.
- **Choose `html5lib`** when you are maintaining legacy code that relies on its specific tree-builder integrations. For new pure-Python HTML5 projects, `justhtml` is both faster and actively designed as a modern replacement.
- **Choose `html.parser` or `xml.etree.ElementTree`** when you want **zero third-party dependencies** for simple event-driven HTML scanning (`html.parser`) or lightweight XML tree construction (`ElementTree`).

---

## Reproducing the Benchmarks

Build MarkupEver in release mode, then run `benchmarks/performance.py` with the comparison libraries installed in an ephemeral environment:

```console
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

Useful flags:

- `--size small|medium|large`; choose the synthetic corpus size (default: `medium`).
- `--html-dir DIR` or `--files FILE...`; benchmark against your own HTML files.
- `--suite parse serialize_compact serialize_pretty build select`; run a subset of suites.
- `--parsers NAME...`; filter specific targets.
- `--json output.json`; save raw results as JSON.
