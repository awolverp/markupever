import pytest

from markupever import Element, QualName, Select, TreeDom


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
