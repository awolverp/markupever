from markupever.dom import BaseNode, Text, TreeDom


def test_content():
    dom = TreeDom(document_kind="html")
    t = dom.root.create_text("hello")
    assert t.content == "hello"
    assert t.serialize() == "hello"

    t.content = "world"
    assert t.content == "world"
    assert t.serialize() == "world"

    t.content = ""
    assert t.content == ""
    assert t.serialize() == ""


def test_isinstance_and_repr():
    dom = TreeDom()
    t = dom.root.create_text("hi")

    assert isinstance(t, Text)
    assert isinstance(t, BaseNode)
    assert repr(t) == 'Text("hi")'
