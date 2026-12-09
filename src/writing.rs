#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChapterId(u64);

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    EmptyTitle,
    InvalidRange,
    UnknownChapter,
    Conflict { actual: u64 },
    Exhausted,
}

#[derive(Debug)]
pub struct Chapter {
    id: ChapterId,
    title: String,
    text: String,
    revision: u64,
}

impl Chapter {
    pub fn id(&self) -> ChapterId { self.id }
    pub fn title(&self) -> &str { &self.title }
    pub fn text(&self) -> &str { &self.text }
    pub fn revision(&self) -> u64 { self.revision }
}

#[derive(Debug)]
pub struct Project {
    title: String,
    chapters: Vec<Chapter>,
    next_id: u64,
}

impl Project {
    pub fn new(title: String) -> Result<Self, Error> {
        if title.trim().is_empty() { return Err(Error::EmptyTitle); }
        Ok(Self { title, chapters: Vec::new(), next_id: 1 })
    }
    pub fn title(&self) -> &str { &self.title }
    pub fn chapters(&self) -> &[Chapter] { &self.chapters }
    pub fn add_chapter(&mut self, title: String) -> Result<ChapterId, Error> {
        if title.trim().is_empty() { return Err(Error::EmptyTitle); }
        let next = self.next_id.checked_add(1).ok_or(Error::Exhausted)?;
        let id = ChapterId(self.next_id);
        self.chapters.push(Chapter { id, title, text: String::new(), revision: 0 });
        self.next_id = next;
        Ok(id)
    }
    pub fn chapter(&self, id: ChapterId) -> Option<&Chapter> {
        self.chapters.iter().find(|c| c.id == id)
    }
    /// Byte-range edit against the current chapter revision.
    pub fn edit_range(&mut self, id: ChapterId, expected: u64, range: std::ops::Range<usize>, replacement: &str) -> Result<u64, Error> {
        let c = self.chapters.iter_mut().find(|c| c.id == id).ok_or(Error::UnknownChapter)?;
        if c.revision != expected { return Err(Error::Conflict { actual: c.revision }); }
        let selected = crate::text::slice(&c.text, range.clone()).map_err(|_| Error::InvalidRange)?;
        if selected == replacement { return Ok(c.revision); }
        let next = c.revision.checked_add(1).ok_or(Error::Exhausted)?;
        crate::text::replace(&mut c.text, range, replacement).map_err(|_| Error::InvalidRange)?;
        c.revision = next;
        Ok(next)
    }
    pub fn replace_text(&mut self, id: ChapterId, expected: u64, text: String) -> Result<u64, Error> {
        let c = self.chapters.iter_mut().find(|c| c.id == id).ok_or(Error::UnknownChapter)?;
        if c.revision != expected { return Err(Error::Conflict { actual: c.revision }); }
        if c.text == text { return Ok(c.revision); }
        let next = c.revision.checked_add(1).ok_or(Error::Exhausted)?;
        c.text = text;
        c.revision = next;
        Ok(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn project() -> Project { Project::new("Truyện".into()).unwrap() }

    #[test]
    fn empty_titles_rejected() {
        assert_eq!(Project::new("  ".into()).unwrap_err(), Error::EmptyTitle);
        let mut p = project();
        assert_eq!(p.add_chapter("\n".into()), Err(Error::EmptyTitle));
        assert!(p.chapters().is_empty());
        assert_eq!(p.next_id, 1);
    }
    #[test]
    fn duplicate_titles_distinct_ids() {
        let mut p = project();
        let a = p.add_chapter("Chương".into()).unwrap();
        let b = p.add_chapter("Chương".into()).unwrap();
        assert_ne!(a, b);
        assert_eq!(p.chapters()[0].id(), a);
        assert_eq!(p.chapters()[1].id(), b);
    }
    #[test]
    fn unicode_exact_and_noop() {
        let mut p = project();
        let id = p.add_chapter("Một".into()).unwrap();
        let text = "Tiếng Việt e\u{301} 漢字 👩‍💻\r\n";
        assert_eq!(p.replace_text(id, 0, text.into()), Ok(1));
        assert_eq!(p.chapter(id).unwrap().text().as_bytes(), text.as_bytes());
        assert_eq!(p.replace_text(id, 1, text.into()), Ok(1));
    }
    #[test]
    fn stale_revision_preserves_text() {
        let mut p = project();
        let id = p.add_chapter("Một".into()).unwrap();
        p.replace_text(id, 0, "new".into()).unwrap();
        assert_eq!(p.replace_text(id, 0, "old".into()), Err(Error::Conflict { actual: 1 }));
        assert_eq!(p.chapter(id).unwrap().text(), "new");
        assert_eq!(p.chapter(id).unwrap().revision(), 1);
    }
    #[test]
    fn unknown_chapter_rejected() {
        let mut p = project();
        assert_eq!(p.replace_text(ChapterId(99), 0, "x".into()), Err(Error::UnknownChapter));
        assert!(p.chapters().is_empty());
    }
    #[test]
    fn revision_overflow_preserves_state() {
        let mut p = project();
        let id = p.add_chapter("Một".into()).unwrap();
        p.chapters[0].revision = u64::MAX;
        assert_eq!(p.replace_text(id, u64::MAX, "x".into()), Err(Error::Exhausted));
        assert_eq!(p.chapter(id).unwrap().text(), "");
        assert_eq!(p.chapter(id).unwrap().revision(), u64::MAX);
    }
    #[test]
    fn id_overflow_preserves_state() {
        let mut p = project();
        p.next_id = u64::MAX;
        assert_eq!(p.add_chapter("Một".into()), Err(Error::Exhausted));
        assert!(p.chapters().is_empty());
        assert_eq!(p.next_id, u64::MAX);
    }
    #[test]
    fn range_edit_revision_and_rejection() {
        let mut p = project();
        let id = p.add_chapter("Một".into()).unwrap();
        p.replace_text(id, 0, "ế漢".into()).unwrap();
        assert_eq!(p.edit_range(id, 1, 1..3, "x"), Err(Error::InvalidRange));
        assert_eq!(p.edit_range(id, 0, 0..3, "x"), Err(Error::Conflict { actual: 1 }));
        assert_eq!(p.edit_range(id, 1, 0..3, "ế"), Ok(1));
        assert_eq!(p.edit_range(id, 1, 3..6, "日"), Ok(2));
        assert_eq!(p.chapter(id).unwrap().text(), "ế日");
        p.chapters[0].revision = u64::MAX;
        assert_eq!(p.edit_range(id, u64::MAX, 0..3, "x"), Err(Error::Exhausted));
        assert_eq!(p.chapter(id).unwrap().text(), "ế日");
        assert_eq!(p.chapter(id).unwrap().revision(), u64::MAX);
    }
}
