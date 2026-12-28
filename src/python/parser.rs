//! PyO3 HTML and XML parser bindings (`HtmlOptions`, `XmlOptions`, `Parser`, `parse`).

use crate::internal::lock;
use crate::internal::repr;
use crate::internal::thread_bound::ThreadBound;
use crate::python::dom;
use crate::python::from_pyobject;
use crate::treedom;

/// Immutable configuration options for HTML5 parsing.
#[pyo3::pyclass(
    name = "HtmlOptions",
    module = "markupever",
    immutable_type,
    frozen,
    from_py_object
)]
#[derive(Clone)]
pub struct PyHtmlOptions {
    full_document: bool,
    exact_errors: bool,
    discard_bom: bool,
    profile: bool,
    iframe_srcdoc: bool,
    drop_doctype: bool,
    quirks_mode: treedom::QuirksMode,
    fragment_context: Option<html5ever::QualName>,
    scripting_enabled: bool,
}

impl Default for PyHtmlOptions {
    fn default() -> Self {
        Self {
            full_document: true,
            exact_errors: false,
            discard_bom: true,
            profile: false,
            iframe_srcdoc: false,
            drop_doctype: false,
            quirks_mode: treedom::QuirksMode::Off,
            fragment_context: None,
            scripting_enabled: true,
        }
    }
}

#[pyo3::pymethods]
impl PyHtmlOptions {
    /// Creates a new `HtmlOptions` configuration.
    #[new]
    #[pyo3(signature=(
        full_document=None,
        exact_errors=false,
        discard_bom=true,
        profile=false,
        iframe_srcdoc=false,
        drop_doctype=false,
        quirks_mode=from_pyobject::IntoFromStr(treedom::QuirksMode::Off),
        fragment_context=None,
        scripting_enabled=true,
    ))]
    #[allow(clippy::too_many_arguments)]
    fn __new__(
        full_document: Option<bool>,
        exact_errors: bool,
        discard_bom: bool,
        profile: bool,
        iframe_srcdoc: bool,
        drop_doctype: bool,
        quirks_mode: from_pyobject::IntoFromStr<treedom::QuirksMode>,
        fragment_context: Option<from_pyobject::IntoQualName>,
        scripting_enabled: bool,
    ) -> pyo3::PyResult<Self> {
        let fragment_context = fragment_context.map(|x| {
            let mut name = x.0;
            // Bare context names (e.g. `"tbody"`) refer to HTML elements unless an
            // explicit namespace was supplied via `QualName`.
            if name.ns.is_empty() {
                name.ns = html5ever::ns!(html);
            }
            name
        });

        let full_document = match (full_document, &fragment_context) {
            (Some(true), Some(_)) => {
                return Err(pyo3::exceptions::PyValueError::new_err(
                    "full_document=True cannot be combined with fragment_context",
                ));
            }
            (Some(full_document), _) => full_document,
            (None, fragment_context) => fragment_context.is_none(),
        };

        Ok(Self {
            full_document,
            exact_errors,
            discard_bom,
            profile,
            iframe_srcdoc,
            drop_doctype,
            quirks_mode: quirks_mode.0,
            fragment_context,
            scripting_enabled,
        })
    }

    /// Whether input is parsed as a complete document (`True`) or as a fragment (`False`).
    #[getter]
    fn full_document(&self) -> bool {
        self.full_document
    }

    /// Whether all spec-defined parse errors are reported at a slight performance cost.
    #[getter]
    fn exact_errors(&self) -> bool {
        self.exact_errors
    }

    /// Whether a leading `U+FEFF` byte order mark is discarded at stream start.
    #[getter]
    fn discard_bom(&self) -> bool {
        self.discard_bom
    }

    /// Whether tokenizer state timings are recorded and printed on finish.
    #[getter]
    fn profile(&self) -> bool {
        self.profile
    }

    /// Whether input is parsed as an `<iframe srcdoc>` document.
    #[getter]
    fn iframe_srcdoc(&self) -> bool {
        self.iframe_srcdoc
    }

    /// Whether `<!DOCTYPE ...>` nodes are dropped from the resulting DOM.
    #[getter]
    fn drop_doctype(&self) -> bool {
        self.drop_doctype
    }

    /// Initial tree-builder quirks mode (`"off"`, `"limited"`, or `"full"`).
    #[getter]
    fn quirks_mode(&self) -> &'static str {
        self.quirks_mode.into()
    }

    /// Fragment context element name, or `None` for full documents or default `<body>` context.
    #[getter]
    fn fragment_context(&self) -> Option<dom::PyQualName> {
        self.fragment_context.clone().map(dom::PyQualName)
    }

    /// Whether `<noscript>` contents are parsed as raw text (`True`) or HTML elements (`False`).
    #[getter]
    fn scripting_enabled(&self) -> bool {
        self.scripting_enabled
    }

    /// Returns a developer-facing string representation of these options.
    fn __repr__(&self) -> String {
        use crate::python_repr::PythonRepr;

        let mut fmt = repr::ReprFormatter::new_call("HtmlOptions");

        fmt.keyword_true("full_document", self.full_document)
            .keyword_true("exact_errors", self.exact_errors)
            .keyword_true("discard_bom", self.discard_bom)
            .keyword_true("profile", self.profile)
            .keyword_true("iframe_srcdoc", self.iframe_srcdoc)
            .keyword_true("drop_doctype", self.drop_doctype)
            .keyword("quirks_mode", Into::<&'static str>::into(self.quirks_mode))
            .keyword("fragment_context", self.fragment_context.as_ref().map(|x| x.python_repr()))
            .keyword_true("scripting_enabled", self.scripting_enabled);

        fmt.into_string()
    }
}

/// Immutable configuration options for XML parsing.
#[pyo3::pyclass(name = "XmlOptions", module = "markupever", immutable_type, frozen, from_py_object)]
#[derive(Clone)]
pub struct PyXmlOptions {
    exact_errors: bool,
    discard_bom: bool,
    profile: bool,
}

impl Default for PyXmlOptions {
    fn default() -> Self {
        Self { exact_errors: false, discard_bom: true, profile: false }
    }
}

#[pyo3::pymethods]
impl PyXmlOptions {
    /// Creates a new `XmlOptions` configuration.
    #[new]
    #[pyo3(signature=(exact_errors=false, discard_bom=true, profile=false))]
    fn __new__(exact_errors: bool, discard_bom: bool, profile: bool) -> Self {
        Self { exact_errors, discard_bom, profile }
    }

    /// Whether all tokenizer parse errors are reported at a slight performance cost.
    #[getter]
    fn exact_errors(&self) -> bool {
        self.exact_errors
    }

    /// Whether a leading `U+FEFF` byte order mark is discarded at stream start.
    #[getter]
    fn discard_bom(&self) -> bool {
        self.discard_bom
    }

    /// Whether tokenizer state timings are recorded and printed on finish.
    #[getter]
    fn profile(&self) -> bool {
        self.profile
    }

    /// Returns a developer-facing string representation of these options.
    fn __repr__(&self) -> String {
        let mut fmt = repr::ReprFormatter::new_call("XmlOptions");
        fmt.keyword_true("exact_errors", self.exact_errors)
            .keyword_true("discard_bom", self.discard_bom)
            .keyword_true("profile", self.profile);

        fmt.into_string()
    }
}

enum ParserState {
    /// Active HTML5 streaming parser.
    OnHtml(
        Box<ThreadBound<treedom::LossyUtf8Decoder<html5ever::driver::Parser<treedom::ParserSink>>>>,
    ),
    /// Active XML streaming parser.
    OnXml(
        Box<
            ThreadBound<
                treedom::LossyUtf8Decoder<xml5ever::driver::XmlParser<treedom::ParserSink>>,
            >,
        >,
    ),
    /// Parsing has finished; metadata and `into_dom()` are ready.
    Finished(Box<treedom::ParserSink>),
    /// The DOM has been moved out via `into_dom()`; the parser is no longer usable.
    Dropped,
}

impl ParserState {
    fn new(options: from_pyobject::IntoParserOptions, capacity: usize) -> Self {
        match options {
            from_pyobject::IntoParserOptions::Html(options) => {
                let tokenizer = html5ever::tokenizer::TokenizerOpts {
                    exact_errors: options.exact_errors,
                    // Handled once at stream start in `LossyUtf8Decoder`.
                    discard_bom: false,
                    profile: options.profile,
                    ..Default::default()
                };
                let tree_builder = html5ever::tree_builder::TreeBuilderOpts {
                    exact_errors: options.exact_errors,
                    iframe_srcdoc: options.iframe_srcdoc,
                    drop_doctype: options.drop_doctype,
                    quirks_mode: options.quirks_mode.into(),
                    scripting_enabled: options.scripting_enabled,
                };

                let parser = if options.full_document {
                    treedom::create_html_document_parser(capacity, tokenizer, tree_builder)
                } else {
                    let context = options.fragment_context.unwrap_or_else(|| {
                        html5ever::QualName::new(
                            None,
                            html5ever::ns!(html),
                            html5ever::local_name!("body"),
                        )
                    });
                    treedom::create_html_fragment_parser(capacity, context, tokenizer, tree_builder)
                };

                Self::OnHtml(Box::new(ThreadBound::new(treedom::LossyUtf8Decoder::new(
                    parser,
                    options.discard_bom,
                ))))
            }
            from_pyobject::IntoParserOptions::Xml(options) => {
                let tokenizer = xml5ever::tokenizer::XmlTokenizerOpts {
                    exact_errors: options.exact_errors,
                    // Handled once at stream start in `LossyUtf8Decoder`.
                    discard_bom: false,
                    profile: options.profile,
                    ..Default::default()
                };
                let parser = treedom::create_xml_document_parser(capacity, tokenizer);
                Self::OnXml(Box::new(ThreadBound::new(treedom::LossyUtf8Decoder::new(
                    parser,
                    options.discard_bom,
                ))))
            }
        }
    }

    fn process(&mut self, content: from_pyobject::BytesOrStrSlice<'_>) -> pyo3::PyResult<()> {
        match self {
            Self::OnHtml(decoder) => match content {
                from_pyobject::BytesOrStrSlice::Bytes(b) => decoder.get_mut().process_bytes(b),
                from_pyobject::BytesOrStrSlice::Str(s) => decoder.get_mut().process_str(s),
            },
            Self::OnXml(decoder) => match content {
                from_pyobject::BytesOrStrSlice::Bytes(b) => decoder.get_mut().process_bytes(b),
                from_pyobject::BytesOrStrSlice::Str(s) => decoder.get_mut().process_str(s),
            },
            Self::Finished(..) | Self::Dropped => {
                return Err(pyo3::exceptions::PyRuntimeError::new_err(
                    "the parser has already finished parsing",
                ));
            }
        }

        Ok(())
    }

    #[inline]
    fn finish(self) -> treedom::ParserSink {
        match self {
            Self::OnHtml(decoder) => decoder.into_inner().finish(),
            Self::OnXml(decoder) => decoder.into_inner().finish(),
            Self::Finished(..) | Self::Dropped => {
                panic!("the parser has already finished parsing")
            }
        }
    }
}

/// Streaming HTML5/XML parser that builds a `TreeDom` incrementally.
///
/// Because `html5ever`/`xml5ever` parsers are thread-bound internally, a `Parser`
/// instance must only be used from the thread that created it. For concurrent parsing
/// across threads, create one `Parser` per thread or use `parse()`.
#[pyo3::pyclass(name = "Parser", module = "markupever", frozen, unsendable)]
pub struct PyParser {
    state: parking_lot::Mutex<ParserState>,
}

#[pyo3::pymethods]
impl PyParser {
    /// Creates a new `Parser`.
    #[new]
    #[pyo3(signature=(options=from_pyobject::IntoParserOptions::default(), *, capacity=0))]
    fn __new__(options: from_pyobject::IntoParserOptions, capacity: usize) -> Self {
        Self { state: parking_lot::Mutex::new(ParserState::new(options, capacity)) }
    }

    /// Feeds a `str` or `bytes` chunk into the parser without holding the GIL.
    fn process<'py>(
        slf: pyo3::PyRef<'py, Self>,
        py: pyo3::Python<'py>,
        content: from_pyobject::IntoBytesOrStr,
    ) -> pyo3::PyResult<pyo3::PyRef<'py, Self>> {
        let state = &slf.state;
        let slice = content.as_slice();
        py.detach(|| state.lock().process(slice))?;
        Ok(slf)
    }

    /// Provided alongside `writable()` so `Parser` implements Python's writable IO interface.
    fn write(
        &self,
        py: pyo3::Python<'_>,
        content: from_pyobject::IntoBytesOrStr,
    ) -> pyo3::PyResult<usize> {
        let written = content.py_len();
        let slice = content.as_slice();
        py.detach(|| self.state.lock().process(slice))?;
        Ok(written)
    }

    /// Returns `True` while the parser can still accept input (shorthand for `not self.is_finished`).
    fn writable(&self) -> bool {
        !self.is_finished()
    }

    /// Finalizes parsing without holding the GIL and flushes any pending incomplete UTF-8 bytes.
    fn finish<'py>(
        slf: pyo3::PyRef<'py, Self>,
        py: pyo3::Python<'py>,
    ) -> pyo3::PyResult<pyo3::PyRef<'py, Self>> {
        let state = &slf.state;

        py.detach(|| {
            let mut state = state.lock();
            if matches!(&*state, ParserState::Finished(..) | ParserState::Dropped) {
                return Err(pyo3::exceptions::PyRuntimeError::new_err(
                    "the parser is already finished",
                ));
            }

            let active = std::mem::replace(&mut *state, ParserState::Dropped);
            *state = ParserState::Finished(Box::new(active.finish()));
            Ok(())
        })?;

        Ok(slf)
    }

    /// Consumes the finished parser and returns the built `TreeDom`.
    #[allow(clippy::wrong_self_convention)]
    fn into_dom(&self) -> pyo3::PyResult<dom::PyTreeDom> {
        let mut state = self.state.lock();
        let current = std::mem::replace(&mut *state, ParserState::Dropped);

        match current {
            ParserState::Finished(sink) => Ok(dom::PyTreeDom(lock::new_arc_mutex(sink.into_dom()))),
            ParserState::Dropped => Err(pyo3::exceptions::PyRuntimeError::new_err(
                "the parser is already converted into dom and dropped",
            )),
            unfinished => {
                // Restore the active parser so callers can still call `finish()` afterwards.
                *state = unfinished;
                Err(pyo3::exceptions::PyRuntimeError::new_err("the parser is not finished yet"))
            }
        }
    }

    /// Returns parse errors recorded during parsing.
    fn errors(&self) -> pyo3::PyResult<Vec<String>> {
        let state = self.state.lock();
        match &*state {
            ParserState::Finished(sink) => {
                Ok(sink.errors().iter().map(|e| e.clone().into_owned()).collect())
            }
            ParserState::Dropped => Err(pyo3::exceptions::PyRuntimeError::new_err(
                "the parser has converted into dom and dropped",
            )),
            _ => Err(pyo3::exceptions::PyRuntimeError::new_err("the parser is not finished yet")),
        }
    }

    /// Determined quirks mode (`"off"`, `"limited"`, or `"full"`; always `"off"` for XML).
    #[getter]
    fn quirks_mode(&self) -> pyo3::PyResult<&'static str> {
        let state = self.state.lock();
        match &*state {
            ParserState::Finished(sink) => Ok(sink.quirks_mode().into()),
            ParserState::Dropped => Err(pyo3::exceptions::PyRuntimeError::new_err(
                "the parser has converted into dom and dropped",
            )),
            _ => Err(pyo3::exceptions::PyRuntimeError::new_err("the parser is not finished yet")),
        }
    }

    /// Line count of the parsed content (always `1` for XML).
    #[getter]
    fn lineno(&self) -> pyo3::PyResult<u64> {
        let state = self.state.lock();
        match &*state {
            ParserState::Finished(sink) => Ok(sink.lineno()),
            ParserState::Dropped => Err(pyo3::exceptions::PyRuntimeError::new_err(
                "the parser has converted into dom and dropped",
            )),
            _ => Err(pyo3::exceptions::PyRuntimeError::new_err("the parser is not finished yet")),
        }
    }

    /// Whether `finish()` has been called (also `True` after `into_dom()`).
    #[getter]
    fn is_finished(&self) -> bool {
        matches!(*self.state.lock(), ParserState::Finished(..) | ParserState::Dropped)
    }

    /// Whether the parser has been consumed by `into_dom()`.
    #[getter]
    fn is_converted(&self) -> bool {
        matches!(*self.state.lock(), ParserState::Dropped)
    }

    /// Returns a developer-facing string representation of this parser's current state.
    fn __repr__(&self) -> String {
        let state = self.state.lock();
        let mut fmt = repr::ReprFormatter::new_call("Parser");
        fmt.keyword(
            "state",
            match &*state {
                ParserState::OnHtml(..) => "parsing html",
                ParserState::OnXml(..) => "parsing xml",
                ParserState::Finished(..) => "finished",
                ParserState::Dropped => "converted",
            },
        );
        fmt.into_string()
    }
}

/// Parses HTML or XML `content` into a `TreeDom` without holding the GIL.
#[pyo3::pyfunction]
#[pyo3(signature=(content, options=from_pyobject::IntoParserOptions::default(), *, capacity=0))]
pub fn parse(
    py: pyo3::Python<'_>,
    content: from_pyobject::IntoBytesOrStr,
    options: from_pyobject::IntoParserOptions,
    mut capacity: usize,
) -> pyo3::PyResult<dom::PyTreeDom> {
    // Guess `capacity` when capacity == 0
    // to avoid reallocations
    if capacity == 0 {
        capacity = content.py_len() / 32;
    }

    let slice = content.as_slice();

    let dom = py.detach(|| {
        let mut state = ParserState::new(options, capacity);
        state.process(slice)?;
        pyo3::PyResult::Ok(state.finish().into_dom())
    })?;

    Ok(dom::PyTreeDom(lock::new_arc_mutex(dom)))
}
