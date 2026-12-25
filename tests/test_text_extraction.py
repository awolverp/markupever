from markupever import Strings, TreeDom


def test_strings_and_text_basic():
    dom = TreeDom()
    div = dom.root.create_element("div")
    assert list(div.strings()) == []
    assert div.text() == ""

    div.create_text("")
    div.create_text("  \x1c\x1d\x1e\x1f  ")
    p = div.create_element("p")
    p.create_text("\xa0hello\u3000")
    div.create_comment("note")
    div.create_processing_instruction("data", "target")
    div.create_doctype("html")
    div.create_text(" world ")

    assert list(div.strings()) == ["", "  \x1c\x1d\x1e\x1f  ", "\xa0hello\u3000", " world "]
    assert list(div.strings(strip=True)) == ["hello", "world"]
    assert div.text() == "  \x1c\x1d\x1e\x1f  \xa0hello\u3000 world "
    assert div.text(strip=True) == "helloworld"
    assert div.text(separator="|", strip=True) == "hello|world"

    for node in (dom.root, div, p):
        for sep in ("", "|"):
            for strip in (False, True):
                for include_comments in (False, True):
                    assert node.text(separator=sep, strip=strip, include_comments=include_comments) == sep.join(
                        node.strings(strip=strip, include_comments=include_comments)
                    )


def test_include_self_and_comments():
    dom = TreeDom()
    div = dom.root.create_element("div")
    txt = div.create_text(" hi ")
    cm = div.create_comment(" secret ")

    assert list(txt.strings()) == [" hi "]
    assert txt.text(strip=True) == "hi"
    assert list(txt.strings(include_self=False)) == []
    assert txt.text(include_self=False) == ""

    assert list(cm.strings()) == []
    assert list(cm.strings(include_comments=True)) == [" secret "]
    assert cm.text(strip=True, include_comments=True) == "secret"
    assert cm.text(include_self=False, include_comments=True) == ""

    assert list(div.strings(strip=True, include_comments=True)) == ["hi", "secret"]
    assert div.text(separator=" ", strip=True, include_comments=True) == "hi secret"


def test_strings_iterator_protocol():
    dom = TreeDom()
    div = dom.root.create_element("div")
    div.create_text("a")
    div.create_text("b")

    it = div.strings()
    assert isinstance(it, Strings)
    assert iter(it) is it
    assert list(it) == ["a", "b"]
    assert list(it) == []
    assert list(Strings(div)) == ["a", "b"]
