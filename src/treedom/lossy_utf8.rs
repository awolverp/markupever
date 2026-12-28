/// Incremental, lossy UTF-8 decoder sitting in front of a `TendrilSink<fmt::UTF8>`.
///
/// Accepts both pre-validated `&str` chunks (zero re-validation) and arbitrary raw `&[u8]`
/// chunks (buffering 1–3 trailing incomplete bytes across chunk boundaries). Invalid or
/// truncated byte sequences emit `U+FFFD` (`\u{FFFD}`) and record a parse error on the
/// underlying sink (matching `tendril::stream::Utf8LossyDecoder` while also allowing callers
/// to mix `bytes` and `str` chunks cleanly in the same stream).
pub struct LossyUtf8Decoder<S> {
    inner: S,
    /// Trailing incomplete UTF-8 prefix carried over from the previous `bytes` chunk.
    pending: [u8; 4],
    /// Number of valid bytes stored in `pending[..pending_len]` (`0..=3`).
    pending_len: u8,
}

impl<S> LossyUtf8Decoder<S>
where
    S: html5ever::tendril::TendrilSink<html5ever::tendril::fmt::UTF8>,
{
    #[inline]
    pub fn new(inner: S) -> Self {
        Self { inner, pending: [0; 4], pending_len: 0 }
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
            self.inner.process(html5ever::tendril::StrTendril::from_slice("\u{FFFD}"));
        }
        if !s.is_empty() {
            self.inner.process(html5ever::tendril::StrTendril::from_slice(s));
        }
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
                    self.inner.process(html5ever::tendril::StrTendril::from_slice(s));
                    self.pending_len = 0;
                    bytes = &bytes[take..];
                }
                Err(err) => {
                    let valid_up_to = err.valid_up_to();
                    if valid_up_to > 0 {
                        let valid = std::str::from_utf8(&self.pending[..valid_up_to]).unwrap();
                        self.inner.process(html5ever::tendril::StrTendril::from_slice(valid));
                        let consumed = valid_up_to - old_len;
                        self.pending_len = 0;
                        bytes = &bytes[consumed..];
                    } else if let Some(err_len) = err.error_len() {
                        self.inner.error("invalid byte sequence".into());
                        self.inner.process(html5ever::tendril::StrTendril::from_slice("\u{FFFD}"));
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
                    self.inner.process(html5ever::tendril::StrTendril::from_slice(s));
                    return;
                }
                Err(err) => {
                    let valid_up_to = err.valid_up_to();
                    if valid_up_to > 0 {
                        let valid = std::str::from_utf8(&bytes[..valid_up_to]).unwrap();
                        self.inner.process(html5ever::tendril::StrTendril::from_slice(valid));
                    }
                    match err.error_len() {
                        Some(err_len) => {
                            self.inner.error("invalid byte sequence".into());
                            self.inner
                                .process(html5ever::tendril::StrTendril::from_slice("\u{FFFD}"));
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
            self.inner.process(html5ever::tendril::StrTendril::from_slice("\u{FFFD}"));
        }
        self.inner.finish()
    }
}
