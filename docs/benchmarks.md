---
title: Benchmarks
description: Real-world performance benchmarks and library comparison for MarkupEver.
---

# Benchmarks

How fast is **MarkupEver** compared to other Python HTML libraries? Below are visual comparisons across five common workloads: **parsing**, **compact serialization**, **pretty serialization**, **CSS selector queries**, and **DOM building**.

## At a Glance

- **Parsing:** MarkupEver ranks **#3 of 10** (66.0 MB/s); turbohtml leads (3.71× faster).
- **Compact serialization:** MarkupEver finishes **#1** (521.1 MB/s).
- **Pretty serialization:** MarkupEver finishes **#1** (342.7 MB/s).
- **CSS selectors:** MarkupEver ranks **#3 of 8** (21.31 ms); turbohtml leads (4.10× faster).
- **DOM building:** MarkupEver ranks **#2 of 4** (0.23 ms); ElementTree (stdlib) leads (1.90× faster).

---

## Parsing

Parses every HTML document in the corpus into a DOM tree.

*Longer bar = faster (higher throughput, median of timed runs).*

<div class="bench-chart">
  <div class="bench-row"><span class="bench-label">turbohtml</span><span class="bench-track"><span class="bench-fill" style="width: 100.0%"></span></span><span class="bench-value">244.9 MB/s</span></div>
  <div class="bench-row"><span class="bench-label">Selectolax (Lexbor)</span><span class="bench-track"><span class="bench-fill" style="width: 86.5%"></span></span><span class="bench-value">211.8 MB/s</span></div>
  <div class="bench-row bench-row--highlight"><span class="bench-label">MarkupEver</span><span class="bench-track"><span class="bench-fill" style="width: 26.9%"></span></span><span class="bench-value">66.0 MB/s</span></div>
  <div class="bench-row"><span class="bench-label">Parsel</span><span class="bench-track"><span class="bench-fill" style="width: 26.7%"></span></span><span class="bench-value">65.4 MB/s</span></div>
  <div class="bench-row"><span class="bench-label">lxml</span><span class="bench-track"><span class="bench-fill" style="width: 26.1%"></span></span><span class="bench-value">63.9 MB/s</span></div>
  <div class="bench-row"><span class="bench-label">html.parser (stdlib)</span><span class="bench-track"><span class="bench-fill" style="width: 5.5%"></span></span><span class="bench-value">13.4 MB/s</span></div>
  <div class="bench-row"><span class="bench-label">JustHTML</span><span class="bench-track"><span class="bench-fill" style="width: 4.7%"></span></span><span class="bench-value">11.6 MB/s</span></div>
  <div class="bench-row"><span class="bench-label">BeautifulSoup (lxml)</span><span class="bench-track"><span class="bench-fill" style="width: 2.3%"></span></span><span class="bench-value">5.7 MB/s</span></div>
  <div class="bench-row"><span class="bench-label">BeautifulSoup (html.parser)</span><span class="bench-track"><span class="bench-fill" style="width: 1.5%"></span></span><span class="bench-value">3.8 MB/s</span></div>
  <div class="bench-row"><span class="bench-label">html5lib</span><span class="bench-track"><span class="bench-fill" style="width: 1.4%"></span></span><span class="bench-value">3.3 MB/s</span></div>
</div>

??? info "Detailed numbers"

    | Library | Median (ms) | Mean (ms) | p95 (ms) | Min–Max (ms) | MB/s | vs MarkupEver |
    | --- | ---: | ---: | ---: | ---: | ---: | --- |
    | turbohtml | 22.631 | 22.987 | 24.457 | 22.595–25.003 | 244.9 | 3.71x faster |
    | Selectolax (Lexbor) | 26.172 | 26.236 | 26.453 | 26.121–26.468 | 211.8 | 3.21x faster |
    | **MarkupEver** | 84.027 | 84.792 | 88.595 | 83.568–91.794 | 66.0 | **baseline** |
    | MarkupEver (bytes) | 84.483 | 85.136 | 87.609 | 83.727–87.871 | 65.6 | ~same |
    | Parsel | 84.797 | 84.915 | 85.770 | 84.423–85.923 | 65.4 | ~same |
    | lxml | 86.771 | 86.733 | 87.083 | 86.293–87.253 | 63.9 | 1.03x slower |
    | MarkupEver (exact_errors) | 202.573 | 202.648 | 203.399 | 201.988–203.548 | 27.4 | 2.41x slower |
    | html.parser (stdlib) | 414.180 | 415.078 | 418.816 | 413.541–419.906 | 13.4 | 4.93x slower |
    | JustHTML | 476.997 | 477.209 | 479.579 | 475.449–479.689 | 11.6 | 5.68x slower |
    | BeautifulSoup (lxml) | 970.174 | 970.603 | 974.001 | 968.638–975.323 | 5.7 | 11.55x slower |
    | BeautifulSoup (html.parser) | 1460.676 | 1461.997 | 1469.839 | 1457.652–1473.114 | 3.8 | 17.38x slower |
    | html5lib | 1656.513 | 1657.112 | 1659.364 | 1654.342–1659.699 | 3.3 | 19.71x slower |

    _Skipped:_ html5-parser (Gumbo) (unavailable (html5-parser and lxml are using different versions of libxml2. This happens commonly when using pip installed versions of lxml. Use pip install --no-binary lxml lxml instead. libxml2 versions: html5-parser: (2, 15, 4) != lxml: (2, 14, 6))).

---

## Serialization (Compact)

Writes pre-parsed DOMs back to HTML with no indentation.

*Longer bar = faster (higher throughput, median of timed runs).*

<div class="bench-chart">
  <div class="bench-row bench-row--highlight"><span class="bench-label">MarkupEver</span><span class="bench-track"><span class="bench-fill" style="width: 100.0%"></span></span><span class="bench-value">521.1 MB/s</span></div>
  <div class="bench-row"><span class="bench-label">turbohtml</span><span class="bench-track"><span class="bench-fill" style="width: 68.3%"></span></span><span class="bench-value">355.7 MB/s</span></div>
  <div class="bench-row"><span class="bench-label">Selectolax (Lexbor)</span><span class="bench-track"><span class="bench-fill" style="width: 61.5%"></span></span><span class="bench-value">320.4 MB/s</span></div>
  <div class="bench-row"><span class="bench-label">Parsel</span><span class="bench-track"><span class="bench-fill" style="width: 32.2%"></span></span><span class="bench-value">167.7 MB/s</span></div>
  <div class="bench-row"><span class="bench-label">lxml</span><span class="bench-track"><span class="bench-fill" style="width: 29.0%"></span></span><span class="bench-value">151.3 MB/s</span></div>
  <div class="bench-row"><span class="bench-label">JustHTML</span><span class="bench-track"><span class="bench-fill" style="width: 7.6%"></span></span><span class="bench-value">39.5 MB/s</span></div>
  <div class="bench-row"><span class="bench-label">BeautifulSoup (lxml)</span><span class="bench-track"><span class="bench-fill" style="width: 1.9%"></span></span><span class="bench-value">10.0 MB/s</span></div>
  <div class="bench-row"><span class="bench-label">BeautifulSoup (html.parser)</span><span class="bench-track"><span class="bench-fill" style="width: 1.9%"></span></span><span class="bench-value">10.0 MB/s</span></div>
  <div class="bench-row"><span class="bench-label">html5lib</span><span class="bench-track"><span class="bench-fill" style="width: 1.6%"></span></span><span class="bench-value">8.1 MB/s</span></div>
</div>

??? info "Detailed numbers"

    | Library | Median (ms) | Mean (ms) | p95 (ms) | Min–Max (ms) | MB/s | vs MarkupEver |
    | --- | ---: | ---: | ---: | ---: | ---: | --- |
    | MarkupEver (bytes) | 9.277 | 9.305 | 9.464 | 9.242–9.566 | 597.6 | 1.15x faster |
    | **MarkupEver** | 10.639 | 10.652 | 10.736 | 10.581–10.757 | 521.1 | **baseline** |
    | turbohtml | 15.586 | 15.526 | 15.918 | 14.274–15.976 | 355.7 | 1.46x slower |
    | Selectolax (Lexbor) | 17.302 | 17.314 | 17.395 | 17.225–17.397 | 320.4 | 1.63x slower |
    | Parsel | 33.054 | 33.102 | 33.426 | 32.837–33.588 | 167.7 | 3.11x slower |
    | lxml | 36.634 | 36.970 | 38.567 | 36.449–39.782 | 151.3 | 3.44x slower |
    | JustHTML | 140.185 | 140.176 | 141.343 | 139.237–141.775 | 39.5 | 13.18x slower |
    | BeautifulSoup (lxml) | 554.130 | 554.477 | 555.352 | 553.654–555.448 | 10.0 | 52.09x slower |
    | BeautifulSoup (html.parser) | 554.161 | 554.204 | 556.025 | 552.087–556.991 | 10.0 | 52.09x slower |
    | html5lib | 682.750 | 683.494 | 687.936 | 681.216–690.771 | 8.1 | 64.18x slower |

---

## Serialization (Pretty)

Writes pre-parsed DOMs back to indented, readable HTML.

*Longer bar = faster (higher throughput, median of timed runs).*

<div class="bench-chart">
  <div class="bench-row bench-row--highlight"><span class="bench-label">MarkupEver</span><span class="bench-track"><span class="bench-fill" style="width: 100.0%"></span></span><span class="bench-value">342.7 MB/s</span></div>
  <div class="bench-row"><span class="bench-label">lxml</span><span class="bench-track"><span class="bench-fill" style="width: 40.7%"></span></span><span class="bench-value">139.6 MB/s</span></div>
  <div class="bench-row"><span class="bench-label">JustHTML</span><span class="bench-track"><span class="bench-fill" style="width: 4.2%"></span></span><span class="bench-value">14.2 MB/s</span></div>
  <div class="bench-row"><span class="bench-label">BeautifulSoup (lxml)</span><span class="bench-track"><span class="bench-fill" style="width: 2.6%"></span></span><span class="bench-value">8.8 MB/s</span></div>
  <div class="bench-row"><span class="bench-label">BeautifulSoup (html.parser)</span><span class="bench-track"><span class="bench-fill" style="width: 2.6%"></span></span><span class="bench-value">8.8 MB/s</span></div>
</div>

??? info "Detailed numbers"

    | Library | Median (ms) | Mean (ms) | p95 (ms) | Min–Max (ms) | MB/s | vs MarkupEver |
    | --- | ---: | ---: | ---: | ---: | ---: | --- |
    | MarkupEver (bytes) | 13.803 | 13.835 | 14.040 | 13.740–14.205 | 401.6 | 1.17x faster |
    | **MarkupEver** | 16.174 | 16.189 | 16.277 | 16.094–16.279 | 342.7 | **baseline** |
    | lxml | 39.711 | 40.317 | 43.230 | 38.283–43.825 | 139.6 | 2.46x slower |
    | JustHTML | 389.228 | 389.526 | 391.857 | 388.197–392.817 | 14.2 | 24.06x slower |
    | BeautifulSoup (lxml) | 629.366 | 629.625 | 631.027 | 628.880–631.525 | 8.8 | 38.91x slower |
    | BeautifulSoup (html.parser) | 629.815 | 629.767 | 630.623 | 628.629–630.644 | 8.8 | 38.94x slower |

    _Skipped:_ turbohtml (pretty serialization not supported by installed turbohtml version).

---

## CSS Selectors

Runs 9 common CSS selectors against every pre-parsed document.

*Longer bar = faster (scaled relative to fastest median time).*

<div class="bench-chart">
  <div class="bench-row"><span class="bench-label">turbohtml</span><span class="bench-track"><span class="bench-fill" style="width: 100.0%"></span></span><span class="bench-value">5.19 ms</span></div>
  <div class="bench-row"><span class="bench-label">Selectolax (Lexbor)</span><span class="bench-track"><span class="bench-fill" style="width: 26.1%"></span></span><span class="bench-value">19.87 ms</span></div>
  <div class="bench-row bench-row--highlight"><span class="bench-label">MarkupEver</span><span class="bench-track"><span class="bench-fill" style="width: 24.4%"></span></span><span class="bench-value">21.31 ms</span></div>
  <div class="bench-row"><span class="bench-label">lxml</span><span class="bench-track"><span class="bench-fill" style="width: 7.6%"></span></span><span class="bench-value">68.03 ms</span></div>
  <div class="bench-row"><span class="bench-label">Parsel</span><span class="bench-track"><span class="bench-fill" style="width: 5.7%"></span></span><span class="bench-value">91.69 ms</span></div>
  <div class="bench-row"><span class="bench-label">BeautifulSoup (html.parser)</span><span class="bench-track"><span class="bench-fill" style="width: 1.8%"></span></span><span class="bench-value">285.63 ms</span></div>
  <div class="bench-row"><span class="bench-label">BeautifulSoup (lxml)</span><span class="bench-track"><span class="bench-fill" style="width: 1.8%"></span></span><span class="bench-value">286.21 ms</span></div>
  <div class="bench-row"><span class="bench-label">JustHTML</span><span class="bench-track"><span class="bench-fill" style="width: 1.0%"></span></span><span class="bench-value">1066.18 ms</span></div>
</div>

??? info "Detailed numbers"

    | Library | Median (ms) | Mean (ms) | p95 (ms) | Min–Max (ms) | Matches | vs MarkupEver |
    | --- | ---: | ---: | ---: | ---: | ---: | --- |
    | turbohtml | 5.192 | 5.195 | 5.257 | 5.148–5.268 | 38,778 | 4.10x faster |
    | Selectolax (Lexbor) | 19.872 | 19.885 | 20.017 | 19.749–20.019 | 38,773 | 1.07x faster |
    | **MarkupEver** | 21.308 | 21.282 | 21.462 | 21.036–21.494 | 38,854 | **baseline** |
    | lxml | 68.028 | 72.025 | 84.751 | 67.620–85.191 | 38,862 | 3.19x slower |
    | Parsel | 91.691 | 92.550 | 96.644 | 91.354–100.263 | 38,862 | 4.30x slower |
    | BeautifulSoup (html.parser) | 285.627 | 285.660 | 286.255 | 284.901–286.396 | 38,773 | 13.40x slower |
    | BeautifulSoup (lxml) | 286.206 | 286.127 | 286.641 | 285.532–286.715 | 38,773 | 13.43x slower |
    | JustHTML | 1066.179 | 1066.770 | 1070.277 | 1062.658–1070.588 | 38,518 | 50.04x slower |

---

## DOM Building

Constructs a DOM tree programmatically from scratch.

*Longer bar = faster (scaled relative to fastest median time).*

<div class="bench-chart">
  <div class="bench-row"><span class="bench-label">ElementTree (stdlib)</span><span class="bench-track"><span class="bench-fill" style="width: 100.0%"></span></span><span class="bench-value">0.12 ms</span></div>
  <div class="bench-row bench-row--highlight"><span class="bench-label">MarkupEver</span><span class="bench-track"><span class="bench-fill" style="width: 52.5%"></span></span><span class="bench-value">0.23 ms</span></div>
  <div class="bench-row"><span class="bench-label">lxml</span><span class="bench-track"><span class="bench-fill" style="width: 21.7%"></span></span><span class="bench-value">0.55 ms</span></div>
  <div class="bench-row"><span class="bench-label">BeautifulSoup</span><span class="bench-track"><span class="bench-fill" style="width: 8.8%"></span></span><span class="bench-value">1.36 ms</span></div>
</div>

??? info "Detailed numbers"

    | Library | Median (ms) | Mean (ms) | p95 (ms) | Min–Max (ms) | vs MarkupEver |
    | --- | ---: | ---: | ---: | ---: | --- |
    | ElementTree (stdlib) | 0.120 | 0.120 | 0.128 | 0.112–0.131 | 1.90x faster |
    | **MarkupEver** | 0.228 | 0.233 | 0.257 | 0.216–0.265 | **baseline** |
    | lxml | 0.551 | 0.549 | 0.566 | 0.529–0.569 | 2.42x slower |
    | BeautifulSoup | 1.363 | 1.366 | 1.398 | 1.331–1.400 | 5.98x slower |

---

## Which Library Should I Pick?

| If you need… | Good choice |
| --- | --- |
| Fast, **spec-compliant HTML5 + XML**, CSS selectors, DOM mutation, streaming, and **free-threaded Python** | **MarkupEver** |
| Maximum raw **HTML parsing speed** or built-in Markdown extraction (no XML) | **Selectolax (Lexbor)** or **turbohtml** |
| **XPath**, **XSLT**, DTD/XML Schema validation, or Scrapy-style pipelines | **lxml** or **Parsel** |
| Zero-dependency **pure-Python HTML5** (e.g. Pyodide) or built-in sanitization | **JustHTML** |
| Familiar, forgiving API for quick scripts (pair with `lxml` for speed) | **BeautifulSoup (lxml)** |
| Zero third-party dependencies for simple event scanning or small XML trees | **`html.parser`** / **`ElementTree`** |

### Feature Comparison

| Library | Engine | HTML5 Spec | XML | CSS Selectors | XPath | Streaming | Free-Threading |
| --- | --- | :---: | :---: | :---: | :---: | :---: | :---: |
| **MarkupEver** | Rust (`html5ever` / `xml5ever` / `selectors`) | Yes | Yes | Yes | No | Yes | Yes |
| **Selectolax (Lexbor)** | C (Lexbor) | Yes | No | Yes | No | No | Yes |
| **turbohtml** | C | Yes (WHATWG) | No | Yes | No | Tokenizer | Yes |
| **lxml** | C (`libxml2`) | Partial | Yes | Via `cssselect` | Yes | `iterparse` | No |
| **Parsel** | Python + `lxml` | Partial | Via `lxml` | Via `cssselect` | Yes | No | No |
| **JustHTML** | Pure Python | Yes | No | Yes | No | No | Yes |
| **BeautifulSoup** | Python (pluggable backend) | Backend | Via `lxml` | `soupsieve` | No | No | Backend |
| **html5lib** | Pure Python | Yes | No | No | No | No | Yes |
| **`html.parser`** | Python stdlib | Partial | No | No | No | Event-based | Yes |
| **`ElementTree`** | C / Python stdlib | No | Yes | Minimal | Limited | `iterparse` | Yes |

---

## Methodology & Environment

- **Corpus:** 16 HTML documents (5676.4 KiB UTF-8) from `real-world corpus (benchmarks/corpus)`.
- **Timing:** 2 warmup runs, 10 timed runs per target (median reported).
- **Build tree:** 12 sections × 8 list items.
- **Runtime:** CPython 3.14.10 on `Linux-7.3.8-arch1-1-x86_64-with-glibc2.44` (`11th Gen Intel(R) Core(TM) i3-1115G4 @ 3.00GHz`).

??? info "Installed library versions"

    - `beautifulsoup4` `4.15.0`
    - `cssselect` `1.6.0`
    - `html5-parser` `0.5.1`
    - `html5lib` `1.1`
    - `justhtml` `3.24.0`
    - `lxml` `6.2.1`
    - `markupever` `1.0.0`
    - `parsel` `1.12.1`
    - `selectolax` `1.0.2`
    - `turbohtml` `1.18.2`

??? info "CSS selectors tested"

    ```text
    a[href]
    img[src]
    meta[content]
    div p
    ul > li
    h1, h2, h3
    a[href^='http']
    div[class]
    li:not(:first-child)
    ```

## Reproducing Locally

```console
make build-prod
uv run --no-sync python benchmarks/performance.py --fetch-corpus
uv run --no-sync \
    --with selectolax \
    --with lxml \
    --with cssselect \
    --with beautifulsoup4 \
    --with justhtml \
    --with html5lib \
    --with turbohtml \
    --with parsel \
    python benchmarks/performance.py --json benchmarks/results.json
```

To regenerate this page from a saved JSON run:

```console
uv run --no-sync python benchmarks/performance.py \
    --markdown-from benchmarks/results.json \
    --markdown-out docs/benchmarks.md
```
