import pytest

from markupever.dom import BaseNode, Document, TreeDom


def test_treedom_and_tree():
    dom = TreeDom()
    el = dom.root.create_element("div")

    assert isinstance(dom.root, BaseNode)
    assert isinstance(dom.root, Document)
    assert isinstance(el, BaseNode)
    assert el.treedom == dom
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


def test_repr():
    dom = TreeDom()
    el = dom.root.create_element("div")
    txt = el.create_text("hi")
    cm = el.create_comment("note")

    assert "Document" in repr(dom.root)
    assert "Element" in repr(el)
    assert "Text" in repr(txt)
    assert "Comment" in repr(cm)
