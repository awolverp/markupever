//! Python `__repr__` formatting trait

use crate::internal::repr;
use crate::treedom;

pub trait PythonRepr {
    /// Generates Python `__repr__` output
    fn python_repr(&self) -> repr::ReprFormatter;
}

impl PythonRepr for html5ever::QualName {
    fn python_repr(&self) -> repr::ReprFormatter {
        let mut fmt = repr::ReprFormatter::new_call("QualName");

        fmt.keyword("prefix", self.prefix.as_deref())
            .keyword("ns", self.ns.as_str())
            .keyword("local", self.local.as_str());

        fmt
    }
}

impl PythonRepr for treedom::ElementAttrs {
    fn python_repr(&self) -> repr::ReprFormatter {
        let mut fmt = repr::ReprFormatter::new_call("ElementAttrs");

        {
            let mut dict = fmt.positional_dict();
            for (key, val) in self.iter() {
                dict.entry(key.python_repr(), &**val);
            }
        }

        fmt
    }
}

impl PythonRepr for treedom::NodeData {
    fn python_repr(&self) -> repr::ReprFormatter {
        match self {
            treedom::NodeData::Document(..) => repr::ReprFormatter::new_call("Document"),
            treedom::NodeData::Doctype(doctype) => {
                let mut fmt = repr::ReprFormatter::new_call("Doctype");

                fmt.keyword("name", &*doctype.name)
                    .keyword("public_id", &*doctype.public_id)
                    .keyword("system_id", &*doctype.system_id);

                fmt
            }
            treedom::NodeData::Comment(comment) => {
                let mut fmt = repr::ReprFormatter::new_call("Comment");
                fmt.positional(&*comment.0);
                fmt
            }
            treedom::NodeData::Text(text) => {
                let mut fmt = repr::ReprFormatter::new_call("Text");
                fmt.positional(&*text.0);
                fmt
            }
            treedom::NodeData::ProcessingInstruction(pi) => {
                let mut fmt = repr::ReprFormatter::new_call("ProcessingInstruction");
                fmt.keyword("data", &*pi.data).keyword("target", &*pi.target);
                fmt
            }
            treedom::NodeData::Element(element) => {
                let mut fmt = repr::ReprFormatter::new_call("Element");

                fmt.positional(element.name.python_repr());

                if !element.attrs.is_empty() {
                    let mut attrs = fmt.positional_list();

                    for (key, val) in element.attrs.iter() {
                        attrs.positional_tuple().positional(key.python_repr()).positional(&**val);
                    }
                }

                fmt.keyword_true("template", element.template).keyword_true(
                    "mathml_annotation_xml_integration_point",
                    element.mathml_annotation_xml_integration_point,
                );
                fmt
            }
        }
    }
}

impl PythonRepr for treedom::TreeDom {
    fn python_repr(&self) -> repr::ReprFormatter {
        let mut fmt = repr::ReprFormatter::new_call("TreeDom");

        fmt.keyword("capacity", self.arena().capacity());

        {
            let mut list = fmt.keyword_list("namespaces");

            for ns in self.namespaces().prefix_namespace_pairs() {
                list.positional_tuple().positional(ns.0.as_str()).positional(ns.1.as_str());
            }
        }

        fmt.keyword("document_kind", Into::<&'static str>::into(self.document_kind))
            .keyword("quirks_mode", Into::<&'static str>::into(self.quirks_mode))
            .keyword("len", self.arena().len())
            .keyword("live_count", self.arena().live_count());

        fmt
    }
}
