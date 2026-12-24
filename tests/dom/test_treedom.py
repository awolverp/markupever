import pytest

from markupever.dom import Comment, Doctype, Document, Element, ProcessingInstruction, QualName, Text, TreeDom


def test_new():
    dom = TreeDom()
    assert dom.document_kind == "unknown"
    assert dom.quirks_mode == "off"
    assert dom.namespaces() == []
    assert len(dom) == 1
    assert dom.live_count() == 1
    assert isinstance(dom.root, Document)

    dom = TreeDom(
        capacity=8,
        namespaces=[("svg", "http://www.w3.org/2000/svg")],
        document_kind="xml",
        quirks_mode="full",
    )
    assert dom.document_kind == "xml"
    assert dom.quirks_mode == "full"
    assert dom.namespaces() == [("svg", "http://www.w3.org/2000/svg")]

    with pytest.raises(ValueError):
        TreeDom(document_kind="invalid")  # ty: ignore[invalid-argument-type]

    with pytest.raises(TypeError):
        TreeDom(document_kind=123)  # ty: ignore[invalid-argument-type]

    with pytest.raises(ValueError):
        TreeDom(quirks_mode="invalid")  # ty: ignore[invalid-argument-type]

    with pytest.raises(TypeError):
        TreeDom(quirks_mode=123)  # ty: ignore[invalid-argument-type]


def test_properties():
    dom = TreeDom()
    dom.document_kind = "html"
    assert dom.document_kind == "html"
    dom.document_kind = "xml"
    assert dom.document_kind == "xml"

    dom.quirks_mode = "limited"
    assert dom.quirks_mode == "limited"
    dom.quirks_mode = "full"
    assert dom.quirks_mode == "full"

    with pytest.raises(ValueError):
        dom.document_kind = "bogus"  # ty: ignore[invalid-assignment]

    with pytest.raises(ValueError):
        dom.quirks_mode = "bogus"  # ty: ignore[invalid-assignment]


def test_namespaces():
    dom = TreeDom()
    assert dom.namespaces() == []

    el = dom.root.create_element(QualName("rect", "svg", prefix="s"))
    assert ("s", "http://www.w3.org/2000/svg") in dom.namespaces()

    el.name = QualName("div", "html")
    assert ("s", "http://www.w3.org/2000/svg") not in dom.namespaces()
    assert dom.document_kind == "html"


def test_len_live_count_and_iter():
    dom = TreeDom(document_kind="html")
    dt = dom.root.create_doctype("html")
    el = dom.root.create_element("div")
    txt = el.create_text("hello")
    cm = el.create_comment("note")
    pi = dom.root.create_processing_instruction("target", "data")

    assert len(dom) == 6
    assert dom.live_count() == 6

    nodes = list(dom)
    assert len(nodes) == 6
    assert nodes == [dom.root, dt, el, txt, cm, pi]
    assert isinstance(nodes[0], Document)
    assert isinstance(nodes[1], Doctype)
    assert isinstance(nodes[2], Element)
    assert isinstance(nodes[3], Text)
    assert isinstance(nodes[4], Comment)
    assert isinstance(nodes[5], ProcessingInstruction)


def test_serialize():
    dom = TreeDom(document_kind="html")
    div = dom.root.create_element("div")
    div.create_element("p").create_text("hi")

    assert dom.serialize() == "<div><p>hi</p></div>"  # ty: ignore[deprecated]
    assert dom.serialize_bytes() == b"<div><p>hi</p></div>"  # ty: ignore[deprecated]
    assert dom.serialize(indent=2) == "<div>\n  <p>hi</p>\n</div>"  # ty: ignore[deprecated]
    assert dom.serialize(document_kind="xml") == "<div><p>hi</p></div>"  # ty: ignore[deprecated]


def test_eq():
    a = TreeDom(document_kind="html")
    b = TreeDom(document_kind="html")
    c = TreeDom(document_kind="xml")

    assert a == a
    assert a == b
    assert not (a != b)
    assert a != c
    assert not (a == c)

    a.root.create_element("div")
    assert a != b

    b.root.create_element("div")
    assert a == b

    b.quirks_mode = "full"
    assert a != b


def test_str_and_repr():
    dom = TreeDom(document_kind="html")
    dom.root.create_element("div").create_text("hello")

    assert "div" in str(dom)
    assert "hello" in str(dom)
    assert repr(dom).startswith("TreeDom(")
