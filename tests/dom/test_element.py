import pytest

from markupever import Comment, Doctype, Element, ElementAttrs, ProcessingInstruction, QualName, Text, TreeDom


def test_name():
    dom = TreeDom()
    el = dom.root.create_element("div")
    assert el.name == QualName("div")

    el.name = "span"
    assert el.name == QualName("span")

    el.name = QualName("p", "html")
    assert el.name == QualName("p", "html")

    el.name = QualName("rect", "svg", prefix="s")
    assert el.name == QualName("rect", "svg", prefix="s")

    el.name = "plain"
    assert el.name == QualName("plain")


def test_flags():
    dom = TreeDom()
    el = dom.root.create_element("template")
    assert not el.template
    assert not el.mathml_annotation_xml_integration_point

    el.template = True
    el.mathml_annotation_xml_integration_point = True
    assert el.template
    assert el.mathml_annotation_xml_integration_point

    el.template = False
    el.mathml_annotation_xml_integration_point = False
    assert not el.template
    assert not el.mathml_annotation_xml_integration_point


def test_id_and_class_list():
    dom = TreeDom()
    el = dom.root.create_element("div")
    assert el.id is None
    assert el.class_list == []

    el.attrs[QualName("id", "xml", prefix="xml")] = "xml-id"
    assert el.id == "xml-id"

    el.attrs["id"] = "html-id"
    assert el.id == "html-id"

    del el.attrs["id"]
    assert el.id == "xml-id"

    el.attrs["class"] = "  foo  bar\nbaz "
    classes = el.class_list
    assert classes == ["foo", "bar", "baz"]
    classes.append("extra")
    assert el.class_list == ["foo", "bar", "baz"]

    el.attrs["class"] = "b a b c"
    assert el.class_list == ["b", "a", "b", "c"]


def test_attrs_assign():
    dom = TreeDom()
    el = dom.root.create_element("div")
    el2 = dom.root.create_element("span")

    el.attrs = {"a": "1", QualName("b", "xml", prefix="x"): "2"}
    assert len(el.attrs) == 2
    assert el.attrs["a"] == "1"
    assert el.attrs[QualName("b", "xml")] == "2"

    el.attrs = [("c", "3"), ["d", "4"]]
    assert dict(el.attrs.to_dict()) == {QualName("c"): "3", QualName("d"): "4"}

    el.attrs = (("e", "5"),)
    assert el.attrs["e"] == "5"

    el.attrs = {("f", "6")}
    assert el.attrs["f"] == "6"

    el2.attrs = el.attrs
    assert el2.attrs["f"] == "6"

    el.attrs = el.attrs
    assert el.attrs["f"] == "6"

    # Duplicate keys in an iterable keep the first occurrence (HTML5 spec rule).
    el.attrs = [("id", "id1"), ("id", "id2"), ("data-role", "button")]
    assert len(el.attrs) == 2
    assert el.id == "id1"
    assert el.attrs["id"] == "id1"

    with pytest.raises(TypeError):
        el.attrs = "bad"  # ty: ignore[invalid-assignment]

    with pytest.raises(ValueError):
        el.attrs = [("only_one",)]  # ty: ignore[invalid-assignment]


def test_attrs_ops():
    dom = TreeDom()
    el = dom.root.create_element("div", {"id": "main"})
    attrs = ElementAttrs(el)

    assert len(attrs) == 1
    assert "id" in attrs
    assert QualName("id") in attrs
    assert "missing" not in attrs
    assert attrs["id"] == "main"
    assert attrs.get("id") == "main"
    assert attrs.get("missing") is None
    assert attrs.get("missing", "fallback") == "fallback"

    attrs[QualName("href", "xlink", prefix="xl")] = "#top"
    assert attrs[QualName("href", "xlink")] == "#top"
    assert len(attrs) == 2

    attrs[QualName("href", "xlink", prefix="x")] = "#bottom"
    assert len(attrs) == 2
    assert attrs[QualName("href", "xlink")] == "#bottom"
    keys = list(attrs)
    assert keys[1].prefix == "x"

    assert attrs.pop("id") == "main"
    assert attrs.pop("id", "gone") == "gone"
    assert "id" not in attrs

    with pytest.raises(KeyError):
        attrs.pop("id")

    with pytest.raises(KeyError):
        _ = attrs["id"]

    with pytest.raises(KeyError):
        del attrs["id"]

    del attrs[QualName("href", "xlink")]
    assert len(attrs) == 0

    attrs["a"] = "1"
    attrs["b"] = "2"
    assert attrs.to_dict() == {QualName("a"): "1", QualName("b"): "2"}
    assert repr(attrs).startswith("ElementAttrs(")

    attrs.clear()
    assert len(attrs) == 0
    assert attrs.to_dict() == {}

    el.remove()
    with pytest.raises(RuntimeError):
        _ = len(attrs)
    with pytest.raises(RuntimeError):
        _ = attrs["a"]
    with pytest.raises(RuntimeError):
        attrs["a"] = "1"
    with pytest.raises(RuntimeError):
        del attrs["a"]
    with pytest.raises(RuntimeError):
        attrs.pop("a")
    with pytest.raises(RuntimeError):
        attrs.clear()


def test_create_methods():
    dom = TreeDom()
    parent = dom.root.create_element("div")
    mid = parent.create_element("p")

    before = mid.create_element("before", position="before")
    after = mid.create_element("after", position="after")
    first = mid.create_text("first", position="prepend")
    last = mid.create_comment("last", position="append")

    assert parent.first_child == before
    assert before.next_sibling == mid
    assert mid.next_sibling == after
    assert parent.last_child == after

    assert isinstance(first, Text)
    assert isinstance(last, Comment)
    assert mid.first_child == first
    assert mid.last_child == last

    dt = mid.create_doctype("html")
    pi = mid.create_processing_instruction("d", "t")
    assert isinstance(dt, Doctype)
    assert isinstance(pi, ProcessingInstruction)
    assert isinstance(mid, Element)

    with pytest.raises(ValueError):
        mid.create_element("x", position="invalid")

    with pytest.raises(TypeError):
        mid.create_element("x", position=123)  # ty: ignore[invalid-argument-type]


def test_repr():
    dom = TreeDom()
    el = dom.root.create_element("div", {"id": "app"})

    assert "Element(" in repr(el)
    assert "div" in repr(el)
