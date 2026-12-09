use std::collections::VecDeque;

pub const HISTORY_ENTRIES: usize = 64;
pub const HISTORY_BYTES: usize = 8 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChapterId(u64);

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    EmptyTitle,
    InvalidRange,
    UnknownChapter,
    Conflict { actual: u64 },
    Exhausted,
    NoHistory,
}

#[derive(Debug)]
pub struct Chapter {
    id: ChapterId,
    title: String,
    text: String,
    revision: u64,
    undo: VecDeque<String>,
    redo: VecDeque<String>,
}

impl Chapter {
    pub fn id(&self) -> ChapterId { self.id }
    pub fn title(&self) -> &str { &self.title }
    pub fn text(&self) -> &str { &self.text }
    pub fn revision(&self) -> u64 { self.revision }
    pub fn can_undo(&self) -> bool { !self.undo.is_empty() }
    pub fn can_redo(&self) -> bool { !self.redo.is_empty() }
    pub fn history_bytes(&self) -> usize {
        self.undo.iter().chain(&self.redo).map(String::capacity).sum()
    }
    // ponytail: whole-text snapshots; replace with deltas only after profiling.
    // Preserve a contiguous history: if an adjacent snapshot cannot fit, clear both stacks.
    fn remember(&mut self, previous: String, undo: bool) {
        if previous.capacity() > HISTORY_BYTES {
            self.undo.clear();
            self.redo.clear();
            return;
        }
        while self.undo.len() + self.redo.len() >= HISTORY_ENTRIES
            || self.history_bytes() > HISTORY_BYTES - previous.capacity() {
            // Evict the farthest state, preferring the destination stack.
            let (first, second) = if undo {
                (&mut self.undo, &mut self.redo)
            } else {
                (&mut self.redo, &mut self.undo)
            };
            if first.pop_front().is_none() { second.pop_front(); }
        }
        if undo { self.undo.push_back(previous); } else { self.redo.push_back(previous); }
    }
    fn commit(&mut self, text: String, next: u64) {
        let previous = std::mem::replace(&mut self.text, text);
        self.redo.clear();
        self.remember(previous, true);
        self.revision = next;
    }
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
        self.chapters.push(Chapter { id, title, text: String::new(), revision: 0, undo: VecDeque::new(), redo: VecDeque::new() });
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
        let mut text = c.text.clone();
        crate::text::replace(&mut text, range, replacement).map_err(|_| Error::InvalidRange)?;
        c.commit(text, next);
        Ok(next)
    }
    pub fn replace_text(&mut self, id: ChapterId, expected: u64, text: String) -> Result<u64, Error> {
        let c = self.chapters.iter_mut().find(|c| c.id == id).ok_or(Error::UnknownChapter)?;
        if c.revision != expected { return Err(Error::Conflict { actual: c.revision }); }
        if c.text == text { return Ok(c.revision); }
        let next = c.revision.checked_add(1).ok_or(Error::Exhausted)?;
        c.commit(text, next);
        Ok(next)
    }
    pub fn undo(&mut self, id: ChapterId, expected: u64) -> Result<u64, Error> {
        self.restore(id, expected, true)
    }
    pub fn redo(&mut self, id: ChapterId, expected: u64) -> Result<u64, Error> {
        self.restore(id, expected, false)
    }
    fn restore(&mut self, id: ChapterId, expected: u64, undo: bool) -> Result<u64, Error> {
        let c = self.chapters.iter_mut().find(|c| c.id == id).ok_or(Error::UnknownChapter)?;
        if c.revision != expected { return Err(Error::Conflict { actual: c.revision }); }
        if (undo && !c.can_undo()) || (!undo && !c.can_redo()) { return Err(Error::NoHistory); }
        let next = c.revision.checked_add(1).ok_or(Error::Exhausted)?;
        let text = if undo { c.undo.pop_back() } else { c.redo.pop_back() }.ok_or(Error::NoHistory)?;
        let previous = std::mem::replace(&mut c.text, text);
        c.remember(previous, !undo);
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
    #[test]
    fn undo_redo_exact_unicode_and_monotonic_revision() {
        let mut p = project();
        let id = p.add_chapter("Một".into()).unwrap();
        let original = "ếe\u{301}👩‍💻\r\n";
        p.replace_text(id, 0, original.into()).unwrap();
        p.edit_range(id, 1, 0..3, "漢").unwrap();
        assert_eq!(p.undo(id, 2), Ok(3));
        assert_eq!(p.chapter(id).unwrap().text(), original);
        assert_eq!(p.undo(id, 3), Ok(4));
        assert_eq!(p.chapter(id).unwrap().text(), "");
        assert_eq!(p.redo(id, 4), Ok(5));
        assert_eq!(p.redo(id, 5), Ok(6));
        assert_eq!(p.chapter(id).unwrap().text(), "漢e\u{301}👩‍💻\r\n");
    }

    #[test]
    fn redo_survives_rejected_and_noop_edits_only() {
        let mut p = project();
        let id = p.add_chapter("Một".into()).unwrap();
        p.replace_text(id, 0, "ế".into()).unwrap();
        p.replace_text(id, 1, "漢".into()).unwrap();
        p.undo(id, 2).unwrap();
        assert_eq!(p.edit_range(id, 3, 1..2, "x"), Err(Error::InvalidRange));
        assert_eq!(p.replace_text(id, 3, "ế".into()), Ok(3));
        assert_eq!(p.redo(id, 2), Err(Error::Conflict { actual: 3 }));
        assert!(p.chapter(id).unwrap().can_redo());
        p.edit_range(id, 3, 0..3, "日").unwrap();
        assert_eq!(p.redo(id, 4), Err(Error::NoHistory));
        assert_eq!(p.undo(id, 4), Ok(5));
        assert_eq!(p.chapter(id).unwrap().text(), "ế");
    }

    #[test]
    fn empty_unknown_and_overflow_restore() {
        let mut p = project();
        let id = p.add_chapter("Một".into()).unwrap();
        assert_eq!(p.undo(id, 0), Err(Error::NoHistory));
        assert_eq!(p.redo(ChapterId(99), 0), Err(Error::UnknownChapter));
        p.replace_text(id, 0, "x".into()).unwrap();
        p.chapters[0].revision = u64::MAX;
        assert_eq!(p.undo(id, u64::MAX), Err(Error::Exhausted));
        assert!(p.chapter(id).unwrap().can_undo());
        assert_eq!(p.chapter(id).unwrap().text(), "x");
    }

    #[test]
    fn history_entry_limit_and_chapter_isolation() {
        let mut p = project();
        let a = p.add_chapter("A".into()).unwrap();
        let b = p.add_chapter("B".into()).unwrap();
        for i in 0..HISTORY_ENTRIES+2 {
            p.replace_text(a, i as u64, i.to_string()).unwrap();
        }
        assert_eq!(p.chapter(a).unwrap().undo.len(), HISTORY_ENTRIES);
        assert_eq!(p.undo(b, 0), Err(Error::NoHistory));
        for i in 0..HISTORY_ENTRIES {
            p.undo(a, (HISTORY_ENTRIES+2+i) as u64).unwrap();
        }
        assert_eq!(p.chapter(a).unwrap().text(), "1");
        assert_eq!(p.undo(a, (2*HISTORY_ENTRIES+2) as u64), Err(Error::NoHistory));
    }

    #[test]
    fn byte_budget_and_oversized_snapshot() {
        let mut p = project();
        let id = p.add_chapter("A".into()).unwrap();
        let large = "a".repeat(HISTORY_BYTES / 2 + 1);
        p.replace_text(id, 0, large.clone()).unwrap();
        p.replace_text(id, 1, large.replace('a', "b")).unwrap();
        p.replace_text(id, 2, "c".into()).unwrap();
        assert!(p.chapter(id).unwrap().history_bytes() <= HISTORY_BYTES);
        assert_eq!(p.chapter(id).unwrap().undo.len(), 1);
        p.replace_text(id, 3, "z".repeat(HISTORY_BYTES + 1)).unwrap();
        p.replace_text(id, 4, "small".into()).unwrap();
        assert!(!p.chapter(id).unwrap().can_undo());
        assert!(!p.chapter(id).unwrap().can_redo());
        assert_eq!(p.chapter(id).unwrap().text(), "small");
    }

    #[test]
    fn oversized_current_on_undo_clears_disconnected_history() {
        let mut p = project();
        let id = p.add_chapter("A".into()).unwrap();
        p.replace_text(id, 0, "small".into()).unwrap();
        p.replace_text(id, 1, "z".repeat(HISTORY_BYTES + 1)).unwrap();
        assert_eq!(p.undo(id, 2), Ok(3));
        assert_eq!(p.chapter(id).unwrap().text(), "small");
        assert!(!p.chapter(id).unwrap().can_redo());
        assert!(!p.chapter(id).unwrap().can_undo());
    }
}
