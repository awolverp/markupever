/// Incremental, lossy UTF-8 decoder sitting in front of a `TendrilSink<fmt::UTF8>`.
///
/// Accepts both pre-validated `&str` chunks (zero re-validation) and arbitrary raw `&[u8]`
/// chunks (buffering 1–3 trailing incomplete bytes across chunk boundaries). Invalid or
/// truncated byte sequences emit `U+FFFD` (`\u{FFFD}`) and record a parse error on the
/// underlying sink (matching `tendril::stream::Utf8LossyDecoder` while also allowing callers
/// to mix `bytes` and `str` chunks cleanly in the same stream).
///
/// Also handles `discard_bom` once at the start of the stream, working around an upstream
/// `html5ever`/`xml5ever` bug where `Tokenizer::discard_bom` is never cleared after the first
/// `feed()` call and therefore strips `U+FEFF` at chunk boundaries or after `<script>`.
pub struct LossyUtf8Decoder<S> {
    inner: S,
    /// Whether to strip a single leading `U+FEFF` from the first non-empty decoded output.
    discard_bom: bool,
    /// Trailing incomplete UTF-8 prefix carried over from the previous `bytes` chunk.
    pending: [u8; 4],
    /// Number of valid bytes stored in `pending[..pending_len]` (`0..=3`).
    pending_len: u8,
}

#[inline]
fn forward<S>(inner: &mut S, discard_bom: &mut bool, mut s: &str)
where
    S: html5ever::tendril::TendrilSink<html5ever::tendril::fmt::UTF8>,
{
    if s.is_empty() {
        return;
    }
    if *discard_bom {
        *discard_bom = false;
        s = s.strip_prefix('\u{FEFF}').unwrap_or(s);
        if s.is_empty() {
            return;
        }
    }
    inner.process(html5ever::tendril::StrTendril::from_slice(s));
}

impl<S> LossyUtf8Decoder<S>
where
    S: html5ever::tendril::TendrilSink<html5ever::tendril::fmt::UTF8>,
{
    #[inline]
    pub fn new(inner: S, discard_bom: bool) -> Self {
        Self { inner, discard_bom, pending: [0; 4], pending_len: 0 }
    }

    /// Feeds a valid `&str` chunk directly into the sink.
    ///
    /// If a previous `bytes` chunk left an incomplete UTF-8 prefix pending, that prefix is
    /// flushed as `U+FFFD` with an `"invalid byte sequence"` error before forwarding `s`.
    #[cfg_attr(feature = "nightly", optimize(speed))]
    pub fn process_str(&mut self, s: &str) {
        if self.pending_len > 0 {
            self.pending_len = 0;
            self.inner.error("invalid byte sequence".into());
            forward(&mut self.inner, &mut self.discard_bom, "\u{FFFD}");
        }
        forward(&mut self.inner, &mut self.discard_bom, s);
    }

    /// Incrementally decodes a raw byte slice, stitching multi-byte code points split across
    /// chunk boundaries and replacing invalid sequences with `U+FFFD`.
    #[cfg_attr(feature = "nightly", optimize(speed))]
    pub fn process_bytes(&mut self, mut bytes: &[u8]) {
        if self.pending_len > 0 && !bytes.is_empty() {
            let old_len = self.pending_len as usize;
            let take = (4 - old_len).min(bytes.len());
            self.pending[old_len..old_len + take].copy_from_slice(&bytes[..take]);
            let combined_len = old_len + take;

            match std::str::from_utf8(&self.pending[..combined_len]) {
                Ok(s) => {
                    forward(&mut self.inner, &mut self.discard_bom, s);
                    self.pending_len = 0;
                    bytes = &bytes[take..];
                }
                Err(err) => {
                    let valid_up_to = err.valid_up_to();
                    if valid_up_to > 0 {
                        let valid = std::str::from_utf8(&self.pending[..valid_up_to]).unwrap();
                        forward(&mut self.inner, &mut self.discard_bom, valid);
                        let consumed = valid_up_to - old_len;
                        self.pending_len = 0;
                        bytes = &bytes[consumed..];
                    } else if let Some(err_len) = err.error_len() {
                        self.inner.error("invalid byte sequence".into());
                        forward(&mut self.inner, &mut self.discard_bom, "\u{FFFD}");
                        // `pending[..old_len]` was a valid incomplete prefix, so `err_len >= old_len`.
                        let consumed = err_len - old_len;
                        self.pending_len = 0;
                        bytes = &bytes[consumed..];
                    } else {
                        // Still an incomplete valid prefix (e.g., 2 of 4 bytes received so far).
                        self.pending_len = combined_len as u8;
                        return;
                    }
                }
            }
        }

        while !bytes.is_empty() {
            match std::str::from_utf8(bytes) {
                Ok(s) => {
                    forward(&mut self.inner, &mut self.discard_bom, s);
                    return;
                }
                Err(err) => {
                    let valid_up_to = err.valid_up_to();
                    if valid_up_to > 0 {
                        let valid = std::str::from_utf8(&bytes[..valid_up_to]).unwrap();
                        forward(&mut self.inner, &mut self.discard_bom, valid);
                    }
                    match err.error_len() {
                        Some(err_len) => {
                            self.inner.error("invalid byte sequence".into());
                            forward(&mut self.inner, &mut self.discard_bom, "\u{FFFD}");
                            bytes = &bytes[valid_up_to + err_len..];
                        }
                        None => {
                            let rem = &bytes[valid_up_to..];
                            self.pending[..rem.len()].copy_from_slice(rem);
                            self.pending_len = rem.len() as u8;
                            return;
                        }
                    }
                }
            }
        }
    }

    /// Flushes any dangling incomplete UTF-8 prefix at EOF as `U+FFFD` and finishes the sink.
    pub fn finish(mut self) -> S::Output {
        if self.pending_len > 0 {
            self.pending_len = 0;
            self.inner.error("incomplete byte sequence at end of stream".into());
            forward(&mut self.inner, &mut self.discard_bom, "\u{FFFD}");
        }
        self.inner.finish()
    }
}
