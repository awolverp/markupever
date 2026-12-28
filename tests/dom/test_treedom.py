import pytest

from markupever import Comment, Doctype, Document, Element, ProcessingInstruction, QualName, Text, TreeDom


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

    rect = dom.root.create_element(QualName("rect", "svg", prefix="s"))
    circle = dom.root.create_element(QualName("circle", "svg", prefix="s"))
    assert ("s", "http://www.w3.org/2000/svg") in dom.namespaces()

    rect.name = QualName("div", "html")
    assert ("s", "http://www.w3.org/2000/svg") in dom.namespaces()
    assert dom.document_kind == "html"

    circle.name = "plain"
    assert ("s", "http://www.w3.org/2000/svg") not in dom.namespaces()

    xml_dom = TreeDom()
    xml_dom.root.create_element(QualName("node", "xml", prefix="xml"))
    assert xml_dom.document_kind == "xml"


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


def test_eq():
    a = TreeDom(document_kind="html")
    b = TreeDom(document_kind="html")
    c = TreeDom(document_kind="xml")

    assert a == a
    assert a == b
    assert not (a != b)
    assert a != c
    assert not (a == c)
    assert a != 1
    assert not (a == 1)

    a.root.create_element("div")
    assert a != b

    b.root.create_element("div")
    assert a == b

    b.quirks_mode = "full"
    assert a != b


def test_equality_from_threads():
    from concurrent.futures import ThreadPoolExecutor

    from markupever import parse

    d1 = parse("<div><p>same</p></div>")
    d2 = parse("<div><p>same</p></div>")
    d3 = parse("<div><p>other</p></div>")

    def worker(i: int) -> bool:
        for _ in range(50):
            if i % 2 == 0:
                assert d1 == d2
                assert d1 != d3
            else:
                assert d2 == d1
                assert d3 != d1

        return True

    with ThreadPoolExecutor(4) as pool:
        assert all(pool.map(worker, range(8)))


def test_str_and_repr():
    dom = TreeDom(document_kind="html")
    dom.root.create_element("div").create_text("hello")

    assert "div" in str(dom)
    assert "hello" in str(dom)
    assert repr(dom).startswith("TreeDom(")
