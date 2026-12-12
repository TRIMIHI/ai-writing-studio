//! A small, versioned binary encoding for W1 records (standard library only).
//! Little-endian integers; strings and lists carry a u64 length. Every decode
//! checks lengths and UTF-8 and must consume the whole input.

#[derive(Debug, Default)]
pub(crate) struct Writer(Vec<u8>);

impl Writer {
    pub(crate) fn new() -> Self {
        Self::default()
    }
    pub(crate) fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    pub(crate) fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub(crate) fn u64(&mut self, v: u64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub(crate) fn u128(&mut self, v: u128) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub(crate) fn opt_u64(&mut self, v: Option<u64>) {
        match v {
            None => self.u8(0),
            Some(v) => {
                self.u8(1);
                self.u64(v);
            }
        }
    }
    pub(crate) fn str(&mut self, v: &str) {
        self.u64(v.len() as u64);
        self.0.extend_from_slice(v.as_bytes());
    }
    pub(crate) fn bytes32(&mut self, v: &[u8; 32]) {
        self.0.extend_from_slice(v);
    }
    pub(crate) fn finish(self) -> Vec<u8> {
        self.0
    }
}

#[derive(Debug)]
pub(crate) struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    pub(crate) fn new(bytes: &'a [u8]) -> Self {
        Self(bytes)
    }
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        if n > self.0.len() {
            return None;
        }
        let (head, tail) = self.0.split_at(n);
        self.0 = tail;
        Some(head)
    }
    fn array<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.take(N)?.try_into().ok()
    }
    pub(crate) fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }
    pub(crate) fn u32(&mut self) -> Option<u32> {
        self.array().map(u32::from_le_bytes)
    }
    pub(crate) fn u64(&mut self) -> Option<u64> {
        self.array().map(u64::from_le_bytes)
    }
    pub(crate) fn u128(&mut self) -> Option<u128> {
        self.array().map(u128::from_le_bytes)
    }
    pub(crate) fn opt_u64(&mut self) -> Option<Option<u64>> {
        match self.u8()? {
            0 => Some(None),
            1 => self.u64().map(Some),
            _ => None,
        }
    }
    pub(crate) fn str(&mut self) -> Option<String> {
        let len = usize::try_from(self.u64()?).ok()?;
        String::from_utf8(self.take(len)?.to_vec()).ok()
    }
    pub(crate) fn bytes32(&mut self) -> Option<[u8; 32]> {
        self.array()
    }
    /// True when every byte was read.
    pub(crate) fn end(&self) -> bool {
        self.0.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn w1_a01_codec_round_trips_values() {
        let mut w = Writer::new();
        w.u8(7);
        w.u32(1);
        w.u64(u64::MAX);
        w.u128(0x0123_4567_89ab_cdef_0011_2233_4455_6677);
        w.opt_u64(None);
        w.opt_u64(Some(42));
        w.str("Chương một 第一章 🙂");
        let bytes = w.finish();
        let mut r = Reader::new(&bytes);
        assert_eq!(r.u8(), Some(7));
        assert_eq!(r.u32(), Some(1));
        assert_eq!(r.u64(), Some(u64::MAX));
        assert_eq!(r.u128(), Some(0x0123_4567_89ab_cdef_0011_2233_4455_6677));
        assert_eq!(r.opt_u64(), Some(None));
        assert_eq!(r.opt_u64(), Some(Some(42)));
        assert_eq!(r.str().as_deref(), Some("Chương một 第一章 🙂"));
        assert!(r.end());
    }

    #[test]
    fn w1_a11_codec_rejects_truncated_or_bad_input() {
        let mut w = Writer::new();
        w.str("abc");
        let bytes = w.finish();
        assert_eq!(Reader::new(&bytes[..bytes.len() - 1]).str(), None);
        let mut huge = Writer::new();
        huge.u64(u64::MAX);
        assert_eq!(Reader::new(&huge.finish()).str(), None);
        let mut bad = Writer::new();
        bad.u64(2);
        let mut bytes = bad.finish();
        bytes.extend_from_slice(&[0xff, 0xfe]);
        assert_eq!(Reader::new(&bytes).str(), None);
        assert_eq!(Reader::new(&[2]).opt_u64(), None);
        let mut r = Reader::new(&[1, 2]);
        assert_eq!(r.u8(), Some(1));
        assert!(!r.end());
    }
}
