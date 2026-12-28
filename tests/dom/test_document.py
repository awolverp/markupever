import pytest

from markupever import Comment, Doctype, Element, ProcessingInstruction, QualName, Text, TreeDom


def test_create_doctype():
    dom = TreeDom()
    dt = dom.root.create_doctype("html")
    assert isinstance(dt, Doctype)
    assert dt.name == "html"
    assert dt.public_id == ""
    assert dt.system_id == ""
    assert dom.root.first_child == dt

    dt2 = dom.root.create_doctype("svg", "pub", "sys", position="prepend")
    assert dt2.name == "svg"
    assert dt2.public_id == "pub"
    assert dt2.system_id == "sys"
    assert dom.root.first_child == dt2
    assert dom.root.last_child == dt


def test_create_comment():
    dom = TreeDom()
    c1 = dom.root.create_comment("first")
    c2 = dom.root.create_comment("before", position="prepend")

    assert isinstance(c1, Comment)
    assert c1.content == "first"
    assert dom.root.first_child == c2
    assert dom.root.last_child == c1


def test_create_text():
    dom = TreeDom()
    t1 = dom.root.create_text("hello")
    t2 = dom.root.create_text("start", position="prepend")

    assert isinstance(t1, Text)
    assert t1.content == "hello"
    assert dom.root.first_child == t2
    assert dom.root.last_child == t1


def test_create_element():
    dom = TreeDom()
    el = dom.root.create_element("div", {"id": "main"})
    assert isinstance(el, Element)
    assert el.name == QualName("div")
    assert el.id == "main"
    assert not el.template
    assert not el.mathml_annotation_xml_integration_point

    el2 = dom.root.create_element(
        QualName("template", "html"),
        [("class", "a b")],
        template=True,
        mathml_annotation_xml_integration_point=True,
        position="prepend",
    )
    assert el2.name == QualName("template", "html")
    assert el2.class_list == ["a", "b"]
    assert el2.template
    assert el2.mathml_annotation_xml_integration_point
    assert dom.root.first_child == el2
    assert dom.root.last_child == el


def test_create_processing_instruction():
    dom = TreeDom()
    pi1 = dom.root.create_processing_instruction("version='1.0'", "xml")
    pi2 = dom.root.create_processing_instruction("href='a.css'", "xml-stylesheet", position="prepend")

    assert isinstance(pi1, ProcessingInstruction)
    assert pi1.data == "version='1.0'"
    assert pi1.target == "xml"
    assert dom.root.first_child == pi2
    assert dom.root.last_child == pi1


def test_invalid_position():
    dom = TreeDom()
    root = dom.root

    for bad_pos in ("before", "after", "invalid"):
        with pytest.raises(ValueError):
            root.create_doctype("html", position=bad_pos)

        with pytest.raises(ValueError):
            root.create_comment("c", position=bad_pos)

        with pytest.raises(ValueError):
            root.create_text("t", position=bad_pos)

        with pytest.raises(ValueError):
            root.create_element("div", position=bad_pos)

        with pytest.raises(ValueError):
            root.create_processing_instruction("d", "t", position=bad_pos)

    with pytest.raises(TypeError):
        root.create_element("div", position=123)  # ty: ignore[invalid-argument-type]


def test_repr():
    dom = TreeDom()
    assert "Document" in repr(dom.root)
