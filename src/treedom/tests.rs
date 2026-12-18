//! Unit tests for `treedom` DOM types, namespaces, serialization, and HTML parsing.

mod node {
    use crate::treedom::AtomicTendril;
    use crate::treedom::ElementAttrs;
    use crate::treedom::into_atomic_tendril;

    fn attr(
        ns: html5ever::Namespace,
        local: &str,
        value: &str,
    ) -> (html5ever::QualName, AtomicTendril) {
        (
            html5ever::QualName::new(None, ns, html5ever::LocalName::from(local)),
            AtomicTendril::from(value),
        )
    }

    #[test]
    fn into_atomic_tendril_handles_inline_owned_and_shared_slices() {
        let inline = html5ever::tendril::StrTendril::from_slice("abc");
        assert_eq!(&*into_atomic_tendril(inline), "abc");

        let long = html5ever::tendril::StrTendril::from_slice("hello world from tendril buffer");
        let shared = long.subtendril(6, 17);
        assert_eq!(&*into_atomic_tendril(shared), "world from tendri");
        assert_eq!(&*into_atomic_tendril(long), "hello world from tendril buffer");
    }

    #[test]
    fn element_attrs_get_and_iter_preserve_order() {
        let empty = ElementAttrs::new(std::iter::empty());
        assert_eq!(empty.iter().count(), 0);
        assert!(
            empty
                .get(&html5ever::QualName::new(
                    None,
                    html5ever::ns!(),
                    html5ever::local_name!("id")
                ))
                .is_none()
        );

        let attrs = ElementAttrs::new([
            attr(html5ever::ns!(), "data-a", "1"),
            attr(html5ever::ns!(), "data-b", "2"),
            attr(html5ever::ns!(xml), "lang", "en"),
            attr(html5ever::ns!(), "data-a", "duplicate"),
            attr(html5ever::ns!(), "data-c", "4"),
        ]);

        assert_eq!(
            attrs.get(&html5ever::QualName::new(
                None,
                html5ever::ns!(),
                html5ever::LocalName::from("data-a"),
            )),
            Some("1")
        );
        assert_eq!(
            attrs.get(&html5ever::QualName::new(
                None,
                html5ever::ns!(xml),
                html5ever::local_name!("lang"),
            )),
            Some("en")
        );
        assert!(
            attrs
                .get(&html5ever::QualName::new(
                    None,
                    html5ever::ns!(),
                    html5ever::local_name!("lang"),
                ))
                .is_none()
        );

        let collected: Vec<(&str, &str)> = attrs.iter().map(|(k, v)| (&*k.local, &**v)).collect();
        assert_eq!(
            collected,
            vec![
                ("data-a", "1"),
                ("data-b", "2"),
                ("lang", "en"),
                ("data-a", "duplicate"),
                ("data-c", "4")
            ]
        );
    }

    #[test]
    fn element_attrs_extend_if_missing_skips_duplicates_and_invalidates_caches() {
        let mut attrs = ElementAttrs::new([attr(html5ever::ns!(), "data-x", "1")]);
        assert_eq!(attrs.get_id(), None);
        assert!(attrs.get_classes().is_empty());

        // Adding only an existing key keeps `id`/`class` caches valid.
        attrs.extend_if_missing([attr(html5ever::ns!(), "data-x", "ignored")]);
        assert_eq!(
            attrs.get(&html5ever::QualName::new(
                None,
                html5ever::ns!(),
                html5ever::LocalName::from("data-x")
            )),
            Some("1")
        );
        assert_eq!(attrs.get_id(), None);

        // Adding new attributes (including duplicates within the batch) invalidates caches.
        attrs.extend_if_missing([
            attr(html5ever::ns!(), "id", "first"),
            attr(html5ever::ns!(), "id", "second"),
            attr(html5ever::ns!(), "class", "a b"),
        ]);

        assert_eq!(attrs.get_id(), Some("first"));
        let classes: Vec<&str> = attrs.get_classes().iter().map(|c| &**c).collect();
        assert_eq!(classes, vec!["a", "b"]);
    }

    #[test]
    fn element_attrs_get_id_prefers_unnamespaced_over_xml_id() {
        let xml_only = ElementAttrs::new([attr(html5ever::ns!(xml), "id", "xml-only")]);
        assert_eq!(xml_only.get_id(), Some("xml-only"));

        let both = ElementAttrs::new([
            attr(html5ever::ns!(xml), "id", "xml-first"),
            attr(html5ever::ns!(), "id", "html-id"),
        ]);
        assert_eq!(both.get_id(), Some("html-id"));
        assert_eq!(both.get_id(), Some("html-id"));

        let other_ns = ElementAttrs::new([attr(html5ever::ns!(svg), "id", "ignored")]);
        assert_eq!(other_ns.get_id(), None);
    }

    #[test]
    fn element_attrs_get_classes_splits_ascii_whitespace_and_ignores_namespaced() {
        let attrs = ElementAttrs::new([
            attr(html5ever::ns!(), "class", "  alpha\tbeta\n"),
            attr(html5ever::ns!(svg), "class", "ignored"),
            attr(html5ever::ns!(), "class", "gamma   delta"),
        ]);

        let classes: Vec<&str> = attrs.get_classes().iter().map(|c| &**c).collect();
        assert_eq!(classes, vec!["alpha", "beta", "gamma", "delta"]);

        let no_classes = ElementAttrs::new([attr(html5ever::ns!(), "id", "x")]);
        assert!(no_classes.get_classes().is_empty());
    }

    #[test]
    fn element_attrs_replace_invalidates_caches() {
        let mut attrs = ElementAttrs::new([
            attr(html5ever::ns!(), "id", "old-id"),
            attr(html5ever::ns!(), "class", "old-a old-b"),
        ]);

        assert_eq!(attrs.get_id(), Some("old-id"));
        assert_eq!(attrs.get_classes().len(), 2);

        attrs.replace([
            attr(html5ever::ns!(xml), "id", "new-xml-id"),
            attr(html5ever::ns!(), "class", "single"),
        ]);

        assert_eq!(attrs.get_id(), Some("new-xml-id"));
        let classes: Vec<&str> = attrs.get_classes().iter().map(|c| &**c).collect();
        assert_eq!(classes, vec!["single"]);

        attrs.replace(std::iter::empty());
        assert_eq!(attrs.get_id(), None);
        assert!(attrs.get_classes().is_empty());
    }

    #[test]
    fn element_attrs_partial_eq_ignores_caches() {
        let cached = ElementAttrs::new([
            attr(html5ever::ns!(), "id", "main"),
            attr(html5ever::ns!(), "class", "btn primary"),
        ]);
        let uncached = cached.clone();

        assert_eq!(cached.get_id(), Some("main"));
        assert_eq!(cached.get_classes().len(), 2);
        assert_eq!(cached, uncached);

        let different = ElementAttrs::new([attr(html5ever::ns!(), "id", "other")]);
        assert_ne!(cached, different);
    }
}

mod namespaces {
    use crate::treedom::NamespaceMap;

    #[test]
    fn default_map_is_empty() {
        let map = NamespaceMap::default();
        let prefix = html5ever::Prefix::from("svg");

        assert!(map.is_empty());
        assert!(!map.contains(&prefix));
        assert!(map.get(&prefix).is_none());
    }

    #[test]
    fn insert_and_remove_refcounted_binding() {
        let mut map = NamespaceMap::default();
        let prefix = html5ever::Prefix::from("svg");
        let ns = html5ever::ns!(svg);

        map.insert(&prefix, &ns);
        map.insert(&prefix, &ns);

        assert!(!map.is_empty());
        assert!(map.contains(&prefix));

        map.remove_binding(&prefix, &ns);
        assert!(map.contains(&prefix));
        assert_eq!(map.get(&prefix).unwrap().collect::<Vec<_>>(), vec![&ns]);

        map.remove_binding(&prefix, &ns);
        assert!(!map.contains(&prefix));
        assert!(map.get(&prefix).is_none());
        assert!(map.is_empty());
    }

    #[test]
    fn multiple_namespaces_per_prefix_preserve_insertion_order() {
        let mut map = NamespaceMap::default();
        let prefix = html5ever::Prefix::from("ns");
        let ns1 = html5ever::ns!(svg);
        let ns2 = html5ever::ns!(mathml);

        map.insert(&prefix, &ns1);
        map.insert(&prefix, &ns2);
        map.insert(&prefix, &ns1);

        assert_eq!(map.get(&prefix).unwrap().collect::<Vec<_>>(), vec![&ns1, &ns2]);

        // Decrementing `ns1` from 2 -> 1 keeps both in insertion order.
        map.remove_binding(&prefix, &ns1);
        assert_eq!(map.get(&prefix).unwrap().collect::<Vec<_>>(), vec![&ns1, &ns2]);

        // Removing `ns1` completely promotes `ns2` to first position.
        map.remove_binding(&prefix, &ns1);
        assert_eq!(map.get(&prefix).unwrap().collect::<Vec<_>>(), vec![&ns2]);

        map.remove_binding(&prefix, &ns2);
        assert!(map.is_empty());
    }

    #[test]
    fn remove_missing_prefix_or_namespace_is_noop() {
        let mut map = NamespaceMap::default();
        let prefix = html5ever::Prefix::from("svg");
        let missing_prefix = html5ever::Prefix::from("xlink");
        let svg_ns = html5ever::ns!(svg);
        let html_ns = html5ever::ns!(html);

        map.insert(&prefix, &svg_ns);

        map.remove_binding(&missing_prefix, &svg_ns);
        map.remove_binding(&prefix, &html_ns);

        assert!(map.contains(&prefix));
        assert_eq!(map.get(&prefix).unwrap().collect::<Vec<_>>(), vec![&svg_ns]);
    }
}

mod serializer {
    use crate::treedom::Comment;
    use crate::treedom::Doctype;
    use crate::treedom::Document;
    use crate::treedom::DocumentKind;
    use crate::treedom::Element;
    use crate::treedom::ElementAttrs;
    use crate::treedom::NamespaceMap;
    use crate::treedom::ProcessingInstruction;
    use crate::treedom::Serializer;
    use crate::treedom::Text;
    use crate::treedom::TreeDom;

    fn make_dom() -> TreeDom {
        TreeDom::new(
            Document,
            NamespaceMap::default(),
            None,
            DocumentKind::Html,
            html5ever::interface::QuirksMode::NoQuirks,
        )
    }

    fn make_element(tag: &str, attrs: Vec<(&str, &str)>) -> Element {
        Element {
            name: html5ever::QualName::new(
                None,
                html5ever::ns!(html),
                html5ever::LocalName::from(tag),
            ),
            attrs: ElementAttrs::new(attrs.into_iter().map(|(k, v)| {
                (
                    html5ever::QualName::new(None, html5ever::ns!(), html5ever::LocalName::from(k)),
                    v.into(),
                )
            })),
            template: false,
            mathml_annotation_xml_integration_point: false,
        }
    }

    fn serialize_node(
        dom: &TreeDom,
        node_id: indextree::NodeId,
        indent: u16,
        traversal_scope: html5ever::serialize::TraversalScope,
    ) -> String {
        let mut buf = Vec::new();
        html5ever::serialize::serialize(
            &mut buf,
            &Serializer::new(dom, node_id, indent),
            html5ever::serialize::SerializeOpts { traversal_scope, ..Default::default() },
        )
        .unwrap();
        String::from_utf8(buf).unwrap()
    }

    #[test]
    fn serialize_compact_preserves_text_whitespace_and_nodes() {
        let mut dom = make_dom();
        let div = dom.arena.new_node(make_element("div", vec![("id", "box")]).into());
        let text = dom.arena.new_node(Text("  hello world  ".into()).into());
        let comment = dom.arena.new_node(Comment("note".into()).into());
        let pi = dom.arena.new_node(
            ProcessingInstruction { target: "target".into(), data: "data".into() }.into(),
        );

        dom.root.append(div, &mut dom.arena);
        div.append(text, &mut dom.arena);
        div.append(comment, &mut dom.arena);
        div.append(pi, &mut dom.arena);

        let out =
            serialize_node(&dom, dom.root, 0, html5ever::serialize::TraversalScope::IncludeNode);
        assert_eq!(out, r#"<div id="box">  hello world  <!--note--><?target data></div>"#);
    }

    #[test]
    fn serialize_pretty_indents_nested_and_keeps_empty_elements_inline() {
        let mut dom = make_dom();
        let outer = dom.arena.new_node(make_element("div", vec![]).into());
        let inner_empty = dom.arena.new_node(make_element("div", vec![]).into());
        let ws_only = dom.arena.new_node(Text("   \n\t  ".into()).into());
        let p = dom.arena.new_node(make_element("p", vec![]).into());
        let text = dom.arena.new_node(Text("hi  \n ".into()).into());
        let section = dom.arena.new_node(make_element("section", vec![]).into());
        let span = dom.arena.new_node(make_element("span", vec![]).into());

        dom.root.append(outer, &mut dom.arena);
        outer.append(inner_empty, &mut dom.arena);
        outer.append(ws_only, &mut dom.arena);
        outer.append(p, &mut dom.arena);
        p.append(text, &mut dom.arena);
        outer.append(section, &mut dom.arena);
        section.append(span, &mut dom.arena);

        let out = serialize_node(&dom, outer, 2, html5ever::serialize::TraversalScope::IncludeNode);
        assert_eq!(
            out,
            "<div>\n  <div></div>\n  <p>hi</p>\n  <section>\n    <span></span>\n  </section>\n</div>"
        );
    }

    #[test]
    fn serialize_doctype_variants_and_escaping() {
        let cases = [
            (
                Doctype { name: "html".into(), public_id: "".into(), system_id: "".into() },
                0,
                "<!DOCTYPE html>",
            ),
            (
                Doctype {
                    name: "html".into(),
                    public_id: "-//W3C//DTD HTML 4.01//EN".into(),
                    system_id: "".into(),
                },
                0,
                "<!DOCTYPE html PUBLIC \"-//W3C//DTD HTML 4.01//EN\">",
            ),
            (
                Doctype {
                    name: "html".into(),
                    public_id: "-//W3C//DTD HTML 4.01//EN".into(),
                    system_id: "http://example.com/strict.dtd".into(),
                },
                0,
                "<!DOCTYPE html PUBLIC \"-//W3C//DTD HTML 4.01//EN\" \"http://example.com/strict.dtd\">",
            ),
            (
                Doctype {
                    name: "a&b\"<c>".into(),
                    public_id: "".into(),
                    system_id: "sys&\"<>".into(),
                },
                2,
                "<!DOCTYPE a&amp;b&quot;&lt;c&gt; SYSTEM \"sys&amp;&quot;&lt;&gt;\">\n",
            ),
        ];

        for (doctype, indent, expected) in cases {
            let mut dom = make_dom();
            let dt_id = dom.arena.new_node(doctype.into());
            dom.root.append(dt_id, &mut dom.arena);

            let out = serialize_node(
                &dom,
                dom.root,
                indent,
                html5ever::serialize::TraversalScope::IncludeNode,
            );
            assert_eq!(out, expected);
        }
    }

    #[test]
    fn serialize_children_only_scope_omits_outer_element() {
        let mut dom = make_dom();
        let div = dom.arena.new_node(make_element("div", vec![]).into());
        let span = dom.arena.new_node(make_element("span", vec![]).into());
        let text = dom.arena.new_node(Text("ok".into()).into());

        dom.root.append(div, &mut dom.arena);
        div.append(span, &mut dom.arena);
        span.append(text, &mut dom.arena);

        let children_out =
            serialize_node(&dom, div, 0, html5ever::serialize::TraversalScope::ChildrenOnly(None));

        assert_eq!(children_out, "<span>ok</span>");

        let leaf_children_out =
            serialize_node(&dom, text, 0, html5ever::serialize::TraversalScope::ChildrenOnly(None));

        assert_eq!(leaf_children_out, "");
    }

    #[test]
    fn serialize_skips_removed_node() {
        let mut dom = make_dom();
        let span = dom.arena.new_node(make_element("span", vec![]).into());
        span.remove(&mut dom.arena);

        let out = serialize_node(&dom, span, 0, html5ever::serialize::TraversalScope::IncludeNode);
        assert_eq!(out, "");
    }
}

mod htmlparser {
    use html5ever::interface::ElemName;
    use html5ever::interface::TreeSink;
    use html5ever::tendril::TendrilSink;

    use crate::treedom::Comment;
    use crate::treedom::Document;
    use crate::treedom::DocumentKind;
    use crate::treedom::HtmlParser;
    use crate::treedom::NodeData;
    use crate::treedom::ProcessingInstruction;
    use crate::treedom::Serializer;
    use crate::treedom::Text;
    use crate::treedom::TreeDom;

    const FULL_HTML: &str = r#"<!DOCTYPE html><html lang="en"><head><title>Document</title></head><body><template>TEST</template></body></html>"#;

    fn serialize_dom(dom: &TreeDom) -> String {
        let mut buf = Vec::new();
        html5ever::serialize::serialize(
            &mut buf,
            &Serializer::new(dom, dom.root, 0),
            Default::default(),
        )
        .unwrap();
        String::from_utf8(buf).unwrap()
    }

    #[test]
    fn parse_full_document_structure_and_metadata() {
        let parser =
            HtmlParser::parse_document(32, Default::default(), Default::default()).one(FULL_HTML);

        assert!(parser.errors().is_empty());
        assert_eq!(parser.lineno(), 1);

        let dom = parser.into_dom();
        assert_eq!(dom.document_kind, DocumentKind::Html);
        assert_eq!(dom.quirks_mode, html5ever::interface::QuirksMode::NoQuirks);
        assert!(dom.fragment_context.is_none());
        assert_eq!(dom.get(dom.root), Some(&NodeData::Document(Document)));
        assert_eq!(
            dom.namespaces().get(&html5ever::Prefix::from("")).unwrap().collect::<Vec<_>>(),
            vec![&html5ever::ns!(html)]
        );

        let root_children: Vec<_> = dom.root.children(&dom.arena).collect();
        assert_eq!(root_children.len(), 2);
        assert!(dom.get(root_children[0]).unwrap().is_doctype());

        let html = root_children[1];
        assert_eq!(&*dom.get(html).unwrap().try_as_element_ref().unwrap().name.local, "html");

        let html_children: Vec<_> = html.children(&dom.arena).collect();
        assert_eq!(html_children.len(), 2);
        assert_eq!(
            &*dom.get(html_children[0]).unwrap().try_as_element_ref().unwrap().name.local,
            "head"
        );
        assert_eq!(
            &*dom.get(html_children[1]).unwrap().try_as_element_ref().unwrap().name.local,
            "body"
        );

        let template_id = html_children[1].first_child(&dom.arena).unwrap();
        let template_el = dom.get(template_id).unwrap().try_as_element_ref().unwrap();
        assert!(template_el.template);
        assert_eq!(&*template_el.name.local, "template");
        let template_text = template_id.first_child(&dom.arena).unwrap();
        assert_eq!(dom.get(template_text), Some(&NodeData::Text(Text("TEST".into()))));
    }

    #[test]
    fn serializer_round_trips_parsed_html() {
        let dom = HtmlParser::parse_document(0, Default::default(), Default::default())
            .one(FULL_HTML)
            .into_dom();

        assert_eq!(serialize_dom(&dom), FULL_HTML);

        let whitespace_html = "<!DOCTYPE html><html><head>\n</head>\n<body><p><b>a</b> <i>b</i></p>\n<pre>  x\n\n</pre>\n</body></html>";
        let ws_dom = HtmlParser::parse_document(0, Default::default(), Default::default())
            .one(whitespace_html)
            .into_dom();

        assert_eq!(serialize_dom(&ws_dom), whitespace_html);
    }

    #[test]
    fn parse_errors_quirks_mode_and_lineno_are_tracked() {
        let no_doctype = HtmlParser::parse_document(
            8,
            html5ever::tokenizer::TokenizerOpts { exact_errors: true, ..Default::default() },
            Default::default(),
        )
        .one("<div>\n<span>\n</div>\n<!-- note -->");

        assert_eq!(no_doctype.lineno(), 4);
        assert!(!no_doctype.errors().is_empty());

        let dom = no_doctype.into_dom();
        assert_eq!(dom.quirks_mode, html5ever::interface::QuirksMode::Quirks);

        let html = dom.root.first_child(&dom.arena).unwrap();
        let body = html.last_child(&dom.arena).unwrap();
        let comment = body.last_child(&dom.arena).unwrap();
        assert_eq!(dom.get(comment), Some(&NodeData::Comment(Comment(" note ".into()))));

        let limited = HtmlParser::parse_document(8, Default::default(), Default::default())
            .one("<!DOCTYPE HTML PUBLIC \"-//W3C//DTD HTML 4.01 Transitional//EN\" \"http://www.w3.org/TR/html4/loose.dtd\"><html></html>")
            .into_dom();

        assert_eq!(limited.quirks_mode, html5ever::interface::QuirksMode::LimitedQuirks);
    }

    #[test]
    fn add_attrs_if_missing_merges_only_new_attributes() {
        let dom = HtmlParser::parse_document(16, Default::default(), Default::default())
            .one("<body a=1><body a=2 b=3><body b=4 c=5>")
            .into_dom();

        let html = dom.root.last_child(&dom.arena).unwrap();
        let body = html.last_child(&dom.arena).unwrap();
        let attrs: Vec<(&str, &str)> = dom
            .get(body)
            .unwrap()
            .try_as_element_ref()
            .unwrap()
            .attrs
            .iter()
            .map(|(k, v)| (&*k.local, &**v))
            .collect();

        assert_eq!(attrs, vec![("a", "1"), ("b", "3"), ("c", "5")]);
    }

    #[test]
    fn parse_fragment_reparents_children_and_frees_wrapper_nodes() {
        let tbody =
            html5ever::QualName::new(None, html5ever::ns!(html), html5ever::local_name!("tbody"));

        let dom =
            HtmlParser::parse_fragment(16, tbody.clone(), Default::default(), Default::default())
                .one("<tr><td>x</td></tr>")
                .into_dom();

        assert_eq!(dom.fragment_context, Some(tbody));

        let children: Vec<_> = dom.root.children(&dom.arena).collect();
        assert_eq!(children.len(), 1);

        let tr = children[0];
        assert_eq!(&*dom.get(tr).unwrap().try_as_element_ref().unwrap().name.local, "tr");

        let td = tr.first_child(&dom.arena).unwrap();

        assert_eq!(&*dom.get(td).unwrap().try_as_element_ref().unwrap().name.local, "td");
        // Only Document + tr + td + "x" remain live (`<html>` and `tbody` context were freed).
        assert_eq!(dom.arena.live_count(), 4);

        let svg =
            html5ever::QualName::new(None, html5ever::ns!(svg), html5ever::local_name!("svg"));

        let svg_dom =
            HtmlParser::parse_fragment(8, svg.clone(), Default::default(), Default::default())
                .one("<path/>")
                .into_dom();

        let path = svg_dom.root.first_child(&svg_dom.arena).unwrap();
        let name = &svg_dom.get(path).unwrap().try_as_element_ref().unwrap().name;
        assert_eq!(name.ns, html5ever::ns!(svg));
        assert_eq!(&*name.local, "path");
        assert_eq!(svg_dom.arena.live_count(), 2);

        // `<template>` fragment context invokes `TreeSink::elem_name` and `template_modes`.
        let template = html5ever::QualName::new(
            None,
            html5ever::ns!(html),
            html5ever::local_name!("template"),
        );
        let tmpl_dom =
            HtmlParser::parse_fragment(8, template, Default::default(), Default::default())
                .one("<td>cell</td>")
                .into_dom();

        let td = tmpl_dom.root.first_child(&tmpl_dom.arena).unwrap();
        assert_eq!(&*tmpl_dom.get(td).unwrap().try_as_element_ref().unwrap().name.local, "td");
    }

    #[test]
    fn streaming_text_chunks_merge_in_append_and_foster_parenting() {
        let mut parser = HtmlParser::parse_document(16, Default::default(), Default::default());
        parser.process("<div>hel".into());
        parser.process("lo ".into());
        parser.process("world</div>".into());
        let dom = parser.finish().into_dom();

        let body = dom.root.last_child(&dom.arena).unwrap().last_child(&dom.arena).unwrap();
        let div = body.first_child(&dom.arena).unwrap();
        let div_children: Vec<_> = div.children(&dom.arena).collect();
        assert_eq!(div_children.len(), 1);
        assert_eq!(dom.get(div_children[0]), Some(&NodeData::Text(Text("hello world".into()))));

        // Foster parenting inside `<table>` hits `append_based_on_parent_node` + `append_before_sibling`.
        let first_foster = HtmlParser::parse_document(16, Default::default(), Default::default())
            .one("<table>first<tr><td>a</td></tr></table>")
            .into_dom();

        let first_body = first_foster
            .root
            .last_child(&first_foster.arena)
            .unwrap()
            .last_child(&first_foster.arena)
            .unwrap();

        let first_children: Vec<_> = first_body.children(&first_foster.arena).collect();
        assert_eq!(
            first_foster.get(first_children[0]),
            Some(&NodeData::Text(Text("first".into())))
        );
        assert_eq!(
            &*first_foster.get(first_children[1]).unwrap().try_as_element_ref().unwrap().name.local,
            "table"
        );

        let mut foster = HtmlParser::parse_document(16, Default::default(), Default::default());
        foster.process("<body><!--c--><table>foo".into());
        foster.process("bar<tr><td>baz</td></tr></table>".into());
        let foster_dom = foster.finish().into_dom();

        let body = foster_dom
            .root
            .last_child(&foster_dom.arena)
            .unwrap()
            .last_child(&foster_dom.arena)
            .unwrap();

        let children: Vec<_> = body.children(&foster_dom.arena).collect();
        assert_eq!(foster_dom.get(children[0]), Some(&NodeData::Comment(Comment("c".into()))));
        assert_eq!(foster_dom.get(children[1]), Some(&NodeData::Text(Text("foobar".into()))));
        assert_eq!(
            &*foster_dom.get(children[2]).unwrap().try_as_element_ref().unwrap().name.local,
            "table"
        );
    }

    #[test]
    fn adoption_agency_triggers_remove_from_parent_and_reparent_children() {
        let dom = HtmlParser::parse_document(32, Default::default(), Default::default())
            .one("<p><b>1<i>2</b>3</i></p>")
            .into_dom();

        let out = serialize_dom(&dom);
        assert_eq!(out, "<html><head></head><body><p><b>1<i>2</i></b><i>3</i></p></body></html>");
    }

    #[test]
    fn mathml_annotation_xml_integration_point_respects_encoding() {
        let html_enc = HtmlParser::parse_document(16, Default::default(), Default::default())
            .one(r#"<math><annotation-xml encoding="text/html"><div>foo</div></annotation-xml></math>"#)
            .into_dom();

        let body =
            html_enc.root.last_child(&html_enc.arena).unwrap().last_child(&html_enc.arena).unwrap();
        let math = body.first_child(&html_enc.arena).unwrap();
        let annotation = math.first_child(&html_enc.arena).unwrap();

        assert!(
            html_enc
                .get(annotation)
                .unwrap()
                .try_as_element_ref()
                .unwrap()
                .mathml_annotation_xml_integration_point
        );

        let div = annotation.first_child(&html_enc.arena).unwrap();
        assert_eq!(
            html_enc.get(div).unwrap().try_as_element_ref().unwrap().name.ns,
            html5ever::ns!(html)
        );
        assert_eq!(&*html_enc.get(div).unwrap().try_as_element_ref().unwrap().name.local, "div");

        let plain_enc = HtmlParser::parse_document(16, Default::default(), Default::default())
            .one(
                r#"<math><annotation-xml encoding="text/plain"><mi>x</mi></annotation-xml></math>"#,
            )
            .into_dom();

        let body = plain_enc
            .root
            .last_child(&plain_enc.arena)
            .unwrap()
            .last_child(&plain_enc.arena)
            .unwrap();

        let annotation =
            body.first_child(&plain_enc.arena).unwrap().first_child(&plain_enc.arena).unwrap();

        assert!(
            !plain_enc
                .get(annotation)
                .unwrap()
                .try_as_element_ref()
                .unwrap()
                .mathml_annotation_xml_integration_point
        );

        let mi = annotation.first_child(&plain_enc.arena).unwrap();
        assert_eq!(
            plain_enc.get(mi).unwrap().try_as_element_ref().unwrap().name.ns,
            html5ever::ns!(mathml)
        );
    }

    #[test]
    fn select_clones_first_or_selected_option_into_selectedcontent() {
        // First option is cloned when none has `selected`; subsequent unselected options do not replace it.
        let dom = HtmlParser::parse_document(32, Default::default(), Default::default())
            .one("<select><div><span></span></div><button><selectedcontent></selectedcontent></button><option>First</option><option>Second</option></select>")
            .into_dom();

        let body = dom.root.last_child(&dom.arena).unwrap().last_child(&dom.arena).unwrap();
        let select = body.first_child(&dom.arena).unwrap();
        let button = select.first_child(&dom.arena).unwrap().next_sibling(&dom.arena).unwrap();
        let selectedcontent = button.first_child(&dom.arena).unwrap();
        let cloned = selectedcontent.first_child(&dom.arena).unwrap();
        assert_eq!(dom.get(cloned), Some(&NodeData::Text(Text("First".into()))));
        assert_eq!(selectedcontent.children(&dom.arena).count(), 1);

        // An explicit `selected` option replaces the previously cloned content, including nested elements.
        let selected_dom = HtmlParser::parse_document(32, Default::default(), Default::default())
            .one("<select><button><selectedcontent></selectedcontent></button><option>First</option><option selected><b>Chosen</b></option></select>")
            .into_dom();

        let body = selected_dom
            .root
            .last_child(&selected_dom.arena)
            .unwrap()
            .last_child(&selected_dom.arena)
            .unwrap();

        let selectedcontent = body
            .first_child(&selected_dom.arena)
            .unwrap()
            .first_child(&selected_dom.arena)
            .unwrap()
            .first_child(&selected_dom.arena)
            .unwrap();

        assert_eq!(selectedcontent.children(&selected_dom.arena).count(), 1);

        let b = selectedcontent.first_child(&selected_dom.arena).unwrap();
        assert_eq!(&*selected_dom.get(b).unwrap().try_as_element_ref().unwrap().name.local, "b");
        assert_eq!(
            selected_dom.get(b.first_child(&selected_dom.arena).unwrap()),
            Some(&NodeData::Text(Text("Chosen".into())))
        );

        // `<option>` without `<selectedcontent>` or outside `<select>` is a safe no-op.
        let noop_dom = HtmlParser::parse_document(16, Default::default(), Default::default())
            .one("<select><option>Plain</option></select><option>Orphan</option>")
            .into_dom();

        assert!(serialize_dom(&noop_dom).contains("<option>Plain</option>"));
    }

    #[test]
    fn direct_treesink_primitives_cover_remaining_branches() {
        let wrapper = HtmlParser::parse_document(8, Default::default(), Default::default());
        let sink = &wrapper.tokenizer.sink.sink;
        let doc = sink.get_document();
        assert!(sink.same_node(&doc, &doc));

        let prefixed = sink.create_element(
            html5ever::QualName::new(
                Some(html5ever::Prefix::from("svg")),
                html5ever::ns!(svg),
                html5ever::local_name!("svg"),
            ),
            vec![],
            Default::default(),
        );
        assert_eq!(sink.elem_name(&prefixed).local_name(), &html5ever::local_name!("svg"));

        let pi = sink.create_pi("target".into(), "payload".into());
        let detached = sink.create_element(
            html5ever::QualName::new(None, html5ever::ns!(html), html5ever::local_name!("div")),
            vec![],
            Default::default(),
        );
        let orphan_text = sink.create_comment("c".into());

        // `append_based_on_parent_node` with detached `element` appends to `prev_element`.
        sink.append_based_on_parent_node(
            &detached,
            &prefixed,
            html5ever::interface::NodeOrText::AppendNode(pi),
        );
        sink.append_based_on_parent_node(
            &detached,
            &prefixed,
            html5ever::interface::NodeOrText::AppendText("tail".into()),
        );
        sink.append(&doc, html5ever::interface::NodeOrText::AppendNode(prefixed));
        sink.append(&prefixed, html5ever::interface::NodeOrText::AppendNode(orphan_text));

        // `append_before_sibling` inserting a node and text before a non-text node.
        let child_div = sink.create_element(
            html5ever::QualName::new(None, html5ever::ns!(html), html5ever::local_name!("span")),
            vec![],
            Default::default(),
        );
        sink.append_before_sibling(
            &orphan_text,
            html5ever::interface::NodeOrText::AppendNode(child_div),
        );
        sink.append_before_sibling(
            &orphan_text,
            html5ever::interface::NodeOrText::AppendText("mid".into()),
        );

        // `get_template_contents` on a template element returns its own handle.
        let mut tmpl_flags = html5ever::interface::ElementFlags::default();
        tmpl_flags.template = true;
        let tmpl = sink.create_element(
            html5ever::QualName::new(
                None,
                html5ever::ns!(html),
                html5ever::local_name!("template"),
            ),
            vec![],
            tmpl_flags,
        );
        assert!(sink.same_node(&sink.get_template_contents(&tmpl), &tmpl));

        // `remove_from_parent` and `reparent_children`.
        sink.remove_from_parent(&pi);
        sink.reparent_children(&prefixed, &tmpl);
        sink.append(&doc, html5ever::interface::NodeOrText::AppendNode(tmpl));

        // `maybe_clone_an_option_into_selectedcontent` on a non-element node is a no-op.
        sink.maybe_clone_an_option_into_selectedcontent(&orphan_text);

        let dom = wrapper.finish().into_dom();
        assert_eq!(
            dom.namespaces().get(&html5ever::Prefix::from("svg")).unwrap().collect::<Vec<_>>(),
            vec![&html5ever::ns!(svg)]
        );
        assert_eq!(
            dom.get(pi),
            Some(&NodeData::ProcessingInstruction(ProcessingInstruction {
                target: "target".into(),
                data: "payload".into(),
            }))
        );
        let tmpl_children: Vec<_> = tmpl.children(&dom.arena).collect();
        assert_eq!(tmpl_children.len(), 4);
        assert_eq!(dom.get(tmpl_children[0]), Some(&NodeData::Text(Text("tail".into()))));
        assert_eq!(
            &*dom.get(tmpl_children[1]).unwrap().try_as_element_ref().unwrap().name.local,
            "span"
        );
        assert_eq!(dom.get(tmpl_children[2]), Some(&NodeData::Text(Text("mid".into()))));
        assert_eq!(dom.get(tmpl_children[3]), Some(&NodeData::Comment(Comment("c".into()))));
    }
}
