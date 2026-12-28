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
            vec![("data-a", "1"), ("data-b", "2"), ("lang", "en"), ("data-c", "4")]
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
        assert_eq!(classes, vec!["alpha", "beta"]);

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

    #[test]
    fn element_attrs_len_contains_insert_remove_clear() {
        let mut attrs = ElementAttrs::default();
        assert_eq!(attrs.len(), 0);
        assert!(attrs.is_empty());

        let q_id = html5ever::QualName::new(None, html5ever::ns!(), html5ever::local_name!("id"));
        let q_xml_id_p1 = html5ever::QualName::new(
            Some(html5ever::Prefix::from("xml")),
            html5ever::ns!(xml),
            html5ever::local_name!("id"),
        );
        let q_xml_id_p2 = html5ever::QualName::new(
            Some(html5ever::Prefix::from("x")),
            html5ever::ns!(xml),
            html5ever::local_name!("id"),
        );
        let q_class =
            html5ever::QualName::new(None, html5ever::ns!(), html5ever::local_name!("class"));
        let q_data =
            html5ever::QualName::new(None, html5ever::ns!(), html5ever::LocalName::from("data-x"));

        // Prime negative caches before inserting.
        assert_eq!(attrs.get_id(), None);
        assert!(attrs.get_classes().is_empty());

        assert_eq!(attrs.insert(q_data.clone(), "v".into()), None);
        assert_eq!(attrs.insert(q_xml_id_p1.clone(), "xml-1".into()), None);
        assert_eq!(attrs.insert(q_class.clone(), "a b".into()), None);
        assert_eq!(attrs.len(), 3);
        assert!(attrs.contains(&q_xml_id_p2));
        assert_eq!(attrs.get_id(), Some("xml-1"));
        assert_eq!(attrs.get_classes().iter().map(|c| &**c).collect::<Vec<_>>(), vec!["a", "b"]);

        // Replacing an existing expanded name updates both prefix and value and invalidates class cache.
        assert_eq!(attrs.insert(q_xml_id_p2.clone(), "xml-2".into()).as_deref(), Some("xml-1"));
        assert_eq!(attrs.len(), 3);
        assert_eq!(attrs.get_id(), Some("xml-2"));
        let stored_prefix = attrs
            .iter()
            .find(|(k, _)| k.local == q_xml_id_p2.local && k.ns == q_xml_id_p2.ns)
            .unwrap()
            .0
            .prefix
            .as_deref();
        assert_eq!(stored_prefix, Some("x"));

        assert_eq!(attrs.insert(q_class.clone(), "c".into()).as_deref(), Some("a b"));
        assert_eq!(attrs.get_classes().iter().map(|c| &**c).collect::<Vec<_>>(), vec!["c"]);

        // Inserting unnamespaced `id` overrides `xml:id` in cache.
        assert_eq!(attrs.insert(q_id.clone(), "html-id".into()), None);
        assert_eq!(attrs.get_id(), Some("html-id"));

        // Removing an attribute before `id` shifts indices; cache must invalidate cleanly.
        assert_eq!(attrs.remove(&q_data).as_deref(), Some("v"));
        assert_eq!(attrs.get_id(), Some("html-id"));
        assert_eq!(attrs.remove(&q_data), None);

        // Removing unnamespaced `id` falls back to `xml:id`.
        assert_eq!(attrs.remove(&q_id).as_deref(), Some("html-id"));
        assert_eq!(attrs.get_id(), Some("xml-2"));

        // Removing `class` clears the class cache.
        assert_eq!(attrs.remove(&q_class).as_deref(), Some("c"));
        assert!(attrs.get_classes().is_empty());

        // `clear()` empties storage and invalidates caches.
        attrs.clear();
        assert_eq!(attrs.len(), 0);
        assert!(attrs.is_empty());
        assert!(!attrs.contains(&q_xml_id_p1));
        assert_eq!(attrs.get_id(), None);
        assert!(attrs.get_classes().is_empty());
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
    use crate::treedom::QuirksMode;
    use crate::treedom::Serializer;
    use crate::treedom::SpaceIndent;
    use crate::treedom::Text;
    use crate::treedom::TreeDom;

    fn make_dom() -> TreeDom {
        TreeDom::new(Document, NamespaceMap::default(), None, DocumentKind::Html, QuirksMode::Off)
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
            &Serializer::with_indent(dom, node_id, SpaceIndent::new(indent)),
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
    use crate::treedom::NodeData;
    use crate::treedom::QuirksMode;
    use crate::treedom::Serializer;
    use crate::treedom::SpaceIndent;
    use crate::treedom::Text;
    use crate::treedom::TreeDom;
    use crate::treedom::create_html_document_parser;
    use crate::treedom::create_html_fragment_parser;

    const FULL_HTML: &str = r#"<!DOCTYPE html><html lang="en"><head><title>Document</title></head><body><template>TEST</template></body></html>"#;

    fn serialize_dom(dom: &TreeDom) -> String {
        let mut buf = Vec::new();
        html5ever::serialize::serialize(
            &mut buf,
            &Serializer::with_indent(dom, dom.root, SpaceIndent::new(0)),
            Default::default(),
        )
        .unwrap();
        String::from_utf8(buf).unwrap()
    }

    #[test]
    fn parse_full_document_structure_and_metadata() {
        let parser =
            create_html_document_parser(32, Default::default(), Default::default()).one(FULL_HTML);

        assert!(parser.errors().is_empty());
        assert_eq!(parser.lineno(), 1);

        let dom = parser.into_dom();
        assert_eq!(dom.document_kind, DocumentKind::Html);
        assert_eq!(dom.quirks_mode, QuirksMode::Off);
        assert!(dom.fragment_context.is_none());
        assert_eq!(dom.arena().get_data(dom.root), Some(&NodeData::Document(Document)));
        assert_eq!(
            dom.namespaces().get(&html5ever::Prefix::from("")).unwrap().collect::<Vec<_>>(),
            vec![&html5ever::ns!(html)]
        );

        let root_children: Vec<_> = dom.root.children(&dom.arena).collect();
        assert_eq!(root_children.len(), 2);
        assert!(dom.arena().get_data(root_children[0]).unwrap().is_doctype());

        let html = root_children[1];
        assert_eq!(
            &*dom.arena().get_data(html).unwrap().try_as_element_ref().unwrap().name.local,
            "html"
        );

        let html_children: Vec<_> = html.children(&dom.arena).collect();
        assert_eq!(html_children.len(), 2);
        assert_eq!(
            &*dom
                .arena()
                .get_data(html_children[0])
                .unwrap()
                .try_as_element_ref()
                .unwrap()
                .name
                .local,
            "head"
        );
        assert_eq!(
            &*dom
                .arena()
                .get_data(html_children[1])
                .unwrap()
                .try_as_element_ref()
                .unwrap()
                .name
                .local,
            "body"
        );

        let template_id = html_children[1].first_child(&dom.arena).unwrap();
        let template_el = dom.arena().get_data(template_id).unwrap().try_as_element_ref().unwrap();
        assert!(template_el.template);
        assert_eq!(&*template_el.name.local, "template");
        let template_text = template_id.first_child(&dom.arena).unwrap();
        assert_eq!(dom.arena().get_data(template_text), Some(&NodeData::Text(Text("TEST".into()))));
    }

    #[test]
    fn serializer_round_trips_parsed_html() {
        let dom = create_html_document_parser(0, Default::default(), Default::default())
            .one(FULL_HTML)
            .into_dom();

        assert_eq!(serialize_dom(&dom), FULL_HTML);

        let whitespace_html = "<!DOCTYPE html><html><head>\n</head>\n<body><p><b>a</b> <i>b</i></p>\n<pre>  x\n\n</pre>\n</body></html>";
        let ws_dom = create_html_document_parser(0, Default::default(), Default::default())
            .one(whitespace_html)
            .into_dom();

        assert_eq!(serialize_dom(&ws_dom), whitespace_html);
    }

    #[test]
    fn parse_errors_quirks_mode_and_lineno_are_tracked() {
        let no_doctype = create_html_document_parser(
            8,
            html5ever::tokenizer::TokenizerOpts { exact_errors: true, ..Default::default() },
            Default::default(),
        )
        .one("<div>\n<span>\n</div>\n<!-- note -->");

        assert_eq!(no_doctype.lineno(), 4);
        assert!(!no_doctype.errors().is_empty());

        let dom = no_doctype.into_dom();
        assert_eq!(dom.quirks_mode, QuirksMode::Full);

        let html = dom.root.first_child(&dom.arena).unwrap();
        let body = html.last_child(&dom.arena).unwrap();
        let comment = body.last_child(&dom.arena).unwrap();
        assert_eq!(
            dom.arena().get_data(comment),
            Some(&NodeData::Comment(Comment(" note ".into())))
        );

        let limited = create_html_document_parser(8, Default::default(), Default::default())
            .one("<!DOCTYPE HTML PUBLIC \"-//W3C//DTD HTML 4.01 Transitional//EN\" \"http://www.w3.org/TR/html4/loose.dtd\"><html></html>")
            .into_dom();

        assert_eq!(limited.quirks_mode, QuirksMode::Limited);
    }

    #[test]
    fn add_attrs_if_missing_merges_only_new_attributes() {
        let dom = create_html_document_parser(16, Default::default(), Default::default())
            .one("<body a=1><body a=2 b=3><body b=4 c=5>")
            .into_dom();

        let html = dom.root.last_child(&dom.arena).unwrap();
        let body = html.last_child(&dom.arena).unwrap();
        let attrs: Vec<(&str, &str)> = dom
            .arena()
            .get_data(body)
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
            create_html_fragment_parser(16, tbody.clone(), Default::default(), Default::default())
                .one("<tr><td>x</td></tr>")
                .into_dom();

        assert_eq!(dom.fragment_context, Some(tbody));

        let children: Vec<_> = dom.root.children(&dom.arena).collect();
        assert_eq!(children.len(), 1);

        let tr = children[0];
        assert_eq!(
            &*dom.arena().get_data(tr).unwrap().try_as_element_ref().unwrap().name.local,
            "tr"
        );

        let td = tr.first_child(&dom.arena).unwrap();

        assert_eq!(
            &*dom.arena().get_data(td).unwrap().try_as_element_ref().unwrap().name.local,
            "td"
        );
        // Only Document + tr + td + "x" remain live (`<html>` and `tbody` context were freed).
        assert_eq!(dom.arena.live_count(), 4);

        let svg =
            html5ever::QualName::new(None, html5ever::ns!(svg), html5ever::local_name!("svg"));

        let svg_dom =
            create_html_fragment_parser(8, svg.clone(), Default::default(), Default::default())
                .one("<path/>")
                .into_dom();

        let path = svg_dom.root.first_child(&svg_dom.arena).unwrap();
        let name = &svg_dom.arena().get_data(path).unwrap().try_as_element_ref().unwrap().name;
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
            create_html_fragment_parser(8, template, Default::default(), Default::default())
                .one("<td>cell</td>")
                .into_dom();

        let td = tmpl_dom.root.first_child(&tmpl_dom.arena).unwrap();
        assert_eq!(
            &*tmpl_dom.arena().get_data(td).unwrap().try_as_element_ref().unwrap().name.local,
            "td"
        );
    }

    #[test]
    fn streaming_text_chunks_merge_in_append_and_foster_parenting() {
        let mut parser = create_html_document_parser(16, Default::default(), Default::default());
        parser.process("<div>hel".into());
        parser.process("lo ".into());
        parser.process("world</div>".into());
        let dom = parser.finish().into_dom();

        let body = dom.root.last_child(&dom.arena).unwrap().last_child(&dom.arena).unwrap();
        let div = body.first_child(&dom.arena).unwrap();
        let div_children: Vec<_> = div.children(&dom.arena).collect();
        assert_eq!(div_children.len(), 1);
        assert_eq!(
            dom.arena().get_data(div_children[0]),
            Some(&NodeData::Text(Text("hello world".into())))
        );

        // Foster parenting inside `<table>` hits `append_based_on_parent_node` + `append_before_sibling`.
        let first_foster = create_html_document_parser(16, Default::default(), Default::default())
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
            first_foster.arena().get_data(first_children[0]),
            Some(&NodeData::Text(Text("first".into())))
        );
        assert_eq!(
            &*first_foster
                .arena()
                .get_data(first_children[1])
                .unwrap()
                .try_as_element_ref()
                .unwrap()
                .name
                .local,
            "table"
        );

        let mut foster = create_html_document_parser(16, Default::default(), Default::default());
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
        assert_eq!(
            foster_dom.arena().get_data(children[0]),
            Some(&NodeData::Comment(Comment("c".into())))
        );
        assert_eq!(
            foster_dom.arena().get_data(children[1]),
            Some(&NodeData::Text(Text("foobar".into())))
        );
        assert_eq!(
            &*foster_dom
                .arena()
                .get_data(children[2])
                .unwrap()
                .try_as_element_ref()
                .unwrap()
                .name
                .local,
            "table"
        );
    }

    #[test]
    fn adoption_agency_triggers_remove_from_parent_and_reparent_children() {
        let dom = create_html_document_parser(32, Default::default(), Default::default())
            .one("<p><b>1<i>2</b>3</i></p>")
            .into_dom();

        let out = serialize_dom(&dom);
        assert_eq!(out, "<html><head></head><body><p><b>1<i>2</i></b><i>3</i></p></body></html>");
    }

    #[test]
    fn mathml_annotation_xml_integration_point_respects_encoding() {
        let html_enc = create_html_document_parser(16, Default::default(), Default::default())
            .one(r#"<math><annotation-xml encoding="text/html"><div>foo</div></annotation-xml></math>"#)
            .into_dom();

        let body =
            html_enc.root.last_child(&html_enc.arena).unwrap().last_child(&html_enc.arena).unwrap();
        let math = body.first_child(&html_enc.arena).unwrap();
        let annotation = math.first_child(&html_enc.arena).unwrap();

        assert!(
            html_enc
                .arena()
                .get_data(annotation)
                .unwrap()
                .try_as_element_ref()
                .unwrap()
                .mathml_annotation_xml_integration_point
        );

        let div = annotation.first_child(&html_enc.arena).unwrap();
        assert_eq!(
            html_enc.arena().get_data(div).unwrap().try_as_element_ref().unwrap().name.ns,
            html5ever::ns!(html)
        );
        assert_eq!(
            &*html_enc.arena().get_data(div).unwrap().try_as_element_ref().unwrap().name.local,
            "div"
        );

        let plain_enc = create_html_document_parser(16, Default::default(), Default::default())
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
                .arena()
                .get_data(annotation)
                .unwrap()
                .try_as_element_ref()
                .unwrap()
                .mathml_annotation_xml_integration_point
        );

        let mi = annotation.first_child(&plain_enc.arena).unwrap();
        assert_eq!(
            plain_enc.arena().get_data(mi).unwrap().try_as_element_ref().unwrap().name.ns,
            html5ever::ns!(mathml)
        );
    }

    #[test]
    fn select_clones_first_or_selected_option_into_selectedcontent() {
        // First option is cloned when none has `selected`; subsequent unselected options do not replace it.
        let dom = create_html_document_parser(32, Default::default(), Default::default())
            .one("<select><div><span></span></div><button><selectedcontent></selectedcontent></button><option>First</option><option>Second</option></select>")
            .into_dom();

        let body = dom.root.last_child(&dom.arena).unwrap().last_child(&dom.arena).unwrap();
        let select = body.first_child(&dom.arena).unwrap();
        let button = select.first_child(&dom.arena).unwrap().next_sibling(&dom.arena).unwrap();
        let selectedcontent = button.first_child(&dom.arena).unwrap();
        let cloned = selectedcontent.first_child(&dom.arena).unwrap();
        assert_eq!(dom.arena().get_data(cloned), Some(&NodeData::Text(Text("First".into()))));
        assert_eq!(selectedcontent.children(&dom.arena).count(), 1);

        // An explicit `selected` option replaces the previously cloned content, including nested elements.
        let selected_dom = create_html_document_parser(32, Default::default(), Default::default())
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
        assert_eq!(
            &*selected_dom.arena().get_data(b).unwrap().try_as_element_ref().unwrap().name.local,
            "b"
        );
        assert_eq!(
            selected_dom.arena().get_data(b.first_child(&selected_dom.arena).unwrap()),
            Some(&NodeData::Text(Text("Chosen".into())))
        );

        // `<option>` without `<selectedcontent>` or outside `<select>` is a safe no-op.
        let noop_dom = create_html_document_parser(16, Default::default(), Default::default())
            .one("<select><option>Plain</option></select><option>Orphan</option>")
            .into_dom();

        assert!(serialize_dom(&noop_dom).contains("<option>Plain</option>"));
    }

    #[test]
    fn declarative_shadow_root_template_stays_regular_element_without_orphan() {
        let html = r#"<div><template shadowrootmode="open"><p>shadow</p></template></div>"#;
        let dom = create_html_document_parser(16, Default::default(), Default::default())
            .one(html)
            .into_dom();

        // Nodes: Document, html, head, body, div, template, p, "shadow".
        // Overriding `allow_declarative_shadow_roots` to `false` avoids allocating an
        // orphaned `<template>` node before falling back to regular template insertion.
        assert_eq!(dom.arena.len(), 8);
        assert_eq!(dom.arena.live_count(), 8);
        assert_eq!(
            serialize_dom(&dom),
            r#"<html><head></head><body><div><template shadowrootmode="open"><p>shadow</p></template></div></body></html>"#,
        );
    }

    #[test]
    fn direct_treesink_primitives_cover_remaining_branches() {
        let wrapper = create_html_document_parser(8, Default::default(), Default::default());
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
        assert_eq!(dom.arena().get_data(pi), None);
        assert!(pi.is_removed(dom.arena()));

        let tmpl_children: Vec<_> = tmpl.children(&dom.arena).collect();
        assert_eq!(tmpl_children.len(), 4);
        assert_eq!(
            dom.arena().get_data(tmpl_children[0]),
            Some(&NodeData::Text(Text("tail".into())))
        );
        assert_eq!(
            &*dom
                .arena()
                .get_data(tmpl_children[1])
                .unwrap()
                .try_as_element_ref()
                .unwrap()
                .name
                .local,
            "span"
        );
        assert_eq!(
            dom.arena().get_data(tmpl_children[2]),
            Some(&NodeData::Text(Text("mid".into())))
        );
        assert_eq!(
            dom.arena().get_data(tmpl_children[3]),
            Some(&NodeData::Comment(Comment("c".into())))
        );
    }

    #[test]
    fn frameset_replaces_implicit_body_without_leaking_orphan() {
        let dom = create_html_document_parser(16, Default::default(), Default::default())
            .one("<!doctype html><p><frameset><frame>")
            .into_dom();

        let reachable = dom.root.descendants(&dom.arena).count();
        assert_eq!(dom.arena.live_count(), reachable);
        let serialized = serialize_dom(&dom);
        assert!(serialized.contains("<frameset>"));
        assert!(!serialized.contains("<body>"));
    }
}

mod xmlparser {
    use html5ever::tendril::TendrilSink;

    use crate::treedom::Comment;
    use crate::treedom::Document;
    use crate::treedom::DocumentKind;
    use crate::treedom::NodeData;
    use crate::treedom::ProcessingInstruction;
    use crate::treedom::QuirksMode;
    use crate::treedom::Serializer;
    use crate::treedom::SpaceIndent;
    use crate::treedom::Text;
    use crate::treedom::TreeDom;
    use crate::treedom::create_xml_document_parser;

    const XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?><!DOCTYPE suite SYSTEM "http://testng.org/testng-1.0.dtd"><suite name="TestSuite"><test name="TestProject"><classes><class name="package.firstClassName" /><class name="package.secondClassName" /></classes></test></suite>"#;

    fn serialize_xml(dom: &TreeDom) -> String {
        let mut buf = Vec::new();
        xml5ever::serialize::serialize(
            &mut buf,
            &Serializer::with_indent(dom, dom.root, SpaceIndent::new(0)),
            Default::default(),
        )
        .unwrap();
        String::from_utf8(buf).unwrap()
    }

    #[test]
    fn parse_xml_document_structure_and_metadata() {
        let parser = create_xml_document_parser(32, Default::default()).one(XML);

        assert!(parser.errors().is_empty());
        assert_eq!(parser.lineno(), 1);

        let dom = parser.into_dom();
        assert_eq!(dom.document_kind, DocumentKind::Xml);
        assert_eq!(dom.quirks_mode, QuirksMode::Off);
        assert!(dom.fragment_context.is_none());
        assert_eq!(dom.arena().get_data(dom.root), Some(&NodeData::Document(Document)));

        let root_children: Vec<_> = dom.root.children(&dom.arena).collect();
        assert_eq!(root_children.len(), 3);
        assert_eq!(
            dom.arena().get_data(root_children[0]),
            Some(&NodeData::ProcessingInstruction(Box::new(ProcessingInstruction {
                target: "xml".into(),
                data: "version=\"1.0\" encoding=\"UTF-8\"".into(),
            })))
        );

        let doctype = dom.arena().get_data(root_children[1]).unwrap().try_as_doctype_ref().unwrap();
        assert_eq!(&*doctype.name, "suite");
        assert_eq!(&*doctype.public_id, "");
        assert_eq!(&*doctype.system_id, "http://testng.org/testng-1.0.dtd");

        let suite = root_children[2];
        let suite_el = dom.arena().get_data(suite).unwrap().try_as_element_ref().unwrap();
        assert_eq!(&*suite_el.name.local, "suite");
        assert_eq!(
            suite_el.attrs.get(&html5ever::QualName::new(
                None,
                html5ever::ns!(),
                html5ever::LocalName::from("name"),
            )),
            Some("TestSuite")
        );

        let test = suite.first_child(&dom.arena).unwrap();
        assert_eq!(
            &*dom.arena().get_data(test).unwrap().try_as_element_ref().unwrap().name.local,
            "test"
        );

        let classes = test.first_child(&dom.arena).unwrap();
        let class_nodes: Vec<_> = classes.children(&dom.arena).collect();
        assert_eq!(class_nodes.len(), 2);
        assert_eq!(
            &*dom
                .arena()
                .get_data(class_nodes[0])
                .unwrap()
                .try_as_element_ref()
                .unwrap()
                .name
                .local,
            "class"
        );
        assert_eq!(
            &*dom
                .arena()
                .get_data(class_nodes[1])
                .unwrap()
                .try_as_element_ref()
                .unwrap()
                .name
                .local,
            "class"
        );
    }

    #[test]
    fn xml_serializer_round_trips_parsed_xml() {
        let dom = create_xml_document_parser(32, Default::default()).one(XML).into_dom();
        assert_eq!(
            serialize_xml(&dom),
            r#"<?xml version="1.0" encoding="UTF-8"?><!DOCTYPE suite SYSTEM "http://testng.org/testng-1.0.dtd"><suite name="TestSuite"><test name="TestProject"><classes><class name="package.firstClassName"></class><class name="package.secondClassName"></class></classes></test></suite>"#
        );
    }

    #[test]
    fn parse_xml_namespaces_and_prefixed_elements() {
        let input = r#"<root xmlns="urn:example:default" xmlns:svg="http://www.w3.org/2000/svg"><svg:svg xml:lang="en"><svg:path d="M0 0"/></svg:svg><item/></root>"#;
        let dom = create_xml_document_parser(16, Default::default()).one(input).into_dom();

        assert_eq!(
            dom.namespaces().get(&html5ever::Prefix::from("svg")).unwrap().collect::<Vec<_>>(),
            vec![&html5ever::ns!(svg)]
        );

        let root = dom.root.first_child(&dom.arena).unwrap();
        let root_el = dom.arena().get_data(root).unwrap().try_as_element_ref().unwrap();
        assert_eq!(&*root_el.name.ns, "urn:example:default");
        assert_eq!(&*root_el.name.local, "root");

        let svg = root.first_child(&dom.arena).unwrap();
        let svg_el = dom.arena().get_data(svg).unwrap().try_as_element_ref().unwrap();
        assert_eq!(svg_el.name.prefix.as_deref(), Some("svg"));
        assert_eq!(svg_el.name.ns, html5ever::ns!(svg));
        assert_eq!(&*svg_el.name.local, "svg");
        assert_eq!(
            svg_el.attrs.get(&html5ever::QualName::new(
                Some(html5ever::Prefix::from("xml")),
                html5ever::ns!(xml),
                html5ever::local_name!("lang"),
            )),
            Some("en")
        );

        let path = svg.first_child(&dom.arena).unwrap();
        let path_el = dom.arena().get_data(path).unwrap().try_as_element_ref().unwrap();
        assert_eq!(path_el.name.prefix.as_deref(), Some("svg"));
        assert_eq!(path_el.name.ns, html5ever::ns!(svg));
        assert_eq!(&*path_el.name.local, "path");

        let item = svg.next_sibling(&dom.arena).unwrap();
        let item_el = dom.arena().get_data(item).unwrap().try_as_element_ref().unwrap();
        assert_eq!(&*item_el.name.ns, "urn:example:default");
        assert_eq!(&*item_el.name.local, "item");
    }

    #[test]
    fn parse_xml_comments_entities_pi_and_streaming_text() {
        let mut parser = create_xml_document_parser(16, Default::default());
        parser.process("<doc><!-- note -->".into());
        parser.process("<?custom do=\"it\"?>".into());
        parser.process("&#83;&amp;".into());
        parser.process("<![CDATA[<raw>]]></doc>".into());
        let dom = parser.finish().into_dom();

        let doc = dom.root.first_child(&dom.arena).unwrap();
        let children: Vec<_> = doc.children(&dom.arena).collect();
        assert_eq!(children.len(), 3);
        assert_eq!(
            dom.arena().get_data(children[0]),
            Some(&NodeData::Comment(Comment(" note ".into())))
        );
        assert_eq!(
            dom.arena().get_data(children[1]),
            Some(&NodeData::ProcessingInstruction(Box::new(ProcessingInstruction {
                target: "custom".into(),
                data: "do=\"it\"".into(),
            })))
        );
        assert_eq!(
            dom.arena().get_data(children[2]),
            Some(&NodeData::Text(Text("S&<raw>".into())))
        );
    }

    #[test]
    fn parse_xml_errors_on_malformed_input() {
        let parser = create_xml_document_parser(
            8,
            xml5ever::tokenizer::XmlTokenizerOpts { exact_errors: true, ..Default::default() },
        )
        .one("<root><item></other></root>");

        assert!(!parser.errors().is_empty());
        let dom = parser.into_dom();
        assert_eq!(dom.document_kind, DocumentKind::Xml);

        let root = dom.root.first_child(&dom.arena).unwrap();
        assert_eq!(
            &*dom.arena().get_data(root).unwrap().try_as_element_ref().unwrap().name.local,
            "root"
        );
    }
}

mod mutation_tests {
    use crate::treedom::Document;
    use crate::treedom::DocumentKind;
    use crate::treedom::DrainError;
    use crate::treedom::Element;
    use crate::treedom::ElementAttrs;
    use crate::treedom::InsertPosition;
    use crate::treedom::NamespaceMap;
    use crate::treedom::NodeData;
    use crate::treedom::QuirksMode;
    use crate::treedom::RemoveError;
    use crate::treedom::Text;
    use crate::treedom::TreeDom;

    fn make_el(prefix: Option<&str>, ns: html5ever::Namespace, local: &str) -> NodeData {
        NodeData::Element(Box::new(Element {
            name: html5ever::QualName::new(
                prefix.map(html5ever::Prefix::from),
                ns,
                html5ever::LocalName::from(local),
            ),
            attrs: ElementAttrs::default(),
            template: false,
            mathml_annotation_xml_integration_point: false,
        }))
    }

    fn empty_dom() -> TreeDom {
        TreeDom::new(
            Document,
            NamespaceMap::default(),
            None,
            DocumentKind::Unknown,
            QuirksMode::Off,
        )
    }

    fn child_locals(dom: &TreeDom, parent: indextree::NodeId) -> Vec<String> {
        parent
            .children(dom.arena())
            .map(|id| match dom.arena().get_data(id).unwrap() {
                NodeData::Element(el) => el.name.local.to_string(),
                NodeData::Text(t) => format!("#text:{}", t.0),
                other => format!("{other:?}"),
            })
            .collect()
    }

    #[test]
    fn remove_subtree_frees_descendants_and_updates_namespaces() {
        let mut dom = empty_dom();
        let svg_prefix = html5ever::Prefix::from("s");

        let div =
            dom.root().append_value(make_el(None, html5ever::ns!(html), "div"), dom.arena_mut());
        let g = div.append_value(make_el(Some("s"), html5ever::ns!(svg), "g"), dom.arena_mut());
        dom.register_element_namespace(Some(&svg_prefix), &html5ever::ns!(svg));
        let path = g.append_value(make_el(Some("s"), html5ever::ns!(svg), "path"), dom.arena_mut());
        dom.register_element_namespace(Some(&svg_prefix), &html5ever::ns!(svg));
        let txt = path.append_value(NodeData::Text(Text("hi".into())), dom.arena_mut());

        assert_eq!(dom.arena().live_count(), 5);
        assert!(dom.namespaces().contains(&svg_prefix));

        assert_eq!(dom.remove_subtree(dom.root()), Err(RemoveError::IsRoot));
        dom.remove_subtree(g).unwrap();

        assert_eq!(dom.arena().live_count(), 2);
        assert!(g.is_removed(dom.arena()));
        assert!(path.is_removed(dom.arena()));
        assert!(txt.is_removed(dom.arena()));
        assert!(!dom.namespaces().contains(&svg_prefix));
        assert_eq!(dom.remove_subtree(g), Err(RemoveError::Removed));
    }

    #[test]
    fn remove_children_clears_descendants_and_keeps_node() {
        let mut dom = empty_dom();
        let svg_prefix = html5ever::Prefix::from("s");

        let div =
            dom.root().append_value(make_el(None, html5ever::ns!(html), "div"), dom.arena_mut());
        let g = div.append_value(make_el(Some("s"), html5ever::ns!(svg), "g"), dom.arena_mut());
        dom.register_element_namespace(Some(&svg_prefix), &html5ever::ns!(svg));
        let leaf = g.append_value(NodeData::Text(Text("leaf".into())), dom.arena_mut());

        // Leaf no-op succeeds.
        dom.remove_children(leaf).unwrap();
        assert_eq!(dom.arena().live_count(), 4);

        // Removing children on `div` removes `g` and `leaf`, keeps `div`, clears prefix.
        dom.remove_children(div).unwrap();
        assert_eq!(dom.arena().live_count(), 2);
        assert!(!div.is_removed(dom.arena()));
        assert!(g.is_removed(dom.arena()));
        assert!(leaf.is_removed(dom.arena()));
        assert!(!dom.namespaces().contains(&svg_prefix));

        // Clearing root removes `div`.
        dom.remove_children(dom.root()).unwrap();
        assert_eq!(dom.arena().live_count(), 1);
        assert_eq!(dom.remove_children(div), Err(indextree::NodeError::Removed));
    }

    #[test]
    fn drain_into_root_preserves_order_for_all_positions() {
        for (pos, expected) in [
            (InsertPosition::Append, vec!["existing", "a", "b", "c"]),
            (InsertPosition::Prepend, vec!["a", "b", "c", "existing"]),
        ] {
            let mut dst = empty_dom();
            let dst_root = dst.root();
            dst_root.append_value(make_el(None, html5ever::ns!(html), "existing"), dst.arena_mut());

            let mut src = empty_dom();
            let src_root = src.root();
            let a =
                src_root.append_value(make_el(None, html5ever::ns!(html), "a"), src.arena_mut());
            a.append_value(NodeData::Text(Text("nested".into())), src.arena_mut());
            src_root.append_value(make_el(None, html5ever::ns!(html), "b"), src.arena_mut());
            src_root.append_value(make_el(None, html5ever::ns!(html), "c"), src.arena_mut());

            dst.drain_into(dst_root, pos, &mut src, src_root).unwrap();

            assert_eq!(child_locals(&dst, dst_root), expected);
            assert_eq!(src.arena().live_count(), 1);
            assert!(src_root.first_child(src.arena()).is_none());
            assert_eq!(dst.arena().live_count(), 6);
        }

        for (pos, expected) in [
            (InsertPosition::After, vec!["prev", "mid", "a", "b", "c", "next"]),
            (InsertPosition::Before, vec!["prev", "a", "b", "c", "mid", "next"]),
        ] {
            let mut dst = empty_dom();
            let dst_root = dst.root();
            dst_root.append_value(make_el(None, html5ever::ns!(html), "prev"), dst.arena_mut());
            let mid =
                dst_root.append_value(make_el(None, html5ever::ns!(html), "mid"), dst.arena_mut());
            dst_root.append_value(make_el(None, html5ever::ns!(html), "next"), dst.arena_mut());

            let mut src = empty_dom();
            let src_root = src.root();
            src_root.append_value(make_el(None, html5ever::ns!(html), "a"), src.arena_mut());
            src_root.append_value(make_el(None, html5ever::ns!(html), "b"), src.arena_mut());
            src_root.append_value(make_el(None, html5ever::ns!(html), "c"), src.arena_mut());

            dst.drain_into(mid, pos, &mut src, src_root).unwrap();
            assert_eq!(child_locals(&dst, dst_root), expected);
        }
    }

    #[test]
    fn drain_into_element_moves_subtree_and_namespaces() {
        let mut dst = empty_dom();
        let mut src = empty_dom();
        let svg_prefix = html5ever::Prefix::from("s");

        let wrap =
            src.root().append_value(make_el(None, html5ever::ns!(html), "wrap"), src.arena_mut());
        let g = wrap.append_value(make_el(Some("s"), html5ever::ns!(svg), "g"), src.arena_mut());
        src.register_element_namespace(Some(&svg_prefix), &html5ever::ns!(svg));
        let path = g.append_value(make_el(None, html5ever::ns!(html), "path"), src.arena_mut());
        src.register_element_namespace(None, &html5ever::ns!(html));
        wrap.append_value(make_el(None, html5ever::ns!(html), "keep"), src.arena_mut());

        dst.drain_into(dst.root(), InsertPosition::Append, &mut src, g).unwrap();

        assert_eq!(child_locals(&src, wrap), vec!["keep"]);
        assert!(g.is_removed(src.arena()));
        assert!(path.is_removed(src.arena()));
        assert!(!src.namespaces().contains(&svg_prefix));

        assert_eq!(child_locals(&dst, dst.root()), vec!["g"]);
        let dst_g = dst.root().first_child(dst.arena()).unwrap();
        assert_eq!(child_locals(&dst, dst_g), vec!["path"]);
        assert!(dst.namespaces().contains(&svg_prefix));
        assert_eq!(dst.document_kind, DocumentKind::Html);
    }

    #[test]
    fn drain_into_handles_empty_removed_and_deep_trees() {
        let mut dst = empty_dom();
        let mut empty = empty_dom();
        let empty_root = empty.root();
        dst.drain_into(dst.root(), InsertPosition::Append, &mut empty, empty_root).unwrap();
        assert_eq!(dst.arena().live_count(), 1);

        let mut src = empty_dom();
        let mut cur = src.root();
        for _ in 0..2_000 {
            cur = cur.append_value(make_el(None, html5ever::ns!(html), "d"), src.arena_mut());
        }
        cur.append_value(NodeData::Text(Text("end".into())), src.arena_mut());

        let dst_root = dst.root();
        let src_root = src.root();
        dst.drain_into(dst_root, InsertPosition::Append, &mut src, src_root).unwrap();
        assert_eq!(src.arena().live_count(), 1);
        assert_eq!(dst.arena().live_count(), 2_002);

        let leaf = src.root().append_value(NodeData::Text(Text("x".into())), src.arena_mut());
        src.remove_subtree(leaf).unwrap();
        assert_eq!(
            dst.drain_into(dst_root, InsertPosition::Append, &mut src, leaf),
            Err(DrainError::SourceRemoved)
        );

        let removed_dst =
            dst.root().append_value(NodeData::Text(Text("y".into())), dst.arena_mut());
        dst.remove_subtree(removed_dst).unwrap();
        assert_eq!(
            dst.drain_into(removed_dst, InsertPosition::Append, &mut src, src_root),
            Err(DrainError::TargetRemoved)
        );
    }
}
