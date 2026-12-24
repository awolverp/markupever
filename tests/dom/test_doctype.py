from markupever.dom import BaseNode, Doctype, TreeDom


def test_properties():
    dom = TreeDom(document_kind="html")
    dt = dom.root.create_doctype("html")
    assert dt.name == "html"
    assert dt.public_id == ""
    assert dt.system_id == ""
    assert dt.serialize() == "<!DOCTYPE html>"

    dt.name = "svg"
    dt.public_id = "-//W3C//DTD SVG 1.1//EN"
    dt.system_id = "http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd"
    assert dt.name == "svg"
    assert dt.public_id == "-//W3C//DTD SVG 1.1//EN"
    assert dt.system_id == "http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd"

    dt.public_id = ""
    dt.system_id = ""
    assert dt.serialize() == "<!DOCTYPE svg>"


def test_isinstance_and_repr():
    dom = TreeDom()
    dt = dom.root.create_doctype("html")

    assert isinstance(dt, Doctype)
    assert isinstance(dt, BaseNode)
    assert "Doctype(" in repr(dt)
