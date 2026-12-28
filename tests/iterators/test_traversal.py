from markupever import (
    Ancestors,
    Children,
    Comment,
    Descendants,
    Doctype,
    Document,
    EdgeTraverse,
    Element,
    FirstChildren,
    LastChildren,
    NextSiblings,
    PrevSiblings,
    ProcessingInstruction,
    Text,
    Traverse,
    TreeDom,
)


def test_children():
    dom = TreeDom()
    root = dom.root

    assert list(root.children()) == []

    nodes = [
        root.create_element("first"),
        root.create_text("second"),
        root.create_doctype("third"),
        root.create_processing_instruction("fourth", "target"),
        root.create_comment("fifth"),
    ]

    it = root.children()
    assert isinstance(it, Children)
    assert iter(it) is it
    result = list(it)
    assert result == nodes
    assert list(it) == []
    assert isinstance(result[0], Element)
    assert isinstance(result[1], Text)
    assert isinstance(result[2], Doctype)
    assert isinstance(result[3], ProcessingInstruction)
    assert isinstance(result[4], Comment)
    assert list(Children(root)) == nodes


def test_ancestors():
    dom = TreeDom()
    root = dom.root
    assert list(root.ancestors()) == []

    a = root.create_element("a")
    b = a.create_element("b")
    c = b.create_element("c")

    it = c.ancestors()
    assert isinstance(it, Ancestors)
    assert iter(it) is it
    assert list(it) == [b, a, root]
    assert isinstance(list(Ancestors(c))[-1], Document)


def test_siblings():
    dom = TreeDom()
    root = dom.root

    nodes = [
        root.create_element("a"),
        root.create_element("b"),
        root.create_element("c"),
    ]

    assert list(nodes[0].prev_siblings()) == []
    assert list(nodes[2].next_siblings()) == []

    next_it = nodes[0].next_siblings()
    assert isinstance(next_it, NextSiblings)
    assert iter(next_it) is next_it
    assert list(next_it) == [nodes[1], nodes[2]]
    assert list(NextSiblings(nodes[1])) == [nodes[2]]

    prev_it = nodes[2].prev_siblings()
    assert isinstance(prev_it, PrevSiblings)
    assert iter(prev_it) is prev_it
    assert list(prev_it) == [nodes[1], nodes[0]]
    assert list(PrevSiblings(nodes[1])) == [nodes[0]]


def test_first_and_last_children():
    dom = TreeDom()
    root = dom.root
    assert list(root.first_children()) == []
    assert list(root.last_children()) == []

    a = root.create_element("a")
    b = root.create_element("b")
    a_first = a.create_element("a1")
    a.create_element("a2")
    a_first_leaf = a_first.create_text("left")
    b.create_element("b1")
    b_last = b.create_element("b2")
    b_last_leaf = b_last.create_comment("right")

    fc = root.first_children()
    assert isinstance(fc, FirstChildren)
    assert iter(fc) is fc
    assert list(fc) == [a, a_first, a_first_leaf]
    assert list(FirstChildren(a)) == [a_first, a_first_leaf]

    lc = root.last_children()
    assert isinstance(lc, LastChildren)
    assert iter(lc) is lc
    assert list(lc) == [b, b_last, b_last_leaf]
    assert list(LastChildren(b)) == [b_last, b_last_leaf]


def test_traverse_and_descendants():
    dom = TreeDom()
    div = dom.root.create_element("div")
    span = div.create_element("span")
    txt = span.create_text("hi")
    br = div.create_element("br")

    leaf_edges = list(br.traverse())
    assert [(e.node, e.closed) for e in leaf_edges] == [(br, False), (br, True)]
    assert isinstance(leaf_edges[0], EdgeTraverse)
    assert leaf_edges[0] == leaf_edges[0]
    assert leaf_edges[0] != leaf_edges[1]
    assert leaf_edges[0] != "edge"
    assert not (leaf_edges[0] == "edge")
    assert repr(leaf_edges[0]).startswith("EdgeTraverse[opened](")
    assert repr(leaf_edges[1]).startswith("EdgeTraverse[closed](")

    tr = div.traverse()
    assert isinstance(tr, Traverse)
    assert iter(tr) is tr
    edges = list(tr)
    assert [(e.node, e.closed) for e in edges] == [
        (div, False),
        (span, False),
        (txt, False),
        (txt, True),
        (span, True),
        (br, False),
        (br, True),
        (div, True),
    ]
    assert list(Traverse(br)) == leaf_edges

    desc = div.descendants()
    assert isinstance(desc, Descendants)
    assert iter(desc) is desc
    assert list(desc) == [div, span, txt, br]
    assert list(Descendants(br)) == [br]
    assert list(div.descendants()) == [e.node for e in edges if not e.closed]


def test_iterator_many_nodes_and_mid_iteration_append():
    dom = TreeDom()
    created = [dom.root.create_text(str(i)) for i in range(1_000)]

    it = iter(dom)
    first = next(it)
    assert isinstance(first, Document)

    late = dom.root.create_text("late")
    yielded = list(it)
    assert len(yielded) == len(created) + 1
    assert yielded[:-1] == created
    assert yielded[-1] == late

    # Removing an earlier node and reusing its slot behind the cursor skips the reused slot.
    dom2 = TreeDom()
    a = dom2.root.create_text("a")
    b = dom2.root.create_text("b")
    c = dom2.root.create_text("c")
    it2 = iter(dom2)
    assert next(it2) == dom2.root
    assert next(it2) == a
    assert next(it2) == b
    a.remove()
    _reused = dom2.root.create_text("reused")
    assert list(it2) == [c]
