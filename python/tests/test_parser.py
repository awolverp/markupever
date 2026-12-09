import sys

import markupever
import pytest


def test_parser():  # this is a copy of test_rustlib.test_parser for markupever.parser.Parser
    parser = markupever.Parser(markupever.HtmlOptions())
    parser.process(b"<html><p>Ali</p></html>")
    parser.finish()

    repr(parser)

    parser = markupever.Parser(markupever.HtmlOptions())
    parser.process("<html><p>Ali</p></html>")

    with pytest.raises(TypeError):
        parser.process(1)

    with pytest.raises(RuntimeError):
        parser.into_dom()

    parser.finish()

    with pytest.raises(RuntimeError):
        parser.process("")

    with pytest.raises(RuntimeError):
        parser.finish()

    parser.into_dom()
    with pytest.raises(RuntimeError):
        parser.into_dom()

    parser = markupever.Parser(markupever.XmlOptions())
    for c in ("<html>", b"Ali", b"</html>"):
        parser.process(c)
    parser.finish()

    assert parser.is_finished
    assert isinstance(parser.errors(), list)
    assert parser.lineno == 1
    assert parser.quirks_mode == 2

    parser = markupever.Parser(markupever.HtmlOptions(full_document=False))
    for c in (b"<html><p>Ali</p>", "\n", "</html>"):
        parser.process(c)
    parser.finish()

    assert parser.lineno == 2

    _ = parser.into_dom()

    assert parser.is_converted

    with pytest.raises(RuntimeError):
        parser.errors()

    _ = markupever.Parser("html")
    _ = markupever.Parser("xml")

    with pytest.raises(ValueError):
        _ = markupever.Parser("invalid")


def test_parse_function():
    assert isinstance(
        markupever.parse("<html></html>", markupever.XmlOptions()),
        markupever.dom.TreeDom,
    )


def test_parse_file_function(tmp_path):
    import io

    file = io.BytesIO(b"<body></body>")
    assert isinstance(markupever.parse_file(file, markupever.XmlOptions()), markupever.dom.TreeDom)
    assert not file.closed
    file.close()

    file = io.StringIO("<body></body>")
    assert isinstance(markupever.parse_file(file, markupever.XmlOptions()), markupever.dom.TreeDom)
    assert not file.closed
    file.close()

    file = tmp_path / "file.html"

    with pytest.raises(FileNotFoundError):
        markupever.parse_file(str(file), markupever.HtmlOptions())

    file.write_bytes(b"<body></body>")
    assert isinstance(
        markupever.parse_file(str(file), markupever.HtmlOptions()),
        markupever.dom.TreeDom,
    )

    markupever.parse_file(file, markupever.HtmlOptions())


@pytest.mark.parametrize(
    "content, options",
    [
        ("<p>text</p>" * 100_000, markupever.HtmlOptions()),
        ("<root>" + "<a>text</a>" * 100_000 + "</root>", markupever.XmlOptions()),
    ],
    ids=["html", "xml"],
)
@pytest.mark.skipif(not getattr(sys, "_is_gil_enabled", lambda: True)(), reason="no GIL")
def test_parse_releases_gil(content, options):
    import time
    from concurrent.futures import ThreadPoolExecutor

    def parse():
        start = time.perf_counter()
        markupever.parse(content, options)
        return time.perf_counter() - start

    longest_pause = 0.0
    with ThreadPoolExecutor(1) as executor:
        last = time.perf_counter()
        future = executor.submit(parse)
        while not future.done():
            now = time.perf_counter()
            longest_pause = max(longest_pause, now - last)
            last = now
        longest_pause = max(longest_pause, time.perf_counter() - last)

    # This thread keeps running while the other one parses.
    assert longest_pause < future.result() / 2


@pytest.mark.parametrize(
    "options",
    [
        markupever.HtmlOptions(),
        markupever.HtmlOptions(full_document=False, drop_doctype=True),
        markupever.HtmlOptions(fragment_context="tbody"),
        markupever.HtmlOptions(scripting_enabled=False),
        markupever.XmlOptions(),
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
    parser = markupever.Parser(options)
    parser.process(content)
    expected = parser.finish().into_dom().serialize()

    assert markupever.parse(content, options).serialize() == expected


def test_parse_invalid_arguments():
    with pytest.raises(TypeError):
        markupever.parse(1)

    with pytest.raises(TypeError):
        markupever.parse("", object())

    with pytest.raises(ValueError):
        markupever.parse("", "invalid")


def test_parse_in_threads():
    from concurrent.futures import ThreadPoolExecutor

    content = "<ul>" + "<li>item &amp; more</li>" * 1_000 + "</ul>"
    expected = markupever.parse(content).serialize()

    with ThreadPoolExecutor(8) as executor:
        results = list(executor.map(lambda _: markupever.parse(content).serialize(), range(64)))

    assert results == [expected] * 64


@pytest.mark.parametrize("kwargs", [{}, {"full_document": False}, {"fragment_context": "div"}])
def test_scripting_enabled_noscript(kwargs):
    html = "<body><noscript><p>Code <strong>1234</strong> &amp; more</p></noscript></body>"
    default = markupever.parse(html, markupever.HtmlOptions(**kwargs))
    assert default.select_one("noscript strong") is None

    enabled = markupever.HtmlOptions(scripting_enabled=True, **kwargs)
    assert enabled.scripting_enabled
    assert markupever.parse(html, enabled).serialize() == default.serialize()

    disabled = markupever.HtmlOptions(scripting_enabled=False, **kwargs)
    assert not disabled.scripting_enabled
    dom = markupever.parse(html, disabled)
    assert dom.select_one("noscript p").text() == "Code 1234 & more"
    assert dom.select_one("noscript strong").text() == "1234"


@pytest.mark.parametrize("scripting_enabled", [True, False])
def test_scripting_enabled_noscript_fragment(scripting_enabled):
    options = markupever.HtmlOptions(
        fragment_context="noscript", scripting_enabled=scripting_enabled
    )
    dom = markupever.parse("<strong>123 &amp; more</strong>", options)
    if scripting_enabled:
        assert dom.select_one("strong") is None
        assert dom.root().text() == "<strong>123 &amp; more</strong>"
    else:
        assert dom.select_one("strong").text() == "123 & more"


@pytest.mark.parametrize("scripting_enabled", [True, False])
def test_scripting_enabled_noscript_in_head(scripting_enabled):
    html = '<head><noscript><link rel="stylesheet" href="/style.css"></noscript></head>'
    dom = markupever.parse(html, markupever.HtmlOptions(scripting_enabled=scripting_enabled))
    assert (dom.select_one("head noscript link") is not None) is (not scripting_enabled)


def test_scripting_enabled_default():
    options = markupever.HtmlOptions(
        None, False, True, False, False, False, markupever.QUIRKS_MODE_OFF, None
    )
    assert options.scripting_enabled
    assert "scripting_enabled=true" in repr(options)


def test_fragment_context():
    options = markupever.HtmlOptions(fragment_context="tbody")
    assert not options.full_document
    assert options.fragment_context == markupever.dom.QualName("tbody", "html")
    assert "fragment_context=" in repr(options)

    # In a tbody context, table rows are kept rather than dropped, and the parsed nodes are the
    # children of the root
    dom = markupever.parse("<tr><td>x", options)
    (tr,) = dom.root().children()
    assert tr.name.local == "tr"
    (td,) = tr.children()
    assert td.name.local == "td"
    assert dom.serialize(indent=0) == "<tr><td>x</td></tr>"

    # In an svg context, elements are created in the SVG namespace
    options = markupever.HtmlOptions(fragment_context=markupever.dom.QualName("svg", "svg"))
    (path,) = markupever.parse("<path/>", options).root().children()
    assert path.name == markupever.dom.QualName("path", "svg")

    # Without a context, fragments are parsed in a body context
    options = markupever.HtmlOptions(full_document=False)
    assert options.fragment_context is None
    dom = markupever.parse("<tr><td>x<p>y", options)
    assert dom.serialize(indent=0) == "x<p>y</p>"

    assert markupever.HtmlOptions().full_document
    with pytest.raises(ValueError):
        markupever.HtmlOptions(full_document=True, fragment_context="td")


def test_meta_content_ending_in_charset():
    # html5ever 0.39 panicked extracting an encoding from this content attribute.
    for content in ("charset", "text/html; charset", "charset  "):
        dom = markupever.parse(f'<meta http-equiv="Content-Type" content="{content}"><p>x</p>')
        assert dom.select_one("p").text() == "x"


def test_fragment_context_serialize():
    # A fragment is serialized as the children of its context element, so that it round-trips.
    src = 'console.log("<br>") &amp;'
    for context, text, html in [
        ("script", src, src),
        ("style", src, src),
        ("xmp", src, src),
        ("plaintext", src, src),
        ("textarea", 'console.log("<br>") &', 'console.log("&lt;br&gt;") &amp;'),
        ("title", 'console.log("<br>") &', 'console.log("&lt;br&gt;") &amp;'),
    ]:
        options = markupever.HtmlOptions(fragment_context=context)
        dom = markupever.parse(src, options)
        assert dom.root().text() == text
        assert dom.serialize() == html
        assert dom.root().serialize(include_self=False) == html
        assert markupever.parse(dom.serialize(), options).root().text() == text

    # Text in other contexts is escaped.
    dom = markupever.parse("a &lt; b", markupever.HtmlOptions(full_document=False))
    assert dom.serialize() == "a &lt; b"

    # Descendants of the fragment's nodes are serialized as usual.
    dom = markupever.parse("<p>a &lt; b</p>", markupever.HtmlOptions(fragment_context="div"))
    assert dom.serialize() == "<p>a &lt; b</p>"


def _reachable_count(dom: markupever.dom.TreeDom) -> int:
    count = 0
    pending = [dom.root()]
    while pending:
        node = pending.pop()
        count += 1
        pending.extend(node.children())
    return count


def test_selectedcontent_clones_the_selected_option():
    document = markupever.parse(
        "<select><button><selectedcontent></selectedcontent></button><option>Hello</option></select>"
    )
    selected = document.select_one("selectedcontent")
    option = document.select_one("option")

    assert selected is not None
    assert selected.text() == "Hello"
    assert option.text() == "Hello"

    replaced = markupever.parse(
        "<select><button><selectedcontent></selectedcontent></button>"
        "<option>A</option><option selected>B</option></select>"
    )
    assert replaced.select_one("selectedcontent").text() == "B"
    assert [element.text() for element in replaced.select("option")] == ["A", "B"]


def test_fragment_iteration_skips_parser_orphans():
    dom = markupever.parse(" <p>hi ", markupever.HtmlOptions(full_document=False))
    assert len(dom) == _reachable_count(dom)
    assert len(dom) < 6

    dom = markupever.parse(
        "<tr><td>x",
        markupever.HtmlOptions(fragment_context="tbody"),
    )
    assert len(dom) == _reachable_count(dom)
    assert not any(
        node.parent is None and not isinstance(node, markupever.dom.Document) for node in dom
    )


@pytest.mark.parametrize(
    "content, options",
    [
        ("<p>text</p>" * 100_000, markupever.HtmlOptions()),
        ("<root>" + "<a>text</a>" * 100_000 + "</root>", markupever.XmlOptions()),
    ],
    ids=["html", "xml"],
)
@pytest.mark.skipif(not getattr(sys, "_is_gil_enabled", lambda: True)(), reason="no GIL")
def test_parser_and_parse_file_release_gil(content, options):
    import io
    import time
    from concurrent.futures import ThreadPoolExecutor

    encoded = content.encode("utf-8")

    def run_stream():
        start = time.perf_counter()
        parser = markupever.Parser(options)
        mid = len(content) // 2
        parser.process(content[:mid])
        parser.process(content[mid:])
        parser.finish()
        parser.into_dom()
        return time.perf_counter() - start

    def run_file():
        start = time.perf_counter()
        markupever.parse_file(io.BytesIO(encoded), options)
        return time.perf_counter() - start

    for target in (run_stream, run_file):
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


def test_parser_mixed_str_and_bytes_utf8():
    # Split 2-, 3-, and 4-byte sequences across bytes chunks (including an empty chunk),
    # then transition cleanly to str chunks.
    parser = markupever.Parser(markupever.HtmlOptions(full_document=False))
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
    assert parser.into_dom().serialize() == "<p>Café € 😀 world</p>"

    # Incomplete UTF-8 prefix interrupted by a str chunk emits one invalid-sequence error.
    parser = markupever.Parser(markupever.HtmlOptions(full_document=False))
    parser.process(b"<p>\xe2\x82")
    parser.process("(ok)</p>")
    parser.finish()
    assert parser.errors() == ["invalid byte sequence"]
    assert parser.into_dom().serialize() == "<p>\ufffd(ok)</p>"

    # Incomplete UTF-8 prefix interrupted by an invalid continuation byte.
    parser = markupever.Parser(markupever.HtmlOptions(full_document=False))
    parser.process(b"<p>\xc3")
    parser.process(b"\x28</p>")
    parser.finish()
    assert parser.errors() == ["invalid byte sequence"]
    assert parser.into_dom().serialize() == "<p>\ufffd(</p>"

    # Incomplete UTF-8 prefix at EOF emits an incomplete-sequence error on finish().
    parser = markupever.Parser(markupever.HtmlOptions(full_document=False))
    parser.process(b"<p>\xf0\x9f")
    parser.finish()
    assert parser.errors() == ["incomplete byte sequence at end of stream"]
    assert parser.into_dom().serialize() == "<p>\ufffd</p>"
