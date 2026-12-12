//! Test-only fault injection over the in-memory medium.
use super::store::{Backend, Change, CommitError, Failure, Image, LoadError, MemoryBackend};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

/// What the next commit does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// Nothing is written; the caller is told it failed.
    FailBefore(Failure),
    /// Nothing is written, but the caller cannot tell.
    UnknownNotApplied,
    /// Everything is written, but the acknowledgement is lost.
    UnknownApplied,
}

/// Clones share the medium and the fault queue.
#[derive(Debug, Clone, Default)]
pub struct FaultyBackend {
    inner: MemoryBackend,
    faults: Arc<Mutex<VecDeque<Fault>>>,
}

impl FaultyBackend {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn inject(&self, fault: Fault) {
        self.faults.lock().unwrap().push_back(fault);
    }
}

impl Backend for FaultyBackend {
    fn load(&self) -> Result<Option<Image>, LoadError> {
        self.inner.load()
    }

    fn commit(&mut self, changes: &[Change]) -> Result<(), CommitError> {
        let fault = self.faults.lock().unwrap().pop_front();
        match fault {
            None => self.inner.commit(changes),
            Some(Fault::FailBefore(failure)) => Err(CommitError::Failed(failure)),
            Some(Fault::UnknownNotApplied) => Err(CommitError::Unknown),
            Some(Fault::UnknownApplied) => {
                self.inner.commit(changes)?;
                Err(CommitError::Unknown)
            }
        }
    }

    fn try_lock_writer(&mut self) -> bool {
        self.inner.try_lock_writer()
    }

    fn unlock_writer(&mut self) {
        self.inner.unlock_writer()
    }
}
