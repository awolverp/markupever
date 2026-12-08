from collections import namedtuple

import markupever
import pytest
from markupever import _rustlib


def test_attrs_missing_key_and_negative_index():
    element = next(markupever.parse("<div></div>").select("div"))

    with pytest.raises(KeyError) as missing:
        del element.attrs["missing"]
    assert missing.value.args == ("missing",)

    with pytest.raises(IndexError):
        _ = element.attrs[-1]

    with pytest.raises(IndexError):
        element.attrs.pop()

    element.attrs["id"] = "a"
    assert element.attrs[-1][1] == "a"


def test_inequality_with_an_unrelated_object_is_true():
    element = next(markupever.parse("<div></div>").select("div"))
    raw = markupever.dom.TreeDom()._raw

    assert element != "div"
    assert not element == "div"  # noqa: SIM201
    assert raw != 1
    assert not raw == 1  # noqa: SIM201

    qualname = markupever._rustlib.QualName("div", "html")
    assert qualname == "div"
    assert hash(qualname) == hash("div")
    assert {qualname: 1}["div"] == 1


def test_strings_strip_skips_whitespace_only_nodes():
    document = markupever.dom.TreeDom()
    div = document.root().create_element("div")
    div.create_text("  ")
    div.create_text(" a ")

    assert list(div.strings(strip=True)) == ["a"]
    assert div.text(separator="|", strip=True) == "a"


def test_document_root_cannot_be_moved_under_an_orphan():
    document = markupever.dom.TreeDom()
    root = document.root()
    root.create_element("body").create_text("hi")
    orphan = markupever._rustlib.Element(document._raw, "orphan", [], False, False)

    with pytest.raises(RuntimeError, match="document root"):
        document._raw.append(orphan, root._raw)

    assert root.parent is None
    assert root.serialize() == "<body>hi</body>"


def test_treedom():
    dom = markupever.dom.TreeDom()

    assert dom.namespaces() == {}
    assert len(dom) == 1

    _ = str(dom)
    _ = repr(dom)

    lst = list(dom)

    assert dom == dom  # ruff: ignore[PLR0124]
    assert dom != 1
    assert len(lst) == 1
    assert isinstance(lst[0], markupever.dom.Document)


def _test_rustlib_node_convert(typ, expected, dom, *args, **kwargs) -> markupever.dom.BaseNode:
    instance = markupever.dom.BaseNode._wrap(typ(dom._raw, *args, **kwargs))
    assert isinstance(instance, expected)
    return instance


def test_basenode_init():
    dom = markupever.dom.TreeDom()

    assert isinstance(dom.root(), markupever.dom.Document)

    _test_rustlib_node_convert(_rustlib.Doctype, markupever.dom.Doctype, dom, "name", "", "")
    _test_rustlib_node_convert(_rustlib.Comment, markupever.dom.Comment, dom, "content")
    _test_rustlib_node_convert(_rustlib.Text, markupever.dom.Text, dom, "content")
    _test_rustlib_node_convert(
        _rustlib.Element, markupever.dom.Element, dom, "name", [], False, False
    )
    _test_rustlib_node_convert(
        _rustlib.ProcessingInstruction,
        markupever.dom.ProcessingInstruction,
        dom,
        "name",
        "data",
    )

    with pytest.raises(TypeError):
        markupever.dom.BaseNode("invalid type")

    markupever.dom.Doctype(_rustlib.Doctype(dom._raw, "m", "", ""))

    with pytest.raises(TypeError):
        markupever.dom.Element(_rustlib.Doctype(dom._raw, "m", "", ""))

    with pytest.raises(TypeError):
        markupever.dom.BaseNode._wrap(1)


def test_connect_node():
    dom = markupever.dom.TreeDom()
    root = dom.root()

    html = root.create_element(
        markupever.dom.QualName("html", "html"), {"lang": "en"}, False, False
    )
    assert isinstance(html, markupever.dom.Element)
    assert html.parent == root
    assert html.name == "html"

    head = html.create_element("head")
    assert isinstance(head, markupever.dom.Element)
    assert head.parent == html
    assert head.name == "head"

    meta_viewport = head.create_element(
        markupever.dom.QualName("meta", "html"),
        [("name", "viewport"), ("content", "width=device-width, initial-scale=1.0")],
    )
    assert isinstance(meta_viewport, markupever.dom.Element)
    assert meta_viewport.parent == head
    assert meta_viewport.name == markupever.dom.QualName("meta", "html")

    meta_charset = meta_viewport.create_element(
        markupever.dom.QualName("meta", "html"),
        {"charset": "UTF-8"},
        ordering=markupever.dom.Ordering.BEFORE,
    )
    assert isinstance(meta_charset, markupever.dom.Element)
    assert meta_charset.parent == head
    assert meta_charset.name == "meta"
    assert meta_charset.next_sibling == meta_viewport

    body = head.create_element("body", {"class": "bg-dark"}, ordering=markupever.dom.Ordering.AFTER)
    assert isinstance(body, markupever.dom.Element)
    assert body.parent == html
    assert body.name == "body"

    with pytest.raises(ValueError):
        root.create_doctype("html", ordering=markupever.dom.Ordering.AFTER)

    with pytest.raises(ValueError):
        root.create_doctype("html", ordering=10)

    doctype = root.create_doctype("html", ordering=markupever.dom.Ordering.PREPEND)
    assert isinstance(doctype, markupever.dom.Doctype)
    assert doctype.parent == root
    assert doctype.name == "html"
    assert doctype.next_sibling == html
    assert html.prev_sibling == doctype

    doctype.name = "HTML"
    doctype.public_id = "public"
    doctype.system_id = "system"
    assert doctype.name == "HTML"
    assert doctype.public_id == "public"
    assert doctype.system_id == "system"

    assert dom.namespaces() == {"": "http://www.w3.org/1999/xhtml"}

    p = body.create_element(
        markupever.dom.QualName("p", "namespace1", "ns1"),
        {"class": "font-sans"},
        ordering=markupever.dom.Ordering.APPEND,
    )
    assert isinstance(p, markupever.dom.Element)
    assert p.parent == body
    assert p.name == "p"

    assert dom.namespaces() == {"": "http://www.w3.org/1999/xhtml", "ns1": "namespace1"}

    comment = p.create_comment("content")
    assert isinstance(comment, markupever.dom.Comment)
    assert comment.parent == p
    assert comment.content == "content"
    assert comment == "content"

    comment.content += "testme"
    assert comment == "contenttestme"

    assert p.text() == ""

    text = p.create_text("\ncontent")
    assert isinstance(text, markupever.dom.Text)
    assert text.parent == p
    assert text.content == "\ncontent"
    assert text == "\ncontent"

    text.content += " 1"

    p.create_text("\ncontent 2")

    assert p.text() == "\ncontent 1\ncontent 2"
    assert p.text(strip=True) == "content 1content 2"
    assert p.text(separator="\t", strip=True) == "content 1\tcontent 2"

    assert text.has_siblings is True
    assert p.has_children is True
    assert text.has_children is False
    assert root.has_siblings is False
    assert p.tree() == dom

    assert (
        root.serialize(0)
        == '<!DOCTYPE HTML PUBLIC "public" "system"><html lang="en"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0"></head><body class="bg-dark"><p class="font-sans"><!--contenttestme-->\ncontent 1\ncontent 2</p></body></html>'
    )

    with pytest.raises(ValueError):
        root.create_comment("content", ordering=markupever.dom.Ordering.AFTER)

    with pytest.raises(ValueError):
        root.create_comment("content", ordering=markupever.dom.Ordering.BEFORE)

    comment = root.create_comment("content")
    assert isinstance(comment, markupever.dom.Comment)
    assert comment.content == "content"
    assert comment == "content"

    text = root.create_text("content")
    assert isinstance(text, markupever.dom.Text)
    assert text.content == "content"
    assert text == "content"

    pi = root.create_processing_instruction("data", "target")
    assert isinstance(pi, markupever.dom.ProcessingInstruction)
    assert pi.data == "data"
    assert pi.target == "target"

    pi.data = "md"
    pi.target = "mt"
    assert pi.data == "md"
    assert pi.target == "mt"

    assert root.first_child == doctype
    assert root.last_child == pi


def test_children():
    dom = markupever.dom.TreeDom()
    root = dom.root()

    testcases = [
        root.create_element("first"),
        root.create_text("second"),
        root.create_doctype("third"),
        root.create_processing_instruction("fourth", "target"),
        root.create_comment("fifth"),
        root.create_element("sixth"),
    ]

    for index, child in enumerate(root.children()):
        assert testcases[index] == child


def test_ancestors():
    dom = markupever.dom.TreeDom()
    root = dom.root()

    testcases = [root]
    parent = root
    for i in range(10):
        elem = parent.create_element(f"test{i}")
        testcases.append(elem)
        parent = elem

    testcases.pop()

    for index, ans in enumerate(parent.ancestors()):
        assert testcases[len(testcases) - (index + 1)] == ans


def test_siblings():
    dom = markupever.dom.TreeDom()
    root = dom.root()

    testcases = [
        root.create_element("first"),
        root.create_text("second"),
        root.create_doctype("third"),
        root.create_processing_instruction("fourth", "target"),
        root.create_comment("fifth"),
        root.create_element("sixth"),
    ]

    for index, sibling in enumerate(testcases[0].next_siblings()):
        assert testcases[index + 1] == sibling

    for index, sibling in enumerate(testcases[-1].prev_siblings()):
        assert testcases[len(testcases) - (index + 2)] == sibling

    # No need to test traverse - it's tested in Rust
    for edge in root.traverse():
        assert isinstance(edge.closed, bool)
        assert isinstance(edge.node, markupever.dom.BaseNode)
        repr(edge)


def test_detach():
    dom = markupever.dom.TreeDom()
    root = dom.root()

    with pytest.raises(ValueError):
        root.detach()

    with pytest.raises(ValueError):
        tmp_dom = markupever.dom.TreeDom()
        root.attach(tmp_dom.root())

    html = root.create_element("html")
    body = html.create_element("body")

    assert body.parent == html

    body.detach()
    assert body.parent is None

    root.attach(body)
    assert body.parent == root
    assert root.last_child == body

    html.attach(body)
    assert body.parent == html


def test_select():
    dom = markupever.parse(
        """<div class="title">
        <nav class="navbar">
            <p id="title">Hello World</p><p id="text">Hello World</p>
        </nav>
        <nav class="nav2"><p>World</p></nav>
        </div>""",
        markupever.HtmlOptions(),
    )

    count = 0
    for tag in dom.select("p:nth-child(1)"):
        count += 1
        assert isinstance(tag, markupever.dom.Element)
        assert tag.name == "p"

    assert count == 2

    count = 0
    for tag in dom.select("p:nth-child(1)", limit=1):
        count += 1
        assert isinstance(tag, markupever.dom.Element)
        assert tag.name == "p"

    assert count == 1

    count = 0
    for tag in dom.select("p"):
        count += 1
        assert isinstance(tag, markupever.dom.Element)
        assert tag.name == "p"

    assert count == 3

    count = 0
    for tag in dom.select("p", limit=1):
        count += 1
        assert isinstance(tag, markupever.dom.Element)
        assert tag.name == "p"
        assert tag.id == "title"

    assert count == 1

    count = 0
    for tag in dom.select("p", offset=2):
        count += 1
        assert isinstance(tag, markupever.dom.Element)
        assert tag.name == "p"
        assert tag.id is None

    assert count == 1

    # offset is the 0-based position of the first match.
    assert [tag.id for tag in dom.select("p", offset=0)] == ["title", "text", None]
    assert [tag.id for tag in dom.select("p", offset=1)] == ["text", None]
    assert [tag.id for tag in dom.select("p", offset=1, limit=1)] == ["text"]
    assert list(dom.select("p", offset=3)) == []
    assert dom.select_one("p", offset=0).id == "title"
    assert dom.select_one("p", offset=1).id == "text"
    assert dom.select_one("p", offset=3) is None

    tag = dom.select_one("nav.nav2")
    assert tag.name == "nav"
    assert tag.class_list == ["nav2"]
    assert tag.text() == "World"

    tag = dom.select_one("nav.nav2", offset=3)
    assert tag is None


def test_element():
    dom = markupever.dom.TreeDom()
    root = dom.root()

    html = root.create_element(
        "html",
        {"lang": "en", "class": "hello world"},
        mathml_annotation_xml_integration_point=True,
    )
    assert html.class_list == ["hello", "world"]
    assert html.template is False
    assert html.mathml_annotation_xml_integration_point is True

    html.name = markupever.dom.QualName("tag", "html")
    html.template = True
    html.mathml_annotation_xml_integration_point = False

    assert html.template is True
    assert html.mathml_annotation_xml_integration_point is False
    assert html.name == "tag"

    html.attrs["class"] = "hello man"
    assert html.class_list == ["hello", "man"]

    assert len(html.attrs) == 2
    del html.attrs[0]
    assert len(html.attrs) == 1

    assert html.class_list == ["hello", "man"]
    assert html.id is None

    html.attrs = [("id", "markup"), ("data-role", "button")]

    assert html.class_list == []
    html.attrs.append("class", "btn border")
    assert "btn" in html.class_list
    assert "border" in html.class_list
    assert html.attrs[0] == (markupever.dom.QualName("id"), "markup")
    assert html.id == "markup"
    assert html.attrs["id"] == "markup"
    assert html.attrs[markupever.dom.QualName("id")] == "markup"

    with pytest.raises(IndexError):
        html.attrs[10]

    with pytest.raises(KeyError):
        html.attrs["ali"]

    html.attrs.insert(0, "onclick", "alert")
    assert html.attrs[0] == (markupever.dom.QualName("onclick"), "alert")

    # An attribute index must be assigned a (key, value) tuple.
    with pytest.raises(TypeError):
        html.attrs[0] = "confirm"  # type: ignore[call-overload]
    assert html.attrs[0] == (markupever.dom.QualName("onclick"), "alert")
    html.attrs[0] = ("onload", "init")
    assert html.attrs[0] == (markupever.dom.QualName("onload"), "init")

    html.attrs = [("id", "id1"), ("id", "id2"), ("data-role", "button")]
    assert html.id == "id1"

    assert html.attrs.get("id") == "id1"
    assert html.attrs.get("id", start=1) == "id2"
    assert html.attrs.get("dt", start=1, default="h") == "h"

    assert html.attrs.index("id") == 0
    assert html.attrs.index("id", start=1) == 1
    assert html.attrs.index(("id", "id1")) == 0
    assert html.attrs.index(("id", "id2")) == 1

    with pytest.raises(ValueError):
        html.attrs.index(("id", "id3"))

    html.attrs.reverse()

    html.attrs.pop()
    assert len(html.attrs) == 2

    html.attrs.remove("data-role")
    assert len(html.attrs) == 1

    assert list(html.attrs) == [_rustlib.QualName("id")]
    assert list(html.attrs.values()) == ["id2"]

    with pytest.raises(KeyError):
        del html.attrs["a"]

    html.attrs["a"] = "b"
    del html.attrs["a"]

    html.attrs = {"a": "b"}

    assert "a" in html.attrs
    assert _rustlib.QualName("a") in html.attrs
    assert (_rustlib.QualName("a"), "b") in html.attrs

    repr(html.attrs)

    html.attrs.clear()
    assert len(html.attrs) == 0

    html.attrs.extend({"b": "c", "d": "e"})
    assert len(html.attrs) == 2


_SerializerIndent = namedtuple("_SerializerIndent", "content is_xml indent expected")


def test_serializer():
    testcases = [
        _SerializerIndent(
            "<html><head><title>Test</title></head><body><h1>Hello, World!</h1></body></html>",
            False,
            2,
            "<html>\n  <head>\n    <title>Test</title>\n  </head>\n  <body>\n    <h1>Hello, World!</h1>\n  </body>\n</html>",
        ),
        _SerializerIndent(
            '<div class="container" id="main"><a href="https://example.com" target="_blank">Click me</a></div>',
            False,
            4,
            '<html>\n    <head></head>\n    <body>\n        <div class="container" id="main">\n            <a href="https://example.com" target="_blank">Click me</a>\n        </div>\n    </body>\n</html>',
        ),
        _SerializerIndent(
            '<img src="image.png" alt="Image" />\n<br />\n<input type="text" placeholder="Enter text" />',
            False,
            1,
            '<html>\n <head></head>\n <body>\n  <img src="image.png" alt="Image">\n  <br>\n  <input type="text" placeholder="Enter text">\n </body>\n</html>',
        ),
        _SerializerIndent(
            '<!DOCTYPE html>\n<html lang="en">\n<head>\n  <meta charset="UTF-8">\n  <meta name="viewport" content="width=device-width, initial-scale=1.0">\n  <title>Complex Test</title>\n  <style>\n    body { font-family: Arial, sans-serif; }\n    .highlight { background-color: yellow; }\n  </style>\n</head>\n<body>\n  <header>\n    <h1>Welcome to the Test Page</h1>\n  </header>\n  <nav>\n    <ul>\n      <li><a href="#home">Home</a></li>\n      <li><a href="#about">About</a></li>\n      <li><a href="#contact">Contact</a></li>\n    </ul>\n  </nav>\n  <main>\n    <section id="home">\n      <p>Home content goes here.</p>\n    </section>\n    <section id="about">\n      <p>About content goes here.</p>\n    </section>\n    <section id="contact">\n      <p>Contact content goes here.</p>\n    </section>\n  </main>\n  <footer>\n    <p>&copy; 2025 Test Page. All rights reserved.</p>\n  </footer>\n</body>\n</html>\n',
            False,
            0,
            '<!DOCTYPE html><html lang="en"><head>\n  <meta charset="UTF-8">\n  <meta name="viewport" content="width=device-width, initial-scale=1.0">\n  <title>Complex Test</title>\n  <style>\n    body { font-family: Arial, sans-serif; }\n    .highlight { background-color: yellow; }\n  </style>\n</head>\n<body>\n  <header>\n    <h1>Welcome to the Test Page</h1>\n  </header>\n  <nav>\n    <ul>\n      <li><a href="#home">Home</a></li>\n      <li><a href="#about">About</a></li>\n      <li><a href="#contact">Contact</a></li>\n    </ul>\n  </nav>\n  <main>\n    <section id="home">\n      <p>Home content goes here.</p>\n    </section>\n    <section id="about">\n      <p>About content goes here.</p>\n    </section>\n    <section id="contact">\n      <p>Contact content goes here.</p>\n    </section>\n  </main>\n  <footer>\n    <p>© 2025 Test Page. All rights reserved.</p>\n  </footer>\n\n\n</body></html>',
        ),
        _SerializerIndent(
            '<!DOCTYPE html>\n<html lang="en">\n<head>\n  <meta charset="UTF-8">\n  <meta name="viewport" content="width=device-width, initial-scale=1.0">\n  <title>Complex Test</title>\n  <style>\n    body { font-family: Arial, sans-serif; }\n    .highlight { background-color: yellow; }\n  </style>\n</head>\n<body>\n  <header>\n    <h1>Welcome to the Test Page</h1>\n  </header>\n  <nav>\n    <ul>\n      <li><a href="#home">Home</a></li>\n      <li><a href="#about">About</a></li>\n      <li><a href="#contact">Contact</a></li>\n    </ul>\n  </nav>\n  <main>\n    <section id="home">\n      <p>Home content goes here.</p>\n    </section>\n    <section id="about">\n      <p>About content goes here.</p>\n    </section>\n    <section id="contact">\n      <p>Contact content goes here.</p>\n    </section>\n  </main>\n  <footer>\n    <p>&copy; 2025 Test Page. All rights reserved.</p>\n  </footer>\n</body>\n</html>\n',
            False,
            4,
            '<!DOCTYPE html>\n<html lang="en">\n    <head>\n        <meta charset="UTF-8">\n        <meta name="viewport" content="width=device-width, initial-scale=1.0">\n        <title>Complex Test</title>\n        <style>\n    body { font-family: Arial, sans-serif; }\n    .highlight { background-color: yellow; }</style>\n    </head>\n    <body>\n        <header>\n            <h1>Welcome to the Test Page</h1>\n        </header>\n        <nav>\n            <ul>\n                <li>\n                    <a href="#home">Home</a>\n                </li>\n                <li>\n                    <a href="#about">About</a>\n                </li>\n                <li>\n                    <a href="#contact">Contact</a>\n                </li>\n            </ul>\n        </nav>\n        <main>\n            <section id="home">\n                <p>Home content goes here.</p>\n            </section>\n            <section id="about">\n                <p>About content goes here.</p>\n            </section>\n            <section id="contact">\n                <p>Contact content goes here.</p>\n            </section>\n        </main>\n        <footer>\n            <p>© 2025 Test Page. All rights reserved.</p>\n        </footer>\n    </body>\n</html>',
        ),
    ]

    for case in testcases:
        dom = markupever.parse(
            case.content,
            markupever.XmlOptions() if case.is_xml else markupever.HtmlOptions(),
        )
        assert dom.serialize(case.indent) == case.expected


def test_serializer_preserves_whitespace():
    for content, options in [
        (
            "<p><b>a</b> <i>b</i></p>\n<p>c </p>",
            markupever.HtmlOptions(full_document=False),
        ),
        (
            "<pre>  x\n\n</pre><textarea>  y\n</textarea>",
            markupever.HtmlOptions(full_document=False),
        ),
        (
            "<script> if (a < b) {}\n</script><style> p { }\n</style>",
            markupever.HtmlOptions(full_document=False),
        ),
        ("<a> <b>x </b>\n  <c></c>\t</a>", markupever.XmlOptions()),
    ]:
        dom = markupever.parse(content, options)
        assert dom.serialize(indent=0) == content
        # indent=0 is the default.
        assert dom.serialize() == content
        assert dom.serialize_bytes() == content.encode()


def test_add_itself():
    tag = markupever.parse("<p>").root().first_child

    with pytest.raises(RuntimeError):
        tag.attach(tag)


def test_attach_into_descendant():
    dom = markupever.parse(
        "<div><p><b>x</b></p></div>", markupever.HtmlOptions(full_document=False)
    )
    div = dom.select_one("div")
    p = dom.select_one("p")
    b = dom.select_one("b")

    for ordering in (
        markupever.dom.Ordering.APPEND,
        markupever.dom.Ordering.PREPEND,
        markupever.dom.Ordering.BEFORE,
        markupever.dom.Ordering.AFTER,
    ):
        with pytest.raises(RuntimeError):
            b.attach(div, ordering=ordering)

    with pytest.raises(RuntimeError):
        p.attach(p, ordering=markupever.dom.Ordering.AFTER)

    for reparent in (dom._raw.reparent_append, dom._raw.reparent_prepend):
        with pytest.raises(RuntimeError):
            reparent(p._raw, p._raw)
        with pytest.raises(RuntimeError):
            reparent(b._raw, div._raw)

    assert dom.serialize(indent=0) == "<div><p><b>x</b></p></div>"

    # Moving a node within its own subtree's parent is fine.
    b.attach(dom.root().create_text("y"), ordering=markupever.dom.Ordering.AFTER)
    div.attach(b)
    assert dom.serialize(indent=0) == "<div><p>y</p><b>x</b></div>"


def test_attach_beside_orphan():
    dom = markupever.parse("<p>x</p>", markupever.HtmlOptions(full_document=False))
    orphan = dom.root().create_element("span")
    orphan.detach()

    for ordering in (markupever.dom.Ordering.BEFORE, markupever.dom.Ordering.AFTER):
        with pytest.raises(RuntimeError):
            orphan.attach(dom.select_one("p"), ordering=ordering)
        with pytest.raises(RuntimeError):
            orphan.create_element("b", ordering=ordering)

    assert dom.serialize(indent=0) == "<p>x</p>"


def test_serializer_children_raw_text():
    dom = markupever.parse(
        "<script>if (a < b && c) {}</script><style>a > b { }</style><p>a < b</p>",
        markupever.HtmlOptions(full_document=False),
    )
    script, style, p = dom.root().children()
    assert script.serialize(indent=0, include_self=False) == "if (a < b && c) {}"
    assert style.serialize(indent=0, include_self=False) == "a > b { }"
    assert p.serialize(indent=0, include_self=False) == "a &lt; b"


def test_node_text_matches_strings_join():
    doc = markupever.dom.TreeDom()
    div = doc.root().create_element("div")
    empty = div.create_text("")
    t1 = div.create_text("  \x1c\x1d\x1e\x1f  ")
    p = div.create_element("p")
    p.create_text("\xa0hello\u3000")
    div.create_text(" world ")

    for node in (doc.root(), div, p, empty, t1):
        for sep in ("", "|"):
            for strip in (False, True):
                assert node.text(separator=sep, strip=strip) == sep.join(node.strings(strip=strip))


def test_treedom_equality_from_threads():
    from concurrent.futures import ThreadPoolExecutor

    d1 = markupever.parse("<div><p>same</p></div>")
    d2 = markupever.parse("<div><p>same</p></div>")
    d3 = markupever.parse("<div><p>other</p></div>")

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
