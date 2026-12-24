from markupever.dom import BaseNode, Comment, TreeDom


def test_content():
    dom = TreeDom(document_kind="html")
    c = dom.root.create_comment("initial")
    assert c.content == "initial"
    assert c.serialize() == "<!--initial-->"

    c.content = "updated"
    assert c.content == "updated"
    assert c.serialize() == "<!--updated-->"

    c.content = ""
    assert c.content == ""
    assert c.serialize() == "<!---->"


def test_isinstance_and_repr():
    dom = TreeDom()
    c = dom.root.create_comment("note")

    assert isinstance(c, Comment)
    assert isinstance(c, BaseNode)
    assert repr(c) == 'Comment("note")'
