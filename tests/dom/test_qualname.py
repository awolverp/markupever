from markupever.dom import QualName


def test_new():
    q = QualName("name")
    assert q.local == "name"
    assert q.ns == ""
    assert q.prefix is None

    q = QualName("")
    assert q.local == ""

    q = QualName("div", "html")
    assert q.local == "div"
    assert q.ns == "http://www.w3.org/1999/xhtml"
    assert q.prefix is None

    q = QualName("div", "xml", prefix="ns1")
    assert q.local == "div"
    assert q.ns == "http://www.w3.org/XML/1998/namespace"
    assert q.prefix == "ns1"


def test_copy_with():
    q = QualName("name")
    assert q.local == "name"
    assert q.ns == ""
    assert q.prefix is None

    q_copy = q.copy_with()
    assert q_copy.local == q.local
    assert q_copy.ns == q.ns
    assert q_copy.prefix == q.prefix

    q_copy = q.copy_with(local="svg")
    assert q_copy.local == "svg"
    assert q.local == "name"
    assert q_copy.ns == q.ns
    assert q_copy.prefix == q.prefix

    q_copy = q.copy_with(prefix="nsprefix")
    assert q_copy.local == q.local
    assert q_copy.ns == q.ns
    assert q_copy.prefix == "nsprefix"

    q_copy = q.copy_with(ns="custom", prefix="nsprefix")
    assert q_copy.local == q.local
    assert q_copy.ns == "custom"
    assert q_copy.prefix == "nsprefix"


def test_compares():
    a = QualName("a")
    b = QualName("b")
    c = QualName("a")

    assert a == c
    assert a != b
    assert a < b
    assert a <= b
    assert a <= c
    assert b > a
    assert b >= a
    assert a >= c

    # same local, different ns
    x = QualName("tag", "html")
    y = QualName("tag", "svg")
    assert x != y
    assert (x < y) or (x > y)

    # compare with str
    assert QualName("mid") < "zzz"
    assert QualName("mid") > "aaa"
