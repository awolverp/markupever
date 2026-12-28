import pytest

from markupever import BaseNode, Element, HtmlOptions, QualName, Text, TreeDom, parse


def test_treedom_and_tree():
    dom = TreeDom()
    el = dom.root.create_element("div")

    assert isinstance(dom.root, BaseNode)
    assert isinstance(el, BaseNode)
    assert el.treedom == dom
    with pytest.warns(DeprecationWarning, match="treedom"):
        assert el.tree == dom  # ty: ignore[deprecated]


def test_navigation():
    dom = TreeDom()
    root = dom.root

    assert root.parent is None
    assert root.prev_sibling is None
    assert root.next_sibling is None
    assert root.first_child is None
    assert root.last_child is None
    assert not root.has_children
    assert not root.has_siblings

    first = root.create_element("a")
    middle = root.create_element("b")
    last = root.create_element("c")

    assert root.has_children
    assert root.first_child == first
    assert root.last_child == last

    assert first.parent == root
    assert first.prev_sibling is None
    assert first.next_sibling == middle
    assert first.has_siblings
    assert not first.has_children

    assert middle.prev_sibling == first
    assert middle.next_sibling == last
    assert middle.has_siblings

    assert last.prev_sibling == middle
    assert last.next_sibling is None
    assert last.has_siblings


def test_serialize():
    dom = TreeDom(document_kind="html")
    div = dom.root.create_element("div")
    div.create_element("span").create_text("hi")

    assert div.serialize() == "<div><span>hi</span></div>"
    assert div.serialize_bytes() == b"<div><span>hi</span></div>"
    assert div.serialize(include_self=False) == "<span>hi</span>"
    assert div.serialize_bytes(include_self=False) == b"<span>hi</span>"
    assert div.serialize(indent=2) == "<div>\n  <span>hi</span>\n</div>"
    assert div.serialize(document_kind="xml") == "<div><span>hi</span></div>"

    with pytest.raises(ValueError):
        div.serialize(document_kind="invalid")  # ty: ignore[invalid-argument-type]

    with pytest.raises(TypeError):
        div.serialize(document_kind=123)  # ty: ignore[invalid-argument-type]


def test_eq():
    dom1 = TreeDom()
    dom2 = TreeDom()

    a = dom1.root.create_element("div")
    b = dom1.root.create_element("div")
    c = dom1.root.create_element("span")
    other = dom2.root.create_element("div")

    assert a == a
    assert a == b
    assert not (a != b)
    assert a != c
    assert a != other
    assert not (a == "not a node")
    assert a != "not a node"


def test_insert_treedom():
    dst = parse("<div><p>mid</p></div>", HtmlOptions(fragment_context="div"))
    div = dst.select_one("div")
    assert isinstance(div, Element)
    p = dst.select_one("p")
    assert isinstance(p, Element)

    src_end = parse("<a>1</a><b>2</b>", HtmlOptions(fragment_context="div"))
    assert div.insert(src_end) is None
    assert src_end.live_count() == 1
    assert not src_end.root.has_children
    assert div.serialize() == "<div><p>mid</p><a>1</a><b>2</b></div>"

    src_start = parse("<i>x</i><em>y</em>", HtmlOptions(fragment_context="div"))
    div.insert(src_start, position="prepend")
    assert div.serialize() == "<div><i>x</i><em>y</em><p>mid</p><a>1</a><b>2</b></div>"

    src_before = parse("<u></u><s></s>", HtmlOptions(fragment_context="div"))
    p.insert(src_before, position="before")
    src_after = parse("<q></q><z></z>", HtmlOptions(fragment_context="div"))
    p.insert(src_after, position="after")
    assert [c.name.local for c in div.children() if isinstance(c, Element)] == [
        "i",
        "em",
        "u",
        "s",
        "p",
        "q",
        "z",
        "a",
        "b",
    ]

    empty = TreeDom()
    dst.root.insert(empty, position="append")
    dst.root.insert(parse("<!--top-->", HtmlOptions(fragment_context="div")), position="prepend")
    assert (
        dst.root.serialize()
        == "<!--top--><div><i>x</i><em>y</em><u></u><s></s><p>mid</p><q></q><z></z><a>1</a><b>2</b></div>"
    )


def test_insert_basenode_and_namespaces():
    dst = TreeDom()
    src = TreeDom()
    wrap = src.root.create_element("wrap")
    svg_g = wrap.create_element(QualName("g", "svg", prefix="s"))
    svg_g.create_element(QualName("path", "html"))
    wrap.create_element("keep")

    assert ("s", "http://www.w3.org/2000/svg") in src.namespaces()
    dst.root.insert(svg_g)

    assert ("s", "http://www.w3.org/2000/svg") not in src.namespaces()
    assert ("s", "http://www.w3.org/2000/svg") in dst.namespaces()
    assert dst.document_kind == "html"
    assert wrap.serialize() == "<wrap><keep></keep></wrap>"
    assert dst.serialize() == "<g><path></path></g>"
    moved_g = dst.root.first_child
    assert isinstance(moved_g, Element)
    assert moved_g.name == QualName("g", "svg", prefix="s")

    with pytest.raises(RuntimeError):
        svg_g.remove()

    # Draining a Document node drains its children and leaves the source Document alive.
    dst.root.insert(src.root, position="prepend")
    assert src.live_count() == 1
    assert not src.root.has_children
    assert [c.name.local for c in dst.root.children() if isinstance(c, Element)] == ["wrap", "g"]

    # Draining a TreeDom with an XML namespace into an unknown-kind DOM infers "xml".
    unknown_dst = TreeDom()
    xml_src = TreeDom()
    xml_src.root.create_element(QualName("item", "xml", prefix="x"))
    unknown_dst.root.insert(xml_src)
    assert unknown_dst.document_kind == "xml"


def test_insert_errors():
    dom = TreeDom()
    div = dom.root.create_element("div")
    txt = div.create_text("hi")

    assert not hasattr(txt, "insert")
    assert isinstance(txt, Text)

    with pytest.raises(ValueError):
        dom.root.insert(dom)
    with pytest.raises(ValueError):
        div.insert(div)
    with pytest.raises(ValueError):
        div.insert(dom.root)

    p = div.create_element("p")
    with pytest.raises(ValueError):
        div.insert(p)

    with pytest.raises(ValueError):
        p.insert(div)

    with pytest.raises(ValueError):
        dom.root.insert(TreeDom(), position="after")

    with pytest.raises(ValueError):
        dom.root.insert(TreeDom(), position="before")

    with pytest.raises(ValueError):
        div.insert(TreeDom(), position="invalid")

    with pytest.raises(TypeError):
        div.insert("not a dom")  # ty: ignore[invalid-argument-type]

    other = TreeDom()
    gone = other.root.create_element("span")
    gone.remove()
    with pytest.raises(RuntimeError):
        div.insert(gone)

    div.remove()
    with pytest.raises(RuntimeError):
        div.insert(other)


def test_remove_and_remove_children():
    dom = TreeDom()
    div = dom.root.create_element("div")
    g = div.create_element(QualName("g", "svg", prefix="s"))
    path = g.create_element(QualName("path", "svg", prefix="s"))
    txt = path.create_text("hi")
    dom.root.create_element("after")

    assert dom.live_count() == 6
    assert ("s", "http://www.w3.org/2000/svg") in dom.namespaces()

    # Leaf remove_children is a no-op.
    txt.remove_children()
    assert dom.live_count() == 6

    g.remove()
    assert dom.live_count() == 3
    assert ("s", "http://www.w3.org/2000/svg") not in dom.namespaces()
    assert not div.has_children

    with pytest.raises(RuntimeError):
        g.remove()
    with pytest.raises(RuntimeError):
        path.remove_children()
    with pytest.raises(RuntimeError):
        _ = txt.content
    with pytest.raises(ValueError):
        dom.root.remove()

    div.create_element(QualName("rect", "svg", prefix="s")).create_text("r")
    assert dom.live_count() == 5
    div.remove_children()
    assert dom.live_count() == 3
    assert not div.has_children
    assert ("s", "http://www.w3.org/2000/svg") not in dom.namespaces()

    dom.root.remove_children()
    assert dom.live_count() == 1
    assert not dom.root.has_children
    # Freed slots were reused by the two new nodes, keeping total arena length at 6.
    assert len(dom) == 6
