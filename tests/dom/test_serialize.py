from collections import namedtuple

from markupever import HtmlOptions, QualName, TreeDom, XmlOptions, parse

_SerializerCase = namedtuple("_SerializerCase", "content is_xml indent expected")


def test_treedom_serialize_delegates_to_root():
    dom = TreeDom(document_kind="html")
    dom.root.create_element("div").create_element("p").create_text("hi")

    assert dom.serialize() == dom.root.serialize()
    assert dom.serialize_bytes() == dom.root.serialize_bytes()
    assert dom.serialize(indent=2) == dom.root.serialize(indent=2)
    assert dom.serialize(document_kind="xml") == dom.root.serialize(document_kind="xml")


def test_pretty_print_and_complex_html():
    cases = [
        _SerializerCase(
            "<html><head><title>Test</title></head><body><h1>Hello, World!</h1></body></html>",
            False,
            2,
            "<html>\n  <head>\n    <title>Test</title>\n  </head>\n  <body>\n    <h1>Hello, World!</h1>\n  </body>\n</html>",
        ),
        _SerializerCase(
            '<div class="container" id="main"><a href="https://example.com" target="_blank">Click me</a></div>',
            False,
            4,
            '<html>\n    <head></head>\n    <body>\n        <div class="container" id="main">\n            <a href="https://example.com" target="_blank">Click me</a>\n        </div>\n    </body>\n</html>',
        ),
        _SerializerCase(
            '<img src="image.png" alt="Image" />\n<br />\n<input type="text" placeholder="Enter text" />',
            False,
            1,
            '<html>\n <head></head>\n <body>\n  <img src="image.png" alt="Image">\n  <br>\n  <input type="text" placeholder="Enter text">\n </body>\n</html>',
        ),
        _SerializerCase(
            '<!DOCTYPE html>\n<html lang="en">\n<head>\n  <meta charset="UTF-8">\n  <title>Complex Test</title>\n  <style>\n    body { font-family: Arial, sans-serif; }\n  </style>\n</head>\n<body>\n  <footer>\n    <p>&copy; 2025 Test Page.</p>\n  </footer>\n</body>\n</html>\n',
            False,
            0,
            '<!DOCTYPE html><html lang="en"><head>\n  <meta charset="UTF-8">\n  <title>Complex Test</title>\n  <style>\n    body { font-family: Arial, sans-serif; }\n  </style>\n</head>\n<body>\n  <footer>\n    <p>© 2025 Test Page.</p>\n  </footer>\n\n\n</body></html>',
        ),
        _SerializerCase(
            '<!DOCTYPE html>\n<html lang="en">\n<head>\n  <meta charset="UTF-8">\n  <title>Complex Test</title>\n  <style>\n    body { font-family: Arial, sans-serif; }\n  </style>\n</head>\n<body>\n  <footer>\n    <p>&copy; 2025 Test Page.</p>\n  </footer>\n</body>\n</html>\n',
            False,
            4,
            '<!DOCTYPE html>\n<html lang="en">\n    <head>\n        <meta charset="UTF-8">\n        <title>Complex Test</title>\n        <style>\n    body { font-family: Arial, sans-serif; }</style>\n    </head>\n    <body>\n        <footer>\n            <p>© 2025 Test Page.</p>\n        </footer>\n    </body>\n</html>',
        ),
    ]

    for case in cases:
        dom = parse(case.content, XmlOptions() if case.is_xml else HtmlOptions())
        assert dom.serialize(case.indent) == case.expected


def test_serializer_preserves_whitespace():
    for content, options in [
        ("<p><b>a</b> <i>b</i></p>\n<p>c </p>", HtmlOptions(full_document=False)),
        ("<pre>  x\n\n</pre><textarea>  y\n</textarea>", HtmlOptions(full_document=False)),
        ("<script> if (a < b) {}\n</script><style> p { }\n</style>", HtmlOptions(full_document=False)),
        ("<a> <b>x </b>\n  <c></c>\t</a>", XmlOptions()),
    ]:
        dom = parse(content, options)
        assert dom.serialize(indent=0) == content
        assert dom.serialize() == content
        assert dom.serialize_bytes() == content.encode()


def test_serializer_children_raw_text():
    dom = parse(
        "<script>if (a < b && c) {}</script><style>a > b { }</style><p>a < b</p>",
        HtmlOptions(full_document=False),
    )
    script, style, p = dom.root.children()
    assert script.serialize(indent=0, include_self=False) == "if (a < b && c) {}"
    assert style.serialize(indent=0, include_self=False) == "a > b { }"
    assert p.serialize(indent=0, include_self=False) == "a &lt; b"


def test_cross_dialect_serialization():
    html_full = parse("<html><body>Ali</body></html>", HtmlOptions(full_document=True))
    assert html_full.serialize(0) == "<html><head></head><body>Ali</body></html>"
    assert (
        html_full.serialize(0, document_kind="xml")
        == '<html xmlns="http://www.w3.org/1999/xhtml"><head></head><body>Ali</body></html>'
    )

    html_frag = parse("<hello>Ali</hello>", HtmlOptions(full_document=False))
    assert html_frag.serialize(0, document_kind="html") == "<hello>Ali</hello>"
    assert html_frag.serialize(0, document_kind="xml") == '<hello xmlns="http://www.w3.org/1999/xhtml">Ali</hello>'

    xml_dom = parse("<hello>Ali</hello>", XmlOptions())
    assert xml_dom.serialize(0) == "<hello>Ali</hello>"
    assert xml_dom.serialize(0, document_kind="xml") == "<hello>Ali</hello>"
    assert xml_dom.serialize(0, document_kind="html") == "<hello>Ali</hello>"


def test_hand_built_html_and_unknown_document_serialization():
    document = TreeDom(document_kind="html")
    root = document.root
    root.create_doctype("html", "pub", "sys")
    body = root.create_element(QualName("body", "html"))
    body.create_element(QualName("br", "html"))
    body.create_element(QualName("img", "html"), {"src": "a.png"})
    body.create_element(QualName("script", "html")).create_text("a < b")
    root.create_element(QualName("p", "html"))

    serialized = root.serialize()
    assert '<!DOCTYPE html PUBLIC "pub" "sys">' in serialized
    assert "<br>" in serialized and "</br>" not in serialized
    assert '<img src="a.png">' in serialized and "</img>" not in serialized
    assert "<script>a < b</script>" in serialized
    assert [element.name.local for element in document.select("p")] == ["p"]
    assert [element.name.local for element in document.select("P")] == ["p"]

    unknown = TreeDom()
    unknown.root.create_doctype("html")
    unknown.root.create_element("br")
    assert unknown.document_kind == "unknown"
    assert unknown.serialize() == "<!DOCTYPE html><br></br>"


def test_doctype_serialization_variants_and_escaping():
    pub_sys = parse('<!DOCTYPE html PUBLIC "-//W3C//DTD HTML 4.01//EN" "http://www.w3.org/TR/html4/strict.dtd"><p>x')
    assert pub_sys.serialize().startswith(
        '<!DOCTYPE html PUBLIC "-//W3C//DTD HTML 4.01//EN" "http://www.w3.org/TR/html4/strict.dtd">'
    )

    sys_only = parse('<!DOCTYPE html SYSTEM "sys.dtd"><p>')
    assert sys_only.serialize().startswith('<!DOCTYPE html SYSTEM "sys.dtd">')

    document = TreeDom()
    doctype = document.root.create_doctype('html"><script>', 'a"b', "c")
    assert doctype.name == 'html"><script>'
    assert document.serialize().startswith('<!DOCTYPE html&quot;&gt;&lt;script&gt; PUBLIC "a&quot;b" "c">')
