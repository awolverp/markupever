import pytest

from markupever import Element, HtmlOptions, Parser, QualName, Select, TreeDom, parse


def test_basic_selectors():
    dom = TreeDom(document_kind="html")
    root = dom.root
    html = root.create_element(QualName("html", "html"))
    body = html.create_element(QualName("body", "html"))
    div = body.create_element(QualName("div", "html"), {"class": "box", "id": "main"})
    p1 = div.create_element(QualName("p", "html"), {"data-i": "1"})
    p1.create_element(QualName("span", "html"))
    p2 = div.create_element(QualName("p", "html"), {"data-i": "2"})
    empty = body.create_element(QualName("div", "html"))

    assert [e.name.local for e in dom.select(":root")] == ["html"]
    assert list(dom.select("#main")) == [div]
    assert list(dom.select("div.box")) == [div]
    assert list(dom.select("div > p")) == [p1, p2]
    assert list(dom.select("p[data-i='2']")) == [p2]
    assert list(dom.select("p:has(span)")) == [p1]
    assert list(dom.select("p:not(:has(span))")) == [p2]
    assert list(dom.select("div:empty")) == [empty]
    assert list(dom.select("p:nth-child(2)")) == [p2]
    assert list(dom.select("span, div:empty")) == [p1.first_child, empty]
    assert list(root.select("p")) == [p1, p2]
    assert all(isinstance(e, Element) for e in dom.select("*"))


def test_scope_behavior():
    dom = TreeDom(document_kind="html")
    outer = dom.root.create_element(QualName("div", "html"), {"class": "box"})
    p = outer.create_element(QualName("p", "html"))
    inner = outer.create_element(QualName("div", "html"), {"class": "box"})

    assert list(dom.select(":scope")) == [outer]
    assert list(outer.select("div")) == [inner]
    assert list(outer.select(":scope")) == [outer]
    assert list(outer.select(":scope.box")) == [outer]
    assert list(outer.select(":scope:has(p)")) == [outer]
    assert list(outer.select(":is(:scope, .box)")) == [inner]
    assert list(outer.select(":scope > p")) == [p]


def test_namespaces_and_quirks():
    dom = TreeDom(document_kind="xml")
    root = dom.root.create_element("root")
    svg = root.create_element(QualName("svg", "svg"))
    path = svg.create_element(QualName("path", "svg"))
    a = root.create_element(QualName("item", "urn:1", prefix="p"))
    b = root.create_element(QualName("item", "urn:2", prefix="p"))

    assert list(dom.select("svg|path")) == [path]
    assert list(dom.select("p|item")) == [a, b]

    quirks = TreeDom(document_kind="html", quirks_mode="full")
    qdiv = quirks.root.create_element(QualName("div", "html"), {"class": "Foo", "id": "Bar"})
    assert list(quirks.select(".foo")) == [qdiv]
    assert list(quirks.select("#bar")) == [qdiv]

    standards = TreeDom(document_kind="html", quirks_mode="off")
    sdiv = standards.root.create_element(QualName("div", "html"), {"class": "Foo", "id": "Bar"})
    assert list(standards.select(".foo")) == []
    assert list(standards.select(".Foo")) == [sdiv]


def test_limit_offset_and_select_one():
    dom = TreeDom()
    items = [dom.root.create_element("p") for _ in range(4)]

    assert list(dom.select("p")) == items
    assert list(dom.select("p", limit=0)) == items
    assert list(dom.select("p", limit=2)) == items[:2]
    assert list(dom.select("p", offset=2)) == items[2:]
    assert list(dom.select("p", limit=1, offset=2)) == [items[2]]
    assert list(dom.select("p", offset=10)) == []

    assert dom.select_one("p") == items[0]
    assert dom.select_one("p", offset=2) == items[2]
    assert dom.select_one("p", offset=10) is None
    assert dom.root.select_one("span") is None
    assert isinstance(dom.select_one("p"), Element)

    with pytest.raises(OverflowError):
        dom.select("p", limit=-1)

    with pytest.raises(OverflowError):
        dom.select("p", offset=-1)

    with pytest.raises(OverflowError):
        dom.select_one("p", offset=-1)


def test_errors_protocol_and_non_element_nodes():
    dom = TreeDom()
    p = dom.root.create_element("p")
    txt = p.create_text("hello")
    cm = p.create_comment("note")

    with pytest.raises(ValueError):
        dom.select("<bad>")

    with pytest.raises(ValueError):
        dom.select_one("<bad>")

    with pytest.raises(ValueError):
        txt.select("div..x")

    assert list(txt.select("p")) == []
    assert txt.select_one("p") is None
    assert list(cm.select("*")) == []

    it = dom.select("p")
    assert isinstance(it, Select)
    assert iter(it) is it
    assert list(it) == [p]
    assert list(it) == []
    assert list(Select(dom.root, "p", 1, 0)) == [p]


def test_nth_of_type_ignores_prefix():
    xml = parse('<r xmlns:a="urn:ns" xmlns:b="urn:ns"><a:item/><b:item/><a:item/></r>', "xml")

    assert [e.name.prefix for e in xml.select("item:nth-of-type(1)")] == ["a"]
    assert [e.name.prefix for e in xml.select("item:nth-of-type(2)")] == ["b"]
    assert [e.name.prefix for e in xml.select("item:nth-of-type(3)")] == ["a"]


def test_id_selector_prefers_unnamespaced_and_falls_back_to_xml_id():
    both = parse('<div xml:id="a" id="b"/>', "xml")
    el = both.select_one("div")
    assert el is not None and el.id == "b"
    assert [e.name.local for e in both.select("#b")] == ["div"]
    assert list(both.select("#a")) == []
    assert [e.name.local for e in both.select("[id=b]")] == ["div"]

    xml_only = parse('<div xml:id="a"/>', "xml")
    el_only = xml_only.select_one("div")
    assert el_only is not None and el_only.id == "a"
    assert [e.name.local for e in xml_only.select("#a")] == ["div"]


def test_removing_one_prefixed_element_keeps_prefix_and_inline_svg():
    xml = parse('<root xmlns:a="urn:a"><a:x/><a:y/></root>', "xml")
    x = xml.select_one("a|x")
    assert x is not None
    x.remove()

    assert any(prefix == "a" for prefix, _ in xml.namespaces())
    assert [el.name.local for el in xml.select("a|y")] == ["y"]

    doc = parse("<svg><path d='M0 0'/></svg>")
    assert [el.name.local for el in doc.select("svg|path")] == ["path"]


def test_fragment_quirks_mode_and_xml_xhtml_case_sensitivity():
    parser = Parser(HtmlOptions(quirks_mode="full", full_document=False))
    parser.process("<p>x<table>")
    parser.finish()

    assert parser.quirks_mode == "full"
    assert "<p>x<table></table></p>" in parser.into_dom().root.serialize()

    xhtml = parse('<html xmlns="http://www.w3.org/1999/xhtml"><SPAN>A</SPAN><span>B</span></html>', "xml")
    assert [el.name.local for el in xhtml.select("SPAN")] == ["SPAN"]
    assert [el.name.local for el in xhtml.select("span")] == ["span"]


def test_empty_ignores_zero_length_text():
    document = TreeDom()
    div = document.root.create_element("div")
    div.create_text("")
    p = document.root.create_element("p")

    assert list(document.select("div:empty")) == [div]
    assert list(document.select("p:empty")) == [p]

    whitespace = parse("<div> </div><p></p>")
    assert "div" not in [e.name.local for e in whitespace.select("div:empty")]


def test_select_caches_nth_and_has_across_many_siblings():
    items = []
    for i in range(500):
        inner = "<em>hit</em>" if i % 5 == 0 else "<span>miss</span>"
        items.append(f"<div class='row' data-i='{i}'>{inner}</div>")
    doc = parse("".join(items), HtmlOptions(full_document=False))

    assert [int(el.attrs["data-i"]) for el in doc.select("div.row:nth-child(odd)")] == list(range(0, 500, 2))
    assert [int(el.attrs["data-i"]) for el in doc.select("div.row:nth-of-type(3n+1)")] == list(range(0, 500, 3))
    assert [int(el.attrs["data-i"]) for el in doc.select("div.row:has(em)")] == list(range(0, 500, 5))


def test_select_scope_with_has_and_remove_during_iteration():
    doc = parse(
        "<section><div class='outer'><p>1</p><p>2</p><p>3</p></div></section>",
        HtmlOptions(full_document=False),
    )
    outer = doc.select_one("div.outer")
    assert outer is not None

    assert [el.name.local for el in outer.select(":scope:has(p)")] == ["div"]
    assert [el.text() for el in outer.select(":scope > p")] == ["1", "2", "3"]

    seen = []
    for el in outer.select("p"):
        seen.append(el.text())
        el.remove()

    assert seen == ["1", "2", "3"]
    assert outer.serialize() == '<div class="outer"></div>'
