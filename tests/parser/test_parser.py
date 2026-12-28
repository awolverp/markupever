import io
import sys
import time
from concurrent.futures import ThreadPoolExecutor

import pytest

from markupever import (
    BaseNode,
    Document,
    Element,
    HtmlOptions,
    Parser,
    QualName,
    TreeDom,
    XmlOptions,
    parse,
    parse_file,
)


def _reachable_count(dom: TreeDom) -> int:
    count = 0
    pending: list[BaseNode] = [dom.root]
    while pending:
        node = pending.pop()
        count += 1
        pending.extend(node.children())

    return count


def test_parser_lifecycle():
    parser = Parser(HtmlOptions())
    assert parser.writable()
    assert not parser.is_finished
    assert not parser.is_converted
    assert parser.process(b"<html><p>Ali</p></html>") is parser
    assert parser.finish() is parser
    assert parser.is_finished
    assert not parser.writable()
    assert not parser.is_converted
    assert "finished" in repr(parser)

    parser = Parser(HtmlOptions())
    assert parser.write("<html><p>é") == len("<html><p>é")
    assert parser.write(b"</p></html>") == len(b"</p></html>")
    assert Parser.__module__ == "markupever"

    with pytest.raises(TypeError):
        parser.process(1)

    with pytest.raises(RuntimeError):
        parser.into_dom()

    # Failed `into_dom()` before `finish()` must preserve the active parser state.
    assert parser.finish() is parser

    with pytest.raises(RuntimeError):
        parser.process("")

    with pytest.raises(RuntimeError):
        parser.finish()

    dom = parser.into_dom()
    assert isinstance(dom, TreeDom)
    assert parser.is_converted
    assert "converted" in repr(parser)

    with pytest.raises(RuntimeError):
        parser.into_dom()

    with pytest.raises(RuntimeError):
        parser.errors()

    with pytest.raises(RuntimeError):
        _ = parser.quirks_mode

    with pytest.raises(RuntimeError):
        _ = parser.lineno

    xml_parser = Parser(XmlOptions())

    for chunk in ("<html>", b"Ali", b"</html>"):
        xml_parser.process(chunk)

    xml_parser.finish()
    assert xml_parser.is_finished
    assert isinstance(xml_parser.errors(), list)
    assert xml_parser.lineno == 1
    assert xml_parser.quirks_mode == "off"

    html_parser = Parser(HtmlOptions(full_document=False))
    for chunk in (b"<html><p>Ali</p>", "\n", "</html>"):
        html_parser.process(chunk)

    html_parser.finish()
    assert html_parser.lineno == 2

    _ = Parser("html")
    _ = Parser("xml")
    _ = Parser()

    with pytest.raises(ValueError):
        _ = Parser("invalid")


def test_options_and_capacity():
    opts = HtmlOptions()
    assert opts.full_document
    assert not opts.exact_errors
    assert opts.discard_bom
    assert not opts.profile
    assert not opts.iframe_srcdoc
    assert not opts.drop_doctype
    assert opts.quirks_mode == "off"
    assert opts.fragment_context is None
    assert opts.scripting_enabled
    assert HtmlOptions.__module__ == "markupever"

    positional = HtmlOptions(None, False, True, False, False, False, "off", None)
    assert positional.scripting_enabled

    xml_opts = XmlOptions()
    assert not xml_opts.exact_errors
    assert xml_opts.discard_bom
    assert not xml_opts.profile
    assert "discard_bom=True" in repr(xml_opts)
    assert XmlOptions.__module__ == "markupever"

    with pytest.raises(ValueError):
        HtmlOptions(full_document=True, fragment_context="td")

    with pytest.raises(ValueError):
        HtmlOptions(quirks_mode="bogus")  # ty: ignore[invalid-argument-type]

    dom = parse("<p>hi</p>", capacity=64)
    assert "capacity=64" in repr(dom)

    parser = Parser("html", capacity=32)
    dom = parser.process("<p>hi</p>").finish().into_dom()
    assert "capacity=32" in repr(dom)

    with pytest.raises(OverflowError):
        Parser(capacity=-1)


def test_parse_function_and_errors():
    dom = parse("<html></html>", XmlOptions())
    assert isinstance(dom, TreeDom)
    assert dom.document_kind == "xml"

    with pytest.raises(TypeError):
        parse(1)  # ty: ignore[invalid-argument-type]

    with pytest.raises(TypeError):
        parse("", object())  # ty: ignore[invalid-argument-type]

    with pytest.raises(ValueError):
        parse("", "invalid")  # ty: ignore[invalid-argument-type]


@pytest.mark.parametrize(
    "options",
    [
        HtmlOptions(),
        HtmlOptions(full_document=False, drop_doctype=True),
        HtmlOptions(fragment_context="tbody"),
        HtmlOptions(scripting_enabled=False),
        XmlOptions(),
    ],
)
@pytest.mark.parametrize(
    "content",
    [
        (
            "\ufeff<!DOCTYPE html><title>Café</title><noscript><b>1234</b></noscript>"
            "<table><tr><td>a &amp; b<!-- c --></table><svg><template>x</template></svg>"
        ),
        b"<p>\xff invalid UTF-8</p>",
    ],
)
def test_parse_matches_parser(options, content):
    parser = Parser(options)
    parser.process(content)
    expected = parser.finish().into_dom().root.serialize()

    assert parse(content, options).root.serialize() == expected


def test_parse_file(tmp_path):
    bytes_io = io.BytesIO(b"<body></body>")
    assert isinstance(parse_file(bytes_io, XmlOptions()), TreeDom)
    assert not bytes_io.closed
    bytes_io.close()

    str_io = io.StringIO("<body></body>")
    assert isinstance(parse_file(str_io, XmlOptions()), TreeDom)
    assert not str_io.closed
    str_io.close()

    missing = tmp_path / "missing.html"
    with pytest.raises(FileNotFoundError):
        parse_file(str(missing), HtmlOptions())

    path = tmp_path / "file.html"
    path.write_bytes(b"<body><p>ok</p></body>")
    p = parse_file(str(path), HtmlOptions(), chunk_size=4, capacity=16).select_one("p")
    assert p is not None and p.text() == "ok"
    assert isinstance(parse_file(path, HtmlOptions()), TreeDom)

    with pytest.raises(ValueError):
        parse_file(io.BytesIO(b""), chunk_size=0)

    with pytest.raises(OverflowError):
        parse_file(io.BytesIO(b""), capacity=-1)

    # bytes path and multibyte UTF-8 split across tiny chunk_size boundaries.
    utf8_path = tmp_path / "utf8.html"
    utf8_path.write_bytes("<p>Café € 😀</p>".encode())
    dom = parse_file(str(utf8_path).encode(), HtmlOptions(full_document=False), chunk_size=2)
    assert dom.serialize() == "<p>Café € 😀</p>"


def test_parse_in_threads():
    content = "<ul>" + "<li>item &amp; more</li>" * 1_000 + "</ul>"
    expected = parse(content).root.serialize()

    with ThreadPoolExecutor(8) as executor:
        results = list(executor.map(lambda _: parse(content).root.serialize(), range(32)))

    assert results == [expected] * 32


@pytest.mark.parametrize(
    "content, options",
    [
        ("<p>text</p>" * 100_000, HtmlOptions()),
        ("<root>" + "<a>text</a>" * 100_000 + "</root>", XmlOptions()),
    ],
    ids=["html", "xml"],
)
@pytest.mark.skipif(not getattr(sys, "_is_gil_enabled", lambda: True)(), reason="no GIL")
def test_parser_and_parse_release_gil(content, options):
    encoded = content.encode("utf-8")

    def run_parse():
        start = time.perf_counter()
        parse(content, options)
        return time.perf_counter() - start

    def run_stream():
        start = time.perf_counter()
        parser = Parser(options)
        mid = len(content) // 2
        parser.process(content[:mid])
        parser.process(content[mid:])
        parser.finish()
        parser.into_dom()
        return time.perf_counter() - start

    def run_file():
        start = time.perf_counter()
        parse_file(io.BytesIO(encoded), options)
        return time.perf_counter() - start

    for target in (run_parse, run_stream, run_file):
        longest_pause = 0.0
        with ThreadPoolExecutor(1) as executor:
            last = time.perf_counter()
            future = executor.submit(target)
            while not future.done():
                now = time.perf_counter()
                longest_pause = max(longest_pause, now - last)
                last = now
            longest_pause = max(longest_pause, time.perf_counter() - last)

        assert longest_pause < future.result() / 2


@pytest.mark.parametrize("kwargs", [{}, {"full_document": False}, {"fragment_context": "div"}])
def test_scripting_enabled_noscript(kwargs):
    html = "<body><noscript><p>Code <strong>1234</strong> &amp; more</p></noscript></body>"
    default = parse(html, HtmlOptions(**kwargs))
    assert default.select_one("noscript strong") is None

    enabled = HtmlOptions(scripting_enabled=True, **kwargs)
    assert enabled.scripting_enabled
    assert parse(html, enabled).root.serialize() == default.root.serialize()

    disabled = HtmlOptions(scripting_enabled=False, **kwargs)
    assert not disabled.scripting_enabled
    dom = parse(html, disabled)
    p = dom.select_one("noscript p")
    strong = dom.select_one("noscript strong")
    assert p is not None and p.text() == "Code 1234 & more"
    assert strong is not None and strong.text() == "1234"


@pytest.mark.parametrize("scripting_enabled", [True, False])
def test_scripting_enabled_noscript_fragment(scripting_enabled):
    options = HtmlOptions(fragment_context="noscript", scripting_enabled=scripting_enabled)
    dom = parse("<strong>123 &amp; more</strong>", options)
    if scripting_enabled:
        assert dom.select_one("strong") is None
        assert dom.root.text() == "<strong>123 &amp; more</strong>"
    else:
        strong = dom.select_one("strong")
        assert strong is not None and strong.text() == "123 & more"


@pytest.mark.parametrize("scripting_enabled", [True, False])
def test_scripting_enabled_noscript_in_head(scripting_enabled):
    html = '<head><noscript><link rel="stylesheet" href="/style.css"></noscript></head>'
    dom = parse(html, HtmlOptions(scripting_enabled=scripting_enabled))
    assert (dom.select_one("head noscript link") is not None) is (not scripting_enabled)


def test_fragment_context_and_orphans():
    options = HtmlOptions(fragment_context="tbody")
    assert not options.full_document
    assert options.fragment_context == QualName("tbody", "html")
    assert "fragment_context=" in repr(options)

    dom = parse("<tr><td>x", options)
    (tr,) = dom.root.children()
    assert isinstance(tr, Element) and tr.name.local == "tr"
    (td,) = tr.children()
    assert isinstance(td, Element) and td.name.local == "td"
    assert dom.root.serialize(indent=0) == "<tr><td>x</td></tr>"
    assert dom.live_count() == _reachable_count(dom)
    assert not any(node.parent is None and not isinstance(node, Document) for node in dom)

    svg_opts = HtmlOptions(fragment_context=QualName("svg", "svg"))
    (path,) = parse("<path/>", svg_opts).root.children()
    assert isinstance(path, Element) and path.name == QualName("path", "svg")

    body_opts = HtmlOptions(full_document=False)
    assert body_opts.fragment_context is None
    dom = parse("<tr><td>x<p>y", body_opts)
    assert dom.root.serialize(indent=0) == "x<p>y</p>"

    dom = parse(" <p>hi ", body_opts)
    assert dom.live_count() == _reachable_count(dom)
    assert dom.live_count() < 6


def test_fragment_context_serialize():
    src = 'console.log("<br>") &amp;'
    for context, text, html in [
        ("script", src, src),
        ("style", src, src),
        ("xmp", src, src),
        ("plaintext", src, src),
        ("textarea", 'console.log("<br>") &', 'console.log("&lt;br&gt;") &amp;'),
        ("title", 'console.log("<br>") &', 'console.log("&lt;br&gt;") &amp;'),
    ]:
        options = HtmlOptions(fragment_context=context)
        dom = parse(src, options)
        assert dom.root.text() == text
        assert dom.root.serialize() == html
        assert dom.root.serialize(include_self=False) == html
        assert parse(dom.root.serialize(), options).root.text() == text

    dom = parse("a &lt; b", HtmlOptions(full_document=False))
    assert dom.root.serialize() == "a &lt; b"

    dom = parse("<p>a &lt; b</p>", HtmlOptions(fragment_context="div"))
    assert dom.root.serialize() == "<p>a &lt; b</p>"


def test_meta_content_ending_in_charset():
    for content in ("charset", "text/html; charset", "charset  "):
        dom = parse(f'<meta http-equiv="Content-Type" content="{content}"><p>x</p>')
        p = dom.select_one("p")
        assert p is not None and p.text() == "x"


def test_selectedcontent_clones_the_selected_option():
    document = parse("<select><button><selectedcontent></selectedcontent></button><option>Hello</option></select>")
    selected = document.select_one("selectedcontent")
    option = document.select_one("option")
    assert selected is not None and selected.text() == "Hello"
    assert option is not None and option.text() == "Hello"

    replaced = parse(
        "<select><button><selectedcontent></selectedcontent></button><option>A</option><option selected>B</option></select>"
    )
    selected_replaced = replaced.select_one("selectedcontent")
    assert selected_replaced is not None and selected_replaced.text() == "B"
    assert [element.text() for element in replaced.select("option")] == ["A", "B"]


def test_parser_mixed_str_and_bytes_utf8():
    # Split 2-, 3-, and 4-byte sequences across bytes chunks (including an empty chunk),
    # then transition cleanly to str chunks.
    parser = Parser(HtmlOptions(full_document=False))
    for chunk in (
        b"<p>Caf",
        b"\xc3",
        b"",
        b"\xa9 ",
        b"\xe2\x82",
        b"\xac ",
        b"\xf0\x9f",
        b"\x98",
        b"\x80 ",
        "world</p>",
    ):
        parser.process(chunk)

    parser.finish()
    assert parser.errors() == []
    assert parser.into_dom().root.serialize() == "<p>Café € 😀 world</p>"

    # Incomplete UTF-8 prefix interrupted by a str chunk emits one invalid-sequence error.
    parser = Parser(HtmlOptions(full_document=False))
    parser.process(b"<p>\xe2\x82")
    parser.process("(ok)</p>")
    parser.finish()
    assert parser.errors() == ["invalid byte sequence"]
    assert parser.into_dom().root.serialize() == "<p>\ufffd(ok)</p>"

    # Incomplete UTF-8 prefix interrupted by an invalid continuation byte.
    parser = Parser(HtmlOptions(full_document=False))
    parser.process(b"<p>\xc3")
    parser.process(b"\x28</p>")
    parser.finish()
    assert parser.errors() == ["invalid byte sequence"]
    assert parser.into_dom().root.serialize() == "<p>\ufffd(</p>"

    # Incomplete UTF-8 prefix at EOF emits an incomplete-sequence error on finish().
    parser = Parser(HtmlOptions(full_document=False))
    parser.process(b"<p>\xf0\x9f")
    parser.finish()
    assert parser.errors() == ["incomplete byte sequence at end of stream"]
    assert parser.into_dom().root.serialize() == "<p>\ufffd</p>"


def test_discard_bom_exact_errors_iframe_srcdoc_and_drop_doctype():
    # discard_bom (HTML & XML)
    bom_html = "\ufeff<p>ok</p>"
    assert parse(bom_html, HtmlOptions(full_document=False, discard_bom=True)).serialize() == "<p>ok</p>"
    assert parse(bom_html, HtmlOptions(full_document=False, discard_bom=False)).serialize() == "\ufeff<p>ok</p>"

    bom_xml = "\ufeff<r/>"
    assert XmlOptions(discard_bom=True).discard_bom
    assert not XmlOptions(discard_bom=False).discard_bom
    assert parse(bom_xml, XmlOptions(discard_bom=True)).serialize() == "<r></r>"
    # xml5ever's tree builder drops non-whitespace characters (including U+FEFF) in the prolog
    # even when discard_bom=False, recording a parse error.
    xml_bom_keep = Parser(XmlOptions(discard_bom=False)).process(bom_xml).finish()
    assert xml_bom_keep.errors() == ["Unexpected element in start phase"]
    assert xml_bom_keep.into_dom().serialize() == "<r></r>"

    # exact_errors (HTML & XML)
    html_p = Parser(HtmlOptions(exact_errors=True)).process("<!DOCTYPE html><div a=1 a=2></div>").finish()
    assert html_p.errors()

    xml_p = Parser(XmlOptions(exact_errors=True)).process("<root><item></other></root>").finish()
    assert xml_p.errors()

    # iframe_srcdoc keeps standards mode without a doctype.
    srcdoc_p = Parser(HtmlOptions(iframe_srcdoc=True)).process("<p>hi</p>").finish()
    assert srcdoc_p.quirks_mode == "off"

    # drop_doctype omits the Doctype node while preserving quirks mode detection.
    drop_p = Parser(HtmlOptions(drop_doctype=True)).process("<!DOCTYPE html><p>hi</p>").finish()
    assert drop_p.quirks_mode == "off"
    drop_dom = drop_p.into_dom()
    assert not drop_dom.serialize().startswith("<!DOCTYPE")


def test_discard_bom_only_at_stream_start():
    # Mid-stream U+FEFF at a chunk boundary must not be stripped (HTML & XML).
    html_opts = HtmlOptions(full_document=True, discard_bom=True)
    html_p = Parser(html_opts).process("<p>").process("\ufeff").process("</p>").finish()
    assert html_p.into_dom().serialize() == "<html><head></head><body><p>\ufeff</p></body></html>"

    xml_opts = XmlOptions(discard_bom=True)
    xml_p = Parser(xml_opts).process("<p>").process("\ufeff").process("</p>").finish()
    assert xml_p.into_dom().serialize() == "<p>\ufeff</p>"

    # Regression for fuzz failure: trailing U+FEFF inside bogus comment chunk.
    fuzz_input = (
        "<html><html><html></html></html></p></td></select><option selected></style><!DOCTYPE html><![CDATA[\ufeff"
    )
    fuzz_opts = HtmlOptions(full_document=True, scripting_enabled=False, exact_errors=False)
    fuzz_streamed = Parser(fuzz_opts).process(fuzz_input[:99]).process(fuzz_input[99:]).finish().into_dom()
    assert fuzz_streamed.serialize() == parse(fuzz_input, fuzz_opts).serialize()

    # Single-call parse must also keep U+FEFF after <script> (driver re-enters tokenizer.feed()).
    script_html = "<script></script>\ufeff<p>hi</p>"
    assert (
        parse(script_html, html_opts).serialize()
        == "<html><head><script></script></head><body>\ufeff<p>hi</p></body></html>"
    )

    # Empty leading chunk does not prevent discarding a leading BOM.
    frag_opts = HtmlOptions(full_document=False, discard_bom=True)
    assert Parser(frag_opts).process("").process("\ufeff<p>ok</p>").finish().into_dom().serialize() == "<p>ok</p>"

    # Only the first leading BOM is discarded.
    assert (
        Parser(frag_opts).process("\ufeff").process("\ufeff<p>ok</p>").finish().into_dom().serialize()
        == "\ufeff<p>ok</p>"
    )

    # Split leading UTF-8 BOM bytes are stitched and stripped.
    assert (
        Parser(frag_opts).process(b"\xef").process(b"\xbb\xbf<p>ok</p>").finish().into_dom().serialize() == "<p>ok</p>"
    )

    # Invalid byte before a BOM consumes stream start, so the following U+FEFF is preserved.
    assert (
        Parser(frag_opts).process(b"\xff").process(b"\xef\xbb\xbf<p>ok</p>").finish().into_dom().serialize()
        == "\ufffd\ufeff<p>ok</p>"
    )
