import os

import pytest
from hypothesis import given, settings
from hypothesis import strategies as st
from hypothesis.stateful import RuleBasedStateMachine, invariant, rule

from markupever import BaseNode, Element, HtmlOptions, Parser, QualName, TreeDom, XmlOptions, parse

settings.register_profile("default", max_examples=100, deadline=None)
settings.register_profile("fuzz", max_examples=5000, deadline=None)
settings.load_profile(os.environ.get("HYPOTHESIS_PROFILE", "default"))

_HTML_TOKENS = st.sampled_from(
    [
        "<html>",
        "</html>",
        "<head>",
        "</head>",
        "<body>",
        "</body>",
        "<div>",
        "</div>",
        "<p>",
        "</p>",
        "<b>",
        "</b>",
        "<i>",
        "</i>",
        "<span>",
        "</span>",
        "<table>",
        "</table>",
        "<tbody>",
        "<tr>",
        "<td>",
        "</td>",
        "<select>",
        "</select>",
        "<option selected>",
        "</option>",
        "<selectedcontent>",
        "</selectedcontent>",
        "<template>",
        "</template>",
        "<noscript>",
        "</noscript>",
        "<svg>",
        "</svg>",
        "<math>",
        "</math>",
        "<annotation-xml encoding='text/html'>",
        "</annotation-xml>",
        "<script>",
        "</script>",
        "<style>",
        "</style>",
        "<textarea>",
        "</textarea>",
        "<pre>",
        "</pre>",
        "<!DOCTYPE html>",
        "<!--",
        "-->",
        "<![CDATA[",
        "]]>",
        "&amp;",
        "&lt;",
        "&gt;",
        "&#x2603;",
        "a=1",
        'id="x"',
        "class='a b'",
        "\ufeff",
        "\x00",
        "\r\n",
        "\n",
        " ",
        "text",
        "é",
        "😀",
    ]
)

_html_inputs = st.one_of(
    st.lists(_HTML_TOKENS, max_size=25).map("".join),
    st.text(max_size=120),
)

_FRAGMENT_CONTEXTS = st.sampled_from([None, "div", "tbody", "script", "textarea", "template", QualName("svg", "svg")])


def _reachable_count(dom: TreeDom) -> int:
    count = 0
    pending: list[BaseNode] = [dom.root]
    while pending:
        node = pending.pop()
        count += 1
        pending.extend(node.children())

    return count


@given(
    content=_html_inputs,
    fragment_context=_FRAGMENT_CONTEXTS,
    scripting_enabled=st.booleans(),
    exact_errors=st.booleans(),
    split_indices=st.lists(st.integers(min_value=0, max_value=200), max_size=5),
)
def test_fuzz_html_parse_invariants(
    content: str,
    fragment_context: str | QualName | None,
    scripting_enabled: bool,
    exact_errors: bool,
    split_indices: list[int],
) -> None:
    if fragment_context is None:
        opts = HtmlOptions(
            full_document=True,
            scripting_enabled=scripting_enabled,
            exact_errors=exact_errors,
        )
    else:
        opts = HtmlOptions(
            fragment_context=fragment_context,
            scripting_enabled=scripting_enabled,
            exact_errors=exact_errors,
        )

    dom = parse(content, opts)
    assert dom.live_count() == _reachable_count(dom)

    serialized = dom.serialize()
    assert serialized == dom.serialize_bytes().decode("utf-8")

    # Round-tripping the serialized markup must not crash or emit invalid UTF-8.
    roundtrip = parse(serialized, opts)
    assert roundtrip.serialize() == roundtrip.serialize_bytes().decode("utf-8")

    # text() matches separator.join(strings()).
    for sep, strip, include_comments in (("", False, False), ("|", True, True)):
        assert dom.root.text(separator=sep, strip=strip, include_comments=include_comments) == sep.join(
            dom.root.strings(strip=strip, include_comments=include_comments)
        )

    # Streaming Parser produces identical output to parse().
    cuts = sorted({i for i in split_indices if 0 < i < len(content)})
    parser = Parser(opts)
    prev = 0
    for cut in cuts:
        parser.process(content[prev:cut])
        prev = cut

    parser.process(content[prev:])
    streamed = parser.finish().into_dom()
    assert streamed.serialize() == serialized


@given(
    raw=st.binary(max_size=128),
    split_indices=st.lists(st.integers(min_value=0, max_value=128), max_size=6),
    is_xml=st.booleans(),
)
def test_fuzz_bytes_utf8_streaming(raw: bytes, split_indices: list[int], is_xml: bool) -> None:
    opts = XmlOptions(exact_errors=True) if is_xml else HtmlOptions(full_document=False, exact_errors=True)
    expected = parse(raw, opts).serialize()

    cuts = sorted({i for i in split_indices if 0 < i < len(raw)})
    parser = Parser(opts)
    prev = 0
    for cut in cuts:
        parser.process(raw[prev:cut])
        prev = cut
    parser.process(raw[prev:])
    streamed = parser.finish().into_dom()

    assert streamed.live_count() == _reachable_count(streamed)
    assert streamed.serialize() == expected


@given(content=_html_inputs, exact_errors=st.booleans())
def test_fuzz_xml_parse_invariants(content: str, exact_errors: bool) -> None:
    opts = XmlOptions(exact_errors=exact_errors)
    dom = parse(content, opts)
    assert dom.live_count() == _reachable_count(dom)
    assert dom.serialize() == dom.serialize_bytes().decode("utf-8")


@given(expr=st.text(max_size=60))
def test_fuzz_selectors(expr: str) -> None:
    dom = parse("<div id='a' class='b c'><p><span>hi</span></p></div>", HtmlOptions(full_document=False))
    try:
        results = list(dom.select(expr))
    except ValueError:
        return

    assert all(isinstance(el, Element) for el in results)
