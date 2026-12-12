//! Save states for one chapter (W1 §5.1–§5.2, AA05, UI04).
//!
//! The editor keeps the user's buffer. "Saved" is shown only after the store
//! reports a durable acknowledgement. On failure the buffer is kept and the UI
//! can offer a retry or a safe copy; an unknown outcome needs reconciliation
//! before any retry (W1 §5.3).
use super::id::{ChapterId, RevisionId};
use super::store::{Backend, CommitError, Failure, SaveError, Store};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveState {
    Saved,
    Dirty,
    Saving,
    Failed(Failure),
    OutcomeUnknown,
}

/// Actions the UI may offer after a failed save.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Offer {
    Retry,
    SaveCopy,
}

/// One save in progress: the exact text and base it will commit.
#[derive(Debug)]
#[must_use]
pub struct SaveTicket {
    text: String,
    base: Option<RevisionId>,
}

#[derive(Debug)]
pub struct ChapterEditor {
    chapter: ChapterId,
    buffer: String,
    base: Option<RevisionId>,
    state: SaveState,
}

impl ChapterEditor {
    /// Start editing a chapter from its current head.
    pub fn open<B: Backend>(store: &Store<B>, chapter: ChapterId) -> Option<Self> {
        let base = store.head(chapter);
        let buffer = match base {
            Some(id) => store.revision(id)?.text().to_owned(),
            None => {
                store.chapter_exists(chapter).then_some(())?;
                String::new()
            }
        };
        Some(Self { chapter, buffer, base, state: SaveState::Saved })
    }

    pub fn chapter(&self) -> ChapterId {
        self.chapter
    }

    pub fn buffer(&self) -> &str {
        &self.buffer
    }

    pub fn base(&self) -> Option<RevisionId> {
        self.base
    }

    pub fn state(&self) -> SaveState {
        self.state
    }

    pub fn offers(&self) -> &'static [Offer] {
        match self.state {
            SaveState::Failed(_) => &[Offer::Retry, Offer::SaveCopy],
            _ => &[],
        }
    }

    /// Replace the buffer. A running save keeps its own copy of the text.
    pub fn edit(&mut self, text: &str) {
        self.buffer = text.to_owned();
        if self.state != SaveState::Saving {
            self.state = SaveState::Dirty;
        }
    }

    /// Begin a save; `None` when there is nothing to save, a save is running,
    /// or the last outcome is unknown and must be reconciled first.
    pub fn begin_save(&mut self) -> Option<SaveTicket> {
        match self.state {
            SaveState::Dirty | SaveState::Failed(_) => {
                self.state = SaveState::Saving;
                Some(SaveTicket { text: self.buffer.clone(), base: self.base })
            }
            SaveState::Saved | SaveState::Saving | SaveState::OutcomeUnknown => None,
        }
    }

    /// Commit the ticket and set the visible state from the store's answer.
    pub fn finish_save<B: Backend>(&mut self, ticket: SaveTicket, store: &mut Store<B>) -> SaveState {
        self.state = match store.save_revision(self.chapter, ticket.base, &ticket.text) {
            Ok(revision) => {
                self.base = Some(revision);
                if self.buffer == ticket.text { SaveState::Saved } else { SaveState::Dirty }
            }
            Err(SaveError::Commit(CommitError::Unknown)) => SaveState::OutcomeUnknown,
            Err(SaveError::Commit(CommitError::Failed(failure))) => SaveState::Failed(failure),
            Err(_) => SaveState::Failed(Failure::Invalid),
        };
        self.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::fake::{Fault, FaultyBackend};
    use crate::data::store::{Backend, Failure, Store};

    fn setup() -> (FaultyBackend, Store<FaultyBackend>, ChapterEditor) {
        let medium = FaultyBackend::new();
        let mut store = Store::create(medium.clone()).unwrap();
        let chapter = store.add_chapter("Chương 1").unwrap();
        let editor = ChapterEditor::open(&store, chapter).unwrap();
        (medium, store, editor)
    }

    fn revision_count(medium: &FaultyBackend) -> usize {
        medium.load().unwrap().unwrap().revisions.len()
    }

    // W1-A03 / AA05: "Saved" only after a durable acknowledgement; before it, "saving".
    #[test]
    fn w1_a03_saved_only_after_durable_ack() {
        let (_medium, mut store, mut editor) = setup();
        assert_eq!(editor.state(), SaveState::Saved);
        editor.edit("Trời vừa hửng sáng.");
        assert_eq!(editor.state(), SaveState::Dirty);
        let ticket = editor.begin_save().unwrap();
        assert_eq!(editor.state(), SaveState::Saving);
        assert_eq!(editor.finish_save(ticket, &mut store), SaveState::Saved);
        let head = store.head(editor.chapter()).unwrap();
        assert_eq!(store.revision(head).unwrap().text(), "Trời vừa hửng sáng.");
        assert_eq!(editor.base(), Some(head));
    }

    // W1-A03: an unknown outcome is never shown as saved.
    #[test]
    fn w1_a03_unknown_outcome_is_not_saved() {
        let (medium, mut store, mut editor) = setup();
        editor.edit("abc");
        medium.inject(Fault::UnknownApplied);
        let ticket = editor.begin_save().unwrap();
        assert_eq!(editor.finish_save(ticket, &mut store), SaveState::OutcomeUnknown);
        assert_eq!(editor.buffer(), "abc");
    }

    // W1-A03: typing during a save keeps the chapter dirty after the acknowledgement.
    #[test]
    fn w1_a03_edit_while_saving_stays_dirty_after_ack() {
        let (_medium, mut store, mut editor) = setup();
        editor.edit("một");
        let ticket = editor.begin_save().unwrap();
        editor.edit("một hai");
        assert_eq!(editor.finish_save(ticket, &mut store), SaveState::Dirty);
        assert_eq!(editor.buffer(), "một hai");
        let head = store.head(editor.chapter()).unwrap();
        assert_eq!(store.revision(head).unwrap().text(), "một");
        assert_eq!(editor.base(), Some(head));
    }

    // Nothing to save when clean; no second save while one is running.
    #[test]
    fn w1_a03_no_save_when_clean_or_already_saving() {
        let (_medium, _store, mut editor) = setup();
        assert!(editor.begin_save().is_none());
        editor.edit("x");
        let _ticket = editor.begin_save().unwrap();
        assert!(editor.begin_save().is_none());
    }

    // W1-A04: a fault before commit keeps the buffer and leaves no revision after reopen.
    #[test]
    fn w1_a04_fault_before_commit_keeps_buffer_and_no_revision() {
        for _ in 0..10 {
            let (medium, mut store, mut editor) = setup();
            editor.edit("Chưa lưu được");
            medium.inject(Fault::FailBefore(Failure::Io));
            let ticket = editor.begin_save().unwrap();
            assert_eq!(editor.finish_save(ticket, &mut store), SaveState::Failed(Failure::Io));
            assert_eq!(editor.buffer(), "Chưa lưu được");
            assert_eq!(revision_count(&medium), 0);
            let reopened = Store::open(medium.clone()).unwrap();
            assert_eq!(reopened.head(editor.chapter()), None);
        }
    }

    // W1-A13: disk full keeps the buffer and offers retry or a safe copy; retry then works.
    #[test]
    fn w1_a13_disk_full_keeps_buffer_and_offers_retry_or_copy() {
        let (medium, mut store, mut editor) = setup();
        editor.edit("Đoạn văn dài");
        medium.inject(Fault::FailBefore(Failure::DiskFull));
        let ticket = editor.begin_save().unwrap();
        assert_eq!(editor.finish_save(ticket, &mut store), SaveState::Failed(Failure::DiskFull));
        assert_eq!(editor.offers(), &[Offer::Retry, Offer::SaveCopy]);
        assert_eq!(editor.buffer(), "Đoạn văn dài");
        let ticket = editor.begin_save().unwrap();
        assert_eq!(editor.finish_save(ticket, &mut store), SaveState::Saved);
        assert_eq!(revision_count(&medium), 1);
        assert!(editor.offers().is_empty());
    }

    #[test]
    fn w1_a13_permission_denied_keeps_buffer() {
        let (medium, mut store, mut editor) = setup();
        editor.edit("x");
        medium.inject(Fault::FailBefore(Failure::PermissionDenied));
        let ticket = editor.begin_save().unwrap();
        assert_eq!(editor.finish_save(ticket, &mut store), SaveState::Failed(Failure::PermissionDenied));
        assert_eq!(editor.buffer(), "x");
        assert_eq!(editor.offers(), &[Offer::Retry, Offer::SaveCopy]);
    }
}
