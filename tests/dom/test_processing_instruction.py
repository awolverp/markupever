from markupever.dom import BaseNode, ProcessingInstruction, TreeDom


def test_data_and_target():
    dom = TreeDom(document_kind="xml")
    pi = dom.root.create_processing_instruction("version='1.0'", "xml")
    assert pi.data == "version='1.0'"
    assert pi.target == "xml"
    assert pi.serialize() == "<?xml version='1.0'?>"

    pi.data = "href='style.css'"
    pi.target = "xml-stylesheet"
    assert pi.data == "href='style.css'"
    assert pi.target == "xml-stylesheet"
    assert pi.serialize() == "<?xml-stylesheet href='style.css'?>"


def test_isinstance_and_repr():
    dom = TreeDom()
    pi = dom.root.create_processing_instruction("data", "target")

    assert isinstance(pi, ProcessingInstruction)
    assert isinstance(pi, BaseNode)
    assert "ProcessingInstruction(" in repr(pi)
