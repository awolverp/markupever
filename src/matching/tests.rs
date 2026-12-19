use html5ever::tendril::TendrilSink;

use super::*;
use crate::treedom;

fn assert_send<T: Send>() {}
fn assert_send_sync<T: Send + Sync>() {}

fn parse_html(input: &str) -> treedom::TreeDom {
    treedom::create_html_document_parser(32, Default::default(), Default::default())
        .one(input)
        .into_dom()
}

fn parse_html_fragment(input: &str) -> treedom::TreeDom {
    let context =
        html5ever::QualName::new(None, html5ever::ns!(html), html5ever::local_name!("body"));

    treedom::create_html_fragment_parser(32, context, Default::default(), Default::default())
        .one(input)
        .into_dom()
}

fn parse_xml(input: &str) -> treedom::TreeDom {
    treedom::create_xml_document_parser(32, Default::default()).one(input).into_dom()
}

fn matching_tags(
    dom: &treedom::TreeDom,
    selector: &str,
    scope: Option<OpaqueElement>,
) -> Vec<String> {
    let expr = ExpressionGroup::new(selector, Some(dom.namespaces()), dom.quirks_mode)
        .unwrap_or_else(|e| panic!("failed to parse selector `{selector}`: {e}"));

    let mut caches = SelectorCaches::default();

    dom.root()
        .descendants(dom.arena())
        .skip(1)
        .filter_map(|id| ElementRef::new(dom, id))
        .filter(|el| expr.matches(*el, scope, &mut caches))
        .map(|el| el.element().name.local.to_string())
        .collect()
}

fn matching_ids(dom: &treedom::TreeDom, selector: &str) -> Vec<String> {
    let expr = ExpressionGroup::new(selector, Some(dom.namespaces()), dom.quirks_mode)
        .unwrap_or_else(|e| panic!("failed to parse selector `{selector}`: {e}"));

    let mut caches = SelectorCaches::default();

    dom.root()
        .descendants(dom.arena())
        .skip(1)
        .filter_map(|id| ElementRef::new(dom, id))
        .filter(|el| expr.matches(*el, None, &mut caches))
        .filter_map(|el| el.element().attrs.get_id().map(str::to_owned))
        .collect()
}

#[test]
fn matching_types_satisfy_thread_bounds() {
    assert_send::<treedom::TreeDom>();
    assert_send_sync::<ExpressionGroup>();
    assert_send_sync::<SelectorParseError>();
}

#[test]
fn parses_valid_and_rejects_invalid_selectors() {
    let valid = [
        "#id",
        "div#id",
        "div.cls",
        ".cls",
        ".title div.cls nav.pad",
        "#table .row-1 div",
        "a:has(href)",
        ":root",
        ".title, div.m",
        "a:nth-child(1)",
        "[href]",
        "[type=\"text\"]",
        "div > li",
        "div + li",
        "div ~ li",
        "a.externals[href]",
        "a[href^=\"https\"]",
        "[href*=ht]",
        "[href~=ht]",
        "[href|=ht]",
        "[src$=\".png\"]",
        "a:empty",
        "a:only-child",
        "a:only-of-type",
        ":-webkit-any(div, span)",
        ":-moz-any(div, span)",
        ":-WEBKIT-ANY(div, p)",
        ":-Moz-Any(div, p)",
    ];

    for expr in valid {
        ExpressionGroup::new(expr, None, html5ever::interface::QuirksMode::NoQuirks)
            .unwrap_or_else(|e| panic!("expected `{expr}` to parse, got {e}"));
    }

    let invalid = ["<bad expr>", "a:child-nth(1)", "div..example", "div - li", ":matches(div)"];
    for expr in invalid {
        let err = ExpressionGroup::new(expr, None, html5ever::interface::QuirksMode::NoQuirks)
            .unwrap_err();

        assert!(!err.to_string().is_empty());
    }
}

#[test]
fn combinators_and_sibling_selectors_skip_self() {
    let dom = parse_html_fragment(
        "<section id='s'><div id='d1'><p id='p1'>1</p><span id='sp'>2</span><p id='p2'>3</p></div></section>",
    );

    assert_eq!(matching_ids(&dom, "section > div"), vec!["d1"]);
    assert_eq!(matching_ids(&dom, "section p"), vec!["p1", "p2"]);
    assert_eq!(matching_ids(&dom, "p + span"), vec!["sp"]);
    assert_eq!(matching_ids(&dom, "p ~ p"), vec!["p2"]);
    assert_eq!(matching_ids(&dom, "p:nth-of-type(2)"), vec!["p2"]);
    assert_eq!(matching_ids(&dom, "span:nth-child(2)"), vec!["sp"]);
    assert_eq!(matching_ids(&dom, "div:only-child"), vec!["d1"]);
    assert_eq!(matching_ids(&dom, "span:only-of-type"), vec!["sp"]);

    // Single elements must never match themselves as parent or sibling.
    let single = parse_html_fragment("<div></div>");
    assert!(matching_tags(&single, "div > div", None).is_empty());
    assert!(matching_tags(&single, "div div", None).is_empty());
    assert!(matching_tags(&single, "div + div", None).is_empty());
    assert!(matching_tags(&single, "div ~ div", None).is_empty());
}

#[test]
fn has_attr_in_no_namespace_matches_only_unnamespaced_attributes() {
    let xml = parse_xml(
        r#"<root xmlns:xlink="http://www.w3.org/1999/xlink"><a id="plain" href="1"/><a id="ns" xlink:href="2"/><x id="upper" Foo="1"/><x id="lower" foo="1"/></root>"#,
    );
    assert_eq!(matching_ids(&xml, "[href]"), vec!["plain"]);
    assert_eq!(matching_ids(&xml, "[Foo]"), vec!["upper"]);
    assert_eq!(matching_ids(&xml, "[foo]"), vec!["lower"]);

    let html = parse_html("<a id='h' href='1'></a>");
    assert_eq!(matching_ids(&html, "[HREF]"), vec!["h"]);
}

#[test]
fn is_aliases_match_case_insensitively() {
    let dom = parse_html_fragment("<div><span>a</span><p>b</p><em>c</em></div>");

    assert_eq!(matching_tags(&dom, ":-webkit-any(span, p)", None), vec!["span", "p"]);
    assert_eq!(matching_tags(&dom, ":-MOZ-ANY(p, em)", None), vec!["p", "em"]);
}

#[test]
fn namespace_prefixes_fall_back_and_handle_rebound_uris() {
    // `svg` is not explicitly declared in `NamespaceMap`; fallback must still resolve `svg|path`.
    let html = parse_html("<svg><path d='M0 0'/></svg>");
    assert_eq!(matching_tags(&html, "svg|path", None), vec!["path"]);

    // Rebound prefix `p` resolves to every namespace URI it was bound to.
    let xml = parse_xml(r#"<a xmlns:p="urn:1"><b xmlns:p="urn:2"><p:t/></b><p:u/></a>"#);
    assert_eq!(matching_tags(&xml, "p|t", None), vec!["t"]);
    assert_eq!(matching_tags(&xml, "p|u", None), vec!["u"]);
}

#[test]
fn root_empty_quirks_and_slot_matching() {
    let doc = parse_html("<!DOCTYPE html><html><body><slot></slot><div></div></body></html>");
    assert_eq!(matching_tags(&doc, ":root", None), vec!["html"]);
    assert_eq!(matching_tags(&doc, "div:empty", None), vec!["div"]);

    let slot_id = doc
        .root()
        .descendants(doc.arena())
        .find(|&id| ElementRef::new(&doc, id).is_some_and(|el| &*el.element().name.local == "slot"))
        .unwrap();
    let slot_el = ElementRef::new(&doc, slot_id).unwrap();
    assert!(selectors::Element::is_html_slot_element(&slot_el));

    let xml_slot = parse_xml("<slot/>");
    let xml_slot_id = xml_slot.root().first_child(xml_slot.arena()).unwrap();
    assert!(!selectors::Element::is_html_slot_element(
        &ElementRef::new(&xml_slot, xml_slot_id).unwrap()
    ));

    let quirks_doc = parse_html("<div class='Foo' id='Bar'></div>");
    assert_eq!(matching_tags(&quirks_doc, ".foo#bar", None), vec!["div"]);
}

#[test]
fn has_scope_and_matches_only_as_scope_behave_accurately() {
    let dom = parse_html_fragment(
        "<div class='box' id='outer'><p id='p1'>1</p><div class='box' id='inner'></div></div>",
    );

    let no_scope = ExpressionGroup::new("div.box", None, dom.quirks_mode).unwrap();
    assert!(!no_scope.has_scope());

    for scoped in
        [":scope", ":scope > p", ":is(:scope, span)", "div:has(:scope)", ":nth-child(1 of :scope)"]
    {
        let expr = ExpressionGroup::new(scoped, None, dom.quirks_mode).unwrap();
        assert!(expr.has_scope(), "expected `{scoped}` to report has_scope() == true");
    }

    let outer_id = dom.root().first_child(dom.arena()).unwrap();
    let outer = ElementRef::new(&dom, outer_id).unwrap();
    let scope = create_opaque_element(outer_id);
    let mut caches = SelectorCaches::default();

    assert!(!no_scope.matches_only_as_scope(outer, scope, &mut caches));

    let scope_only = ExpressionGroup::new(":scope", None, dom.quirks_mode).unwrap();
    assert!(scope_only.matches_only_as_scope(outer, scope, &mut caches));

    let scope_box = ExpressionGroup::new(":scope.box", None, dom.quirks_mode).unwrap();
    assert!(scope_box.matches_only_as_scope(outer, scope, &mut caches));

    let scope_has_p = ExpressionGroup::new(":scope:has(p)", None, dom.quirks_mode).unwrap();
    assert!(scope_has_p.matches_only_as_scope(outer, scope, &mut caches));

    let scope_child = ExpressionGroup::new(":scope > p", None, dom.quirks_mode).unwrap();
    assert!(!scope_child.matches_only_as_scope(outer, scope, &mut caches));

    let not_scope = ExpressionGroup::new(":not(:scope)", None, dom.quirks_mode).unwrap();
    assert!(!not_scope.matches_only_as_scope(outer, scope, &mut caches));

    let either = ExpressionGroup::new(":is(:scope, .box)", None, dom.quirks_mode).unwrap();
    assert!(!either.matches_only_as_scope(outer, scope, &mut caches));

    // Even on the document's `<html>` root, `foreign_scope()` must not match `:scope`.
    let full = parse_html("<!DOCTYPE html><html><body></body></html>");
    let html_id = full.root().children(full.arena()).nth(1).unwrap();
    let html = ElementRef::new(&full, html_id).unwrap();
    let mut full_caches = SelectorCaches::default();
    assert!(scope_only.matches_only_as_scope(
        html,
        create_opaque_element(html_id),
        &mut full_caches,
    ));
}

#[test]
fn scope_check_does_not_poison_relative_selector_cache() {
    let dom = parse_html_fragment(
        "<div id='outer'><span></span><div id='inner'><span></span></div></div>",
    );
    let outer_id = dom.root().first_child(dom.arena()).unwrap();
    let outer = ElementRef::new(&dom, outer_id).unwrap();
    let outer_scope = create_opaque_element(outer_id);
    let inner_id = outer_id.last_child(dom.arena()).unwrap();
    let inner = ElementRef::new(&dom, inner_id).unwrap();

    let expr = ExpressionGroup::new("div:has(> span):not(:scope)", None, dom.quirks_mode).unwrap();
    let mut caches = SelectorCaches::default();

    assert!(!expr.matches_only_as_scope(outer, outer_scope, &mut caches));
    assert!(expr.matches(inner, Some(outer_scope), &mut caches));
}
